//! Generic packages declared in each other, lowered in every place an
//! instance can have (LRM 1076-2008 4.2.1, 4.3, 4.7, 4.9).
//!
//! Three or four packages `g1` to `g4` stand in each other: the declaration of
//! the next is in the declaration or the body of a package or in a function of
//! it, and so is its instance, `i2` to `i4`. The first is in a library, an
//! architecture, a block, a generate statement, a process or a function, with
//! two instances `i1` and `j1`. Every name has the number of the package that
//! declares it, so what a design names is checked from the names alone. Each
//! value and bound follows from the number and the actual of `i1` or `j1`.
use downto::api::{ElabRequest, Session};
use downto::design::{
    BaseType, Body, Bounds, Call, Callee, DeclarationId, ExprKind, GlobalOrigin, IndexRange, Init, Known, ObjectId, ObjectKind, Segment, StmtKind,
    TypeKind, Unit, Value,
};
use downto::{SourceId, base::Severity, dump};
use std::fmt::Write as _;

mod common;
use common::pool;

/// Where in a package something stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum At {
    Declaration,
    Body,
    Function,
}

/// Where the next package and its instance stand, the instance not before.
const STEPS: [(At, At); 6] = [
    (At::Declaration, At::Declaration),
    (At::Declaration, At::Body),
    (At::Declaration, At::Function),
    (At::Body, At::Body),
    (At::Body, At::Function),
    (At::Function, At::Function),
];

/// Where the first package and its instances stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outer {
    Library,
    /// The package in a library, its instances in the architecture.
    Instances,
    Architecture,
    Block,
    Generate,
    Process,
    Function,
}

const OUTER: [Outer; 7] = [
    Outer::Library,
    Outer::Instances,
    Outer::Architecture,
    Outer::Block,
    Outer::Generate,
    Outer::Process,
    Outer::Function,
];

/// What the first generic is in `i1` and in `j1`. The next has 1000 more, and
/// a constant of each package 1 more. The default is in no instance.
const ACTUALS: [(&str, i32); 2] = [("i1", 103), ("j1", 205)];
const DEFAULT: i32 = 977;

/// The declaration and the body of package `k` and those in it.
fn package(k: usize, steps: &[(At, At)], signals: bool) -> (String, String) {
    let class = if signals { "signal" } else { "constant" };
    let mut spec = format!(
        "package g{k} is\n generic (n{k} : integer := {DEFAULT}; \
         function m{k}(q{k} : integer) return integer);\n type t{k} is (u{k}, v{k});\n \
         type r{k} is record d{k} : integer; end record;\n \
         subtype a{k} is bit_vector(0 to 3);\n \
        {class} s{k} : integer := 1;\n constant c{k} : integer := n{k} + 1;\n \
         subtype sa{k} is integer range n{k} to c{k};\n \
         impure function f{k}(b{k} : integer) return integer;\n"
    );
    let mut body = format!(
        "package body g{k} is\n impure function h{k}(e{k} : integer) return integer is\n \
         begin\n  return e{k} + s{k} + c{k} + n{k};\n end;\n"
    );
    let mut local = format!("  variable va{k} : sa{k};\n");
    let mut result = format!("w{k} + m{k}(b{k})");
    let mut early = format!("x{k} = u{k}");
    if k > 1 {
        // Of a type of the package around: a signal, a parameter, a result.
        let o = k - 1;
        let _ = write!(
            spec,
            " {class} y{k} : t{o} := v{o};\n impure function p{k}(z{k} : t{o}) return t{o};\n \
             subtype sb{k} is integer range n{o} to c{k};\n \
             subtype sc{k} is sb{k} range c{o} to n{k};\n \
             subtype sd{k} is bit_vector(n{o} to c{o});\n"
        );
        let _ = write!(
            local,
            "  constant cb{k} : integer := c{o} + 1000;\n  constant cc{k} : integer := sc{k}'left;\n  \
             variable vb{k} : sb{k};\n  variable vc{k} : sc{k};\n  variable vd{k} : sd{k};\n  \
             variable ve{k} : integer range c{o} to n{k};\n"
        );
        let _ = write!(
            body,
            " impure function p{k}(z{k} : t{o}) return t{o} is\n begin\n  \
             if z{k} = u{o} then return y{k}; end if;\n  return z{k};\n end;\n"
        );
        let _ = write!(early, " or p{k}(y{k}) = u{o}");
        let _ = write!(result, " + h{}(b{k})", k - 1);
    }
    for j in 1..=k {
        let _ = write!(result, " + s{j} + c{j} + n{j}");
    }
    if let Some(((declared, made), rest)) = steps.split_first() {
        let n = k + 1;
        let (s, b) = package(n, rest, signals && *declared != At::Function);
        let instance = format!(
            "package i{n} is new g{n} generic map (n{n} => n{k} + 1000, m{n} => m{k});\n"
        );
        match declared {
            At::Declaration => {
                spec += &s;
                body += &b;
            }
            At::Body => body += &(s + &b),
            At::Function => local += &(s + &b),
        }
        match made {
            At::Declaration => spec += &instance,
            At::Body => body += &instance,
            At::Function => local += &instance,
        }
        let _ = write!(result, " + i{n}.f{n}(b{k})");
    }
    let _ = write!(
        body,
        " impure function f{k}(b{k} : integer) return integer is\n{local}  \
         variable x{k} : t{k} := v{k};\n  variable w{k} : integer := b{k};\n  \
         variable k{k} : r{k};\n  variable l{k} : a{k};\n begin\n  \
         k{k}.d{k} := w{k};\n  l{k}(0) := '1';\n  \
         if {early} then return h{k}(b{k}); end if;\n  return {result};\n end;\n\
         end package body;\n"
    );
    (spec + "end package;\n", body)
}

