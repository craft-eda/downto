//! Native tests of the design stage: every top of the corpus gives a design
//! with the diagnostics of elaboration, the JSON is canonical, the dumps do
//! not depend on the order of the files, and a unit is shared across edits
//! that only move text.
use downto::api::{ArchDefault, DesignReport, ElabRequest, Session, WordLimits};
use downto::design::{Attributed, Body, Call, Callee, ParameterClass, Scope, Subprogram, SubprogramKind, 
    BaseType, Binding, BlackBoxGenericKind, Bounds, Choice, Connection, Delay, Design, DesignUnit,
    DynamicRange, ExprId, ExprKind, Generic, GenericKind, GlobalOrigin, IndexRange, Init, Known,
    ObjectId, Object, ObjectKind, PackageActual, Segment, Part, ProcessOrigin, Reason, RegionKind, Scheme, Resolution,
    Sensitivity, SpanId, StmtId, StmtKind, SubprogramActual, TypeId, TypeKind, Unit, UnitId,
    UnknownId, Value, code,
};
use downto::dump;
use downto::{SourceId, base::Severity};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::Arc;

mod common;
use common::corpus::{designs, files_of};
use common::pool;
use common::session::Reused;

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

fn request(top: &downto_testdata::Top, arch_default: ArchDefault) -> ElabRequest {
    let mut req = ElabRequest::new(&top.library, &top.unit);
    req.generics = top.generics.clone();
    req.arch_default = arch_default;
    req
}

/// JSON with the members of objects in their order and numbers as written,
/// which is all the canonical form fixes.
enum Json {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn space(&mut self) {
        let rest = &self.text[self.at..];
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\r', '\n']).len();
    }

    fn eat(&mut self, c: char) -> bool {
        self.space();
        let found = self.text[self.at..].starts_with(c);
        if found {
            self.at += c.len_utf8();
        }
        found
    }

    fn string(&mut self) -> String {
        assert!(self.eat('"'), "a string at {}", self.at);
        let start = self.at;
        let mut escaped = false;
        for (i, c) in self.text[start..].char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => {
                    self.at = start + i + 1;
                    return serde_json::from_str(&self.text[start - 1..self.at]).unwrap();
                }
                _ => {}
            }
        }
        panic!("an unterminated string at {start}")
    }

    fn value(&mut self) -> Json {
        self.space();
        let rest = &self.text[self.at..];
        if self.eat('{') {
            let mut members = Vec::new();
            while !self.eat('}') {
                assert!(members.is_empty() || self.eat(','), "a comma at {}", self.at);
                let name = self.string();
                assert!(self.eat(':'), "a colon at {}", self.at);
                members.push((name, self.value()));
            }
            Json::Object(members)
        } else if self.eat('[') {
            let mut items = Vec::new();
            while !self.eat(']') {
                assert!(items.is_empty() || self.eat(','), "a comma at {}", self.at);
                items.push(self.value());
            }
            Json::List(items)
        } else if rest.starts_with('"') {
            Json::String(self.string())
        } else if rest.starts_with("null") {
            self.at += 4;
            Json::Null
        } else if rest.starts_with("true") {
            self.at += 4;
            Json::Bool(true)
        } else if rest.starts_with("false") {
            self.at += 5;
            Json::Bool(false)
        } else {
            let len = rest
                .find(|c: char| !c.is_ascii_digit() && c != '-')
                .unwrap_or(rest.len());
            let number = &rest[..len];
            let value: i64 = number.parse().unwrap_or_else(|_| panic!("a value at {}", self.at));
            self.at += len;
            Json::Number(value.to_string())
        }
    }
}

fn write(json: &Json, out: &mut String) {
    match json {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Number(n) => out.push_str(n),
        Json::String(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        Json::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out);
            }
            out.push(']');
        }
        Json::Object(members) => {
            out.push('{');
            for (i, (name, item)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}:", serde_json::to_string(name).unwrap());
                write(item, out);
            }
            out.push('}');
        }
    }
}

/// Parse the JSON of a report and write it again without white space.
fn reserialised(text: &str) -> String {
    let mut p = Parser { text, at: 0 };
    let json = p.value();
    p.space();
    assert_eq!(p.at, text.len(), "one JSON value");
    let mut out = String::new();
    write(&json, &mut out);
    out.push('\n');
    out
}

/// The root as the dump of `elab` shows it: the names of the unit, then the
/// generic constants, each with its value where that is an integer, and the
/// ports with their modes.
fn header(dump: &str) -> Vec<String> {
    let mut lines = dump.lines();
    let first = lines.next().unwrap();
    let unit = first.split(' ').nth(1).unwrap();
    let mut out = vec![unit.to_owned()];
    for line in lines {
        // A name can be an extended identifier with spaces.
        let Some((declared, rest)) = line.split_once(" : ") else {
            continue;
        };
        if let Some(name) = declared.strip_prefix("  generic ") {
            let value = rest.split_once(" = ").and_then(|(_, v)| v.parse::<i64>().ok());
            out.push(format!("{name} {value:?}"));
        } else if let Some(name) = declared.strip_prefix("  port ") {
            let mode = rest.split(' ').next().unwrap();
            out.push(format!("{name} {mode}"));
        }
    }
    out
}

/// The same of a unit.
fn header_of(unit: &DesignUnit) -> Vec<String> {
    let u = &unit.unit;
    let mut out = vec![format!("{}.{}({})", u.library, u.entity, u.architecture)];
    for g in &u.generics {
        let value = match &g.kind {
            GenericKind::Constant(o) => match &u.objects[o.index()] {
                Object {
                    ty: Known::Known(t),
                    init: Some(Init::Value(Known::Known(Value::Integer(v)))),
                    ..
                } if matches!(u.types[t.index()].kind, TypeKind::Integer { .. }) => Some(*v),
                _ => None,
            },
            _ => None,
        };
        out.push(format!("{} {value:?}", g.name));
    }
    for p in &u.ports {
        let mode = format!("{:?}", p.mode).to_lowercase();
        out.push(format!("{} {mode}", u.objects[p.object.index()].name));
    }
    out
}

/// The hierarchy of a design as `elab` prints it as facts: its blocks,
/// instances, generics, ports and signals with their index ranges, each with
/// the path of its block. The instances of a unit are written out.
fn facts(design: &Design) -> Vec<String> {
    let mut out = Vec::new();
    let Some(top) = design.top else {
        return out;
    };
    let name = &design.units[top.index()].unit.entity;
    let mut stack = vec![(top, format!(":{name}"))];
    while let Some((id, path)) = stack.pop() {
        let DesignUnit { unit: u, children, .. } = &design.units[id.index()];
        out.push(format!("instance {path} {}({})", u.entity, u.architecture));
        let mut paths = vec![path.clone()];
        for r in &u.regions[1..] {
            let parent = &paths[r.parent.unwrap().index()];
            let label = r.label.as_ref().unwrap();
            let index = match r.kind {
                RegionKind::ForGenerate { parameter } => {
                    let o = &u.objects[parameter.index()];
                    let Some(Init::Value(Known::Known(Value::Integer(v)))) = o.init else {
                        panic!("{o:?}");
                    };
                    format!("({})", position(u, o.ty.known(), v))
                }
                _ => String::new(),
            };
            let path = format!("{parent}:{label}{index}");
            if let RegionKind::Alternative { label: Some(l), .. } = &r.kind {
                out.push(format!("alternative {path} {l}"));
            }
            paths.push(path);
        }
        for (r, path) in u.regions.iter().zip(&paths) {
            if !matches!(r.kind, RegionKind::Unknown(_)) {
                out.push(format!("scope {path}"));
            }
            // `elab` gives no facts of the header of a block statement.
            if r.kind != RegionKind::DesignEntity {
                continue;
            }
            for g in &u.generics {
                if let GenericKind::Constant(o) = g.kind
                    && let Some(v) = integer(u, &u.objects[o.index()])
                {
                    out.push(format!("generic {path} {} {v}", g.name));
                }
            }
            for p in &u.ports {
                let o = &u.objects[p.object.index()];
                let mode = format!("{:?}", p.mode).to_lowercase();
                out.push(format!("port {path} {} {mode}", o.name));
                out.push(format!("bounds {path} {} {}", o.name, ranges(u, &o.ty)));
            }
        }
        for o in &u.objects {
            if let ObjectKind::Signal { .. } = o.kind
                && o.package.is_none()
                && o.name.as_str() != "guard"
            {
                let path = &paths[o.region.index()];
                out.push(format!("signal {path} {}", o.name));
                out.push(format!("bounds {path} {} {}", o.name, ranges(u, &o.ty)));
            }
        }
        for i in &u.instances {
            let path = format!("{}:{}", paths[i.region.index()], i.label);
            match &i.binding {
                Binding::Unit { unit, .. } => stack.push((children[unit.index()], path)),
                Binding::BlackBox { .. } => out.push(format!("instance {path} unbound")),
                Binding::Unknown(_) => {}
            }
        }
    }
    out.sort();
    out
}

/// The processes of a design with the signals each is sensitive to and the
/// constants and variables it declares, the instances of a unit written out.
fn processes(design: &Design) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<UnitId> = design.top.into_iter().collect();
    while let Some(id) = stack.pop() {
        let DesignUnit { unit: u, children, .. } = &design.units[id.index()];
        stack.extend(children);
        for p in &u.processes {
            let word = match p.origin {
                ProcessOrigin::Process => "process",
                ProcessOrigin::Assignment => "assignment",
                ProcessOrigin::Call => "call",
                ProcessOrigin::Assertion => "assertion",
                // No process of `elab`.
                ProcessOrigin::Psl => continue,
            };
            let (names, all) = match &p.sensitivity {
                Sensitivity::None => (&[][..], false),
                Sensitivity::List(names) => (names.as_slice(), false),
                Sensitivity::Inferred(names) => {
                    (names.as_slice(), p.origin == ProcessOrigin::Process)
                }
            };
            let names = names.iter().chain(&p.also).map(|&x| root(u, x)).collect();
            let locals = p.locals.iter().map(|o| &u.objects[o.index()]);
            let locals = locals.filter(|o| {
                // `elab` lists no object of a package in a process.
                matches!(o.kind, ObjectKind::Constant | ObjectKind::Variable { .. })
                    && o.package.is_none()
            });
            let locals = locals.map(|o| o.name.to_string()).collect();
            out.push(sensitive(p.postponed, word, all, names, locals));
        }
    }
    out.sort();
    out
}

fn sensitive(
    postponed: bool,
    word: &str,
    all: bool,
    names: BTreeSet<String>,
    locals: BTreeSet<String>,
) -> String {
    let postponed = if postponed { "postponed " } else { "" };
    let all = if all { " all" } else { "" };
    format!("{postponed}{word}{all} {names:?} {locals:?}")
}

/// The name of the object that `x` is of.
fn root(u: &Unit, mut x: ExprId) -> String {
    loop {
        x = match &u.exprs[x.index()].kind {
            ExprKind::Object(o) => return u.objects[o.index()].name.to_string(),
            ExprKind::Global(g) => {
                // One of an external name, which `elab` writes with its path.
                let GlobalOrigin::Package(d) = u.globals[g.index()].origin else {
                    return "<<".to_owned();
                };
                let name = u.expanded_name(d);
                return name.rsplit('.').next().unwrap().to_owned();
            }
            ExprKind::Index { prefix, .. }
            | ExprKind::Slice { prefix, .. }
            | ExprKind::Field { prefix, .. }
            | ExprKind::Convert(prefix)
            | ExprKind::Attribute { prefix, .. } => *prefix,
            ExprKind::Unknown(_) => return "?".to_owned(),
            other => panic!("{other:?} is no name"),
        }
    }
}

