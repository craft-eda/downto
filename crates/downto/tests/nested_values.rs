//! Random generic packages in each other, in an entity that is instantiated
//! twice, with the values and bounds of each instance (LRM 1076-2008 4.9,
//! 6.5.7.2, 14.4.2.9).
//!
//! A source is made as a tree of declarations. A small interpreter elaborates
//! the tree: an instance starts from what was visible where its uninstantiated
//! package is declared, in the instance that holds that declaration, adds the
//! generic and runs the declarations. No code of the tool takes part in it.
//! What each function of each instance has and reads is then compared with the
//! design.
use downto::api::{ElabRequest, Session};
use downto::design::{
    BaseType, Bounds, ExprKind, IndexRange, Init, Known, ObjectId, Segment, Subprogram, TypeKind, Unit,
    Value,
};
use downto::{SourceId, base::Severity};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::rc::Rc;

mod common;
use common::mutate::Rng;
use common::pool;

trait Choose {
    fn of<'a, T>(&mut self, from: &'a [T]) -> &'a T;
}

impl Choose for Rng {
    fn of<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len())]
    }
}

/// A name or a left bound, and what is added to it.
#[derive(Clone, Debug)]
enum Ex {
    Name(String, i64),
    Left(String, i64),
}

impl Ex {
    fn plus(&self, more: i64) -> Self {
        match self {
            Ex::Name(n, d) => Ex::Name(n.clone(), d + more),
            Ex::Left(n, d) => Ex::Left(n.clone(), d + more),
        }
    }

    fn text(&self) -> String {
        match self {
            Ex::Name(n, 0) => n.clone(),
            Ex::Name(n, d) => format!("{n} + {d}"),
            Ex::Left(n, 0) => format!("{n}'left"),
            Ex::Left(n, d) => format!("{n}'left + {d}"),
        }
    }
}

#[derive(Debug)]
enum Decl {
    Constant(String, Ex),
    /// A subtype of a mark, from a bound to another.
    Subtype(String, String, Ex, Ex),
    Vector(String, Ex, Ex),
    TypeAlias(String, String),
    ObjectAlias(String, String),
    Variable(String, String),
    Package(Rc<Package>),
    /// An instance of the package of that name, with its actual.
    Instance(String, String, Ex),
}

#[derive(Debug)]
struct Function {
    name: String,
    decls: Vec<Decl>,
    reads: Vec<Ex>,
    calls: Vec<String>,
}

#[derive(Debug)]
struct Package {
    n: usize,
    spec: Vec<Decl>,
    body: Vec<Decl>,
    function: Function,
}

/// A subtype that is visible: its name, its width, whether it is an array.
type Sub = (String, i64, bool);

/// The names that are visible.
#[derive(Clone, Default)]
struct Scope {
    ints: Vec<String>,
    subs: Vec<Sub>,
    /// Each uninstantiated package with what its declaration declares.
    packages: Vec<(String, Rc<Scope>)>,
}

struct Maker {
    rng: Rng,
    next: usize,
    packages: usize,
}

/// The most packages of a source: each can hold two instances of the one before.
const PACKAGES: usize = 5;

/// Where declarations stand, which says what can stand there.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Package,
    Function,
}