fn source(outer: Outer, steps: &[(At, At)]) -> String {
    let (spec, body) = package(1, steps, !matches!(outer, Outer::Process | Outer::Function));
    let package = spec + &body;
    let library = matches!(outer, Outer::Library | Outer::Instances);
    let of = if library { "work.g1" } else { "g1" };
    let instances: String = ACTUALS
        .iter()
        .map(|(i, n)| format!("package {i} is new {of} generic map (n1 => {n}, m1 => work.ba.inc);\n"))
        .collect();
    let base = "package ba is\n function inc(r : integer) return integer;\nend package;\n\
                package body ba is\n function inc(r : integer) return integer is\n begin\n  \
                return r + 1;\n end;\nend package body;\n";
    let entity = "entity top is port (i : in integer; o : out integer); end entity;\n\
                  architecture rtl of top is\n";
    let within = if outer == Outer::Library { "work." } else { "" };
    let calls = format!("{within}i1.f1(i) + {within}j1.f1(i)");
    let process = format!("process (i) is\nbegin\n o <= {calls};\nend process;\n");
    let rest = match outer {
        Outer::Library => format!("{package}{instances}{entity}begin\n{process}end;\n"),
        Outer::Instances => format!("{package}{entity}{instances}begin\n{process}end;\n"),
        Outer::Architecture => format!("{entity}{package}{instances}begin\n{process}end;\n"),
        Outer::Block => format!(
            "{entity}begin\nbl : block is\n{package}{instances}begin\n{process}end block;\nend;\n"
        ),
        Outer::Generate => format!(
            "{entity}begin\nge : for z in 0 to 0 generate\n{package}{instances}begin\n\
             {process}end generate;\nend;\n"
        ),
        Outer::Process => format!(
            "{entity}begin\nprocess (i) is\n{package}{instances}begin\n o <= {calls};\n\
             end process;\nend;\n"
        ),
        Outer::Function => format!(
            "{entity}impure function ff(i : integer) return integer is\n{package}{instances}\
             begin\n return {calls};\nend;\nbegin\nprocess (i) is\nbegin\n o <= ff(i);\n\
             end process;\nend;\n"
        ),
    };
    base.to_owned() + &rest
}

/// The names on the way to a declaration.
fn way(u: &Unit, d: DeclarationId) -> Vec<&str> {
    let path = u.declarations[d.index()].path.iter();
    path.filter_map(|s| match s {
        Segment::Name { name, .. } => Some(name.as_str()),
        _ => None,
    })
    .collect()
}

/// The letter and number of a name of the packages.
fn numbered(name: &str) -> Option<(&str, u32)> {
    let (letter, n) = name.split_at_checked(1)?;
    Some((letter, n.parse().ok()?))
}