/// The same of the dump of `elab`, which names an alias where the source
/// does.
fn processes_of(dump: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut lines = dump.lines().peekable();
    while let Some(line) = lines.next() {
        let words = ["process", "assignment", "call", "assertion"];
        let Some(word) = words.into_iter().find(|w| {
            let before = line.strip_suffix(w);
            before.is_some_and(|b| b.ends_with(": ") || b.ends_with(": postponed "))
        }) else {
            continue;
        };
        let names = lines
            .next_if(|l| l.trim_start().starts_with("sensitivity "))
            .map_or("", |l| l.trim_start().trim_start_matches("sensitivity "))
            .replace("; also ", ", ");
        let all = names.strip_prefix("all:");
        let (names, all) = (all.unwrap_or(&names), all.is_some());
        let mut locals = BTreeSet::new();
        while let Some(l) = lines.next_if(|l| {
            let l = l.trim_start();
            l.starts_with("variable ") || l.starts_with("constant ")
        }) {
            locals.insert(l.split_whitespace().nth(1).unwrap().to_owned());
        }
        // The commas between names, not those between indexes.
        let mut depth = 0;
        let names = names.split(|c| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            depth == 0 && c == ','
        });
        let names = names.map(str::trim).filter(|n| !n.is_empty()).map(|n| {
            let end = n.find(['.', '(', '\'', ' ']).unwrap_or(n.len());
            n[..end].to_owned()
        });
        let postponed = line.ends_with(&format!(": postponed {word}"));
        out.push(sensitive(postponed, word, all, names.collect(), locals));
    }
    out.sort();
    out
}

/// Whether a fact of `elab` is among those of [`facts`].
fn compared(fact: &str) -> bool {
    let mut words = fact.split(' ');
    match words.next() {
        Some("instance" | "scope" | "alternative" | "signal" | "port" | "bounds") => true,
        // The value is compared where it is an integer.
        Some("generic") => words.next_back().is_some_and(|v| v.parse::<i64>().is_ok()),
        _ => false,
    }
}

/// The value of an object of an integer type.
fn integer(u: &Unit, o: &Object) -> Option<i64> {
    let kind = &u.types[o.ty.known()?.index()].kind;
    match (kind, &o.init) {
        (TypeKind::Integer { .. }, Some(Init::Value(Known::Known(Value::Integer(v))))) => Some(*v),
        _ => None,
    }
}

/// The value `v` of a discrete type, or its literal.
fn position(u: &Unit, t: Option<&TypeId>, v: i64) -> String {
    match t.map(|t| &u.types[t.index()].kind) {
        Some(TypeKind::Enumeration { literals, .. }) => literals[v as usize].to_string(),
        _ => v.to_string(),
    }
}

/// The index ranges of an array subtype and those of its elements.
fn ranges(u: &Unit, t: &Known<TypeId>) -> String {
    let mut out = String::new();
    let Known::Known(mut t) = *t else {
        return "?".to_owned();
    };
    while let Some(TypeKind::Array { indexes, element }) = u.types.get(t.index()).map(|t| &t.kind) {
        let one = |i: &downto::design::Index| match i.range {
            IndexRange::Static(r) => {
                let at = |v| position(u, Some(&i.ty), v);
                let word = format!("{:?}", r.direction).to_lowercase();
                format!("{} {word} {}", at(r.left), at(r.right))
            }
            _ => "?".to_owned(),
        };
        let list: Vec<String> = indexes.iter().map(one).collect();
        let _ = write!(out, "({})", list.join(", "));
        t = *element;
    }
    if let Some(TypeKind::Record { .. }) = u.types.get(t.index()).map(|t| &t.kind) {
        out.push_str("record");
    }
    if out.is_empty() { "-".to_owned() } else { out }
}

/// What holds of every design made of `texts`: its tables, and what its units
/// refer to.
fn check_report<'a>(report: &DesignReport, texts: impl IntoIterator<Item = &'a str>) {
    check_tables(&report.design);
    // What is said to be an instance of a package without a generic clause
    // leaves that package with objects of its own.
    let plain: HashSet<&str> = (report.diagnostics.iter())
        .filter(|(_, d)| d.code == "DT0354")
        .filter_map(|(_, d)| d.message.split_whitespace().next())
        .collect();
    // With an error, the text does not tell which package is one of the name.
    let wrong = report.diagnostics.iter().any(|(_, d)| d.severity == Severity::Error);
    let (generic, lone) = match wrong {
        true => Default::default(),
        false => packages(texts),
    };
    let plain = plain.into_iter().map(str::to_lowercase).chain(lone).collect();
    for u in &report.design.units {
        check_instances(&u.unit, &generic, &plain);
    }
}

/// The names that only uninstantiated packages have in `texts`, and those that
/// more package bodies have than packages, which is an error; in lower case.
fn packages<'a>(texts: impl IntoIterator<Item = &'a str>) -> (HashSet<String>, HashSet<String>) {
    let (mut generic, mut other) = (HashSet::new(), HashSet::new());
    let mut count: HashMap<String, i32> = HashMap::new();
    for text in texts {
        let mut words: Vec<String> = Vec::new();
        for line in text.lines() {
            let line = line.split("--").next().unwrap_or_default().to_lowercase();
            let mut word = String::new();
            for c in line.chars().chain([' ']) {
                if c.is_alphanumeric() || c == '_' {
                    word.push(c);
                    continue;
                }
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
                if !c.is_whitespace() {
                    words.push(c.into());
                }
            }
        }
        let word = |i: usize| words.get(i).map_or("", String::as_str);
        for i in 0..words.len() {
            let name = word(i).to_owned();
            // A label, or an object of the name.
            if word(i + 1) == ":" || matches!(word(i.wrapping_sub(1)), "entity" | "function") {
                other.insert(name);
                continue;
            }
            if word(i.wrapping_sub(1)) == "body" && word(i + 1) == "is" {
                *count.entry(name).or_default() -= 1;
                continue;
            }
            if word(i.wrapping_sub(1)) != "package" || word(i + 1) != "is" {
                continue;
            }
            *count.entry(name.clone()).or_default() += i32::from(word(i + 2) != "new");
            // One with a generic map is itself an instance (LRM 4.7).
            let mut depth = 0;
            let end = (i + 3..words.len()).find(|&j| {
                depth += i32::from(word(j) == "(") - i32::from(word(j) == ")");
                depth == 0
            });
            let mapped = end.is_some_and(|e| (1..4).any(|n| word(e + n) == "map"));
            match word(i + 2) == "generic" && !mapped {
                true => generic.insert(name),
                false => word(i.wrapping_sub(2)) != "end" && other.insert(name),
            };
        }
    }
    generic.retain(|n| !other.contains(n));
    let lone = count.into_iter().filter(|(_, n)| *n < 0).map(|(n, _)| n);
    (generic, lone.collect())
}

/// What holds of the tables of every design: each reference is to an entry
/// that is there, and before the entry that names it where the model says
/// so; each place is named; a declaration, subtype and unit is listed once.
pub(crate) fn check_tables(design: &Design) {
    // One that is not given all it needs, or something its instance can
    // declare, is of one instance (DS-2).
    let shared = design.units.iter().filter(|u| {
        let values = |g: &Generic| matches!(g.kind, GenericKind::Constant(_));
        u.unit.unknowns.is_empty() && u.unit.generics.iter().all(values)
    });
    let units: HashSet<_> = shared.clone().map(|u| (&u.unit, &u.children)).collect();
    assert_eq!(units.len(), shared.count(), "a unit is listed twice");
    let mut named = vec![false; design.units.len()];
    named[design.top.map_or(0, UnitId::index)] = true;
    for (i, d) in design.units.iter().enumerate() {
        for c in &d.children {
            assert!(c.index() < i, "unit {i} instantiates {c:?}");
            named[c.index()] = true;
        }
        for i in &d.unit.instances {
            if let Binding::Unit { unit, .. } = i.binding {
                let of = &design.units[d.children[unit.index()].index()];
                check_connections(&i.connections, of.unit.ports.len());
            }
        }
        check_unit(d);
    }
    assert!(named.iter().all(|n| *n), "a unit has no instance");
}

/// The entries of a table of `len` whose `id` nothing in a unit, written as
/// `text`, has.
fn unused(text: &str, id: &str, len: usize) -> Vec<usize> {
    let mut named = vec![false; len];
    for (at, found) in text.match_indices(id) {
        // Not the end of a longer name.
        let whole = !text[..at].ends_with(|c: char| c.is_ascii_alphanumeric());
        let n = text[at + found.len()..].strip_prefix('(').filter(|_| whole);
        if let Some((n, _)) = n.and_then(|n| n.split_once(')')) {
            named[n.parse::<usize>().unwrap()] = true;
        }
    }
    (0..len).filter(|i| !named[*i]).collect()
}

/// The connections of `ports` ports: each port has one, or one for each of its
/// parts, in the order of the ports, and no part is that of another (DS-7).
fn check_connections(connections: &[Connection], ports: usize) {
    let of: Vec<usize> = connections.iter().map(|c| c.port as usize).collect();
    assert!(of.is_sorted());
    let mut once = of.clone();
    once.dedup();
    assert_eq!(once, (0..ports).collect::<Vec<_>>(), "every port has a connection");
    for (a, b) in connections.iter().zip(connections.iter().skip(1)) {
        let parts = !a.part.is_empty() && !b.part.is_empty() && a.part != b.part;
        assert!(a.port != b.port || parts, "{a:?} and {b:?}");
    }
    for c in connections {
        // What is open is so as a whole and without a conversion (LRM 6.5.7.1).
        assert!(c.actual.is_some() || (c.part.is_empty() && c.conversions.is_empty()));
    }
}

/// The expressions of a range that is not static.
fn ends(r: &DynamicRange) -> Vec<ExprId> {
    match r {
        DynamicRange::Bounds { left, right, .. } => vec![*left, *right],
        DynamicRange::Attribute { prefix, .. } => vec![*prefix],
    }
}

