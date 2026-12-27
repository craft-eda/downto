//! Random access types that lead to each other, and names through their
//! values (LRM 1076-2008 5.4, 8.1 to 8.6).
//!
//! The types are declared in every kind of place, in two orders. A name is
//! written with `.all` or without, at random, and what the design shows of it
//! has every dereference: the text of both is made in one walk over the types,
//! in which no code of the tool takes part.
use downto::api::{ElabRequest, Session};
use downto::design::{
    ExprKind, IndexRange, Known, TypeId, TypeKind, Unit,
};
use downto::{SourceId, dump};
use std::collections::BTreeSet;
use std::fmt::Write as _;

mod common;
use common::mutate::Rng;
use common::pool;

/// A type of the model; the number is that of a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ty {
    Integer,
    Bit,
    /// `bit_vector (3 downto 0)`.
    Bits,
    Record(usize),
    /// `type aN is access rN`.
    Link(usize),
    /// `type dN is access aN`.
    Double(usize),
    /// `type lN is array (0 to 2) of aN`.
    Links(usize),
    /// `type s is access bit_vector`, with the left bound of a constraint.
    Vector(Option<u8>),
}

impl Ty {
    fn mark(self) -> String {
        match self {
            Ty::Integer => "integer".into(),
            Ty::Bit => "bit".into(),
            Ty::Bits => "bit_vector(3 downto 0)".into(),
            Ty::Record(i) => format!("r{i}"),
            Ty::Link(i) => format!("a{i}"),
            Ty::Double(i) => format!("d{i}"),
            Ty::Links(i) => format!("l{i}"),
            Ty::Vector(None) => "s".into(),
            Ty::Vector(Some(n)) => format!("s({n} downto 0)"),
        }
    }

    fn is_access(self) -> bool {
        matches!(self, Ty::Link(_) | Ty::Double(_) | Ty::Vector(_))
    }
}

/// Where the types are declared, and what uses them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Library,
    Instance,
    Architecture,
    Generate,
    Process,
    /// A process, and a procedure in it has the statements.
    Around,
    Procedure,
}

const PLACES: [Place; 7] = [
    Place::Library,
    Place::Instance,
    Place::Architecture,
    Place::Generate,
    Place::Process,
    Place::Around,
    Place::Procedure,
];

struct Maker {
    rng: Rng,
    /// The elements of each record.
    records: Vec<Vec<(String, Ty)>>,
}

/// A name as it is written, as it is shown, and its type.
type Walk = (String, String, Ty);