#[derive(Default)]
struct Found {
    errors: usize,
    internal: usize,
    /// Those that refer to an object, a type, or a callee of a package that is
    /// not instantiated, or to the wrong instance.
    objects: usize,
    types: usize,
    callees: usize,
    parameters: usize,
    values: usize,
    /// Those that name a type of the other instance of the first package.
    foreign_types: usize,
    /// Those with a value or bound that is not what the generic maps give.
    inexact: usize,
    /// Those with something unknown, and with an unknown callee.
    unknown: usize,
    uncalled: usize,
    first: Vec<String>,
}

/// What is wrong with the way to a declaration: every package on it is an
/// instance, and the last is the one of the number of the name.
fn misplaced(way: &[&str]) -> bool {
    let of = |w: &&str| match numbered(w) {
        Some(("i" | "j" | "g", n)) => Some(n),
        _ => None,
    };
    let last = way.iter().rev().skip(1).find_map(of);
    let own = way.last().and_then(|w| numbered(w)).filter(|(l, _)| !matches!(*l, "i" | "j"));
    way.iter().any(|w| matches!(numbered(w), Some(("g", _))))
        || own.is_some_and(|(_, n)| last != Some(n))
}

/// The instance of the first package that the type `t` is of, itself or its mark.
fn of_type(u: &Unit, t: usize) -> Option<&str> {
    let base = match u.types[t].base {
        BaseType::Declared(d) => Some(d),
        _ => None,
    };
    let mut ways = base.into_iter().chain(u.types[t].mark).map(|d| way(u, d));
    ways.find_map(|w| w.into_iter().find(|n| ACTUALS.iter().any(|(i, _)| i == n)))
}

/// The bounds of the subtype of an object, or of its index subtype.
fn bounds(u: &Unit, o: ObjectId) -> Option<(i64, i64)> {
    let ty = u.objects[o.index()].ty.known()?;
    let range = match &u.types[ty.index()].kind {
        TypeKind::Integer { range: Bounds::Static(range) } => range,
        TypeKind::Array { indexes, .. } => match &indexes[0].range {
            IndexRange::Static(range) => range,
            _ => return None,
        },
        _ => return None,
    };
    Some((range.left, range.right))
}

/// What is not the value or bound that the generic maps give (LRM 6.5.6.2).
/// `n1` is the actual of the first package, `n2` is 1000 more, and `c1` and
/// `c2` are one more than those.
fn inexact(u: &Unit, deepest: usize) -> Vec<String> {
    let mut wrong = Vec::new();
    let (mut due, mut functions) = (Vec::new(), 0);
    for s in &u.subprograms {
        let way = way(u, s.declaration);
        let Some((letter @ ("f" | "h"), k)) = way.last().and_then(|n| numbered(n)) else { continue };
        let Some((_, first)) = ACTUALS.iter().find(|(i, _)| way.contains(i)) else {
            wrong.push(format!("{way:?} is of no instance"));
            continue;
        };
        let n = |k: u32| i64::from(*first) + 1000 * (i64::from(k) - 1);
        let c = |k: u32| n(k) + 1;
        if letter == "h" {
            due.extend([c(k), n(k)]);
            continue;
        }
        functions += 1;
        due.extend((1..=k).flat_map(|j| [c(j), n(j)]));
        let mut objects = 0;
        for &l in &s.locals {
            let name = u.objects[l.index()].name.as_str();
            let o = k.saturating_sub(1);
            let (found, right) = match name.get(..2) {
                Some("va") => (bounds(u, l), (n(k), c(k))),
                Some("vb") => (bounds(u, l), (n(o), c(k))),
                Some("vc" | "ve") => (bounds(u, l), (c(o), n(k))),
                Some("vd") => (bounds(u, l), (n(o), c(o))),
                Some("cb" | "cc") => {
                    let value = match &u.objects[l.index()].init {
                        Some(Init::Value(Known::Known(Value::Integer(v)))) => Some((*v, *v)),
                        _ => None,
                    };
                    let right = if name.starts_with("cb") { c(k) } else { c(o) };
                    (value, (right, right))
                }
                _ => continue,
            };
            objects += 1;
            if found != Some(right) {
                wrong.push(format!("{name} of {way:?} has {found:?} and not {right:?}"));
            }
        }
        if objects != if k == 1 { 1 } else { 7 } {
            wrong.push(format!("{objects} objects of {way:?} have bounds and values"));
        }
    }
    if functions != ACTUALS.len() * deepest {
        wrong.push(format!("{functions} functions and not {} for each instance", deepest));
    }
    let mut read: Vec<i64> = (u.exprs.iter())
        .filter_map(|x| match x.kind {
            ExprKind::Value(Value::Integer(v)) if v >= 100 => Some(v),
            _ => None,
        })
        .collect();
    read.sort_unstable();
    due.sort_unstable();
    if read != due {
        wrong.push(format!("the bodies read {read:?} and not {due:?}"));
    }
    wrong
}