impl Maker {
    fn id(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    fn ex(&mut self, sc: &Scope) -> Ex {
        let more = i64::try_from(self.rng.below(4)).unwrap() * 7;
        // What was declared last is of the innermost package.
        let late = |rng: &mut Rng, n: usize| if rng.below(2) == 0 { rng.below(n) } else { n - 1 - rng.below(n.min(3)) };
        if !sc.subs.is_empty() && self.rng.below(3) == 0 {
            let at = late(&mut self.rng, sc.subs.len());
            return Ex::Left(sc.subs[at].0.clone(), more);
        }
        let at = late(&mut self.rng, sc.ints.len());
        Ex::Name(sc.ints[at].clone(), more)
    }

    /// Some declarations. `sc` has what is visible and gets what they declare,
    /// and so has `own`.
    fn decls(&mut self, sc: &mut Scope, own: &mut Scope, depth: usize, place: Place, calls: &mut Vec<String>) -> Vec<Decl> {
        let mut out = Vec::new();
        // What a function declares is elaborated at each call, and a package in
        // it that reads that is another matter (DS-12).
        let around = (place == Place::Function).then(|| sc.clone());
        for _ in 0..3 + self.rng.below(5) {
            let id = self.id();
            match self.rng.below(12) {
                0..=2 => {
                    let ex = self.ex(sc);
                    let name = format!("{}{id}", if place == Place::Function { "k" } else { "c" });
                    out.push(Decl::Constant(name.clone(), ex));
                    sc.ints.push(name.clone());
                    own.ints.push(name);
                }
                3 => {
                    let left = self.ex(sc);
                    let array = self.rng.below(3) == 0;
                    let (name, right) = (format!("s{id}"), left.plus(12));
                    out.push(if array {
                        Decl::Vector(name.clone(), left, right)
                    } else {
                        Decl::Subtype(name.clone(), "integer".into(), left, right)
                    });
                    sc.subs.push((name.clone(), 12, array));
                    own.subs.push((name, 12, array));
                }
                4 => {
                    let of: Vec<Sub> = sc.subs.iter().filter(|s| !s.2 && s.1 > 4).cloned().collect();
                    let Some((mark, width, _)) = (!of.is_empty()).then(|| self.rng.of(&of).clone()) else {
                        continue;
                    };
                    let left = Ex::Left(mark.clone(), 1);
                    let (name, width) = (format!("s{id}"), width - 3);
                    let right = left.plus(width);
                    out.push(Decl::Subtype(name.clone(), mark, left, right));
                    sc.subs.push((name.clone(), width, false));
                    own.subs.push((name, width, false));
                }
                5 if !sc.subs.is_empty() => {
                    let (of, width, array) = self.rng.of(&sc.subs).clone();
                    let name = format!("s{id}");
                    out.push(Decl::TypeAlias(name.clone(), of));
                    sc.subs.push((name.clone(), width, array));
                    own.subs.push((name, width, array));
                }
                6 if place == Place::Function => {
                    // A generate parameter has no alias (LRM 6.6.1).
                    let of = self.rng.of(&sc.ints).clone();
                    if of == "z" {
                        continue;
                    }
                    let name = format!("a{id}");
                    out.push(Decl::ObjectAlias(name.clone(), of));
                    sc.ints.push(name.clone());
                    own.ints.push(name);
                }
                7 if place == Place::Function && !sc.subs.is_empty() => {
                    let of = self.rng.of(&sc.subs).0.clone();
                    out.push(Decl::Variable(format!("v{id}"), of));
                }
                8 | 9 if depth > 0 && self.packages < PACKAGES => {
                    let (p, declared) = self.package(around.as_ref().unwrap_or(sc), depth - 1);
                    let name = format!("g{}", p.n);
                    out.push(Decl::Package(Rc::new(p)));
                    let declared = Rc::new(declared);
                    sc.packages.push((name.clone(), Rc::clone(&declared)));
                    own.packages.push((name, declared));
                    self.instance(sc, own, calls, &mut out);
                }
                _ => self.instance(sc, own, calls, &mut out),
            }
        }
        out
    }

    fn instance(&mut self, sc: &mut Scope, own: &mut Scope, calls: &mut Vec<String>, out: &mut Vec<Decl>) {
        // An instance of a package declares all instances in that one again.
        if sc.packages.is_empty() || calls.len() >= 2 {
            return;
        }
        let at = sc.packages.len() - 1 - self.rng.below(sc.packages.len().min(3));
        let (of, declared) = sc.packages[at].clone();
        let (name, ex) = (format!("i{}", self.id()), self.ex(sc));
        out.push(Decl::Instance(name.clone(), of.clone(), ex));
        let of = of.rsplit('.').next().unwrap();
        calls.push(format!("{name}.f{}", &of[1..]));
        for to in [sc, own] {
            to.ints.extend(declared.ints.iter().map(|n| format!("{name}.{n}")));
            to.subs.extend(declared.subs.iter().map(|(n, w, a)| (format!("{name}.{n}"), *w, *a)));
            let packages = declared.packages.iter();
            to.packages.extend(packages.map(|(n, p)| (format!("{name}.{n}"), Rc::clone(p))));
        }
    }

    /// A package with what its declaration declares.
    fn package(&mut self, sc: &Scope, depth: usize) -> (Package, Scope) {
        let n = self.id();
        self.packages += 1;
        let (mut sc, mut own, mut calls) = (sc.clone(), Scope::default(), Vec::new());
        sc.ints.push(format!("n{n}"));
        let spec = self.decls(&mut sc, &mut own, depth, Place::Package, &mut calls);
        let body = self.decls(&mut sc, &mut Scope::default(), depth, Place::Package, &mut calls);
        let function = self.function(&sc, depth, format!("f{n}"), calls);
        (Package { n, spec, body, function }, own)
    }

    fn function(&mut self, sc: &Scope, depth: usize, name: String, mut calls: Vec<String>) -> Function {
        let mut sc = sc.clone();
        let decls = self.decls(&mut sc, &mut Scope::default(), depth, Place::Function, &mut calls);
        let mut reads = Vec::new();
        for _ in 0..3 {
            reads.push(match self.ex(&sc) {
                Ex::Name(n, _) => Ex::Name(n, 0),
                Ex::Left(n, _) => Ex::Left(n, 0),
            });
        }
        Function { name, decls, reads, calls }
    }
}

/// The text of declarations, and of the bodies that a package body has for them
/// where they are of a package declaration.
fn text(decls: &[Decl], bodies: Option<&mut String>) -> String {
    let (mut out, mut later) = (String::new(), String::new());
    for d in decls {
        let _ = match d {
            Decl::Constant(n, e) => writeln!(out, "constant {n} : integer := {};", e.text()),
            Decl::Subtype(n, mark, l, r) => {
                writeln!(out, "subtype {n} is {mark} range {} to {};", l.text(), r.text())
            }
            Decl::Vector(n, l, r) => {
                writeln!(out, "subtype {n} is bit_vector({} to {});", l.text(), r.text())
            }
            Decl::TypeAlias(n, of) | Decl::ObjectAlias(n, of) => writeln!(out, "alias {n} is {of};"),
            Decl::Variable(n, of) => writeln!(out, "variable {n} : {of};"),
            Decl::Instance(n, of, e) => {
                let g = of.rsplit('.').next().unwrap();
                writeln!(out, "package {n} is new {of} generic map (n{} => {});", &g[1..], e.text())
            }
            Decl::Package(p) => {
                let n = p.n;
                let mut body = String::new();
                let spec = text(&p.spec, Some(&mut body));
                body += &text(&p.body, None);
                body += &function(&p.function);
                let _ = write!(
                    out,
                    "package g{n} is\ngeneric (n{n} : integer := 9999);\n{spec}\
                     function f{n}(b : integer) return integer;\nend package;\n"
                );
                let to = if bodies.is_some() { &mut later } else { &mut out };
                writeln!(to, "package body g{n} is\n{body}end package body;")
            }
        };
    }
    if let Some(b) = bodies {
        *b += &later;
    }
    out
}

fn function(f: &Function) -> String {
    let mut sum = "b".to_owned();
    f.reads.iter().for_each(|r| sum += &format!(" + {}", r.text()));
    f.calls.iter().for_each(|c| sum += &format!(" + {c}(b)"));
    format!(
        "function {}(b : integer) return integer is\n{}begin\n return {sum};\nend;\n",
        f.name,
        text(&f.decls, None)
    )
}

/// What the names denote in an instance.
#[derive(Clone, Default)]
struct Env {
    ints: BTreeMap<String, i64>,
    subs: BTreeMap<String, (i64, i64)>,
    packages: BTreeMap<String, (Rc<Package>, Rc<Env>)>,
    instances: BTreeMap<String, Rc<Env>>,
}

impl Env {
    fn find<'a, T>(&'a self, name: &str, of: &dyn Fn(&'a Env) -> &'a BTreeMap<String, T>) -> &'a T {
        match name.split_once('.') {
            Some((i, rest)) => self.instances[i].find(rest, of),
            None => &of(self)[name],
        }
    }