impl Maker {
    fn new(seed: u64) -> Maker {
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            rng.next();
        }
        let n = 1 + rng.below(5);
        let elements = |_| {
            let count = 1 + rng.below(5);
            (0..count).map(|f| {
                let ty = match rng.below(9) {
                    0 => Ty::Integer,
                    1 => Ty::Bits,
                    2 => Ty::Double(rng.below(n)),
                    3 => Ty::Links(rng.below(n)),
                    4 => Ty::Vector(None),
                    5 => Ty::Vector(Some(rng.below(4) as u8)),
                    _ => Ty::Link(rng.below(n)),
                };
                (format!("e{f}"), ty)
            })
            .collect()
        };
        let records = (0..n).map(elements).collect();
        Maker { rng, records }
    }

    /// The declarations of the types, with those that may change places
    /// turned round for `turned`.
    fn types(&self, turned: bool) -> String {
        let n = self.records.len();
        let order: Vec<usize> = if turned { (0..n).rev().collect() } else { (0..n).collect() };
        let mut out = String::new();
        for i in &order {
            let _ = writeln!(out, "  type r{i};");
        }
        let _ = writeln!(out, "  type s is access bit_vector;");
        for i in &order {
            let _ = writeln!(out, "  type a{i} is access r{i};\n  type d{i} is access a{i};");
            let _ = writeln!(out, "  type l{i} is array (0 to 2) of a{i};");
        }
        for i in &order {
            let _ = writeln!(out, "  type r{i} is record");
            for (name, ty) in &self.records[*i] {
                let _ = writeln!(out, "    {name} : {};", ty.mark());
            }
            let _ = writeln!(out, "  end record;");
        }
        out
    }

    /// An index within 0 to 2, as a value or as a variable.
    fn index(&mut self) -> String {
        match self.rng.below(4) {
            3 => "n".into(),
            i => i.to_string(),
        }
    }

    /// A name from the variable `root` on.
    fn walk(&mut self, root: &str, mut ty: Ty) -> Walk {
        let (mut written, mut shown) = (root.to_owned(), root.to_owned());
        for _ in 0..self.rng.below(7) {
            let explicit = self.rng.below(2) == 0;
            // Alone, a value stands for itself and not for its object.
            let last = self.rng.below(5) == 0;
            if ty.is_access() {
                shown += ".all";
                if explicit || last || matches!(ty, Ty::Double(_)) {
                    written += ".all";
                }
            }
            let part = match ty {
                Ty::Double(i) => {
                    ty = Ty::Link(i);
                    continue;
                }
                Ty::Link(i) if last => {
                    ty = Ty::Record(i);
                    continue;
                }
                Ty::Vector(_) if last => {
                    // A vector without bounds is assigned to none.
                    let i = self.index();
                    ty = Ty::Bit;
                    format!("({i})")
                }
                Ty::Link(i) | Ty::Record(i) => {
                    let e = self.rng.below(self.records[i].len());
                    let (name, of) = &self.records[i][e];
                    ty = *of;
                    format!(".{name}")
                }
                Ty::Links(i) => {
                    ty = Ty::Link(i);
                    format!("({})", self.index())
                }
                Ty::Vector(_) | Ty::Bits => {
                    ty = Ty::Bit;
                    format!("({})", self.index())
                }
                Ty::Integer | Ty::Bit => break,
            };
            written += &part;
            shown += &part;
        }
        (written, shown, ty)
    }

    fn any(&mut self, vars: &[(String, Ty)]) -> Walk {
        let (name, ty) = vars[self.rng.below(vars.len())].clone();
        self.walk(&name, ty)
    }

    /// Statements, and what the design shows of them without the types.
    fn statements(&mut self, vars: &[(String, Ty)], n: usize) -> (String, Vec<String>) {
        let mut out = String::new();
        let mut lines = Vec::new();
        for _ in 0..n {
            let (to, shown, ty) = self.any(vars);
            // A value of the type: another name, or one that is written out.
            let mut from = None;
            for _ in 0..12 {
                let (w, s, of) = self.any(vars);
                // A constraint makes no other type.
                let same = |t: Ty| if let Ty::Vector(_) = t { Ty::Vector(None) } else { t };
                if same(of) == same(ty) {
                    from = Some((w, s));
                }
            }
            let null = || ("null".to_owned(), "null".to_owned());
            let (w, s) = from.filter(|_| self.rng.below(4) > 0).unwrap_or_else(|| match ty {
                Ty::Integer => ("5".into(), "5".into()),
                Ty::Bit => ("'1'".into(), "'1'".into()),
                t if t.is_access() => null(),
                _ => (to.clone(), shown.clone()),
            });
            match self.rng.below(5) {
                0 if ty.is_access() => {
                    let _ = writeln!(out, "    if {to} /= {w} then null; end if;");
                    lines.extend([format!("if ({shown} /= {s})"), "null".into()]);
                }
                1 if ty.is_access() => {
                    let _ = writeln!(out, "    deallocate({to});");
                    lines.push(format!("call deallocate({shown})"));
                }
                2 if matches!(ty, Ty::Vector(_)) => {
                    let all = ["", ".all"][self.rng.below(2)];
                    let _ = writeln!(out, "    n := {to}{all}'length;");
                    lines.push(format!("n := {shown}.all'length"));
                }
                _ => {
                    let _ = writeln!(out, "    {to} := {w};");
                    lines.push(format!("{shown} := {s}"));
                }
            }
        }
        (out, lines)
    }

    /// The type of each variable.
    fn variables(&mut self) -> Vec<(String, Ty)> {
        let n = self.records.len();
        let mut of = |v: usize| {
            let i = self.rng.below(n);
            let ty = match self.rng.below(7) {
                0 => Ty::Double(i),
                1 => Ty::Links(i),
                2 => Ty::Record(i),
                3 => Ty::Vector(Some(v as u8)),
                _ => Ty::Link(i),
            };
            (format!("v{v}"), ty)
        };
        (0..4).map(&mut of).collect()
    }
}

/// The two files, with the types in two orders, and what a design shows.
struct Case {
    texts: [String; 2],
    lines: Vec<String>,
    vars: Vec<(String, Ty)>,
    records: Vec<Vec<(String, Ty)>>,
}