fn check(outer: Outer,steps: &[(At, At)], out: &mut Found) {
    let text = source(outer, steps);
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text.as_str());
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let mut wrong: Vec<String> = Vec::new();
    if let Some((_, d)) = report.diagnostics.iter().find(|(_, d)| d.severity == Severity::Error) {
        match d.code {
            "DT0601" => out.internal += 1,
            _ => out.errors += 1,
        }
        wrong.push(d.message.clone());
    }
    for u in report.design.units.iter().map(|u| &u.unit) {
        let mut note = |count: &mut usize, list: Vec<String>| {
            *count += usize::from(!list.is_empty());
            wrong.extend(list);
        };
        let bad = |list: &mut dyn Iterator<Item = DeclarationId>| -> Vec<String> {
            list.filter(|d| misplaced(&way(u, *d))).map(|d| u.expanded_name(d)).collect()
        };
        let globals = || {
            u.globals.iter().filter_map(|g| match g.origin {
                GlobalOrigin::Package(d) => Some(d),
                GlobalOrigin::External(_) => None,
            })
        };
        let packages = u.objects.iter().filter_map(|o| o.package);
        note(&mut out.objects, bad(&mut globals().chain(packages)));
        let types = u.types.iter().flat_map(|t| {
            let base = match t.base {
                BaseType::Declared(d) => Some(d),
                _ => None,
            };
            base.into_iter().chain(t.mark)
        });
        note(&mut out.types, bad(&mut types.into_iter()));
        note(&mut out.callees, bad(&mut u.subprograms.iter().map(|s| s.declaration)));
        // Each read of a parameter in the source is one in the design, and no
        // object of a subprogram is one outside the unit.
        let local = |n: &str| matches!(numbered(n), Some(("b" | "e" | "w" | "x" | "z", _)));
        let mut lost: Vec<String> = globals()
            .filter(|d| way(u, *d).last().is_some_and(|n| local(n)))
            .map(|d| format!("{} is no global", u.expanded_name(d)))
            .collect();
        for x in &u.unknowns {
            let name = x.what.rsplit(' ').next().unwrap_or_default();
            if x.what.starts_with("the object ") && local(name) {
                lost.push(x.what.clone());
            }
        }
        let deepest = steps.len() + 1;
        let (mut due, mut functions) = (0, 0);
        for s in &u.subprograms {
            assert!(!matches!(s.body, Body::Foreign(_)));
            due += match way(u, s.declaration).last().and_then(|n| numbered(n)) {
                Some(("h", _)) => 1,
                Some(("p", _)) => 2,
                Some(("f", k)) => {
                    functions += 1;
                    3 + usize::from(k > 1) + usize::from((k as usize) < deepest)
                }
                _ => 0,
            };
        }
        let read = (u.exprs.iter())
            .filter(|x| match x.kind {
                ExprKind::Object(o) => {
                    let o = &u.objects[o.index()];
                    o.kind == ObjectKind::Parameter && local(o.name.as_str())
                }
                _ => false,
            })
            .count();
        if read != due {
            lost.push(format!("{read} reads of parameters and not {due}"));
        }
        note(&mut out.parameters, lost);
        let unknowns = u.unknowns.iter().map(|x| format!("unknown: {}", x.what)).collect();
        note(&mut out.unknown, unknowns);
        note(&mut out.inexact, inexact(u, deepest));
        // Each `f` calls what its generic function denotes, through the actuals
        // of the instances around it.
        let calls = || {
            u.exprs.iter().filter_map(|x| match &x.kind {
                ExprKind::Call(c) => Some(c),
                _ => None,
            })
        };
        let actual = |c: &&Call| match c.callee {
            Callee::Subprogram(s) => {
                way(u, u.subprograms[s.index()].declaration).last() == Some(&"inc")
            }
            _ => false,
        };
        let called = calls().filter(actual).count();
        if called != functions {
            out.uncalled += 1;
            wrong.push(format!("{called} calls of the actual and not {functions}"));
        }
        let stmts = u.stmts.iter().filter_map(|s| match &s.kind {
            StmtKind::Call(c) => Some(c),
            _ => None,
        });
        out.uncalled += usize::from(
            calls().chain(stmts).any(|c| matches!(c.callee, Callee::Unknown(_))),
        );
    }
    // A value and a type are of the instance that the callee, global or type is
    // of: those of two instances are distinct (LRM 4.9, 6.2).
    let top = report.design.units.iter().map(|u| &u.unit).find(|u| u.entity.as_str() == "top");
    let top = top.unwrap();
    let shown = dump::design(&report);
    let (mut mixed, mut foreign_types) = (Vec::new(), Vec::new());
    let mut own = None;
    for line in shown.lines().filter(|l| l.starts_with("  ")) {
        if !line.starts_with("    ") {
            own = ACTUALS.iter().find(|(i, _)| line.contains(&format!(".{i}")));
        }
        let line = line.rsplit_once(" at ").map_or(line, |(l, _)| l);
        for t in line.split("type ").skip(1) {
            let digits = t.split(|c: char| !c.is_ascii_digit()).next().unwrap_or_default();
            let of = digits.parse().ok().and_then(|t| of_type(top, t));
            if own.is_some_and(|(i, _)| of.is_some_and(|of| of != *i)) {
                foreign_types.push(format!("a type of the other instance in {line}"));
            }
        }
        let numbers = line.split(|c: char| !c.is_ascii_alphanumeric()).filter_map(|w| {
            let n: i32 = w.parse().ok()?;
            (n % 1000 >= 100 && n < 10_000).then_some(n % 1000)
        });
        for n in numbers {
            let foreign = own.is_some_and(|(_, a)| n != *a && n != a + 1);
            if n == DEFAULT || n == DEFAULT + 1 || foreign {
                mixed.push(format!("{n} in {line}"));
            }
        }
    }
    out.values += usize::from(!mixed.is_empty());
    wrong.extend(mixed);
    out.foreign_types += usize::from(!foreign_types.is_empty());
    wrong.extend(foreign_types);
    if !wrong.is_empty() {
        out.first.push(format!("{outer:?} {steps:?}\n  {}", wrong.join("\n  ")));
    }
}