fn check_unit(d: &DesignUnit) {
    let u = &*d.unit;
    let mut placed = vec![false; d.spans.len()];
    let mut at = |s: SpanId| placed[s.index()] = true;
    let known = |t: &Known<TypeId>| match t {
        Known::Known(t) => assert!(t.index() < u.types.len()),
        Known::Unknown(x) => assert!(x.index() < u.unknowns.len()),
    };
    at(u.entity_span);
    at(u.architecture_span);
    let paths: HashSet<_> = u.declarations.iter().map(|d| (&d.library, &d.path)).collect();
    assert_eq!(paths.len(), u.declarations.len(), "a declaration is listed twice");
    u.declarations.iter().for_each(|d| at(d.span));
    u.unknowns.iter().for_each(|x| at(x.span));
    assert_eq!(d.explanations.len(), u.unknowns.len());
    let types: HashSet<_> = u.types.iter().collect();
    assert_eq!(types.len(), u.types.len(), "a subtype is listed twice");
    let mut used = vec![0; u.exprs.len()];
    // The bounds of a local subtype or alias are evaluated when it is
    // declared, whether or not anything uses it.
    let mut moving = HashSet::new();
    for (i, t) in u.types.iter().enumerate() {
        if let BaseType::Declared(d) = t.base {
            assert!(d.index() < u.declarations.len());
        }
        match &t.kind {
            TypeKind::Array { indexes, element } => {
                assert!(element.index() < i && indexes.iter().all(|x| x.ty.index() < i));
                for x in indexes {
                    if let IndexRange::Dynamic(r) = &x.range {
                        moving.insert(i);
                        ends(r).iter().for_each(|x| used[x.index()] += 1);
                    }
                }
            }
            TypeKind::Integer { range: Bounds::Dynamic(r) }
            | TypeKind::Enumeration { range: Bounds::Dynamic(r), .. }
            | TypeKind::Physical { range: Bounds::Dynamic(r), .. }
            | TypeKind::Floating { range: Bounds::Dynamic(r) } => {
                moving.insert(i);
                ends(r).iter().for_each(|x| used[x.index()] += 1);
            }
            TypeKind::Record { fields } => assert!(fields.iter().all(|f| f.ty.index() < i)),
            // The one entry that may come later (DS-16).
            TypeKind::Access { designated } => {
                known(designated);
                if designated.known().is_some_and(|t| moving.contains(&t.index())) {
                    moving.insert(i);
                }
            }
            _ => {}
        }
    }
    let mut lists: Vec<&[Generic]> = vec![&u.generics];
    let mut ports = vec![(&u.ports, 0)];
    for (i, r) in u.regions.iter().enumerate() {
        at(r.span);
        assert_eq!(r.parent.is_none(), i == 0);
        assert!(r.parent.is_none_or(|p| p.index() < i));
        match &r.kind {
            RegionKind::Block { guard, generics, ports: list, connections } => {
                lists.push(generics);
                ports.push((list, i));
                check_connections(connections, list.len());
                connections.iter().filter_map(|c| c.actual).for_each(|x| used[x.index()] += 1);
                if let Some(g) = guard {
                    used[g.condition.index()] += 1;
                    assert_eq!(u.objects[g.signal.index()].region.index(), i);
                }
            }
            RegionKind::ForGenerate { parameter } => {
                let o = &u.objects[parameter.index()];
                assert!(o.kind == ObjectKind::Constant && o.region.index() == i);
            }
            RegionKind::DesignEntity => assert_eq!(i, 0),
            RegionKind::Alternative { .. } | RegionKind::Unknown(_) => {}
        }
    }
    while let Some(list) = lists.pop() {
        for g in list {
            at(g.span);
            match &g.kind {
                GenericKind::Constant(o) => {
                    assert_eq!(u.objects[o.index()].kind, ObjectKind::Constant);
                }
                GenericKind::Type(t) => known(t),
                GenericKind::Package(Known::Known(PackageActual::Local { generics, .. })) => {
                    lists.push(generics);
                }
                GenericKind::Subprogram(Known::Known(SubprogramActual::Declared(d))) => {
                    assert!(u.declarations[d.index()].path.len() > 1);
                }
                GenericKind::Package(_) | GenericKind::Subprogram(_) => {}
            }
        }
    }
    for (list, region) in ports {
        for p in list {
            let o = &u.objects[p.object.index()];
            assert!(matches!(o.kind, ObjectKind::Port { .. }) && o.region.index() == region);
        }
    }
    let object = |ty: &Known<TypeId>, kind: &ObjectKind, init: &Option<Init>| {
        known(ty);
        if let ObjectKind::File { open: Some(o) } = kind {
            return [Some(o.logical_name), o.kind];
        }
        // The value of a constant is there, or the reason it is not.
        assert!(*kind != ObjectKind::Constant || init.is_some());
        match init {
            Some(Init::Expr(x)) => [Some(*x), None],
            _ => [None, None],
        }
    };
    for o in &u.objects {
        at(o.span);
        assert!(o.region.index() < u.regions.len());
        for x in object(&o.ty, &o.kind, &o.init).into_iter().flatten() {
            used[x.index()] += 1;
        }
    }
    for g in &u.globals {
        at(g.span);
        for x in object(&g.ty, &g.kind, &g.init).into_iter().flatten() {
            used[x.index()] += 1;
        }
    }
    let mut child = 0;
    for i in &u.instances {
        at(i.span);
        assert!(i.region.index() < u.regions.len());
        i.connections.iter().filter_map(|c| c.actual).for_each(|x| used[x.index()] += 1);
        match &i.binding {
            Binding::Unit { unit, .. } => {
                assert_eq!(unit.index(), child);
                child += 1;
            }
            Binding::BlackBox { generics, ports, .. } => {
                for g in generics {
                    at(g.span);
                    if let BlackBoxGenericKind::Constant { ty, .. } = &g.kind {
                        known(ty);
                    }
                }
                for p in ports {
                    at(p.span);
                    known(&p.ty);
                }
                check_connections(&i.connections, ports.len());
            }
            Binding::Unknown(_) => assert!(i.connections.is_empty()),
        }
    }
    assert_eq!(child, d.children.len());
    for (i, x) in u.exprs.iter().enumerate() {
        at(x.span);
        known(&x.ty);
        let mut operand = |e: &ExprId| {
            assert!(e.index() < i, "an operand after its expression");
            used[e.index()] += 1;
        };
        match &x.kind {
            ExprKind::Value(_) | ExprKind::Unknown(_) => {}
            ExprKind::Object(o) => assert!(o.index() < u.objects.len()),
            ExprKind::Global(g) => assert!(g.index() < u.globals.len()),
            ExprKind::Index { prefix, indexes } => {
                operand(prefix);
                indexes.iter().for_each(&mut operand);
            }
            ExprKind::Slice { prefix, range } => {
                operand(prefix);
                if let Bounds::Dynamic(r) = range {
                    ends(r).iter().for_each(&mut operand);
                }
            }
            ExprKind::Field { prefix, .. }
            | ExprKind::Convert(prefix)
            | ExprKind::Dereference(prefix) => operand(prefix),
            ExprKind::Qualify(x) => operand(x),
            ExprKind::Attribute { prefix, argument, .. } => {
                operand(prefix);
                argument.iter().for_each(&mut operand);
            }
            ExprKind::Call(c) => {
                c.object.iter().for_each(&mut operand);
                c.arguments.iter().flatten().for_each(&mut operand);
            }
            ExprKind::Aggregate(list) => {
                for a in list {
                    for c in &a.choices {
                        match c {
                            Choice::Expr(x) => operand(x),
                            Choice::Dynamic(r) => ends(r).iter().for_each(&mut operand),
                            _ => {}
                        }
                    }
                    operand(&a.value);
                }
            }
            other => panic!("{other:?} is not lowered yet"),
        }
    }
    let mut shared = HashSet::new();
    let mut run = vec![0; u.stmts.len()];
    let mut local = HashSet::new();
    for p in &u.processes {
        at(p.span);
        assert!(p.region.index() < u.regions.len());
        p.body.iter().for_each(|s| run[s.index()] += 1);
        if let Sensitivity::Inferred(names) | Sensitivity::List(names) = &p.sensitivity {
            names.iter().chain(&p.also).for_each(|x| used[x.index()] += 1);
        }
        for o in &p.locals {
            assert_eq!(u.objects[o.index()].region, p.region);
            assert!(local.insert(*o), "an object of two processes");
        }
    }
    for (i, s) in u.subprograms.iter().enumerate() {
        at(s.span);
        match s.within {
            Some(Scope::Region(r)) => assert!(r.index() < u.regions.len()),
            Some(Scope::Process(p)) => assert!(p.index() < u.processes.len()),
            Some(Scope::Subprogram(o)) => assert!(o.index() < u.subprograms.len() && o.index() != i),
            None => {}
        }
        if let SubprogramKind::Function { result, .. } = &s.kind {
            known(result);
        }
        for p in &s.parameters {
            let o = &u.objects[p.object.index()];
            assert_eq!(o.kind, ObjectKind::Parameter);
            assert_eq!(p.mode.is_none(), p.class == ParameterClass::File);
            assert!(local.insert(p.object), "a parameter of two subprograms");
        }
        for o in &s.locals {
            assert!(local.insert(*o), "an object of two subprograms");
        }
        if let Body::Statements(list) = &s.body {
            list.iter().for_each(|s| run[s.index()] += 1);
        }
    }
    check_calls(u);
    check_taken(u, &local);
    for (i, s) in u.stmts.iter().enumerate() {
        at(s.span);
        let mut within = |list: &[StmtId]| {
            for s in list {
                assert!(s.index() < i, "a statement after the one around it");
                run[s.index()] += 1;
            }
        };
        // The assignments of a conditional or selected one share its target.
        let mut once = |x: ExprId, used: &mut Vec<usize>| {
            used[x.index()] += usize::from(shared.insert(x));
        };
        match &s.kind {
            StmtKind::SignalAssign { target, delay, waveform } => {
                once(*target, &mut used);
                if let Delay::Inertial { reject: Some(x) } = delay {
                    once(*x, &mut used);
                }
                for x in waveform.iter().flat_map(|w| [w.value, w.after]).flatten() {
                    used[x.index()] += 1;
                }
            }
            StmtKind::If { branches, otherwise } => {
                for b in branches {
                    used[b.condition.index()] += 1;
                    within(&b.body);
                }
                within(otherwise);
            }
            StmtKind::Case { selector, alternatives, .. } => {
                used[selector.index()] += 1;
                for a in alternatives {
                    let dynamic = |c: &Choice| matches!(c, Choice::Expr(_) | Choice::Dynamic(_));
                    assert!(!a.choices.is_empty() && !a.choices.iter().any(dynamic));
                    within(&a.body);
                }
            }
            StmtKind::VariableAssign { target, value }
            | StmtKind::Force { target, value, .. } => {
                once(*target, &mut used);
                used[value.index()] += 1;
            }
            StmtKind::Release { target, .. } => used[target.index()] += 1,
            StmtKind::Wait { on, also, until, timeout } => {
                on.iter().chain(also).chain(until).chain(timeout).for_each(|x| used[x.index()] += 1);
            }
            StmtKind::Assert { condition, report, severity } => {
                let all = [condition].into_iter().chain(report).chain(severity);
                all.for_each(|x| used[x.index()] += 1);
            }
            StmtKind::Report { message, severity } => {
                [message].into_iter().chain(severity).for_each(|x| used[x.index()] += 1);
            }
            StmtKind::Call(c) => {
                let all = c.object.iter().chain(c.arguments.iter().flatten());
                all.for_each(|x| used[x.index()] += 1);
            }
            StmtKind::Loop { scheme, body } => {
                match scheme {
                    Scheme::Forever => {}
                    Scheme::While(x) => used[x.index()] += 1,
                    Scheme::For { parameter, range } => {
                        let o = &u.objects[parameter.index()];
                        assert_eq!(o.kind, ObjectKind::LoopParameter);
                        assert!(!local.contains(parameter));
                        if let Bounds::Dynamic(r) = range {
                            ends(r).iter().for_each(|x| used[x.index()] += 1);
                        }
                    }
                }
                within(body);
            }
            StmtKind::Next { condition, .. } | StmtKind::Exit { condition, .. } => {
                condition.iter().for_each(|x| used[x.index()] += 1);
            }
            StmtKind::Return { value } => value.iter().for_each(|x| used[x.index()] += 1),
            StmtKind::Null | StmtKind::Unknown(_) => {}
        }
    }
    for a in &u.attributes {
        at(a.span);
        known(&a.ty);
        assert!(a.declaration.index() < u.declarations.len());
        assert!(match a.of {
            Attributed::Entity | Attributed::Architecture => true,
            Attributed::Object(o) => o.index() < u.objects.len(),
            Attributed::Instance(i) => i.index() < u.instances.len(),
            Attributed::Process(p) => p.index() < u.processes.len(),
            Attributed::Region(r) => r.index() < u.regions.len(),
            Attributed::Statement(s) => u.stmts[s.index()].label.is_some(),
            Attributed::Declaration(d) => d.index() < u.declarations.len(),
        });
    }
    check_exits(u);
    assert!(run.iter().all(|n| *n == 1), "each statement has one user: {run:?}");
    assert!(used.iter().all(|n| *n == 1), "each expression has one user: {used:?}");
    let text = format!("{u:?}");
    for (id, len) in [
        ("DeclarationId", u.declarations.len()),
        ("TypeId", u.types.len()),
        ("UnknownId", u.unknowns.len()),
        ("GlobalId", u.globals.len()),
        ("SubprogramId", u.subprograms.len()),
    ] {
        let mut unused = unused(&text, id, len);
        unused.retain(|i| id != "TypeId" || !moving.contains(i));
        assert!(unused.is_empty(), "nothing names {id} {unused:?}");
    }
    let lost = placed.iter().position(|p| !p).map(|i| d.span(SpanId(i as u32)));
    assert!(lost.is_none(), "a place is of nothing: {lost:?}");
}