fn case(place: Place, seed: u64) -> Case {
    let mut m = Maker::new(seed);
    let vars = m.variables();
    let n = 4 + m.rng.below(12);
    let (body, lines) = m.statements(&vars, n);
    let list = |by: &str, class: &str, mode: &str| {
        let each = vars.iter().map(|(v, t)| format!("{class}{v} : {mode}{}", t.mark()));
        each.collect::<Vec<_>>().join(by)
    };
    let declared = format!("  {};\n  variable n : natural;\n", list(";\n  ", "variable ", ""));
    let text = |turned: bool| {
        let types = m.types(turned);
        let mut before = String::new();
        let mut outer = String::new();
        let mut inner = String::new();
        let mut run = body.clone();
        match place {
            Place::Library => {
                before = format!("package p is\n{types}end package;\nuse work.p.all;\n");
            }
            Place::Instance => {
                before = format!("package p is\n  generic (w : natural);\n{types}end package;\n");
                outer = "  package pi is new work.p generic map (3);\n  use pi.all;\n".into();
            }
            Place::Architecture => outer = types,
            Place::Generate | Place::Process => inner = types,
            Place::Around => {
                inner = format!(
                    "{types}  procedure run({}) is\n  variable n : natural;\n  begin\n{body}  end procedure;\n",
                    list("; ", "variable ", "inout ")
                );
                run = "    run(v0, v1, v2, v3);\n".into();
            }
            Place::Procedure => {
                inner = format!("  procedure run is\n{types}{declared}  begin\n{body}  end procedure;\n");
                run = "    run;\n".into();
            }
        }
        let own = if place == Place::Procedure { "" } else { &declared };
        let process = format!("  process\n{inner}{own}  begin\n{run}    wait;\n  end process;\n");
        let process = if place == Place::Generate {
            format!("  g : for i in 0 to 1 generate\n{process}  end generate;\n")
        } else {
            process
        };
        format!(
            "{before}entity top is\nend entity;\narchitecture rtl of top is\n{outer}begin\n{process}end architecture;\n"
        )
    };
    let texts = [text(false), text(true)];
    Case { texts, lines, vars, records: m.records }
}

/// `line` without the types of its operations.
fn untyped(line: &str) -> String {
    let mut parts = line.trim().split(" : type ");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for p in parts {
        out += p.trim_start_matches(|c: char| c.is_ascii_digit());
    }
    out
}

/// Check the subtype `t` of a unit, and those it leads to, by the model.
fn check_type(u: &Unit, records: &[Vec<(String, Ty)>], t: TypeId, ty: Ty) {
    let mut met = BTreeSet::new();
    let mut todo = vec![(t, ty)];
    while let Some((t, ty)) = todo.pop() {
        if !met.insert((t.index(), ty)) {
            continue;
        }
        let entry = &u.types[t.index()];
        let to = match &entry.kind {
            TypeKind::Access { designated: Known::Known(d) } => Some(*d),
            _ => None,
        };
        match (ty, &entry.kind) {
            (Ty::Integer, TypeKind::Integer { .. }) | (Ty::Bit, TypeKind::Enumeration { .. }) => {}
            (Ty::Link(i), _) if to.is_some() => todo.extend(to.map(|d| (d, Ty::Record(i)))),
            (Ty::Double(i), _) if to.is_some() => todo.extend(to.map(|d| (d, Ty::Link(i)))),
            (Ty::Links(i), TypeKind::Array { element, .. }) => todo.push((*element, Ty::Link(i))),
            (Ty::Record(i), TypeKind::Record { fields }) => {
                assert_eq!(fields.len(), records[i].len());
                for (f, (name, ty)) in fields.iter().zip(&records[i]) {
                    assert_eq!(f.name.as_str(), name);
                    todo.push((f.ty, *ty));
                }
            }
            (Ty::Vector(n), _) if to.is_some() => {
                let Some(TypeKind::Array { indexes, .. }) = to.map(|d| &u.types[d.index()].kind) else {
                    panic!("{ty:?} designates no array");
                };
                match (&indexes[0].range, n) {
                    (IndexRange::Open, None) => {}
                    (IndexRange::Static(r), Some(n)) => {
                        assert_eq!((r.left, r.right), (i64::from(n), 0));
                    }
                    (r, n) => panic!("{r:?} for {n:?}"),
                }
            }
            (Ty::Bits, TypeKind::Array { indexes, .. }) => {
                assert!(matches!(&indexes[0].range, IndexRange::Static(r) if r.left == 3));
            }
            (ty, k) => panic!("{k:?} for {ty:?}"),
        }
    }
}

