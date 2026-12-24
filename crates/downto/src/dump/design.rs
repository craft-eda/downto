//! The `design` dumps: the typed design as text for people and as JSON for
//! programs. Both begin with the name and version of the format.
use crate::design::DesignReport;
use crate::design::{
    ArrayValue, Design, DesignUnit, Direction, Elements, FORMAT, GenericKind, Known, Mode,
    ObjectKind, Part, Range, RegionKind, Resolution, SourceSpan, Type, TypeId, TypeKind, UnknownId,
    VERSION, Value,
};
use std::fmt::Write as _;

/// The most literals of an enumeration type the text dump lists; of a
/// longer one, such as CHARACTER, it gives the number. The JSON dump lists
/// every literal.
const LITERALS: usize = 32;

/// Print the design of `report` as text. A subtype is an entry of its
/// unit's table, `type N`; what is not known is `unknown N`, listed with
/// its reason and the code that explains it.
///
/// ```text
/// downto-design 1
/// top: work.top(rtl)
/// unit 0: work.top(rtl)
///   entity t.vhd:7..10
///   architecture t.vhd:73..76
///   type 0: natural = std.standard.integer range 0 to 2147483647
///   type 1: std.standard.bit enumeration ('0', '1') range '0' to '1'
///   type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
///   generic n : type 0 = 4 at t.vhd:23..24
///   port d : in type 2, unresolved at t.vhd:50..51
///   not yet emitted: instances (DS-7)
/// ```
pub fn design(report: &DesignReport) -> String {
    let d = &report.design;
    let mut out = format!("{FORMAT} {VERSION}\n");
    match d.top.and_then(|t| d.units.get(t.index())) {
        Some(u) => {
            let _ = write!(out, "top: {}", unit_name(u));
            if let Some(c) = &d.configuration {
                let _ = write!(out, " [configuration {c}]");
            }
            out.push('\n');
        }
        None => out.push_str("top: not elaborated\n"),
    }
    for (i, u) in d.units.iter().enumerate() {
        let _ = writeln!(out, "unit {i}: {}", unit_name(u));
        Text { design: d, unit: u }.unit(&mut out);
    }
    out
}

fn unit_name(u: &DesignUnit) -> String {
    let u = &u.unit;
    format!("{}.{}({})", u.library, u.entity, u.architecture)
}

fn mode(m: Mode) -> &'static str {
    match m {
        Mode::In => "in",
        Mode::Out => "out",
        Mode::Inout => "inout",
        Mode::Buffer => "buffer",
        Mode::Linkage => "linkage",
    }
}

fn direction(d: Direction) -> &'static str {
    match d {
        Direction::To => "to",
        Direction::Downto => "downto",
    }
}

/// The text dump of one unit.
struct Text<'a> {
    design: &'a Design,
    unit: &'a DesignUnit,
}