    fn value(&self, ex: &Ex) -> i64 {
        match ex {
            Ex::Name(n, d) => self.find(n, &|e| &e.ints) + d,
            Ex::Left(n, d) => self.find(n, &|e| &e.subs).0 + d,
        }
    }
}

/// A function of an instance: the instances on the way to it with its name, and
/// the values and bounds of its objects.
type Shown = (Vec<String>, Vec<(String, i64, i64)>);

#[derive(Default)]
struct Expected {
    functions: Vec<Shown>,
    reads: Vec<i64>,
}

/// The function of each instance, to be run when it is called.
type Bodies = BTreeMap<String, (Rc<Package>, Env, Bodied)>;
#[derive(Clone, Default)]
struct Bodied(Rc<Bodies>);

fn elaborate(decls: &[Decl], env: &mut Env, bodies: &mut Bodies) {
    for d in decls {
        match d {
            Decl::Constant(n, e) => {
                env.ints.insert(n.clone(), env.value(e));
            }
            Decl::Subtype(n, _, l, r) | Decl::Vector(n, l, r) => {
                env.subs.insert(n.clone(), (env.value(l), env.value(r)));
            }
            Decl::TypeAlias(n, of) => {
                env.subs.insert(n.clone(), *env.find(of, &|e| &e.subs));
            }
            Decl::ObjectAlias(n, of) => {
                env.ints.insert(n.clone(), *env.find(of, &|e| &e.ints));
            }
            Decl::Variable(..) => {}
            Decl::Package(p) => {
                let around = Rc::new(env.clone());
                env.packages.insert(format!("g{}", p.n), (Rc::clone(p), around));
            }
            Decl::Instance(n, of, actual) => {
                let (p, around) = env.find(of, &|e| &e.packages).clone();
                let (mut inner, mut held) = ((*around).clone(), Bodies::new());
                inner.ints.insert(format!("n{}", p.n), env.value(actual));
                elaborate(&p.spec, &mut inner, &mut held);
                env.instances.insert(n.clone(), Rc::new(inner.clone()));
                elaborate(&p.body, &mut inner, &mut held);
                bodies.insert(n.clone(), (p, inner, Bodied(Rc::new(held))));
            }
        }
    }
}