/// What a unit refers to is of an instance and never of a package that is not
/// instantiated, at any level: one of the names `generic`, or one that a
/// declaration of the unit is an instance of. The packages `plain` are none.
fn check_instances(u: &Unit, generic: &HashSet<String>, plain: &HashSet<String>) {
    let of: HashSet<_> = u.declarations.iter().filter_map(|d| d.uninstantiated).collect();
    let globals = u.globals.iter().filter_map(|g| match g.origin {
        GlobalOrigin::Package(d) => Some(d),
        GlobalOrigin::External(_) => None,
    });
    let packages = u.objects.iter().filter_map(|o| o.package);
    let types = u.types.iter().flat_map(|t| {
        let base = match t.base {
            BaseType::Declared(d) => Some(d),
            _ => None,
        };
        base.into_iter().chain(t.mark)
    });
    let callees = u.subprograms.iter().map(|s| s.declaration);
    for d in globals.chain(packages).chain(types).chain(callees) {
        let name = u.expanded_name(d);
        // The packages and regions on the way, without the subprograms.
        let path = &u.declarations[d.index()].path;
        let way: Vec<String> = path
            .iter()
            .filter_map(|s| match s {
                Segment::Name { name, signature: None, .. } => Some(name.as_str().to_lowercase()),
                _ => None,
            })
            .collect();
        if way.iter().any(|n| plain.contains(n)) {
            continue;
        }
        let last = usize::from(matches!(path.last(), Some(Segment::Name { signature: None, .. })));
        assert!(
            !of.contains(&d) && !way[..way.len() - last].iter().any(|n| generic.contains(n)),
            "{name} is of a package that is not instantiated"
        );
    }
}

/// What the subtypes read cannot change after their declarations: constants,
/// index ranges, and the bounds that a callee takes, which are among its
/// `local` objects.
fn check_taken(u: &Unit, local: &HashSet<ObjectId>) {
    let is_bound = |o: &ObjectId| u.objects[o.index()].kind == ObjectKind::Bound;
    let bounds = (0..u.objects.len()).map(|i| ObjectId(i as u32)).filter(is_bound);
    bounds.for_each(|o| assert!(local.contains(&o), "a bound that no callee takes"));
    let parameters = u.subprograms.iter().flat_map(|s| &s.parameters);
    let constants: HashSet<_> =
        parameters.filter(|p| p.class == ParameterClass::Constant).map(|p| p.object).collect();
    // The expressions, each with whether its index range alone is read.
    let mut todo: Vec<(ExprId, bool)> = Vec::new();
    let mut add = |r: &DynamicRange| {
        let range = matches!(r, DynamicRange::Attribute { .. });
        todo.extend(ends(r).into_iter().map(|x| (x, range)));
    };
    for t in &u.types {
        match &t.kind {
            TypeKind::Array { indexes, .. } => {
                for x in indexes {
                    if let IndexRange::Dynamic(r) = &x.range {
                        add(r);
                    }
                }
            }
            TypeKind::Integer { range: Bounds::Dynamic(r) }
            | TypeKind::Enumeration { range: Bounds::Dynamic(r), .. }
            | TypeKind::Physical { range: Bounds::Dynamic(r), .. }
            | TypeKind::Floating { range: Bounds::Dynamic(r) } => add(r),
            _ => {}
        }
    }
    while let Some((x, range)) = todo.pop() {
        match &u.exprs[x.index()].kind {
            ExprKind::Value(_) | ExprKind::Unknown(_) => {}
            ExprKind::Object(_) | ExprKind::Global(_) if range => {}
            ExprKind::Object(o) => {
                let kind = &u.objects[o.index()].kind;
                let fixed = matches!(kind, ObjectKind::Constant | ObjectKind::Bound);
                assert!(fixed || constants.contains(o), "a subtype reads {kind:?}");
            }
            ExprKind::Global(g) => {
                assert_eq!(u.globals[g.index()].kind, ObjectKind::Constant);
            }
            ExprKind::Index { prefix, indexes } => {
                todo.push((*prefix, range));
                todo.extend(indexes.iter().map(|x| (*x, false)));
            }
            ExprKind::Slice { prefix, range: bounds } => {
                todo.push((*prefix, range));
                if let Bounds::Dynamic(r) = bounds {
                    let range = matches!(r, DynamicRange::Attribute { .. });
                    todo.extend(ends(r).into_iter().map(|x| (x, range)));
                }
            }
            ExprKind::Field { prefix: x, .. } | ExprKind::Convert(x) | ExprKind::Qualify(x) => {
                todo.push((*x, range));
            }
            ExprKind::Attribute { prefix, argument, .. } => {
                todo.push((*prefix, true));
                todo.extend(argument.map(|x| (x, false)));
            }
            ExprKind::Call(c) => {
                assert!(matches!(c.callee, Callee::Operation(_)), "a subtype calls a subprogram");
                todo.extend(c.arguments.iter().flatten().map(|x| (*x, false)));
            }
            other => panic!("a subtype reads {other:?}"),
        }
    }
}

/// The statements of a callee.
fn body_of(s: &Subprogram) -> &[StmtId] {
    match &s.body {
        Body::Statements(list) => list,
        _ => &[],
    }
}

/// Each callee stands after those it calls, unless they call each other.
fn check_calls(u: &Unit) {
    let id = |c: &Call| match c.callee {
        Callee::Subprogram(s) => Some(s.index()),
        _ => None,
    };
    let of_expr: Vec<Option<usize>> = (u.exprs.iter())
        .map(|x| match &x.kind {
            ExprKind::Call(c) => id(c),
            _ => None,
        })
        .collect();
    assert!(of_expr.iter().flatten().all(|c| *c < u.subprograms.len()));
    // The expressions of a body stand between those of its statements.
    let mut calls = vec![HashSet::new(); u.subprograms.len()];
    for (s, calls) in u.subprograms.iter().zip(&mut calls) {
        let mut todo: Vec<StmtId> = body_of(s).to_vec();
        let mut exprs: Vec<ExprId> = Vec::new();
        while let Some(s) = todo.pop() {
            match &u.stmts[s.index()].kind {
                StmtKind::If { branches, otherwise } => {
                    exprs.extend(branches.iter().map(|b| b.condition));
                    todo.extend(branches.iter().flat_map(|b| &b.body).chain(otherwise));
                }
                StmtKind::Case { selector, alternatives, .. } => {
                    exprs.push(*selector);
                    todo.extend(alternatives.iter().flat_map(|a| &a.body));
                }
                StmtKind::Loop { body, .. } => todo.extend(body),
                StmtKind::Return { value } => exprs.extend(value),
                StmtKind::VariableAssign { value, .. } => exprs.push(*value),
                StmtKind::Call(c) => {
                    calls.extend(id(c));
                    exprs.extend(c.arguments.iter().flatten());
                }
                _ => {}
            }
        }
        while let Some(x) = exprs.pop() {
            calls.extend(of_expr[x.index()]);
            match &u.exprs[x.index()].kind {
                ExprKind::Call(c) => exprs.extend(c.arguments.iter().flatten()),
                ExprKind::Convert(x) | ExprKind::Qualify(x) => exprs.push(*x),
                _ => {}
            }
        }
    }
    for (i, list) in calls.iter().enumerate() {
        for &c in list.iter().filter(|c| **c > i) {
            let (mut met, mut todo) = (HashSet::from([c]), vec![c]);
            while let Some(c) = todo.pop() {
                todo.extend(calls[c].iter().copied().filter(|c| met.insert(*c)));
            }
            assert!(met.contains(&i), "callee {c} stands after its caller {i}");
        }
    }
}

/// Each next and exit statement is in as many loops as it names.
fn check_exits(u: &Unit) {
    let mut todo: Vec<(StmtId, u32)> =
        u.processes.iter().flat_map(|p| p.body.iter().map(|s| (*s, 0))).collect();
    todo.extend(u.subprograms.iter().flat_map(body_of).map(|s| (*s, 0)));
    while let Some((s, depth)) = todo.pop() {
        let mut within = |list: &[StmtId], depth| todo.extend(list.iter().map(|s| (*s, depth)));
        match &u.stmts[s.index()].kind {
            StmtKind::Next { outward, .. } | StmtKind::Exit { outward, .. } => {
                assert!(*outward < depth, "loop {outward} of {depth}");
            }
            StmtKind::Loop { body, .. } => within(body, depth + 1),
            StmtKind::If { branches, otherwise } => {
                branches.iter().for_each(|b| within(&b.body, depth));
                within(otherwise, depth);
            }
            StmtKind::Case { alternatives, .. } => {
                alternatives.iter().for_each(|a| within(&a.body, depth));
            }
            _ => {}
        }
    }
}