impl Text<'_> {
    fn unit(&self, out: &mut String) {
        let u = &self.unit.unit;
        let place = |id| self.place(self.unit.span(id));
        let _ = writeln!(out, "  entity {}", place(u.entity_span));
        let _ = writeln!(out, "  architecture {}", place(u.architecture_span));
        for (i, t) in u.types.iter().enumerate() {
            let _ = writeln!(out, "  type {i}: {}", self.ty(t));
        }
        for (i, (x, e)) in u.unknowns.iter().zip(&self.unit.explanations).enumerate() {
            let _ = writeln!(
                out,
                "  unknown {i}: {}, {}: {} at {}",
                x.reason.word(),
                e.code,
                e.message,
                self.place(e.span)
            );
        }
        for g in &u.generics {
            let _ = write!(out, "  generic {} : ", g.name);
            let _ = match &g.kind {
                GenericKind::Constant { ty, value } => {
                    write!(out, "{} = {}", type_ref(ty), self.known(value, ty))
                }
                GenericKind::Type { ty } => write!(out, "type is {}", type_ref(ty)),
                GenericKind::Subprogram { denotes } => {
                    write!(out, "subprogram is {}", name_ref(denotes))
                }
                GenericKind::Package { denotes } => write!(out, "package is {}", name_ref(denotes)),
            };
            let _ = writeln!(out, " at {}", place(g.span));
        }
        for p in &u.ports {
            let o = &u.objects[p.object.index()];
            let _ = write!(
                out,
                "  port {} : {} {}",
                o.name,
                mode(p.mode),
                type_ref(&o.ty)
            );
            if let ObjectKind::Port { resolution } = &o.kind {
                let _ = write!(out, ", {}", resolved(resolution));
            }
            let _ = writeln!(out, " at {}", place(o.span));
        }
        for p in &u.pending {
            let _ = writeln!(out, "  not yet emitted: {} ({})", p.word(), p.requirement());
        }
    }

    fn place(&self, s: SourceSpan) -> String {
        let path = self
            .design
            .files
            .get(s.file as usize)
            .map_or("?", |f| &*f.path);
        format!("{path}:{}..{}", s.start, s.end)
    }

    fn ty(&self, t: &Type) -> String {
        let mut text = String::new();
        if let Some(m) = &t.mark {
            let _ = write!(text, "{m} = ");
        }
        text.push_str(&t.base);
        let of = |i: i64| scalar(t, i);
        let bounds = |r: &Range| {
            format!(
                " range {} {} {}",
                of(r.left),
                direction(r.direction),
                of(r.right)
            )
        };
        match &t.kind {
            TypeKind::Enumeration { literals, range } => {
                if literals.len() > LITERALS {
                    let _ = write!(text, " enumeration ({} literals)", literals.len());
                } else {
                    let list: Vec<&str> = literals.iter().map(|l| l.as_str()).collect();
                    let _ = write!(text, " enumeration ({})", list.join(", "));
                }
                text.push_str(&bounds(range));
            }
            TypeKind::Integer { range } => text.push_str(&bounds(range)),
            TypeKind::Physical { units, range } => {
                let list: Vec<String> = units
                    .iter()
                    .map(|u| match u.position {
                        Known::Known(p) => format!("{} = {p}", u.name),
                        Known::Unknown(x) => format!("{} = {}", u.name, unknown(x)),
                    })
                    .collect();
                let _ = write!(text, " physical ({})", list.join(", "));
                text.push_str(&bounds(range));
            }
            TypeKind::Floating { range } => {
                let _ = write!(
                    text,
                    " range {:?} {} {:?}",
                    range.left.get(),
                    direction(range.direction),
                    range.right.get()
                );
            }
            TypeKind::Array { indexes, element } => {
                let list: Vec<String> = indexes
                    .iter()
                    .map(|i| match &i.range {
                        Known::Known(r) => {
                            format!("type {} range {}", i.ty.0, self.index_range(i.ty, r))
                        }
                        Known::Unknown(x) => format!("type {} range {}", i.ty.0, unknown(*x)),
                    })
                    .collect();
                let _ = write!(text, " array ({}) of type {}", list.join(", "), element.0);
            }
            TypeKind::Record { fields } => {
                let list: Vec<String> = fields
                    .iter()
                    .map(|f| format!("{} : type {}", f.name, f.ty.0))
                    .collect();
                let _ = write!(text, " record ({})", list.join("; "));
            }
            TypeKind::Access { designated } => {
                let _ = write!(text, " access {}", type_ref(designated));
            }
            TypeKind::File { of } => {
                let _ = write!(text, " file of {}", type_ref(of));
            }
            TypeKind::Protected => text.push_str(" protected"),
        }
        text
    }

    fn entry(&self, id: TypeId) -> &Type {
        &self.unit.unit.types[id.index()]
    }

    fn index_range(&self, ty: TypeId, r: &Range) -> String {
        let t = self.entry(ty);
        format!(
            "{} {} {}",
            scalar(t, r.left),
            direction(r.direction),
            scalar(t, r.right)
        )
    }

    fn known(&self, v: &Known<Value>, ty: &Known<TypeId>) -> String {
        match v {
            Known::Known(v) => self.value(v, ty.known().copied()),
            Known::Unknown(u) => unknown(*u),
        }
    }

    /// A value as a literal or aggregate: an array of a character type as a
    /// string, followed by its index ranges.
    fn value(&self, v: &Value, ty: Option<TypeId>) -> String {
        let t = ty.map(|t| self.entry(t));
        match v {
            Value::Integer(i) => t.map_or_else(|| i.to_string(), |t| scalar(t, *i)),
            Value::Real(r) => format!("{:?}", r.get()),
            Value::Array(a) => self.array(a, t),
            Value::Record(list) => {
                let fields = match t.map(|t| &t.kind) {
                    Some(TypeKind::Record { fields }) => fields.as_slice(),
                    _ => &[],
                };
                let list: Vec<String> = list
                    .iter()
                    .enumerate()
                    .map(|(i, v)| match fields.get(i) {
                        Some(f) => format!("{} => {}", f.name, self.value(v, Some(f.ty))),
                        None => self.value(v, None),
                    })
                    .collect();
                format!("({})", list.join(", "))
            }
        }
    }

    fn array(&self, a: &ArrayValue, t: Option<&Type>) -> String {
        let (indexes, element) = match t.map(|t| &t.kind) {
            Some(TypeKind::Array { indexes, element }) => (indexes.as_slice(), Some(*element)),
            _ => (&[][..], None),
        };
        let one = |i: i64| self.value(&Value::Integer(i), element);
        let items: Vec<String> = match &a.elements {
            Elements::Positions(v) => v.iter().map(|&i| one(i64::from(i))).collect(),
            Elements::Integers(v) => v.iter().map(|&i| one(i)).collect(),
            Elements::Reals(v) => v.iter().map(|r| format!("{:?}", r.get())).collect(),
            Elements::Composites(v) => v.iter().map(|v| self.value(v, element)).collect(),
        };
        // The character of each element that is a character literal.
        let glyphs: Option<Vec<&str>> = match element.map(|e| &self.entry(e).kind) {
            Some(TypeKind::Enumeration { literals, .. })
                if literals.iter().any(|l| l.as_str().starts_with('\'')) =>
            {
                items
                    .iter()
                    .map(|i| i.strip_prefix('\'')?.strip_suffix('\''))
                    .collect()
            }
            _ => None,
        };
        let mut text = match glyphs {
            Some(g) => format!("\"{}\"", g.concat().replace('"', "\"\"")),
            None => format!("({})", items.join(", ")),
        };
        for (i, r) in a.ranges.iter().enumerate() {
            let range = match indexes.get(i) {
                Some(x) => self.index_range(x.ty, r),
                None => format!("{} {} {}", r.left, direction(r.direction), r.right),
            };
            let _ = write!(text, " ({range})");
        }
        text
    }
}