fn check(place: Place, seed: u64) {
    let c = case(place, seed);
    let design = |text: &str| {
        let mut s = Session::default();
        s.set_file(SourceId(0), "t.vhd", "work", text.to_owned());
        s.design(&ElabRequest::new("work", "top")).expect("a root")
    };
    let [a, b] = [design(&c.texts[0]), design(&c.texts[1])];
    let text = &c.texts[0];
    assert!(a.diagnostics.is_empty(), "{:?}\n{text}", a.diagnostics);
    crate::design::check_tables(&a.design);
    let shown = dump::design(&a);
    assert_eq!(shown, dump::design(&design(text)), "not the same twice");
    let lines: Vec<String> = shown.lines().map(untyped).collect();
    let runs = lines.windows(c.lines.len()).filter(|w| *w == c.lines).count();
    let blocks = if place == Place::Generate { 2 } else { 1 };
    assert_eq!(runs, blocks, "{text}\n{shown}\n{:#?}", c.lines);
    let u = &a.design.units[0].unit;
    assert!(u.unknowns.is_empty());
    assert_eq!(**u, *b.design.units[0].unit, "the order of the types shows\n{text}");
    for o in &u.objects {
        if let Some((_, ty)) = c.vars.iter().find(|(v, _)| o.name.as_str() == v) {
            let Known::Known(t) = o.ty else {
                panic!("no subtype");
            };
            check_type(u, &c.records, t, *ty);
        }
    }
    // No subtype has a second entry, also where the types lead to themselves.
    let names = u.types.iter().map(|t| format!("{:?} {:?}", t.base, t.mark));
    let marked: Vec<String> = names.filter(|n| !n.ends_with("None")).collect();
    let once: BTreeSet<&String> = marked.iter().collect();
    // The types of the two processes are not the same types.
    assert!(marked.len() <= once.len() * blocks, "{shown}");
    for x in &u.exprs {
        if let ExprKind::Dereference(of) = x.kind {
            let Known::Known(t) = u.exprs[of.index()].ty else {
                panic!("a dereference of no type");
            };
            let TypeKind::Access { designated } = u.types[t.index()].kind else {
                panic!("a dereference of no access value");
            };
            assert_eq!(x.ty, designated);
        }
    }
}

#[test]
fn names_through_random_access_types_have_every_dereference() {
    let seeds = if cfg!(debug_assertions) { 40 } else { 400 };
    let cases: Vec<(Place, u64)> =
        PLACES.iter().flat_map(|p| (1..=seeds).map(move |s| (*p, s))).collect();
    pool::map(&cases, |(p, s)| format!("{p:?} {s}"), || (), |(), (p, s)| check(*p, *s));
}

/// A static bound of a constraint is in the designated subtype (LRM 5.4.1).
#[test]
fn a_constraint_is_that_of_the_designated_subtype() {
    let text = "entity top is end entity;\narchitecture rtl of top is\n\
         type ptr is access bit_vector;\nsubtype byte is ptr(7 downto 0);\nbegin\n\
         process\nvariable a : byte;\nvariable b : ptr(7 downto 0);\nvariable c : ptr;\n\
         begin\na := b;\nwait;\nend process;\nend architecture;\n";
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text.to_owned());
    let found = s.design(&ElabRequest::new("work", "top")).expect("a root");
    assert!(found.diagnostics.is_empty(), "{:?}", found.diagnostics);
    let u = &found.design.units[0].unit;
    let mut designated = u.objects.iter().map(|o| {
        let Known::Known(t) = o.ty else { panic!("no subtype") };
        let t = &u.types[t.index()];
        let TypeKind::Access { designated: Known::Known(d) } = t.kind else { panic!("no access type") };
        (t.base, t.mark, d)
    });
    let (a, b, c) = (designated.next(), designated.next(), designated.next());
    let (a, b, c) = (a.expect("a"), b.expect("b"), c.expect("c"));
    assert!(a.0 == b.0 && b.0 == c.0, "one base type");
    assert!(a.1.is_some() && b.1.is_none() && c.1.is_some());
    assert!(a.2 == b.2 && b.2 != c.2);
    let TypeKind::Array { indexes, .. } = &u.types[a.2.index()].kind else { panic!("no array") };
    assert!(matches!(&indexes[0].range, IndexRange::Static(r) if (r.left, r.right) == (7, 0)));
}