/// Runs a function in its instance, `way`, and those it calls.
fn run(f: &Function, env: &Env, held: &Bodies, way: &[String], out: &mut Expected) {
    let (mut env, mut held) = (env.clone(), held.clone());
    elaborate(&f.decls, &mut env, &mut held);
    let mut objects = Vec::new();
    for d in &f.decls {
        match d {
            Decl::Constant(n, _) => objects.push((n.clone(), env.ints[n], env.ints[n])),
            Decl::Variable(n, of) => {
                let (l, r) = *env.find(of, &|e| &e.subs);
                objects.push((n.clone(), l, r));
            }
            _ => {}
        }
    }
    let mut name = way.to_vec();
    name.push(f.name.clone());
    out.functions.push((name, objects));
    out.reads.extend(f.reads.iter().map(|r| env.value(r)));
    for c in &f.calls {
        let i = c.split_once('.').unwrap().0;
        let (p, inner, Bodied(held)) = &held[i];
        let way: Vec<String> = way.iter().cloned().chain([i.to_owned()]).collect();
        run(&p.function, inner, held, &way, out);
    }
}

/// The bounds of the subtype of an object, or of its index subtype.
fn bounds(u: &Unit, o: ObjectId) -> Option<(i64, i64)> {
    let ty = &u.types[u.objects[o.index()].ty.known()?.index()];
    assert!(matches!(ty.base, BaseType::Declared(_)));
    let range = match &ty.kind {
        TypeKind::Integer { range: Bounds::Static(range) } => range,
        TypeKind::Array { indexes, .. } => match &indexes[0].range {
            IndexRange::Static(range) => range,
            _ => return None,
        },
        _ => return None,
    };
    Some((range.left, range.right))
}