/// Every top of the corpus gives the hierarchy of `elab` with the root it
/// shows, with the diagnostics of `elab`
/// and no more than warnings of this stage beside them, the parts this
/// version leaves out listed, and JSON that is canonical. Its words have the
/// recorded counts (WS-12).
#[test]
fn corpus_tops_have_designs() {
    let designs = designs();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../xtask/word-expected.txt");
    let census = std::fs::read_to_string(root).unwrap();
    let census = crate::word::recorded(&census);
    let results = pool::map(&designs, |d| d.name.clone(), Reused::new, |r, design| {
        let s = r.load(&files_of(&design.files));
        let mut problems = Vec::new();
        let mut counts = [0usize; 10];
        let mut sum = 0;
        for (n, top) in design.tops.iter().enumerate() {
            let req = request(top, ArchDefault::LastInFileOrder);
            let name = format!("{} {}", design.name, n + 1);
            let elab = s.elab(&req).unwrap();
            let report = s.design(&req).unwrap();
            let (own, earlier): (Vec<_>, Vec<_>) = report
                .diagnostics
                .iter()
                .cloned()
                .partition(|(_, d)| d.code == code::UNKNOWN);
            if earlier != elab.diagnostics {
                problems.push(format!("{name}: the diagnostics are not those of elab"));
            }
            let json = dump::design_json(&report);
            if reserialised(&json) != json {
                problems.push(format!("{name}: the JSON is not canonical"));
            }
            let text = dump::design(&report);
            if !text.starts_with("downto-design 6\ntop: ")
                || text.matches("not yet emitted: ").count() != report.design.units.len()
            {
                problems.push(format!("{name}: {text}"));
            }
            check_report(&report, design.files.iter().map(|f| f.text.as_str()));
            let words = s.word(&req, WordLimits::default()).unwrap();
            let lowered = crate::word::check_report(&words);
            let [anonymous, instances] = crate::word::instances::counted(&words);
            let lowered =
                [lowered, crate::word::signals::refused(&words), anonymous, instances];
            if census.get(name.as_str()) != Some(&lowered) {
                problems.push(format!(
                    "{name}: words {lowered:?}, not as in xtask/word-expected.txt, which cargo \
                     xtask word --write records"
                ));
            }
            let json = dump::word_json(&words);
            if reserialised(&json) != json {
                problems.push(format!("{name}: the JSON of the words is not canonical"));
            }
            let shown: HashSet<String> = facts(&report.design).into_iter().collect();
            let seen: HashSet<String> = dump::elab_facts(&elab)
                .lines()
                .filter(|f| compared(f))
                .map(str::to_owned)
                .collect();
            for f in seen.difference(&shown) {
                problems.push(format!("{name}: only elab has {f}"));
            }
            for f in shown.difference(&seen) {
                problems.push(format!("{name}: only the design has {f}"));
            }
            // `elab` names an alias where the design has the object.
            let (mut seen, mut shown) =
                (processes_of(&dump::elab(&elab)), processes(&report.design));
            sum += shown.len();
            assert_eq!(seen.len(), shown.len(), "{name}");
            let all: HashSet<String> = shown.iter().cloned().collect();
            let before: HashSet<String> = seen.iter().cloned().collect();
            seen.retain(|s| !all.contains(s));
            shown.retain(|s| !before.contains(s));
            let object = |n: &str| {
                let units = report.design.units.iter().map(|u| &u.unit);
                units.into_iter().any(|u| {
                    // The body of a callee is in no list of a process.
                    let own = u.subprograms.iter().flat_map(|s| {
                        let parameters = s.parameters.iter().map(|p| p.object);
                        parameters.chain(s.locals.iter().copied())
                    });
                    let own: HashSet<ObjectId> = own.collect();
                    let mut objects = (0..).map(ObjectId).zip(&u.objects);
                    objects.any(|(i, o)| o.name.as_str() == n && !own.contains(&i))
                })
            };
            for a in &seen {
                let alias = a.split('"').skip(1).step_by(2).any(|n| !object(n));
                // One with an expression that is not known has none of its
                // names, or not all. An alias may be of an external name.
                let word = a.split('{').next().unwrap();
                let at = shown.iter().position(|s| {
                    s.starts_with(word) && ["\"?\"", "\"<<\""].iter().any(|n| s.contains(n))
                });
                if let Some(i) = at {
                    shown.swap_remove(i);
                } else if !alias {
                    problems.push(format!("{name}: {a} of elab is not among {shown:?}"));
                }
            }
            let unit = &report.design.units[report.design.top.unwrap().index()];
            let (seen, shown) = (header(&dump::elab(&elab)), header_of(unit));
            if seen != shown {
                problems.push(format!("{name}: elab {seen:?}, design {shown:?}"));
            }
            let mut explained = 0;
            counts[0] += 1;
            for unit in &report.design.units {
                for (u, e) in unit.unit.unknowns.iter().zip(&unit.explanations) {
                    println!("{name}: {}: {}: {}", u.what, e.reason.word(), e.message);
                }
                explained += unit.explanations.len();
                counts[1] += unit.unit.generics.len();
                counts[2] += unit.unit.ports.len();
                counts[3] += unit.unit.types.len();
                counts[4] += unit.unit.unknowns.len();
                counts[6] += unit.unit.stmts.len();
                counts[7] += unit.unit.subprograms.len();
                let attributes = &unit.unit.attributes;
                counts[8] += attributes.len();
                counts[9] += attributes.iter().filter(|a| a.value.known().is_none()).count();
            }
            if own.len() > explained {
                problems.push(format!("{name}: a warning is of no unknown"));
            }
        }
        counts[5] = sum;
        (problems, counts)
    });
    let mut total = [0usize; 10];
    let mut failures = Vec::new();
    for (problems, counts) in results {
        failures.extend(problems);
        for (t, c) in total.iter_mut().zip(counts) {
            *t += c;
        }
    }
    let [tops, generics, ports, types, unknowns, processes, statements, subprograms, attributes, unvalued] = total;
    println!(
        "design: {tops} tops, {generics} generics, {ports} ports, {types} types, {processes} processes, {statements} statements, {subprograms} subprograms, {attributes} attributes ({unvalued} without a value), {unknowns} unknowns"
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(tops > 400 && ports > 0 && generics > 0);
}

/// The text, the JSON and the diagnostics of a design are the same in every
/// order the host adds the files in, and so under other ids: of every design
/// in a release build, of every fourth in a debug build, as each needs three
/// sessions of its own.
#[test]
fn designs_do_not_depend_on_file_order() {
    let stride = if cfg!(debug_assertions) { 4 } else { 1 };
    let designs: Vec<_> = designs().into_iter().step_by(stride).collect();
    assert!(designs.len() >= 120 / stride, "{} designs", designs.len());
    let render = |report: &DesignReport| {
        let mut out = dump::design(report) + &dump::design_json(report);
        for (path, d) in &report.diagnostics {
            let _ = writeln!(out, "{path}:{:?}: {}: {}", d.span.range, d.code, d.message);
        }
        out
    };
    let results = pool::map(&designs, |d| d.name.clone(), || (), |_, design| {
        // One top per design: every top of one reads the same files.
        let top = design.tops.first()?;
        let req = request(top, ArchDefault::Sole);
        let files = files_of(&design.files);
        let mut reversed = files.clone();
        reversed.reverse();
        let mut rotated = files.clone();
        rotated.rotate_left(files.len() / 2);
        let first = render(&session(&files).design(&req).unwrap());
        let same = [reversed, rotated]
            .iter()
            .all(|order| render(&session(order).design(&req).unwrap()) == first);
        (!same).then(|| design.name.clone())
    });
    let failures: Vec<String> = results.into_iter().flatten().collect();
    assert!(failures.is_empty(), "designs that depend on the order: {failures:?}");
}

/// The files of a design are listed by path, whichever order the host adds
/// them in, and each place names the file it is in: here the entity and the
/// architecture are in two files.
#[test]
fn files_are_listed_by_path() {
    let entity = "entity top is end entity;";
    let architecture = "architecture rtl of top is begin end architecture;";
    let files = [("b.vhd", "work", entity), ("a.vhd", "work", architecture)];
    let reversed = [files[1], files[0]];
    let req = ElabRequest::new("work", "top");
    for order in [files, reversed] {
        let design = session(&order).design(&req).unwrap().design;
        let paths: Vec<&str> = design.files.iter().map(|f| &*f.path).collect();
        assert_eq!(paths, ["a.vhd", "b.vhd"]);
        let top = &design.units[0];
        let text = |id| {
            let span = top.span(id);
            let (_, _, text) = order[design.files[span.file as usize].id.0 as usize];
            &text[span.start..span.end]
        };
        assert_eq!(text(top.unit.entity_span), "top");
        assert_eq!(text(top.unit.architecture_span), "rtl");
    }
}

/// A request for every entity of `files` as the root.
fn roots(files: &[(&str, &str, &str)]) -> Vec<ElabRequest> {
    let mut out = Vec::new();
    for (_, library, text) in files {
        for line in text.lines() {
            let mut words = line.split_whitespace();
            if let (Some("entity"), Some(name), Some("is")) =
                (words.next(), words.next(), words.next())
            {
                let mut req = ElabRequest::new(library, name);
                req.arch_default = ArchDefault::LastInFileOrder;
                out.push(req);
            }
        }
    }
    out
}

/// What a design with an error does not know is unknown because of an
/// error, which the report lists, and has no warning of this stage beside it
/// (DS-12).
#[test]
fn errors_explain_the_unknowns_of_rejected_designs() {
    let cases = common::reject::cases();
    let results = pool::map(&cases, |c| c.name.clone(), Reused::new, |r, c| {
        let mut problems = Vec::new();
        let mut count = 0;
        let files = files_of(&c.files);
        let s = r.load(&files);
        for req in roots(&files) {
            // An entity without an architecture is no root.
            let Ok(report) = s.design(&req) else {
                continue;
            };
            // No fault of the tool is among them.
            let faults = report.diagnostics.iter().filter(|(_, d)| d.code == code::INTERNAL);
            problems.extend(faults.map(|(_, d)| format!("{}: {}", c.name, d.message)));
            let errors: HashSet<_> = report
                .diagnostics
                .iter()
                .filter(|(_, d)| d.severity == Severity::Error)
                .map(|(path, d)| (path, d.code, &d.message, d.span.range.start, d.span.range.end))
                .collect();
            for u in &report.design.units {
                let open = u.explanations.iter().any(|e| e.reason == Reason::Unconstrained);
                for (x, e) in u.unit.unknowns.iter().zip(&u.explanations) {
                    count += usize::from(e.reason == Reason::Error);
                    let path = &report.design.files[e.span.file as usize].path;
                    let cited = (path, e.code, &e.message, e.span.start, e.span.end);
                    // A port left open, what a generic type, subprogram or
                    // package of the root denotes, and an expression that is
                    // not lowered is unknown whatever else the design has.
                    let explained = match e.reason {
                        Reason::Error => errors.contains(&cited),
                        Reason::Unconstrained => true,
                        Reason::Unsupported => {
                            e.message.contains(" denotes is not elaborated")
                                || e.message.contains(" is not evaluated (generic)")
                                || e.message.contains(" calls a subprogram that is not elaborated")
                                || e.message.contains(" not lowered")
                                // The length of a port left open.
                                || (open && e.message.contains(" is not evaluated (unsupported)"))
                        }
                    };
                    if !explained {
                        problems.push(format!("{}: {}: {}", c.name, x.what, e.message));
                    }
                }
            }
        }
        (problems, count)
    });
    let unknowns: usize = results.iter().map(|r| r.1).sum();
    let failures: Vec<String> = results.into_iter().flat_map(|r| r.0).collect();
    println!("design: {unknowns} unknowns in the reject corpus");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(unknowns >= 20);
}

/// Fixtures with random faults give a design with the diagnostics of `elab`,
/// whose tables hold together, whatever the fault is: an error in the source
/// is never one of the tool (DT0601, DS-12). `DESIGN_SEED` and
/// `DESIGN_MUTATIONS`, a number for each fixture, run others.
#[test]
fn mutated_fixtures_have_designs() {
    check_mutations(common::mutate::mutations);
}

/// The same for names and literals in the places of others, which most often
/// give a source that parses and is wrong in its meaning.
#[test]
fn renamed_fixtures_have_designs() {
    check_mutations(common::mutate::renamings);
}

type Mutate = fn(&str, &mut common::mutate::Rng, usize) -> Vec<String>;

fn check_mutations(mutate: Mutate) {
    let number = |name: &str, default: u64| {
        std::env::var(name).map_or(default, |v| v.parse().unwrap())
    };
    let mut paths = Vec::new();
    for stage in ["design", "elab"] {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
        common::edits::lit_fixtures(&dir.join(stage), &mut paths);
    }
    paths.sort();
    let stride = if cfg!(debug_assertions) { 7 } else { 1 };
    let inputs: Vec<String> = paths
        .iter()
        .step_by(stride)
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    let per_input = number("DESIGN_MUTATIONS", if cfg!(debug_assertions) { 3 } else { 12 });
    let failures = std::sync::Mutex::new(Vec::new());
    let (total, _) = common::mutate::each_mutation_by(
        mutate,
        &inputs,
        number("DESIGN_SEED", 0x0246_D2D2_0000_0001),
        per_input as usize,
        Session::default,
        |s, text| {
            s.set_file(SourceId(0), "m.vhd", "work", text);
            for mut req in roots(&[("m.vhd", "work", text)]) {
                // A fault can turn a tree with a limit into one without.
                req.max_instances = 4096;
                // A generic type made of that of the instance around, in an
                // instantiation without end, doubles at each level.
                req.max_depth = 12;
                let (Ok(elab), Ok(report)) = (s.elab(&req), s.design(&req)) else {
                    continue;
                };
                let of = |code: &str| report.diagnostics.iter().find(|(_, d)| d.code == code);
                let earlier = report.diagnostics.iter().filter(|(_, d)| d.code != code::UNKNOWN);
                let problem = match of(code::INTERNAL) {
                    Some((_, d)) => d.message.clone(),
                    None if !earlier.eq(&elab.diagnostics) => "other diagnostics than elab".to_owned(),
                    None => {
                        let check = || check_report(&report, [text]);
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(check)) {
                            Ok(()) => continue,
                            Err(e) => format!(
                                "tables: {:?}",
                                e.downcast_ref::<String>().map(String::as_str)
                                    .or(e.downcast_ref::<&str>().copied())
                            ),
                        }
                    }
                };
                failures.lock().unwrap().push(format!("{}: {problem}\n{text}", req.unit));
            }
        },
    );
    let failures = failures.into_inner().unwrap();
    println!("design: {total} mutated fixtures");
    assert!(failures.is_empty(), "{} faults\n{}", failures.len(), failures.join("\n----\n"));
    assert!(total >= inputs.len());
}

