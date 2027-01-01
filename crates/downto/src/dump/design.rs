//! The `design` dumps: the typed design as text for people and as JSON for
//! programs. Both begin with the name and version of the format.
use crate::base::Name;
use crate::design::{
    ArrayValue, Attributed, BaseType, Binding, BlackBoxGenericKind, Bounds, Connection, Conversion,
    DeclarationId, Design, DesignReport, DesignUnit, Direction, Elements, FORMAT, FileOpen,
    Generic, GenericKind, GlobalOrigin, IndexRange, Init, Instance, Known, Mode, Object, ObjectId,
    ObjectKind, Operation, PackageActual, Port, Range, Real, Region, RegionId, RegionKind,
    Resolution, Segment, Selector, SignalKind, SourceSpan, SubprogramActual, Type, TypeId,
    TypeKind, UnknownId, VERSION, Value,
};
use std::fmt::Write as _;

mod expr;
mod json;
mod stmt;
mod word;

pub use json::{design_json, word_json};
pub use word::word;

/// The most literals of an enumeration type the text dump lists; of a
/// longer one, such as CHARACTER, it gives the number. The JSON dump lists
/// every literal.
const LITERALS: usize = 32;

/// Print the design of `report` as text, for people to read: its layout can
/// change without a new version. A subtype is an entry of its unit's table,
/// `type N`; what is not known is `unknown N`, listed with its reason and
/// the diagnostic that explains it.
///
/// ```text
/// downto-design 6
/// top: work.top(rtl)
/// unit 0: work.top(rtl)
///   entity t.vhd:7..10
///   architecture t.vhd:73..76
///   type 0: natural = std.standard.integer range 0 to 2147483647
///   type 1: std.standard.bit enumeration ('0', '1') range '0' to '1'
///   type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
///   generic n : type 0 = 4 at t.vhd:23..24
///   port d : in type 2, unresolved at t.vhd:50..51
///   signal s : type 2, unresolved = "0000" (3 downto 0) at t.vhd:90..91
///   block 1 g in 0: for generate, i : type 0 = 2 at t.vhd:120..121
///   instance u in block 1: unit 0 [component work.top(rtl).leaf] at t.vhd:150..151
///     port 0 => s(2)
///   process p in block 0: assignment on s at t.vhd:180..181
///     q <= s(0) after 1 ns
///   process r in block 0: process on list clk at t.vhd:200..201
///     variable v : type 0 at t.vhd:210..211
///     if (clk = '1') : type 3
///       v := (v + 1) : type 0
///   subprogram 0: function work.p.inc[std.standard.integer return
///   std.standard.integer] return type 0 at t.vhd:230..233
///     parameter a : constant in type 0 at t.vhd:234..235
///     return (a + 1) : type 0
///   attribute work.top(rtl).keep of signal s : type 3 = true at t.vhd:250..254
///   not yet emitted: attributes (DS-5)
/// ```
pub fn design(report: &DesignReport) -> String {
    let d = &report.design;
    let mut out = format!("{FORMAT} {VERSION}\n");
    top(d, &mut out);
    for (i, u) in d.units.iter().enumerate() {
        let _ = writeln!(out, "unit {i}: {}", u.name());
        let text = Text {
            design: d,
            unit: u,
            added: &[],
        };
        text.tables(&mut out);
        text.unit(&mut out);
    }
    out
}

/// The line that names the root.
fn top(d: &Design, out: &mut String) {
    match d.top {
        Some(t) => {
            let _ = write!(out, "top: {}", d.units[t.index()].name());
            if let Some(c) = &d.configuration {
                let _ = write!(out, " [configuration {c}]");
            }
            out.push('\n');
        }
        None => out.push_str("top: not elaborated\n"),
    }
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
    /// Subtypes that count on after those of the unit.
    added: &'a [Type],
}