fn unknown(u: UnknownId) -> String {
    format!("unknown {}", u.0)
}

fn type_ref(t: &Known<TypeId>) -> String {
    match t {
        Known::Known(t) => format!("type {}", t.0),
        Known::Unknown(u) => unknown(*u),
    }
}

fn name_ref(n: &Known<std::sync::Arc<str>>) -> String {
    match n {
        Known::Known(n) => n.to_string(),
        Known::Unknown(u) => unknown(*u),
    }
}

/// A scalar of type `t`: the literal of an enumeration value, a physical
/// value in its primary unit, an integer.
fn scalar(t: &Type, i: i64) -> String {
    match &t.kind {
        TypeKind::Enumeration { literals, .. } => usize::try_from(i)
            .ok()
            .and_then(|i| literals.get(i))
            .map_or_else(|| i.to_string(), ToString::to_string),
        TypeKind::Physical { units, .. } => match units.first() {
            Some(u) => format!("{i} {}", u.name),
            None => i.to_string(),
        },
        _ => i.to_string(),
    }
}

fn resolved(r: &Resolution) -> String {
    match r {
        Resolution::Unresolved => "unresolved".into(),
        Resolution::Function(f) => format!("resolved by {f}"),
        Resolution::Elements(r) => format!("elements {}", resolved(r)),
        Resolution::Fields(list) => {
            let list: Vec<String> = list.iter().map(resolved).collect();
            format!("fields ({})", list.join("; "))
        }
        Resolution::Unknown(u) => format!("resolution {}", unknown(*u)),
    }
}

/// Print the design of `report` as one line of JSON in the canonical form
/// of the format: no white space, the members of each object always
/// present and in the order of the fields of [`crate::design`], `null` for
/// what is absent, integers in decimal, up to 64 bits.
///
/// - A span is `[file,start,end]`, with the index of the file and byte
///   offsets of its UTF-8 text.
/// - A range is `[left,"to",right]` or `[left,"downto",right]`.
/// - What can be unknown is itself, or `{"unknown":N}` with the index of
///   the entry of `unknowns`, whose `code`, `message` and `span` are those
///   of the diagnostic that explains it.
/// - A value is an integer or position number, `{"real":"1.5"}` with the
///   shortest decimal that reads back as the same binary64 number,
///   `{"ranges":[...],"elements":[...]}` or `{"record":[...]}`.
/// - A table of a part that `pending` lists is `null`, or holds only what is
///   emitted: the ports among `objects`, and the block of the design entity
///   among `regions`.
pub fn design_json(report: &DesignReport) -> String {
    let d = &report.design;
    let mut j = Json(String::new());
    j.0.push_str("{\"format\":");
    j.string(FORMAT);
    let _ = write!(j.0, ",\"version\":{VERSION},\"files\":");
    j.list(&d.files, |j, f| {
        j.0.push_str("{\"path\":");
        j.string(&f.path);
        j.0.push_str(",\"library\":");
        j.string(f.library.as_str());
        j.0.push('}');
    });
    j.0.push_str(",\"configuration\":");
    j.option(d.configuration.as_ref(), |j, c| j.string(c.as_str()));
    j.0.push_str(",\"top\":");
    j.option(d.top, |j, t| j.number(t.0));
    j.0.push_str(",\"units\":");
    j.list(&d.units, Json::unit);
    j.0.push_str("}\n");
    j.0
}