/// Every form of expression as the actual of a generic type is one DT0350
/// at the actual (LRM 6.5.7.2), and all that a package, subprogram or entity
/// instance has of that type is unknown because of it: with no DT0600 beside
/// it and no DT0601 (DS-12).
#[test]
fn an_expression_as_type_actual_is_the_cause_of_what_is_unknown() {
    const FORMS: &[&str] = &[
        "(bit)",
        "((bit))",
        "(w'subtype)",
        "(bit_vector(1 downto 0))",
        "5",
        "5.0",
        "'0'",
        "\"01\"",
        "x\"0f\"",
        "\"and\"",
        "5 ns",
        "-1",
        "abs 1",
        "not w",
        "?? w",
        "c + 1",
        "bit + 1",
        "c ** 2",
        "c = 1",
        "w and w",
        "w & w",
        "bit'('0')",
        "bit'(others => '0')",
        "(others => '0')",
        "('0', '1')",
        "(0 => '0')",
        "1 to 3",
        "c downto 1",
        "null",
        "new bit",
        "new bit'('0')",
        "<<signal .top.w : bit>>",
        "(c)",
        "(c + 1)",
    ];
    const UNITS: &str = "package gp is
  generic (type t);
  subtype st is t;
  type pair is array (0 to 1) of t;
end package;
entity leaf is
  generic (type t);
  port (z : in t);
end entity;
architecture a of leaf is
  signal s : t;
begin
end architecture;
entity top is
end entity;
architecture a of top is
  constant c : integer := 1;
  signal w : bit;
";
    let instances = |form: &str| {
        [
            format!(
                "  package p is new work.gp generic map (t => {form});
  package q is new work.gp generic map (t => p.t);
  signal s0 : p.t;
  signal s1 : p.st;
  signal s2 : p.pair;
  signal s3 : q.t;
begin
"
            ),
            format!(
                "  procedure h generic (type t) is
    variable v : t;
  begin
  end procedure;
  procedure k is new h generic map (t => {form});
begin
  k;
"
            ),
            format!(
                "begin
  u : entity work.leaf generic map (t => {form}) port map (z => w);
"
            ),
        ]
    };
    let mut wrong = Vec::new();
    for form in FORMS {
        for part in instances(form) {
            let text = format!("{UNITS}{part}end architecture;\n");
            let s = session(&[("t.vhd", "work", &text)]);
            let report = s.design(&ElabRequest::new("work", "top")).unwrap();
            check_report(&report, [text.as_str()]);
            let found: Vec<_> = report
                .diagnostics
                .iter()
                .map(|(_, d)| (d.code, &text[d.span.range.clone()]))
                .collect();
            if found != [("DT0350", *form)] {
                wrong.push(format!("{form}: {found:?}\n{text}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const TOP: &str = "entity top is
  generic (n : natural := 4);
  port (d : in bit_vector(n - 1 downto 0); q : out bit_vector);
end entity;
architecture rtl of top is
begin
end architecture;
";

/// The typed data of a small design, as a consumer reads it.
#[test]
fn a_design_is_typed_data() {
    let s = session(&[("t.vhd", "work", TOP)]);
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let design = &report.design;
    let top = &design.units[design.top.unwrap().index()];
    let unit = &top.unit;
    assert_eq!(unit.entity.as_str(), "top");
    assert!(!unit.is_complete() && unit.pending.contains(&Part::Attributes));
    let GenericKind::Constant(n) = unit.generics[0].kind else {
        panic!("a constant");
    };
    let value = Init::Value(Known::Known(Value::Integer(4)));
    assert_eq!(unit.objects[n.index()].init, Some(value));
    let span = top.span(unit.generics[0].span);
    assert_eq!(&TOP[span.start..span.end], "n");
    assert_eq!(design.files[span.file as usize].id, SourceId(0));
    assert_eq!(top.explanations[0].reason, Reason::Unconstrained);
    assert_eq!(top.explanations[0].code, code::UNKNOWN);
    let (_, warning) = &report.diagnostics[0];
    assert_eq!(warning.message, top.explanations[0].message);
}

/// An edit that only moves text gives the same unit, in the same
/// allocation, with new places; an edit of a value gives another.
#[test]
fn moving_text_keeps_the_unit() {
    let mut s = session(&[("t.vhd", "work", TOP)]);
    let req = ElabRequest::new("work", "top");
    let before = s.design(&req).unwrap().design;
    let moved = format!("-- A new first line.\n{TOP}");
    s.set_file(SourceId(0), "t.vhd", "work", moved.as_str());
    let after = s.design(&req).unwrap().design;
    assert!(Arc::ptr_eq(&before.units[0].unit, &after.units[0].unit));
    assert_ne!(before.units[0].spans, after.units[0].spans);
    let fresh = session(&[("t.vhd", "work", &moved)]).design(&req).unwrap();
    assert_eq!(after, fresh.design);
    let edited = TOP.replace(":= 4", ":= 5");
    s.set_file(SourceId(0), "t.vhd", "work", edited.as_str());
    let changed = s.design(&req).unwrap().design;
    assert_ne!(changed.units[0].unit, before.units[0].unit);
    let fresh = session(&[("t.vhd", "work", &edited)]).design(&req).unwrap();
    assert_eq!(changed, fresh.design);
}

/// The identity of an overloaded declaration survives an edit that declares
/// another of its name before it, and tells it from that one (DS-3).
#[test]
fn a_new_overload_keeps_the_identity_of_the_others() {
    const PACKAGE: &str = "package p is
  function f (v : bit_vector) return bit;
end package;
";
    const PORT: &str = "entity top is port (d : in work.p.f bit); end entity;
architecture rtl of top is begin end architecture;
";
    let resolved_by = |s: &Session| {
        let design = s.design(&ElabRequest::new("work", "top")).unwrap().design;
        let unit = &design.units[0].unit;
        let ObjectKind::Port {
            resolution: Resolution::Function(f),
        } = unit.objects[0].kind
        else {
            panic!("{:?}", unit.objects);
        };
        unit.expanded_name(f)
    };
    let mut s = session(&[("p.vhd", "work", PACKAGE), ("t.vhd", "work", PORT)]);
    let before = resolved_by(&s);
    assert_eq!(
        before,
        "work.p.f[std.standard.bit_vector return std.standard.bit]"
    );
    let overload = "  function f (v : boolean_vector) return boolean;\n  function f (v";
    let edited = PACKAGE.replacen("  function f (v", overload, 1);
    s.set_file(SourceId(0), "p.vhd", "work", edited.as_str());
    assert_eq!(resolved_by(&s), before);
    s.set_file(SourceId(1), "t.vhd", "work", PORT.replace("bit)", "boolean)"));
    assert_eq!(
        resolved_by(&s),
        "work.p.f[std.standard.boolean_vector return std.standard.boolean]"
    );
}

const LEAVES: &str = "entity one is
  generic (n : natural);
  port (d : in bit_vector);
end entity;
architecture rtl of one is
  constant k : natural := 1;
begin
end architecture;
entity two is
end entity;
architecture rtl of two is
  constant k : natural := 2;
begin
end architecture;
";

const TREE: &str = "entity top is
end entity;
architecture rtl of top is
  signal s : bit_vector(3 downto 0);
begin
  a : entity work.one generic map (n => 1) port map (d => s);
  b : entity work.one generic map (n => 1) port map (d => s);
  c : entity work.one generic map (n => 2) port map (d => s);
  g : for i in 0 to 1 generate
    t : entity work.two;
  end generate;
end architecture;
";

/// The path, unit and expanded name of the entity of every instance, as a
/// consumer walks the tree.
fn tree(design: &Design) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = vec![("top".to_owned(), design.top.unwrap())];
    while let Some((path, id)) = open.pop() {
        let of = &design.units[id.index()];
        out.push(format!("{path} {} {}", id.index(), of.unit.entity));
        for i in &of.unit.instances {
            let Binding::Unit { unit, .. } = i.binding else {
                panic!("{:?}", i.binding);
            };
            let mut at = format!("{path}.{}", i.label);
            let region = &of.unit.regions[i.region.index()];
            if let RegionKind::ForGenerate { parameter } = region.kind {
                let i = &of.unit.objects[parameter.index()];
                let Some(Init::Value(Known::Known(Value::Integer(n)))) = i.init else {
                    panic!("{i:?}");
                };
                at = format!("{at}({n})");
            }
            open.push((at, of.children[unit.index()]));
        }
    }
    out.sort();
    out
}

/// The hierarchy is a tree over shared units: instances that agree in their
/// generics and port subtypes have one, which comes before those that
/// instantiate it (DS-2).
#[test]
fn instances_share_the_units_of_a_tree() {
    let s = session(&[("l.vhd", "work", LEAVES), ("t.vhd", "work", TREE)]);
    let design = s.design(&ElabRequest::new("work", "top")).unwrap().design;
    assert_eq!(
        tree(&design),
        [
            "top 3 top",
            "top.a 0 one",
            "top.b 0 one",
            "top.c 1 one",
            "top.t(0) 2 two",
            "top.t(1) 2 two",
        ]
    );
}

/// An edit of one design entity lowers its units again and no other: the
/// rest of the design is in the same allocations (DS-13).
#[test]
fn an_edit_lowers_the_units_of_its_entity_alone() {
    let mut s = session(&[("l.vhd", "work", LEAVES), ("t.vhd", "work", TREE)]);
    let req = ElabRequest::new("work", "top");
    let lowered = |s: &Session| s.take_executions().get("design_unit").copied().unwrap_or(0);
    let before = s.design(&req).unwrap().design;
    assert_eq!(lowered(&s), 4);
    let same = |a: &Design, b: &Design| -> Vec<bool> {
        let pairs = a.units.iter().zip(&b.units);
        pairs.map(|(a, b)| Arc::ptr_eq(&a.unit, &b.unit)).collect()
    };
    assert_eq!(s.design(&req).unwrap().design, before);
    assert_eq!(lowered(&s), 0);

    let edited = LEAVES.replace(":= 2", ":= 22");
    s.set_file(SourceId(0), "l.vhd", "work", edited.as_str());
    let after = s.design(&req).unwrap().design;
    assert_eq!(same(&before, &after), [true, true, false, true]);
    let fresh = session(&[("l.vhd", "work", &edited), ("t.vhd", "work", TREE)]);
    assert_eq!(after, fresh.design(&req).unwrap().design);
}

/// A root that does not exist, no root and a format of another action are
/// usage errors: exit status 2 with no design, as for `downto elab`.
#[test]
fn design_usage_errors_print_no_design() {
    let s = session(&[("t.vhd", "work", TOP)]);
    let missing = ElabRequest::new("work", "missing");
    assert_eq!(
        s.design(&missing).unwrap_err(),
        s.elab(&missing).unwrap_err()
    );
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/lit/design/empty_entity.vhd"
    );
    for (args, message) in [
        (vec!["--top", "work.missing"], "no unit work.missing"),
        (vec![], "--top LIB.UNIT[(ARCH)] names the root"),
        (
            vec!["--top", "work.top", "--format=facts"],
            "--format takes text or json, not facts",
        ),
    ] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_downto"))
            .arg("design")
            .args(&args)
            .arg(file)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert_eq!(stderr, format!("downto: {message}\n"));
    }
}

/// Packages that hold two instances of the next one each have more objects
/// than any memory holds. The unit has those of the first 65,536 instances
/// and an unknown for the rest, in the block and for a name (DS-14).
#[test]
fn package_instances_without_number_are_unknown_beyond_a_limit() {
    let mut text = String::from(
        "package g0 is generic (z : natural); signal s : bit; end package;
package h is generic (z : natural); signal s : bit; end package;\n",
    );
    for i in 1..40 {
        let p = i - 1;
        text += &format!(
            "package g{i} is
  generic (z : natural);
  package a is new work.g{p} generic map (z => z);
  package b is new work.g{p} generic map (z => z);
end package;\n"
        );
    }
    text += "entity leaf is port (d : in bit); end entity;
architecture a of leaf is begin end architecture;
entity top is end entity;
architecture a of top is
  package first is new work.h generic map (z => 1);
  package many is new work.g39 generic map (z => 1);
  package last is new work.h generic map (z => 1);
begin
  u : entity work.leaf port map (d => first.s);
  v : entity work.leaf port map (d => last.s);
end architecture;\n";
    let s = session(&[("t.vhd", "work", &text)]);
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    check_report(&report, [text.as_str()]);
    let codes: Vec<&str> = report.diagnostics.iter().map(|(_, d)| d.code).collect();
    assert_eq!(codes, [code::UNKNOWN, code::UNKNOWN], "{:?}", report.diagnostics);
    let top = &report.design.units[report.design.top.unwrap().index()];
    let u = &*top.unit;
    let what = |u: UnknownId| (top.unit.unknowns[u.index()].what.as_str(), &top.explanations[u.index()]);
    let (of, why) = what(u.regions[0].undeclared.expect("the limit is passed"));
    assert!(of.starts_with("what package instance ") && of.ends_with(" and any after it declare"));
    assert_eq!((why.reason, why.code), (Reason::Unsupported, code::UNKNOWN));
    let signals = u.objects.iter().filter(|o| matches!(o.kind, ObjectKind::Signal { .. }));
    assert!((30_000..65_536).contains(&signals.count()));
    let actual = |i: usize| &u.exprs[u.instances[i].connections[0].actual.unwrap().index()];
    assert!(matches!(actual(0).kind, ExprKind::Object(_)));
    let ExprKind::Unknown(x) = actual(1).kind else { panic!("{:?}", actual(1)) };
    assert_eq!(what(x).0, "the object s");
}

/// A declaration with a fault in it, as the text without the fault and the
/// text with it.
struct Fault {
    right: &'static str,
    wrong: &'static str,
    /// The part of the declaration they stand for `@` in.
    declaration: &'static str,
}

const fn fault(declaration: &'static str, right: &'static str, wrong: &'static str) -> Fault {
    Fault { right, wrong, declaration }
}

/// Faults that stop evaluation as something it does not do stops it, or as
/// an error does.
const FAULTS: &[Fault] = &[
    fault("signal z : bit_vector(@);", "v'range", "nosuch'range"),
    fault("signal z : bit_vector(@);", "v'range", "x'range"),
    fault("signal z : bit_vector(@);", "v'range", "v'nosuch"),
    fault("signal z : bit_vector(@);", "v'length downto 0", "nosuch'length downto 0"),
    fault("signal z : bit_vector(@);", "v'range(1)", "v'range(nosuch)"),
    fault("signal z : bit_vector(@);", "natural range 0 to 3", "nosuch range 0 to 3"),
    fault("signal z : bit_vector(@);", "3 downto 0", "3 0"),
    fault("signal z : bit_vector(@);", "3 downto 0", "v downto 0"),
    fault("signal z : integer range @;", "0 to 3", "0 3"),
    fault("signal z : integer range @;", "0 to 3", "0 to"),
    fault("signal z : integer range @;", "0 to 3", "nosuch'range"),
    fault("signal z : integer range @;", "0 to 3", "0 to nosuch'high"),
    fault("signal z : @;", "v'subtype", "nosuch'subtype"),
    fault("signal z : @;", "v'element", "x'element"),
    fault("signal z : @;", "integer", "nosuch"),
    fault("constant z : integer := @;", "v'length", "nosuch'length"),
    fault("constant z : integer := @;", "v'length", "x'length"),
    fault("constant z : integer := @;", "v'left", "v'left(2)"),
    fault("constant z : integer := @;", "integer'high", "nosuch'high"),
    fault("constant z : integer := @;", "integer'pos(3)", "integer'pos(nosuch)"),
    fault("constant z : bit_vector := @;", "(v'range => '0')", "(nosuch'range => '0')"),
    fault("constant z : bit_vector := @;", "(0 to 3 => '0')", "(v to 3 => '0')"),
    fault("constant z : bit_vector := @;", "\"0101\"", "nosuch(3 downto 0)"),
    fault("function f return integer @; constant z : integer := f;", "is begin return 3; end", ""),
    fault("function g return integer is begin return 3; end; function f return integer @; constant z : integer := g + f;", "is begin return 3; end", ""),
    fault("function f return bit_vector @; constant w : bit_vector := f; constant z : integer := w'length;", "is begin return \"00\"; end", ""),
    // Beside what is not evaluated for a reason of its own.
    fault("function f return integer @; constant own1 : integer := b8'level + f; constant z : integer := f + b8'level;", "is begin return 3; end", ""),
    fault("alias l is v(@); constant own1 : integer := b8'level + l'length; constant z : integer := l'length;", "2 downto 1", "7 downto 1"),
    fault("signal w : bit_vector(@); constant own1 : integer := b8'level + w'length; constant z : integer := w'length;", "3 downto 0", "v to 3"),
    fault("signal y : bit_vector(b8'level downto @); signal z : bit_vector(3 downto @);", "0", "v"),
    fault("signal w : bit_vector(@); attribute level of w : signal is 7; constant own1 : integer := w'level; signal z : bit_vector(w'range);", "3 downto 0", "nosuch'range"),
    fault("constant w : integer := @; attribute level of w : constant is 7; constant own1 : integer := w'level; constant z : integer := w;", "3", "nosuch'length"),
    fault("signal w : bit_vector(3 downto 0) := @; constant own1 : bit_vector := w; constant z : bit_vector := @;", "x\"3\"", "nosuch'path_name"),
    fault("signal w : integer := @; constant own1 : integer := w; constant z : integer := @;", "3", "nosuch'length"),
    fault("signal own1 : bit_vector(b8'level downto 0) := @; constant z : bit_vector := @;", "x\"3\"", "(nosuch'range => '0')"),
    fault("constant w : bit_vector(b8'level downto 0) := (@ => '0'); constant own1 : integer := w'length; constant own2 : integer := own1; constant z : bit_vector := (@ => '0');", "7 downto 0", "nosuch'range"),
    fault("package lp is constant own2 : integer := b8'level; constant z : integer := @; end package; constant own1 : integer := lp.own2;", "3", "nosuch'length"),
    fault("function g return integer is variable a : integer := @; begin return a; end; signal w : integer := g; constant own1 : integer := w; constant z : integer := g;", "3", "nosuch'length"),
    fault("function f return integer @; signal w : integer := f; constant own1 : integer := w; constant z : integer := f;", "is begin return 3; end", ""),
    fault("alias l is x; constant own1 : integer := l; alias m is v(@); constant z : bit_vector(m'range) := \"00\";", "2 downto 1", "7 downto 6"),
    fault("function f return integer is begin return @; end; constant z : integer := f;", "3", "nosuch"),
    fault("function f return integer is begin return @; end; constant z : integer := f;", "v'length", "nosuch'length"),
    fault("function f return integer is variable a : bit_vector(@); begin return a'length; end; constant z : integer := f;", "3 downto 0", "nosuch'range"),
    fault("function f (a : integer) return integer is begin return a; end; constant z : integer := f(@);", "3", "nosuch"),
    fault("function f (a : integer) return integer is begin return a; end; constant z : integer := f(@);", "v'length", "nosuch'length"),
    fault("function f (a : integer := @) return integer is begin return a; end; constant z : integer := f;", "3", "nosuch'length"),
    fault("constant w : bit_vector(3 downto 0) := \"0011\"; type t is array (1 to @) of bit; signal z : t;", "3", "w"),
    fault("signal w : bit_vector(3 downto 0); type t is array (1 to @) of bit; signal z : t;", "3", "w"),
    fault("type t is record a : bit_vector(@); end record; signal z : t;", "3 downto 0", "nosuch'range"),
    fault("subtype t is bit_vector(@); signal z : t;", "3 downto 0", "nosuch'range"),
    fault("signal w : bit_vector(@); signal z : bit_vector(w'range);", "3 downto 0", "nosuch'range"),
    fault("signal w : bit_vector(@); signal z : w'subtype;", "3 downto 0", "x'range"),
    fault("signal w : bit_vector(@); alias l : bit_vector is w; signal z : bit_vector(l'range);", "3 downto 0", "x'range"),
    fault("signal w : bit_vector(3 downto 0); alias l : bit_vector(@) is w; signal z : bit_vector(l'range);", "3 downto 0", "x'range"),
    fault("signal w : bit_vector(3 downto 0); alias l is w(@); signal z : bit_vector(l'range);", "2 downto 1", "7 downto 1"),
    fault("constant w : bit_vector(3 downto 0) := \"0011\"; alias l is w(@); constant z : bit_vector := l;", "2 downto 1", "7 downto 1"),
    fault("alias l : @ is v; constant z : integer := l'length;", "bit_vector", "integer"),
    fault("alias l : @ is x; constant z : integer := l;", "integer", "bit"),
    fault("signal w : integer range 0 to 3; alias l : integer range @ is w; constant z : integer := l;", "0 to 3", "0 3"),
    fault("alias t is @; signal z : t;", "integer", "nosuch"),
    fault("constant z : integer := << constant .top.@ : integer >>;", "k6", "k7"),
    fault("constant z : bit_vector := << constant .top.@ : bit_vector >>;", "k8", "k6"),
    fault("alias l is << constant .top.@ : integer >>; constant z : integer := l;", "k6", "k7"),
    fault("alias l is << signal .top.@ : bit_vector >>; signal z : bit_vector(l'range);", "v", "u"),
    fault("signal z : bit_vector(<< signal .top.@ : bit_vector >>'range);", "v", "u"),
    fault("package lp is constant z : integer := << constant .top.@ : integer >>; end package;", "k6", "k7"),
    fault("package lp is constant w : integer := @; end package; constant z : integer := lp.w;", "3", "nosuch'length"),
    fault("package lp is constant w : integer := v'length; end package; constant z : integer := lp.@;", "w", "nosuch"),
    fault("type t is (a, b); constant z : integer := t'pos(@);", "a", "c"),
    fault("type t is range 0 to @; signal z : t;", "3", "nosuch'length"),
    fault("type t is range 0 to @; signal z : t;", "3", "x"),
];

/// Faults in the declarations and statements of a process.
const PROCESS_FAULTS: &[Fault] = &[
    fault("process is @; begin wait; end process;", "variable w : bit_vector(v'range)", "variable w : bit_vector(nosuch'range)"),
    fault("process is variable w : @; begin wait; end process;", "integer", "nosuch"),
    fault("process is variable w : @; begin wait; end process;", "bit_vector(1 to 2)", "bit_vector"),
    fault("process is variable w : integer := @; begin wait; end process;", "x", "nosuch"),
    fault("process is constant w : integer := @; begin wait; end process;", "x", "nosuch"),
    fault("process is constant w : integer := @; variable z : integer := w; begin wait; end process;", "3", "nosuch"),
    fault("process is type t is range 0 to @; variable w : t; begin w := 0; wait; end process;", "3", "nosuch"),
    fault("process is type t is range 0 to @; variable w : t; begin w := 0; wait; end process;", "3", "x"),
    fault("process is file f : @; begin wait; end process;", "std.textio.text", "nosuch"),
    fault("process is alias w is @; variable z : integer; begin z := w; wait; end process;", "x", "nosuch"),
    fault("process is alias w is v(@); variable z : bit; begin z := w; wait; end process;", "1", "9"),
    fault("process (@) is begin end process;", "x", "nosuch"),
    fault("process (@) is begin end process;", "x", "k6"),
    fault("process (@) is begin end process;", "v(1)", "v('1')"),
    fault("process (all) is begin x <= @; end process;", "x + 1", "nosuch"),
    fault("process is begin wait on @; end process;", "x", "nosuch"),
    fault("process is begin wait on @; end process;", "x", "k6"),
    fault("process is begin wait until @; end process;", "x = 1", "x"),
    fault("process is begin wait until @; end process;", "x = 1", "x = '1'"),
    fault("process is begin wait for @; end process;", "1 ns", "1"),
    fault("process is begin assert @; wait; end process;", "x = 1", "nosuch"),
    fault("process is begin assert x = 1 report @; wait; end process;", "\"a\"", "1"),
    fault("process is begin assert x = 1 severity @; wait; end process;", "note", "nosuch"),
    fault("process is begin report @; wait; end process;", "\"a\"", "nosuch"),
    fault("process is begin x <= @; wait; end process;", "1", "'1'"),
    fault("process is begin x <= 1 after @; wait; end process;", "1 ns", "nosuch"),
    fault("process is begin x <= reject @ inertial 1 after 2 ns; wait; end process;", "1 ns", "nosuch"),
    fault("process is begin @ <= '1'; wait; end process;", "v(1)", "v(nosuch)"),
    fault("process is begin @ <= 1; wait; end process;", "x", "k6"),
    fault("process is begin x <= 1 when @ else 2; wait; end process;", "x = 1", "nosuch"),
    fault("process is begin with x select x <= 1 when @, 2 when others; wait; end process;", "1", "nosuch"),
    fault("process is begin with @ select x <= 1 when 1, 2 when others; wait; end process;", "x", "nosuch"),
    fault("process is begin x <= force @; wait; end process;", "1", "nosuch"),
    fault("process is begin @ <= force 1; wait; end process;", "x", "k6"),
    fault("process is begin x <= @; wait; end process;", "1", "guarded 1"),
    fault("process is begin m : loop exit; end loop; l : loop @; end loop; end process;", "exit l", "exit m"),
    fault("process is begin @ <= release; wait; end process;", "x", "nosuch"),
    fault("process is begin @ <= release; wait; end process;", "x", "k6"),
    fault("process is variable w : integer; begin @ := 1; wait; end process;", "w", "x"),
    fault("process is variable w : integer; begin w := @; wait; end process;", "1", "nosuch"),
    fault("process is variable w : integer; begin w := 1 when @ else 2; wait; end process;", "x = 1", "x"),
    fault("process is variable w, z : integer; begin (w, z) := @; wait; end process;", "integer_vector'(1, 2)", "integer_vector'(1, nosuch)"),
    fault("process is begin if @ then x <= 1; end if; wait; end process;", "x = 1", "nosuch"),
    fault("process is begin if x = 1 then x <= 1; elsif @ then x <= 2; end if; wait; end process;", "x = 2", "x"),
    fault("process is begin if x = 1 then x <= @; end if; wait; end process;", "1", "nosuch"),
    fault("process is begin case @ is when 1 => null; when others => null; end case; wait; end process;", "x", "nosuch"),
    fault("process is begin case x is when @ => null; when others => null; end case; wait; end process;", "1", "nosuch"),
    fault("process is begin case x is when @ => null; when others => null; end case; wait; end process;", "1", "'1'"),
    fault("process is begin case x is when @ => null; when others => null; end case; wait; end process;", "1 to 2", "1 to nosuch"),
    fault("process is begin case x is when @ => null; when others => null; end case; wait; end process;", "1", "x"),
    fault("process is begin for i in @ loop x <= i; end loop; wait; end process;", "0 to 3", "0 to nosuch"),
    fault("process is begin for i in @ loop x <= 1; end loop; wait; end process;", "v'range", "nosuch'range"),
    fault("process is begin for i in @ loop x <= 1; end loop; wait; end process;", "v'range", "x'range"),
    fault("process is begin for i in @ loop x <= 1; end loop; wait; end process;", "v'range(1)", "v'range(2)"),
    fault("process is begin for i in @ loop x <= 1; end loop; wait; end process;", "0 to x", "nosuch to x"),
    fault("process is begin for i in @ loop x <= 1; end loop; wait; end process;", "natural range 0 to x", "nosuch range 0 to x"),
    fault("process is begin while @ loop x <= 1; end loop; wait; end process;", "x = 1", "nosuch"),
    fault("process is begin l : loop @; end loop; end process;", "exit l", "exit m"),
    fault("process is begin l : loop exit when @; end loop; end process;", "x = 1", "nosuch"),
    fault("process is begin l : loop next when @; end loop; end process;", "x = 1", "x"),
    fault("process is begin @; wait; end process;", "null", "next"),
    fault("process is begin @; wait; end process;", "null", "return"),
    fault("process is begin @; wait; end process;", "null", "nosuch(x)"),
    fault("process is type fs is file of integer; file f : fs; variable w : integer; begin @; wait; end process;", "read(f, w)", "read(f, nosuch)"),
    fault("process is type fs is file of integer; file f : fs; variable w : integer; begin @; wait; end process;", "read(f, w)", "read(w, f)"),
    fault("assert @;", "x = 1", "nosuch"),
    fault("assert @ report \"a\";", "x = 1", "x"),
    fault("l : assert x = 1 severity @;", "note", "1"),
    fault("process is package p is constant w : integer := @; end package; begin x <= p.w; wait; end process;", "1", "nosuch"),
];

/// The facts a design with these declarations and statements does not know:
/// what each is, with the reason and the diagnostic.
fn unknown_facts(
    declarations: &str,
    statements: &str,
) -> (Vec<(String, Reason, String)>, Vec<String>) {
    let text = format!(
        "package pack is
  constant b8 : bit_vector(7 downto 0) := x\"5a\";
  attribute level : integer;
  attribute level of b8 : constant is 7;
end package;
use work.pack.all;
entity top is
end entity;
architecture a of top is
  constant k6 : integer := 6;
  constant k8 : bit_vector(3 downto 0) := x\"5\";
  signal v : bit_vector(3 downto 0);
  signal x : integer;
  constant own : integer := b8'level;
  {declarations}
begin
  {statements}
end architecture;
"
    );
    let s = session(&[("t.vhd", "work", &text)]);
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let mut out = Vec::new();
    for u in &report.design.units {
        for (x, e) in u.unit.unknowns.iter().zip(&u.explanations) {
            out.push((x.what.clone(), e.reason, e.message.clone()));
        }
    }
    let errors = report.diagnostics.iter().filter(|(_, d)| d.severity == Severity::Error);
    (out, errors.map(|(_, d)| format!("{} {}", d.code, d.message)).collect())
}

/// What a fault leaves unknown cites its error, and what is unknown without
/// the fault as well does not (DS-12).
#[test]
fn faults_are_cited_where_they_are_the_cause() {
    let mut problems = Vec::new();
    let declared = FAULTS.iter().map(|f| (f, false));
    for (f, process) in declared.chain(PROCESS_FAULTS.iter().map(|f| (f, true))) {
        let of = |t: &str| {
            let text = f.declaration.replace('@', t);
            match process {
                true => unknown_facts("", &text),
                false => unknown_facts(&text, ""),
            }
        };
        let ((before, right), (after, wrong)) = (of(f.right), of(f.wrong));
        let name = f.declaration.replace('@', f.wrong);
        if !right.is_empty() || wrong.is_empty() {
            problems.push(format!("{name}: errors {right:?}, {wrong:?}"));
        }
        for (what, reason, message) in &after {
            let expected = if what.contains("constant own") || what.contains("signal own") { Reason::Unsupported } else { Reason::Error };
            if *reason != expected {
                problems.push(format!("{name}: {what}: {message} {wrong:?}"));
            }
        }
        let own = before.iter().filter(|b| b.0.contains(" own")).count();
        if after.len() == own {
            problems.push(format!("{name}: nothing unknown, {wrong:?}"));
        }
    }
    assert!(problems.is_empty(), "{} problems\n{}", problems.len(), problems.join("\n"));
}

/// Every entity of a class has the value that the last word on it gives, for
/// each class, form of the entity name list and specialisation: written as a
/// list of names, `others` after some names, or `all` (DS-5, LRM 7.2). The value
/// is one more in the unit with the greater generic.
#[test]
fn attributes_reach_what_their_specifications_name() {
    // The class, a declaration of the entity `NAME`, and the text of the
    // entity in the dump.
    let classes = [
        ("signal", "signal NAME : bit;", "signal NAME"),
        ("constant", "constant NAME : bit := '0';", "constant NAME"),
        ("file", "file NAME : numbers;", "file NAME"),
        ("type", "type NAME is (NAMEl);", "work.leaf(rtl).NAME"),
        ("subtype", "type NAME is range 0 to 1;", "work.leaf(rtl).NAME"),
        ("subtype", "subtype NAME is bit;", "work.leaf(rtl).NAME"),
        ("literal", "type NAMEt is (NAME);", "work.leaf(rtl).NAME[return work.leaf(rtl).NAMEt]"),
        ("units", "type NAMEt is range 0 to 9 units NAME; end units;", "work.leaf(rtl).NAME"),
        ("component", "component NAME is end component;", "work.leaf(rtl).NAME"),
        ("function", "function NAME return bit;", "work.leaf(rtl).NAME[return std.standard.bit]"),
        ("procedure", "procedure NAME;", "work.leaf(rtl).NAME[]"),
        ("package", "package NAME is end package;", "work.leaf(rtl).NAME"),
        ("label", "", "process NAME"),
    ];
    let names = ["e0", "e1", "e2", "e3"];
    type Form<'a> = (&'a [(&'a str, usize)], [usize; 4]);
    let forms: [Form; 3] = [
        (&[("e2, e0", 10), ("e1", 20), ("e3", 30)], [10, 20, 10, 30]),
        (&[("e3", 10), ("others", 20)], [20, 20, 20, 10]),
        (&[("all", 10)], [10; 4]),
    ];
    for (class, declaration, shown) in classes {
        for (specs, values) in &forms {
            let of = |text: &str, n: &str| text.replace("NAME", n);
            let declared: String =
                names.iter().map(|n| format!("  {}\n", of(declaration, n))).collect();
            let specs: String = specs
                .iter()
                .map(|(list, v)| format!("  attribute a of {list} : {class} is g + {v};\n"))
                .collect();
            let processes: String =
                names.iter().map(|n| format!("  {n} : process begin wait; end process;\n")).collect();
            let processes = if class == "label" { processes } else { String::new() };
            let numbers = if class == "file" { "type numbers is file of integer;\n" } else { "" };
            // Bodies complete what is declared, and are decorated by nothing.
            let bodies: String = match class {
                "function" => names
                    .iter()
                    .map(|n| {
                        format!("  function {n} return bit is begin return '0'; end function;\n")
                    })
                    .collect(),
                "procedure" => names
                    .iter()
                    .map(|n| format!("  procedure {n} is begin end procedure;\n"))
                    .collect(),
                _ => String::new(),
            };
            let text = format!(
                "entity leaf is\n  generic (g : integer);\nend entity;\n\
                 architecture rtl of leaf is\n  attribute a : integer;\n  \
                 {numbers}{declared}{bodies}{specs}begin\n{processes}\
                 end architecture;\nentity top is\nend entity;\narchitecture rtl of top is\nbegin\n  \
                 x : entity work.leaf generic map (0);\n  y : entity work.leaf generic map (1);\n\
                 end architecture;\n"
            );
            let s = session(&[("t.vhd", "work", &text)]);
            let report = s.design(&ElabRequest::new("work", "top")).unwrap();
            assert!(report.diagnostics.is_empty(), "{text}{:?}", report.diagnostics);
            check_report(&report, [text.as_str()]);
            let dump = dump::design(&report);
            let mut seen: Vec<String> = dump
                .lines()
                .filter_map(|l| l.strip_prefix("  attribute work.leaf(rtl).a of "))
                .map(|l| {
                    let (of, rest) = l.split_once(" : ").unwrap();
                    let value = rest.split_once(" = ").unwrap().1;
                    format!("{of} {}", value.split_once(" at ").unwrap().0)
                })
                .collect();
            let mut expected: Vec<String> = [0, 1]
                .iter()
                .flat_map(|g| names.iter().zip(values).map(move |(n, v)| (n, v + g)))
                .map(|(n, v)| format!("{} {v}", of(shown, n)))
                .collect();
            seen.sort();
            expected.sort();
            assert_eq!(seen, expected, "{text}");
        }
    }
}