/// Types that a block or call elaborates have the entries of the block or call
/// before where they are equal, whatever the depth of what they lead to (DS-3).
#[test]
fn equal_types_of_two_places_are_one_entry() {
    // Typing a chain needs more than the stack of a test.
    let run = std::thread::Builder::new().stack_size(64 << 20);
    let run = run.spawn(equal_types_of_two_places).expect("a thread");
    run.join().expect("no panic");
}

fn equal_types_of_two_places() {
    let chain = |first: &str, step: &str, n: usize| {
        let steps = (1..n).map(|i| step.replace("$i", &i.to_string()).replace("$j", &(i - 1).to_string()));
        format!("{first}\n{}", steps.collect::<Vec<_>>().join("\n"))
    };
    let pair = "type t$i is record e : q$j; end record; type q$i is access t$i;";
    for n in [2, 31, 32, 33, 34, 64, 65, 66, 100, 200] {
        let last = n - 1;
        for (what, types) in [
            ("records", chain("type t0 is record e : integer; end record; type q0 is access t0;", pair, n)),
            ("access types", chain("type q0 is access integer;", "type q$i is access q$j;", n)),
            (
                "a chain that leads back",
                format!(
                    "type back; type q0 is access back;\n{}\ntype back is record e : q{last}; f : q0; end record;",
                    chain("", pair, n)
                ),
            ),
            // The last ones differ and the others are equal.
            (
                "a bound of the place",
                chain("type q0 is access integer;", "type q$i is access q$j;", n)
                    + &format!("type u is record e : q{last}; b : bit_vector(i downto 0); end record;"),
            ),
        ] {
            let top = if what == "a bound of the place" { "u".to_owned() } else { format!("q{last}") };
            let blocks = |list: &str| format!(
                "entity top is end entity;\narchitecture rtl of top is\nbegin\n\
                 g : for i in {list} generate\n{types}\nbegin\nprocess\nvariable v : {top};\nbegin\n\
                 wait;\nend process;\nend generate;\nend architecture;\n"
            );
            let calls = |list: &str| format!(
                "entity top is end entity;\narchitecture rtl of top is\nbegin\nprocess\n\
                 procedure run(i : natural) is\n{types}\nvariable v : {top};\nbegin\nnull;\nend procedure;\n\
                 begin\n{list}\nwait;\nend process;\nend architecture;\n"
            );
            let count = |text: String| {
                let mut s = Session::default();
                s.set_file(SourceId(0), "t.vhd", "work", text);
                let found = s.design(&ElabRequest::new("work", "top")).expect("a root");
                assert!(found.diagnostics.is_empty(), "{:?}", found.diagnostics);
                crate::design::check_tables(&found.design);
                found.design.units[0].unit.types.len()
            };
            // The record and the vector of each other place.
            let more = if what == "a bound of the place" { 4 } else { 0 };
            assert_eq!(
                count(blocks("1 to 3")),
                count(blocks("1 to 1")) + more,
                "{what}, {n} levels, blocks"
            );
            assert_eq!(
                count(calls("run(1); run(2); run(3);")),
                count(calls("run(1);")) + more,
                "{what}, {n} levels, calls"
            );
            if what == "a chain that leads back" {
                // The blocks meet the types that lead to each other from
                // different ones.
                let enter = |list: &str| {
                    let part = |i: usize, top: &str| {
                        format!(
                            "p{i} : if i = {i} generate\nprocess\nvariable v : {top};\nbegin\n\
                             wait;\nend process;\nend generate;\n"
                        )
                    };
                    let parts = part(1, &top) + &part(2, &format!("t{}", n / 2)) + &part(3, "back");
                    count(format!(
                        "entity top is end entity;\narchitecture rtl of top is\nbegin\n\
                         g : for i in {list} generate\n{types}\nbegin\n{parts}end generate;\n\
                         end architecture;\n"
                    ))
                };
                assert_eq!(enter("1 to 3"), enter("1 to 1"), "{n} levels, from different types");
            }
        }
    }
}