impl Text<'_> {
    /// The tables of the unit up to its instances.
    fn tables(&self, out: &mut String) {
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
                "  unknown {i}: {}: {}, {} at {}: {}",
                x.what,
                e.reason.word(),
                e.code,
                self.place(e.span),
                e.message,
            );
        }
        self.interface(&u.generics, &u.ports, "  ", out);
        // The objects each block declares, without those of its header and
        // those of a process, which stand there.
        let mut shown = vec![false; u.objects.len()];
        for p in &u.processes {
            p.locals.iter().for_each(|o| shown[o.index()] = true);
        }
        for s in &u.subprograms {
            s.locals.iter().for_each(|o| shown[o.index()] = true);
            (s.parameters.iter()).for_each(|p| shown[p.object.index()] = true);
        }
        let mut lists: Vec<&[Generic]> = vec![&u.generics];
        for r in &u.regions {
            match &r.kind {
                RegionKind::Block { generics, .. } => lists.push(generics),
                RegionKind::ForGenerate { parameter } => shown[parameter.index()] = true,
                _ => {}
            }
        }
        while let Some(list) = lists.pop() {
            for g in list {
                match &g.kind {
                    GenericKind::Constant(o) => shown[o.index()] = true,
                    GenericKind::Package(Known::Known(PackageActual::Local {
                        generics, ..
                    })) => lists.push(generics),
                    _ => {}
                }
            }
        }
        let mut declared: Vec<Vec<&Object>> = vec![Vec::new(); u.regions.len()];
        for (o, shown) in u.objects.iter().zip(shown) {
            if !shown && !matches!(o.kind, ObjectKind::Port { .. } | ObjectKind::LoopParameter) {
                declared[o.region.index()].push(o);
            }
        }
        for (i, r) in u.regions.iter().enumerate() {
            let indent = if i == 0 { "  " } else { "    " };
            if i > 0 {
                self.region(i, r, out);
            }
            for o in &declared[i] {
                self.object(o, indent, out);
            }
            if let Some(u) = r.undeclared {
                let _ = writeln!(out, "{indent}further declarations: {}", unknown(u));
            }
        }
        for (i, g) in u.globals.iter().enumerate() {
            let origin = match &g.origin {
                GlobalOrigin::Package(d) => self.name(*d),
                GlobalOrigin::External(Known::Known(p)) => p.to_string(),
                GlobalOrigin::External(Known::Unknown(x)) => unknown(*x),
            };
            let _ = writeln!(
                out,
                "  global {i} {origin} : {} at {}",
                self.object_text(&g.kind, &g.ty, &g.init),
                place(g.span)
            );
        }
        for i in &u.instances {
            self.instance(i, out);
        }
    }

    /// What follows the instances.
    fn unit(&self, out: &mut String) {
        let u = &self.unit.unit;
        let place = |id| self.place(self.unit.span(id));
        for p in &u.processes {
            self.process(p, out);
        }
        for (i, s) in u.subprograms.iter().enumerate() {
            self.callee(i, s, out);
        }
        for a in &u.attributes {
            let _ = writeln!(
                out,
                "  attribute {} of {} : {} = {} at {}",
                self.name(a.declaration),
                self.decorated(a.of),
                type_ref(&a.ty),
                self.known(&a.value, &a.ty),
                place(a.span)
            );
        }
        for p in &u.pending {
            let _ = writeln!(out, "  not yet emitted: {} ({})", p.word(), p.requirement());
        }
    }

    /// What an attribute belongs to, with its block where that is not the one
    /// of the design entity.
    fn decorated(&self, of: Attributed) -> String {
        let u = &self.unit.unit;
        let label = |l: &Option<Name>| l.as_ref().map_or("?", |l| l.as_str()).to_owned();
        let (text, region) = match of {
            Attributed::Entity => ("entity".to_owned(), RegionId(0)),
            Attributed::Architecture => ("architecture".to_owned(), RegionId(0)),
            Attributed::Object(o) => {
                let o = &u.objects[o.index()];
                (self.object_name(o), o.region)
            }
            Attributed::Instance(i) => {
                let i = &u.instances[i.index()];
                (format!("instance {}", i.label), i.region)
            }
            Attributed::Process(p) => {
                let p = &u.processes[p.index()];
                (format!("process {}", label(&p.label)), p.region)
            }
            Attributed::Region(r) => return format!("block {}", r.0),
            Attributed::Statement(s) => {
                let s = &u.stmts[s.index()];
                return format!("statement {}", label(&s.label));
            }
            Attributed::Declaration(d) => return self.name(d),
        };
        match region {
            RegionId(0) => text,
            RegionId(r) => format!("{text} in block {r}"),
        }
    }

    fn place(&self, s: SourceSpan) -> String {
        let path = &self.design.files[s.file as usize].path;
        format!("{path}:{}..{}", s.start, s.end)
    }

    fn name(&self, d: DeclarationId) -> String {
        self.unit.unit.expanded_name(d)
    }

    /// The generics and ports of the unit or of a block statement.
    fn interface(&self, generics: &[Generic], ports: &[Port], indent: &str, out: &mut String) {
        let place = |id| self.place(self.unit.span(id));
        for g in generics {
            let _ = writeln!(
                out,
                "{indent}generic {} : {} at {}",
                g.name,
                self.generic(&g.kind),
                place(g.span)
            );
        }
        for p in ports {
            let o = &self.unit.unit.objects[p.object.index()];
            let _ = writeln!(
                out,
                "{indent}port {} : {} {} at {}",
                o.name,
                mode(p.mode),
                self.object_text(&o.kind, &o.ty, &o.init),
                place(o.span)
            );
        }
    }

    fn object(&self, o: &Object, indent: &str, out: &mut String) {
        let _ = writeln!(
            out,
            "{indent}{} : {} at {}",
            self.object_name(o),
            self.object_text(&o.kind, &o.ty, &o.init),
            self.place(self.unit.span(o.span))
        );
    }

    /// The class and the name of an object, with the package that declares
    /// it.
    fn object_name(&self, o: &Object) -> String {
        let word = match &o.kind {
            ObjectKind::Port { .. } => "port",
            ObjectKind::Signal { .. } => "signal",
            ObjectKind::Constant => "constant",
            ObjectKind::Variable { shared: true } => "shared variable",
            ObjectKind::Variable { shared: false } => "variable",
            ObjectKind::File { .. } => "file",
            ObjectKind::LoopParameter => "loop parameter",
            ObjectKind::Bound => "bound",
            ObjectKind::Parameter => "parameter",
        };
        match o.package {
            Some(p) => format!("{word} {} of {}", o.name, self.name(p)),
            None => format!("{word} {}", o.name),
        }
    }

    /// The subtype, resolution and initial value of an object.
    fn object_text(&self, kind: &ObjectKind, ty: &Known<TypeId>, init: &Option<Init>) -> String {
        let mut text = type_ref(ty);
        match kind {
            ObjectKind::Port { resolution } => {
                let _ = write!(text, ", {}", self.resolved(resolution));
            }
            ObjectKind::Signal {
                resolution,
                guarded,
            } => {
                let _ = write!(text, ", {}", self.resolved(resolution));
                match guarded {
                    Some(SignalKind::Register) => text.push_str(", register"),
                    Some(SignalKind::Bus) => text.push_str(", bus"),
                    None => {}
                }
            }
            ObjectKind::File {
                open: Some(FileOpen { logical_name, kind }),
            } => {
                let _ = write!(text, ", open {}", self.expr(*logical_name));
                if let Some(k) = kind {
                    let _ = write!(text, " in {}", self.expr(*k));
                }
            }
            _ => {}
        }
        match init {
            Some(Init::Value(v)) => {
                let _ = write!(text, " = {}", self.known(v, ty));
            }
            Some(Init::Expr(e)) => {
                let _ = write!(text, " = {}", self.expr(*e));
            }
            None => {}
        }
        text
    }

    fn region(&self, i: usize, r: &Region, out: &mut String) {
        let label = r.label.as_ref().map_or("?", |l| l.as_str());
        let parent = r.parent.map_or(0, |p| p.0);
        let kind = match &r.kind {
            RegionKind::DesignEntity => "design entity".to_owned(),
            RegionKind::Block { guard: None, .. } => "block".to_owned(),
            RegionKind::Block { guard: Some(g), .. } => {
                format!("block guarded by {}", self.typed(g.condition))
            }
            RegionKind::ForGenerate { parameter } => {
                let o = &self.unit.unit.objects[parameter.index()];
                format!("for generate, {} : {}", o.name, self.constant(*parameter))
            }
            RegionKind::Alternative {
                label: Some(l),
                position,
            } => format!("alternative {position} {l}"),
            RegionKind::Alternative {
                label: None,
                position,
            } => format!("alternative {position}"),
            RegionKind::Unknown(u) => unknown(*u),
        };
        let place = self.place(self.unit.span(r.span));
        let _ = writeln!(out, "  block {i} {label} in {parent}: {kind} at {place}");
        if let RegionKind::Block {
            generics,
            ports,
            connections,
            ..
        } = &r.kind
        {
            self.interface(generics, ports, "    ", out);
            self.connections(connections, out);
        }
    }

    fn instance(&self, i: &Instance, out: &mut String) {
        let mut text = format!("instance {} in block {}: ", i.label, i.region.0);
        let mut below = String::new();
        match &i.binding {
            Binding::Unit {
                unit,
                component,
                configuration,
            } => {
                let _ = write!(text, "unit {}", self.unit.children[unit.index()].0);
                if let Some(c) = component {
                    let _ = write!(text, " [component {}]", self.name(*c));
                }
                if let Some(c) = configuration {
                    let _ = write!(text, " [configuration {}]", self.name(*c));
                }
            }
            Binding::BlackBox {
                component,
                generics,
                ports,
            } => {
                let _ = write!(text, "black box {}", self.name(*component));
                for g in generics {
                    let kind = match &g.kind {
                        BlackBoxGenericKind::Constant { ty, value } => {
                            format!("{} = {}", type_ref(ty), self.known(value, ty))
                        }
                        BlackBoxGenericKind::Type(t) => format!("type is {}", type_ref(t)),
                        BlackBoxGenericKind::Subprogram(s) => self.subprogram(s),
                        BlackBoxGenericKind::Package(Known::Known(p)) => {
                            format!("package is {}", self.name(*p))
                        }
                        BlackBoxGenericKind::Package(Known::Unknown(u)) => {
                            format!("package is {}", unknown(*u))
                        }
                    };
                    let _ = writeln!(below, "    generic {} : {kind}", g.name);
                }
                for p in ports {
                    let _ = write!(
                        below,
                        "    port {} : {} {}",
                        p.name,
                        mode(p.mode),
                        type_ref(&p.ty)
                    );
                    if let Some(v) = &p.default {
                        let _ = write!(below, " = {}", self.known(v, &p.ty));
                    }
                    below.push('\n');
                }
            }
            Binding::Unknown(u) => text.push_str(&unknown(*u)),
        }
        let place = self.place(self.unit.span(i.span));
        let _ = writeln!(out, "  {text} at {place}");
        out.push_str(&below);
        self.connections(&i.connections, out);
    }

    /// One line for each association, with the port by its position.
    fn connections(&self, list: &[Connection], out: &mut String) {
        for c in list {
            let mut formal = format!("port {}", c.port);
            for s in &c.part {
                match s {
                    Selector::Index(v) => {
                        let v: Vec<String> = v.iter().map(i64::to_string).collect();
                        let _ = write!(formal, "({})", v.join(", "));
                    }
                    Selector::Slice(r) => {
                        let _ = write!(formal, "({})", static_range(r, i64::to_string));
                    }
                    Selector::Field(f) => {
                        let _ = write!(formal, ".{f}");
                    }
                }
            }
            for c in &c.conversions {
                formal = match c {
                    Conversion::Type(t) => format!("type {}({formal})", t.0),
                    Conversion::Function(f) => format!("{}({formal})", self.callee_name(f)),
                };
            }
            let actual = c
                .actual
                .map_or_else(|| "open".to_owned(), |e| self.typed(e));
            let _ = writeln!(out, "    {formal} => {actual}");
        }
    }

    /// What a generic subprogram denotes.
    fn subprogram(&self, s: &Known<SubprogramActual>) -> String {
        let of = match s {
            Known::Known(SubprogramActual::Declared(d)) => self.name(*d),
            Known::Known(SubprogramActual::Predefined { of, operation }) => {
                let operation = match operation {
                    Operation::Unary(o) => format!("unary {o:?}"),
                    Operation::Binary(o) => format!("binary {o:?}"),
                    Operation::Predefined(n) => n.to_string(),
                    Operation::Attribute { of, attribute } => format!("type {}'{attribute}", of.0),
                    Operation::Package { declaration, .. } => self.name(*declaration),
                };
                format!("predefined {operation} of {}", self.base(of))
            }
            Known::Unknown(u) => unknown(*u),
        };
        format!("subprogram is {of}")
    }

    fn base(&self, t: &BaseType) -> String {
        match t {
            BaseType::Declared(d) => self.name(*d),
            BaseType::UniversalInteger => "universal_integer".into(),
            BaseType::UniversalReal => "universal_real".into(),
        }
    }

    /// What a generic is and denotes.
    fn generic(&self, kind: &GenericKind) -> String {
        match kind {
            GenericKind::Constant(o) => self.constant(*o),
            GenericKind::Type(ty) => format!("type is {}", type_ref(ty)),
            GenericKind::Subprogram(s) => self.subprogram(s),
            GenericKind::Package(Known::Unknown(x)) => format!("package is {}", unknown(*x)),
            GenericKind::Package(Known::Known(PackageActual::Library(p))) => {
                format!("package is {}", self.name(*p))
            }
            GenericKind::Package(Known::Known(PackageActual::Local { package, generics })) => {
                let list: Vec<String> = generics
                    .iter()
                    .map(|g| format!("{} : {}", g.name, self.generic(&g.kind)))
                    .collect();
                format!(
                    "package is new {} ({})",
                    self.name(*package),
                    list.join("; ")
                )
            }
        }
    }

    /// The subtype of a constant and its value.
    fn constant(&self, id: ObjectId) -> String {
        let o = &self.unit.unit.objects[id.index()];
        self.object_text(&o.kind, &o.ty, &o.init)
    }

    fn ty(&self, t: &Type) -> String {
        let base = self.base(&t.base);
        let mut text = match t.mark {
            Some(m) => {
                let path = &self.unit.unit.declarations[m.index()].path;
                match path.last() {
                    Some(Segment::Name { name, .. }) => format!("{name} = {base}"),
                    _ => format!("{} = {base}", self.name(m)),
                }
            }
            None => base,
        };
        let of = |i: &i64| scalar(t, *i);
        match &t.kind {
            TypeKind::Enumeration { literals, range } => {
                if literals.len() > LITERALS {
                    let _ = write!(text, " enumeration ({} literals)", literals.len());
                } else {
                    let list: Vec<&str> = literals.iter().map(|l| l.as_str()).collect();
                    let _ = write!(text, " enumeration ({})", list.join(", "));
                }
                let _ = write!(text, " range {}", self.bounds(range, of));
            }
            TypeKind::Integer { range } => {
                let _ = write!(text, " range {}", self.bounds(range, of));
            }
            TypeKind::Physical { units, range } => {
                let list: Vec<String> = units
                    .iter()
                    .map(|u| match u.position {
                        Known::Known(p) => format!("{} = {p}", u.name),
                        Known::Unknown(x) => format!("{} = {}", u.name, unknown(x)),
                    })
                    .collect();
                let _ = write!(
                    text,
                    " physical ({}) range {}",
                    list.join(", "),
                    self.bounds(range, of)
                );
            }
            TypeKind::Floating { range } => {
                let _ = write!(text, " range {}", self.bounds(range, real));
            }
            TypeKind::Array { indexes, element } => {
                let list: Vec<String> = indexes
                    .iter()
                    .map(|i| {
                        let of = |v: &i64| scalar(self.entry(i.ty), *v);
                        let range = match &i.range {
                            IndexRange::Static(r) => format!("range {}", static_range(r, of)),
                            IndexRange::Dynamic(r) => {
                                format!("range {}", self.range(&Bounds::Dynamic(*r), None))
                            }
                            IndexRange::Open => "range <>".into(),
                            IndexRange::Unknown(x) => format!("range {}", unknown(*x)),
                        };
                        format!("type {} {range}", i.ty.0)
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

    fn bounds<T>(&self, b: &Bounds<T>, of: impl Fn(&T) -> String) -> String {
        match b {
            Bounds::Static(r) => static_range(r, of),
            Bounds::Dynamic(r) => self.range(&Bounds::Dynamic(*r), None),
        }
    }

    fn entry(&self, id: TypeId) -> &Type {
        let types = &self.unit.unit.types;
        match id.index().checked_sub(types.len()) {
            None => &types[id.index()],
            Some(i) => &self.added[i],
        }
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
            Value::Real(r) => real(r),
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
            Value::Null => "null".into(),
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
            Elements::Reals(v) => v.iter().map(real).collect(),
            Elements::Values(v) => v.iter().map(|v| self.value(v, element)).collect(),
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
                Some(x) => static_range(r, |v| scalar(self.entry(x.ty), *v)),
                None => static_range(r, i64::to_string),
            };
            let _ = write!(text, " ({range})");
        }
        text
    }

    fn resolved(&self, r: &Resolution) -> String {
        match r {
            Resolution::Unresolved => "unresolved".into(),
            Resolution::Function(f) => format!("resolved by {}", self.name(*f)),
            Resolution::Elements(r) => format!("elements {}", self.resolved(r)),
            Resolution::Fields(list) => {
                let list: Vec<String> = list.iter().map(|r| self.resolved(r)).collect();
                format!("fields ({})", list.join("; "))
            }
            Resolution::Unknown(u) => format!("resolution {}", unknown(*u)),
        }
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

fn real(r: &Real) -> String {
    format!("{:?}", r.get())
}

fn static_range<T>(r: &Range<T>, of: impl Fn(&T) -> String) -> String {
    format!(
        "{} {} {}",
        of(&r.left),
        direction(r.direction),
        of(&r.right)
    )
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