/// A JSON text being written.
struct Json(String);

impl Json {
    /// A string with the escapes of RFC 8259 that must be written, the
    /// short forms where they exist, and no others.
    fn string(&mut self, s: &str) {
        self.0.push('"');
        for c in s.chars() {
            match c {
                '"' => self.0.push_str("\\\""),
                '\\' => self.0.push_str("\\\\"),
                '\u{8}' => self.0.push_str("\\b"),
                '\u{c}' => self.0.push_str("\\f"),
                '\n' => self.0.push_str("\\n"),
                '\r' => self.0.push_str("\\r"),
                '\t' => self.0.push_str("\\t"),
                c if c < ' ' => {
                    let _ = write!(self.0, "\\u{:04x}", c as u32);
                }
                c => self.0.push(c),
            }
        }
        self.0.push('"');
    }

    fn number(&mut self, n: impl std::fmt::Display) {
        let _ = write!(self.0, "{n}");
    }

    fn list<T>(&mut self, items: impl IntoIterator<Item = T>, mut f: impl FnMut(&mut Self, T)) {
        self.0.push('[');
        for (i, x) in items.into_iter().enumerate() {
            if i > 0 {
                self.0.push(',');
            }
            f(self, x);
        }
        self.0.push(']');
    }

    fn option<T>(&mut self, x: Option<T>, f: impl FnOnce(&mut Self, T)) {
        match x {
            Some(x) => f(self, x),
            None => self.0.push_str("null"),
        }
    }

    fn known<T>(&mut self, x: &Known<T>, f: impl FnOnce(&mut Self, &T)) {
        match x {
            Known::Known(x) => f(self, x),
            Known::Unknown(u) => self.unknown(*u),
        }
    }

    fn unknown(&mut self, u: UnknownId) {
        let _ = write!(self.0, "{{\"unknown\":{}}}", u.0);
    }

    fn span(&mut self, s: SourceSpan) {
        let _ = write!(self.0, "[{},{},{}]", s.file, s.start, s.end);
    }

    fn range(&mut self, r: &Range) {
        let _ = write!(
            self.0,
            "[{},\"{}\",{}]",
            r.left,
            direction(r.direction),
            r.right
        );
    }

    fn type_id(&mut self, t: &Known<TypeId>) {
        self.known(t, |j, t| j.number(t.0));
    }