/// What the design has for a function, or none for the function around all.
fn shown(u: &Unit, s: &Subprogram) -> Shown {
    let numbered = |n: &&str| {
        n.split_at_checked(1).is_some_and(|(l, n)| l == "i" && n.parse::<u32>().is_ok())
    };
    let names: Vec<&str> = (u.declarations[s.declaration.index()].path.iter())
        .filter_map(|s| match s {
            Segment::Name { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    let (last, before) = names.split_last().unwrap();
    let way = before.iter().filter(|n| numbered(n)).chain([last]).map(|n| (*n).to_owned()).collect();
    let mut objects = Vec::new();
    for &l in &s.locals {
        let o = &u.objects[l.index()];
        let name = o.name.as_str();
        let (left, right) = match name.get(..1) {
            Some("k") => match &o.init {
                Some(Init::Value(Known::Known(Value::Integer(v)))) => (*v, *v),
                _ => (-1, -1),
            },
            Some("v") => bounds(u, l).unwrap_or((-1, -1)),
            _ => continue,
        };
        objects.push((name.to_owned(), left, right));
    }
    (way, objects)
}

const PLACES: usize = 6;

/// The source, and what each unit of the entity `leaf` has by its generic.
fn source(seed: u64) -> (String, Vec<(i64, Expected)>) {
    let mut m = Maker { rng: Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1), next: 0, packages: 0 };
    let place = m.rng.below(PLACES);
    let mut sc = Scope { ints: vec!["w".into()], ..Scope::default() };
    let looped = place == 2;
    if looped {
        sc.ints.push("z".into());
    }
    let (package, declared) = m.package(&sc, 3);
    let first = Decl::Package(Rc::new(package));
    let Decl::Package(p) = &first else { unreachable!() };
    sc.packages.push((format!("g{}", p.n), Rc::new(declared)));
    let (mut calls, mut decls) = (Vec::new(), Vec::new());
    m.instance(&mut sc, &mut Scope::default(), &mut calls, &mut decls);
    // Of the first package again, or of one that its instance declares.
    m.instance(&mut sc, &mut Scope::default(), &mut calls, &mut decls);
    decls.insert(0, first);
    let shown = text(&decls, None);
    let sum: String = calls.iter().map(|c| format!(" + {c}(i)")).collect();
    let process = |d: &str| format!("process (i) is\n{d}begin\n o <= i{sum};\nend process;\n");
    let inner = match place {
        0 => format!("{shown}begin\n{}", process("")),
        1 => format!("begin\nbl : block is\n{shown}begin\n{}end block;\n", process("")),
        2 => format!(
            "begin\nge : for z in 1 to 2 generate\nsignal o : integer;\n{shown}begin\n{}end generate;\n",
            process("")
        ),
        3 => format!("begin\nge : if w > 0 generate\n{shown}begin\n{}end generate;\n", process("")),
        4 => format!("begin\n{}", process(&shown)),
        _ => format!(
            "function ff(i : integer) return integer is\n{shown}begin\n return i{sum};\nend;\n\
             begin\nprocess (i) is\nbegin\n o <= ff(i);\nend process;\n"
        ),
    };
    let text = format!(
        "entity leaf is generic (w : integer); port (i : in integer; o : out integer); end entity;\n\
         architecture rtl of leaf is\n{inner}end;\n\
         entity top is port (i : in integer; o, p : out integer); end entity;\n\
         architecture rtl of top is\nbegin\n\
         l1 : entity work.leaf generic map (1000) port map (i, o);\n\
         l2 : entity work.leaf generic map (3000) port map (i, p);\nend;\n"
    );
    let units = [1000, 3000].map(|w| {
        let mut out = Expected::default();
        for z in 1..=if looped { 2 } else { 1 } {
            let (mut env, mut held) = (Env::default(), Bodies::new());
            env.ints.insert("w".into(), w);
            env.ints.insert("z".into(), z);
            elaborate(&decls, &mut env, &mut held);
            for c in &calls {
                let i = c.split_once('.').unwrap().0;
                let (p, inner, Bodied(held)) = &held[i];
                run(&p.function, inner, held, &[i.to_owned()], &mut out);
            }
        }
        out.functions.sort();
        out.reads.sort_unstable();
        (w, out)
    });
    (text, units.into())
}

#[derive(Default)]
struct Count {
    functions: usize,
    values: usize,
    wrong: Vec<String>,
}

fn check(seed: u64, count: &mut Count) {
    let (text, units) = source(seed);
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text.as_str());
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let mut wrong = Vec::new();
    for (_, d) in report.diagnostics.iter().filter(|(_, d)| d.severity == Severity::Error) {
        wrong.push(format!("{} {}", d.code, d.message));
    }
    for (w, expected) in &units {
        let value = Some(Init::Value(Known::Known(Value::Integer(*w))));
        let unit = report.design.units.iter().map(|u| &u.unit);
        let Some(u) = unit.clone().find(|u| u.entity.as_str() == "leaf" && u.objects[0].init == value)
        else {
            wrong.push(format!("no unit for {w}"));
            continue;
        };
        wrong.extend(u.unknowns.iter().map(|x| format!("unknown: {}", x.what)));
        let mut found: Vec<Shown> = (u.subprograms.iter().map(|s| shown(u, s)))
            .filter(|(way, _)| way.last().is_some_and(|n| n != "ff"))
            .collect();
        found.sort();
        let mut reads: Vec<i64> = (u.exprs.iter())
            .filter_map(|x| match x.kind {
                ExprKind::Value(Value::Integer(v)) => Some(v),
                _ => None,
            })
            .collect();
        reads.sort_unstable();
        count.functions += expected.functions.len();
        count.values += expected.reads.len() + expected.functions.iter().map(|f| f.1.len()).sum::<usize>();
        for f in expected.functions.iter().filter(|f| !found.contains(f)) {
            let has = found.iter().filter(|h| h.0 == f.0).collect::<Vec<_>>();
            wrong.push(format!("w = {w}: expected {f:?}, found {has:?}"));
        }
        if found.len() != expected.functions.len() {
            wrong.push(format!("{} functions, not {}", found.len(), expected.functions.len()));
        }
        if reads != expected.reads {
            let less = |a: &[i64], b: &[i64]| {
                let mut b = b.to_vec();
                let mut out = a.to_vec();
                out.retain(|v| b.iter().position(|w| w == v).map(|i| b.remove(i)).is_none());
                out
            };
            let (more, fewer) = (less(&reads, &expected.reads), less(&expected.reads, &reads));
            wrong.push(format!("w = {w}: read {more:?}, not {fewer:?}"));
        }
    }
    if !wrong.is_empty() {
        count.wrong.push(format!("seed {seed}\n  {}", wrong.join("\n  ")));
    }
}

/// `NESTED_SEEDS=N` runs N seeds, `NESTED_SHOW=N` prints the source of seed N.
#[test]
fn values_of_random_nested_instances() {
    let number = |name| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    if let Some(seed) = number("NESTED_SHOW") {
        println!("{}", source(seed).0);
    }
    if let Ok(dir) = std::env::var("NESTED_DIR") {
        for seed in 1..=number("NESTED_SEEDS").unwrap_or(400) {
            std::fs::write(format!("{dir}/{seed}.vhd"), source(seed).0).unwrap();
        }
        return;
    }
    let seeds: Vec<u64> = (1..=number("NESTED_SEEDS").unwrap_or(400)).collect();
    let parts: Vec<&[u64]> = seeds.chunks(20).collect();
    let all = pool::map(&parts, |c| format!("seeds from {}", c[0]), || (), |(), part| {
        let mut count = Count::default();
        part.iter().for_each(|s| check(*s, &mut count));
        count
    });
    let sum = |of: fn(&Count) -> usize| all.iter().map(of).sum::<usize>();
    let wrong: Vec<&str> = all.iter().flat_map(|c| &c.wrong).map(String::as_str).collect();
    println!(
        "{} sources, {} functions, {} values and bounds; {} sources are wrong",
        seeds.len(),
        sum(|c| c.functions),
        sum(|c| c.values),
        wrong.len()
    );
    assert!(wrong.is_empty(), "{}", wrong[..wrong.len().min(number("NESTED_FIRST").unwrap_or(6) as usize)].join("\n"));
}