/// Where the outermost package is, and where each next one and its instance are.
type Case = (Outer, Vec<(At, At)>);

fn check_all(cases: &[Case]) {
    let parts: Vec<&[Case]> = cases.chunks(16).collect();
    let all = pool::map(&parts, |c| format!("{:?}", c[0]), || (), |(), part| {
        let mut f = Found::default();
        part.iter().for_each(|(o, steps)| check(*o, steps, &mut f));
        f
    });
    let sum = |of: fn(&Found) -> usize| all.iter().map(of).sum::<usize>();
    println!(
        "{} sources: {} errors, {} DT0601, wrong: {} objects, {} types, {} callees, \
         {} parameters, {} values, {} types of the other instance, \
         {} inexact values; {} with an unknown, {} with an unknown callee",
        cases.len(),
        sum(|f| f.errors),
        sum(|f| f.internal),
        sum(|f| f.objects),
        sum(|f| f.types),
        sum(|f| f.callees),
        sum(|f| f.parameters),
        sum(|f| f.values),
        sum(|f| f.foreign_types),
        sum(|f| f.inexact),
        sum(|f| f.unknown),
        sum(|f| f.uncalled),
    );
    let wrong: Vec<&str> = all.iter().flat_map(|f| &f.first).map(String::as_str).collect();
    assert!(wrong.is_empty(), "{} are wrong\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
}

#[test]
fn three_packages_in_each_other() {
    let mut cases = Vec::new();
    for outer in OUTER {
        for a in STEPS {
            cases.extend(STEPS.map(|b| (outer, vec![a, b])));
        }
    }
    check_all(&cases);
}

#[test]
fn four_packages_in_each_other() {
    let mut cases = Vec::new();
    for a in STEPS {
        for b in STEPS {
            for c in STEPS {
                let outer = OUTER[cases.len() % OUTER.len()];
                cases.push((outer, vec![a, b, c]));
            }
        }
    }
    check_all(&cases);
}