    fn unit(&mut self, d: &DesignUnit) {
        let u = &d.unit;
        self.0.push_str("{\"library\":");
        self.string(u.library.as_str());
        self.0.push_str(",\"entity\":");
        self.string(u.entity.as_str());
        self.0.push_str(",\"architecture\":");
        self.string(u.architecture.as_str());
        self.0.push_str(",\"entity_span\":");
        self.span(d.span(u.entity_span));
        self.0.push_str(",\"architecture_span\":");
        self.span(d.span(u.architecture_span));
        self.0.push_str(",\"types\":");
        self.list(&u.types, Self::ty);
        self.0.push_str(",\"unknowns\":");
        self.list(u.unknowns.iter().zip(&d.explanations), |j, (x, e)| {
            let _ = write!(j.0, "{{\"reason\":\"{}\",\"code\":", x.reason.word());
            j.string(e.code);
            j.0.push_str(",\"message\":");
            j.string(&e.message);
            j.0.push_str(",\"span\":");
            j.span(e.span);
            j.0.push('}');
        });
        self.0.push_str(",\"generics\":");
        self.list(&u.generics, |j, g| {
            j.0.push_str("{\"name\":");
            j.string(g.name.as_str());
            match &g.kind {
                GenericKind::Constant { ty, value } => {
                    j.0.push_str(",\"kind\":\"constant\",\"type\":");
                    j.type_id(ty);
                    j.0.push_str(",\"value\":");
                    j.known(value, Self::value);
                }
                GenericKind::Type { ty } => {
                    j.0.push_str(",\"kind\":\"type\",\"type\":");
                    j.type_id(ty);
                }
                GenericKind::Subprogram { denotes } => {
                    j.0.push_str(",\"kind\":\"subprogram\",\"denotes\":");
                    j.known(denotes, |j, n| j.string(n));
                }
                GenericKind::Package { denotes } => {
                    j.0.push_str(",\"kind\":\"package\",\"denotes\":");
                    j.known(denotes, |j, n| j.string(n));
                }
            }
            j.0.push_str(",\"span\":");
            j.span(d.span(g.span));
            j.0.push('}');
        });
        self.0.push_str(",\"ports\":");
        self.list(&u.ports, |j, p| {
            let _ = write!(
                j.0,
                "{{\"object\":{},\"mode\":\"{}\",\"default\":",
                p.object.0,
                mode(p.mode)
            );
            j.option(p.default.as_ref(), |j, v| j.known(v, Self::value));
            j.0.push('}');
        });
        self.0.push_str(",\"objects\":");
        self.list(&u.objects, |j, o| {
            j.0.push_str("{\"name\":");
            j.string(o.name.as_str());
            j.object_kind(&o.kind);
            j.0.push_str(",\"type\":");
            j.type_id(&o.ty);
            j.0.push_str(",\"value\":");
            j.option(o.value.as_ref(), |j, v| j.known(v, Self::value));
            let _ = write!(j.0, ",\"region\":{},\"span\":", o.region.0);
            j.span(d.span(o.span));
            j.0.push('}');
        });
        self.table("globals", Part::DeclaredObjects);
        self.0.push_str(",\"regions\":");
        self.list(&u.regions, |j, r| {
            j.0.push_str("{\"parent\":");
            j.option(r.parent, |j, p| j.number(p.0));
            j.0.push_str(",\"label\":");
            j.option(r.label.as_ref(), |j, l| j.string(l.as_str()));
            j.0.push_str(",\"kind\":");
            j.string(match r.kind {
                RegionKind::DesignEntity => "design_entity",
                RegionKind::Block { .. } => "block",
                RegionKind::ForGenerate { .. } => "for_generate",
                RegionKind::Alternative { .. } => "alternative",
            });
            j.0.push_str(",\"span\":");
            j.span(d.span(r.span));
            j.0.push('}');
        });
        self.table("instances", Part::Instances);
        self.table("processes", Part::Processes);
        self.table("subprograms", Part::Subprograms);
        self.table("exprs", Part::Processes);
        self.table("stmts", Part::Processes);
        self.table("attributes", Part::Attributes);
        debug_assert!(
            [
                Part::DeclaredObjects,
                Part::Regions,
                Part::Instances,
                Part::Processes,
                Part::Subprograms,
                Part::Attributes
            ]
            .iter()
            .all(|p| u.pending.contains(p)),
            "a part is emitted that the dump does not print"
        );
        self.0.push_str(",\"pending\":");
        self.list(&u.pending, |j, p| {
            j.0.push_str("{\"part\":");
            j.string(p.word());
            j.0.push_str(",\"requirement\":");
            j.string(p.requirement());
            j.0.push('}');
        });
        self.0.push('}');
    }

    /// A table this version leaves out, which `part` of `pending` says.
    fn table(&mut self, name: &str, _part: Part) {
        let _ = write!(self.0, ",\"{name}\":null");
    }

    fn object_kind(&mut self, k: &ObjectKind) {
        let resolution = |j: &mut Self, r: &Resolution| {
            j.0.push_str(",\"resolution\":");
            j.resolution(r);
        };
        match k {
            ObjectKind::Port { resolution: r } => {
                self.0.push_str(",\"kind\":\"port\"");
                resolution(self, r);
            }
            ObjectKind::Signal { resolution: r, .. } => {
                self.0.push_str(",\"kind\":\"signal\"");
                resolution(self, r);
            }
            ObjectKind::Constant => self.0.push_str(",\"kind\":\"constant\""),
            ObjectKind::Variable { shared } => {
                let _ = write!(self.0, ",\"kind\":\"variable\",\"shared\":{shared}");
            }
            ObjectKind::File => self.0.push_str(",\"kind\":\"file\""),
            ObjectKind::LoopParameter => self.0.push_str(",\"kind\":\"loop_parameter\""),
            ObjectKind::Parameter => self.0.push_str(",\"kind\":\"parameter\""),
        }
    }

    fn resolution(&mut self, r: &Resolution) {
        match r {
            Resolution::Unresolved => self.0.push_str("null"),
            Resolution::Function(f) => {
                self.0.push_str("{\"function\":");
                self.string(f);
                self.0.push('}');
            }
            Resolution::Elements(r) => {
                self.0.push_str("{\"elements\":");
                self.resolution(r);
                self.0.push('}');
            }
            Resolution::Fields(list) => {
                self.0.push_str("{\"fields\":");
                self.list(list, Self::resolution);
                self.0.push('}');
            }
            Resolution::Unknown(u) => self.unknown(*u),
        }
    }

    fn ty(&mut self, t: &Type) {
        self.0.push_str("{\"base\":");
        self.string(&t.base);
        self.0.push_str(",\"mark\":");
        self.option(t.mark.as_ref(), |j, m| j.string(m.as_str()));
        match &t.kind {
            TypeKind::Enumeration { literals, range } => {
                self.0.push_str(",\"kind\":\"enumeration\",\"literals\":");
                self.list(literals, |j, l| j.string(l.as_str()));
                self.0.push_str(",\"range\":");
                self.range(range);
            }
            TypeKind::Integer { range } => {
                self.0.push_str(",\"kind\":\"integer\",\"range\":");
                self.range(range);
            }
            TypeKind::Physical { units, range } => {
                self.0.push_str(",\"kind\":\"physical\",\"units\":");
                self.list(units, |j, u| {
                    j.0.push_str("{\"name\":");
                    j.string(u.name.as_str());
                    j.0.push_str(",\"position\":");
                    j.known(&u.position, |j, p| j.number(p));
                    j.0.push('}');
                });
                self.0.push_str(",\"range\":");
                self.range(range);
            }
            TypeKind::Floating { range } => {
                let _ = write!(
                    self.0,
                    ",\"kind\":\"floating\",\"range\":[\"{:?}\",\"{}\",\"{:?}\"]",
                    range.left.get(),
                    direction(range.direction),
                    range.right.get()
                );
            }
            TypeKind::Array { indexes, element } => {
                self.0.push_str(",\"kind\":\"array\",\"indexes\":");
                self.list(indexes, |j, i| {
                    let _ = write!(j.0, "{{\"type\":{},\"range\":", i.ty.0);
                    j.known(&i.range, Self::range);
                    j.0.push('}');
                });
                let _ = write!(self.0, ",\"element\":{}", element.0);
            }
            TypeKind::Record { fields } => {
                self.0.push_str(",\"kind\":\"record\",\"fields\":");
                self.list(fields, |j, f| {
                    j.0.push_str("{\"name\":");
                    j.string(f.name.as_str());
                    let _ = write!(j.0, ",\"type\":{}}}", f.ty.0);
                });
            }
            TypeKind::Access { designated } => {
                self.0.push_str(",\"kind\":\"access\",\"designated\":");
                self.type_id(designated);
            }
            TypeKind::File { of } => {
                self.0.push_str(",\"kind\":\"file\",\"of\":");
                self.type_id(of);
            }
            TypeKind::Protected => self.0.push_str(",\"kind\":\"protected\""),
        }
        self.0.push('}');
    }

    fn value(&mut self, v: &Value) {
        match v {
            Value::Integer(i) => self.number(i),
            Value::Real(r) => {
                let _ = write!(self.0, "{{\"real\":\"{:?}\"}}", r.get());
            }
            Value::Array(a) => {
                self.0.push_str("{\"ranges\":");
                self.list(&a.ranges, Self::range);
                self.0.push_str(",\"elements\":");
                match &a.elements {
                    Elements::Positions(v) => self.list(v, Self::number),
                    Elements::Integers(v) => self.list(v, Self::number),
                    Elements::Reals(v) => self.list(v, |j, r| j.value(&Value::Real(*r))),
                    Elements::Composites(v) => self.list(v, Self::value),
                }
                self.0.push('}');
            }
            Value::Record(list) => {
                self.0.push_str("{\"record\":");
                self.list(list, Self::value);
                self.0.push('}');
            }
        }
    }
}
