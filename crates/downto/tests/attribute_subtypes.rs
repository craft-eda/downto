//! Random objects of the subtypes that `'SUBTYPE` and `'ELEMENT` of other
//! objects denote, in an entity that is instantiated with two sets of generics
//! and ports (LRM 1076-2008 5.3.2.2, 16.2.2, 16.2.3).
//!
//! A subtype is kept with bounds that name the generics, and each attribute is
//! applied to that. What it is in an instance follows by putting in the values
//! of the instance. No code of the tool takes part in it.
use downto::api::{ElabRequest, Session};
use downto::design::{
    Bounds, Direction, IndexRange, Init, Known, Object, Range, RegionKind, TypeId, TypeKind, Unit,
    Value,
};
use downto::{SourceId, base::Severity};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Arc;

mod common;
use common::mutate::Rng;
use common::pool;

/// A bound: a name with a value in each instance, and what is added to it.
#[derive(Clone, Copy, Debug)]
struct Ex(&'static str, i64);

impl Ex {
    fn text(self) -> String {
        match self {
            Ex("", d) => d.to_string(),
            Ex(n, d) if d < 0 => format!("{n} - {}", -d),
            Ex(n, d) => format!("{n} + {d}"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Dir {
    To,
    Downto,
    /// That of the actual of the port.
    OfPort,
}

#[derive(Clone, Copy, Debug)]
struct Rg {
    left: Ex,
    dir: Dir,
    right: Ex,
    null: bool,
}

impl Rg {
    fn text(self) -> String {
        let word = if matches!(self.dir, Dir::To) { "to" } else { "downto" };
        format!("{} {word} {}", self.left.text(), self.right.text())
    }
}

#[derive(Clone, Debug)]
enum Ty {
    Bit,
    Number(Rg),
    Bits(Rg),
    Words(Rg, Rg),
    Grid(Rg, Rg, Rg),
    Pair(Rg, Rg),
    Pairs(Rg, Rg, Rg),
}

impl Ty {
    fn indexes(&self) -> Vec<Rg> {
        match self {
            Ty::Bits(r) | Ty::Words(r, _) | Ty::Pairs(r, ..) => vec![*r],
            Ty::Grid(r, s, _) => vec![*r, *s],
            _ => Vec::new(),
        }
    }

    fn element(&self) -> Option<Ty> {
        Some(match self {
            Ty::Bits(_) => Ty::Bit,
            Ty::Words(_, e) | Ty::Grid(_, _, e) => Ty::Bits(*e),
            Ty::Pairs(_, a, k) => Ty::Pair(*a, *k),
            _ => return None,
        })
    }

    /// The subtype indication that gives it; the range of the number of a pair
    /// is that of its type.
    fn text(&self) -> String {
        match self {
            Ty::Bit => "bit".into(),
            Ty::Number(r) => format!("integer range {}", r.text()),
            Ty::Bits(r) => format!("bit_vector({})", r.text()),
            Ty::Words(r, e) => format!("words({})({})", r.text(), e.text()),
            Ty::Grid(r, s, e) => format!("grid({}, {})({})", r.text(), s.text(), e.text()),
            Ty::Pair(a, _) => format!("pair(a({}))", a.text()),
            Ty::Pairs(r, a, _) => format!("pairs({})(a({}))", r.text(), a.text()),
        }
    }

    /// What it is in an instance.
    fn shown(&self, env: &Env) -> String {
        let r = |r: &Rg| {
            let word = match r.dir {
                Dir::To => "to",
                Dir::Downto => "downto",
                Dir::OfPort if env.port_descends => "downto",
                Dir::OfPort => "to",
            };
            format!("{} {word} {}", env.value(r.left), env.value(r.right))
        };
        match self {
            Ty::Bit => "bit".into(),
            Ty::Number(n) => format!("<{}>", r(n)),
            Ty::Bits(i) => format!("[{}]bit", r(i)),
            Ty::Words(i, e) => format!("[{}][{}]bit", r(i), r(e)),
            Ty::Grid(i, j, e) => format!("[{}, {}][{}]bit", r(i), r(j), r(e)),
            Ty::Pair(a, k) => format!("{{[{}]bit <{}>}}", r(a), r(k)),
            Ty::Pairs(i, a, k) => format!("[{}]{{[{}]bit <{}>}}", r(i), r(a), r(k)),
        }
    }
}

/// The values of an instance.
struct Env {
    values: BTreeMap<&'static str, i64>,
    port_descends: bool,
}

impl Env {
    fn value(&self, e: Ex) -> i64 {
        e.1 + if e.0.is_empty() { 0 } else { self.values[e.0] }
    }
}

/// A name that is visible: an object, or a subtype.
#[derive(Clone, Debug)]
struct Named {
    name: String,
    ty: Ty,
    object: bool,
    constant: bool,
}

/// What is to be found: an object by its name, in each block of a generate
/// statement, with its subtype or its value.
enum Wanted {
    Subtype(String, Ty),
    Left(String, Rg),
    Right(String, Rg),
    Length(String, Rg),
}

struct Maker {
    rng: Rng,
    next: usize,
    wanted: Vec<Wanted>,
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Block,
    /// A process or subprogram, with variables.
    Body,
    /// A package, without aliases: those of its instances are not known (DS-12).
    Package,
}

impl Maker {
    fn name(&mut self, letter: char) -> String {
        self.next += 1;
        format!("{letter}{}", self.next)
    }

    /// A range over what is visible, `vars`.
    fn range(&mut self, vars: &[&'static str]) -> Rg {
        let var = vars[self.rng.below(vars.len())];
        let low = 1 + self.rng.below(4) as i64;
        let (low, high, null) = match self.rng.below(5) {
            // From a number to a bound that is no less.
            0 => (Ex("", low), Ex(var, low), false),
            n => {
                let length = [0, 1, 2, 5][n - 1];
                (Ex(var, low), Ex(var, low + length - 1), length == 0)
            }
        };
        if self.rng.below(2) == 0 {
            Rg { left: low, dir: Dir::To, right: high, null }
        } else {
            Rg { left: high, dir: Dir::Downto, right: low, null }
        }
    }

    fn explicit(&mut self, vars: &[&'static str]) -> Ty {
        // The bound of the element K of a pair.
        let k = Rg { left: Ex("", 0), dir: Dir::To, right: Ex("n", 0), null: false };
        let mut r = || self.range(vars);
        let (a, b, c) = (r(), r(), r());
        match self.rng.below(6) {
            0 => Ty::Number(a),
            1 => Ty::Bits(a),
            2 => Ty::Words(a, b),
            3 => Ty::Grid(a, b, c),
            4 => Ty::Pair(a, k),
            _ => Ty::Pairs(a, b, k),
        }
    }

    /// A type mark with an attribute of something visible, or a subtype.
    fn mark(&mut self, scope: &[Named]) -> (String, Ty) {
        let late = self.rng.below(2) == 0;
        let at = if late { scope.len() - 1 - self.rng.below(scope.len().min(4)) } else { self.rng.below(scope.len()) };
        let of = scope[at].clone();
        let (mut path, mut ty) = (of.name, of.ty);
        let mut attribute = false;
        if of.object {
            // Elements of it, and elements of these.
            while self.rng.below(2) == 0 {
                let ranges = ty.indexes();
                if !ranges.is_empty() && ranges.iter().all(|r| !r.null) {
                    let index = |i: usize| match ranges.len() {
                        1 => format!("{path}'left"),
                        _ => format!("{path}'left({i})"),
                    };
                    let list: Vec<String> = (1..=ranges.len()).map(index).collect();
                    path = format!("{path}({})", list.join(", "));
                    ty = ty.element().unwrap();
                } else if let Ty::Pair(a, k) = &ty {
                    let first = self.rng.below(2) == 0;
                    path = format!("{path}.{}", if first { "a" } else { "k" });
                    ty = if first { Ty::Bits(*a) } else { Ty::Number(*k) };
                } else {
                    break;
                }
            }
        }
        if of.object && (self.rng.below(2) == 0 || ty.element().is_none()) {
            path += "'subtype";
            attribute = true;
        }
        while let Some(e) = ty.element() {
            // The type stage reads `'ELEMENT` of `'ELEMENT` alone.
            if path.ends_with("'subtype") || attribute && self.rng.below(2) == 0 {
                break;
            }
            if !of.object && !attribute && self.rng.below(3) == 0 {
                break;
            }
            path += "'element";
            ty = e;
            attribute = true;
        }
        (path, ty)
    }

    fn declarations(&mut self, scope: &mut Vec<Named>, vars: &[&'static str], place: Place, some: usize) -> String {
        let mut out = String::new();
        for _ in 0..some {
            let object = |name: &str, ty: &Ty| Named { name: name.into(), ty: ty.clone(), object: true, constant: false };
            match self.rng.below(9) {
                3 if place == Place::Package => {}
                0 => {
                    let (n, ty) = (self.name('o'), self.explicit(vars));
                    let class = if place == Place::Body { "variable" } else { "signal" };
                    let _ = writeln!(out, "  {class} {n} : {};", ty.text());
                    scope.push(object(&n, &ty));
                    self.wanted.push(Wanted::Subtype(n, ty));
                }
                // Constants with the index ranges of their values.
                1 => {
                    let of: Vec<&Named> =
                        scope.iter().filter(|s| s.constant && matches!(s.ty, Ty::Bits(_))).collect();
                    let of = of[self.rng.below(of.len())].clone();
                    let Ty::Bits(e) = of.ty else { unreachable!() };
                    let n = self.name('c');
                    let mut r = self.range(vars);
                    if r.null || !matches!(r.dir, Dir::To) {
                        r = Rg { left: Ex("", 2), dir: Dir::To, right: Ex(vars[0], 3), null: false };
                    }
                    let k = Rg { left: Ex("", 0), dir: Dir::To, right: Ex("n", 0), null: false };
                    let (text, value, ty) = match self.rng.below(4) {
                        0 => ("bit_vector", of.name.clone(), Ty::Bits(e)),
                        1 => ("words", format!("({} => {})", r.text(), of.name), Ty::Words(r, e)),
                        2 => ("pair", format!("(a => {}, k => 0)", of.name), Ty::Pair(e, k)),
                        _ => {
                            let value = format!("({} => (a => {}, k => 0))", r.text(), of.name);
                            ("pairs", value, Ty::Pairs(r, e, k))
                        }
                    };
                    let _ = writeln!(out, "  constant {n} : {text} := {value};");
                    scope.push(Named { constant: true, ..object(&n, &ty) });
                    self.wanted.push(Wanted::Subtype(n, ty));
                }
                2 => {
                    let n = self.name('s');
                    let (mark, ty) = self.mark(scope);
                    let _ = writeln!(out, "  subtype {n} is {mark};");
                    scope.push(Named { object: false, ..object(&n, &ty) });
                }
                // Another view of a vector, or the same. That of a constant that
                // reads a generic has no value in the blocks and processes inside.
                3 => {
                    let of: Vec<&Named> =
                        scope.iter().filter(|s| s.object && !s.constant && matches!(s.ty, Ty::Bits(_))).collect();
                    let of = of[self.rng.below(of.len())].clone();
                    let Ty::Bits(r) = of.ty else { unreachable!() };
                    let known = vars.contains(&r.left.0) || r.left.0.is_empty();
                    let known = known && (vars.contains(&r.right.0) || r.right.0.is_empty());
                    let n = self.name('a');
                    let ty = match r.dir {
                        Dir::To if known => {
                            Ty::Bits(Rg { left: r.right, dir: Dir::Downto, right: r.left, null: r.null })
                        }
                        _ => Ty::Bits(r),
                    };
                    let view = if matches!(r.dir, Dir::To) && known {
                        format!(" : {}", ty.text())
                    } else {
                        String::new()
                    };
                    let _ = writeln!(out, "  alias {n}{view} is {};", of.name);
                    scope.push(object(&n, &ty));
                }
                4 => {
                    let (mark, ty) = self.mark(scope);
                    let range = match &ty {
                        Ty::Number(r) => *r,
                        ty => match ty.indexes().first() {
                            Some(r) => *r,
                            None => continue,
                        },
                    };
                    let n = self.name('k');
                    let word = match self.rng.below(3) {
                        0 => {
                            self.wanted.push(Wanted::Left(n.clone(), range));
                            "left"
                        }
                        2 if !matches!(ty, Ty::Number(_)) => {
                            self.wanted.push(Wanted::Length(n.clone(), range));
                            "length"
                        }
                        _ => {
                            self.wanted.push(Wanted::Right(n.clone(), range));
                            "right"
                        }
                    };
                    let _ = writeln!(out, "  constant {n} : integer := {mark}'{word};");
                }
                _ => {
                    let n = self.name('o');
                    let class = if place == Place::Body { "variable" } else { "signal" };
                    let (mark, ty) = self.mark(scope);
                    let _ = writeln!(out, "  {class} {n} : {mark};");
                    scope.push(object(&n, &ty));
                    self.wanted.push(Wanted::Subtype(n, ty));
                }
            }
        }
        out
    }
}

const TYPES: &str = "  type words is array (natural range <>) of bit_vector;
  type grid is array (natural range <>, integer range <>) of bit_vector;
  type pair is record a : bit_vector; k : integer range 0 to n; end record;
  type pairs is array (natural range <>) of pair;
";

/// The source, what is to be found, and the values of its two instances.
fn source(seed: u64) -> (String, Vec<Wanted>, [Env; 2]) {
    let mut m = Maker {
        rng: rng(seed),
        next: 0,
        wanted: Vec::new(),
    };
    let of = |name: &str, r: Rg, constant: bool| Named {
        name: name.into(),
        ty: Ty::Bits(r),
        object: true,
        constant,
    };
    // The generic G and the port P are open.
    let g = Rg { left: Ex("", 0), dir: Dir::To, right: Ex("last", 0), null: false };
    let p = Rg { left: Ex("from", 0), dir: Dir::OfPort, right: Ex("until", 0), null: false };
    let mut scope = vec![of("g", g, true), of("p", p, false)];
    // A package with a generic of its own, W, that is N + 5.
    let mut inner = scope.clone();
    let held = m.declarations(&mut inner, &["w"], Place::Package, 7);
    let first = m.declarations(&mut scope, &["n"], Place::Block, 6);
    let of_package = inner.into_iter().skip(2).map(|s| Named { name: format!("pi.{}", s.name), ..s });
    scope.extend(of_package);
    let second = m.declarations(&mut scope, &["n"], Place::Block, 8);
    let mut around = scope.clone();
    let third = m.declarations(&mut around, &["n", "i"], Place::Block, 8);
    let variables = m.declarations(&mut around, &["n", "i"], Place::Body, 6);
    // A procedure takes the index range of P from its call.
    let mut own = scope.clone();
    own.push(of("x", p, false));
    let locals = m.declarations(&mut own, &["n"], Place::Body, 8);
    let text = format!(
        "entity leaf is generic (n : integer; g : bit_vector); port (p : in bit_vector); end entity;\n\
         architecture rtl of leaf is\n{TYPES}  package gp is\n    generic (w : integer);\n{held}  end package;\n\
         {first}  package pi is new gp generic map (n + 5);\n{second}\
         begin\nge : for i in 1 to 2 generate\n{third}begin\nprocess\n{variables}begin\n  wait;\nend process;\nend generate;\n\
         process (p)\nprocedure run(x : in bit_vector) is\n{locals}begin\n  null;\nend procedure;\nbegin\n  run(p);\nend process;\n\
         end architecture;\n\
         entity top is end entity;\narchitecture rtl of top is\n\
         signal s : bit_vector(9 downto 4);\nsignal t : bit_vector(2 to 3);\nbegin\n\
         l1 : entity work.leaf generic map (3, \"01101\") port map (s);\n\
         l2 : entity work.leaf generic map (6, \"10\") port map (t);\nend architecture;\n"
    );
    let env = |n: i64, last: i64, from: i64, until: i64| Env {
        values: BTreeMap::from([("n", n), ("w", n + 5), ("last", last), ("from", from), ("until", until)]),
        port_descends: from > until,
    };
    (text, m.wanted, [env(3, 4, 9, 4), env(6, 1, 2, 3)])
}

fn shown(u: &Unit, t: TypeId) -> String {
    let range = |r: &Range| {
        let word = if r.direction == Direction::To { "to" } else { "downto" };
        format!("{} {word} {}", r.left, r.right)
    };
    match &u.types[t.index()].kind {
        TypeKind::Enumeration { .. } => "bit".into(),
        TypeKind::Integer { range: Bounds::Static(r) } => format!("<{}>", range(r)),
        TypeKind::Array { indexes, element } => {
            let list: Vec<String> = indexes
                .iter()
                .map(|i| match &i.range {
                    IndexRange::Static(r) => range(r),
                    r => format!("{r:?}"),
                })
                .collect();
            format!("[{}]{}", list.join(", "), shown(u, *element))
        }
        TypeKind::Record { fields } => {
            let list: Vec<String> = fields.iter().map(|f| known(u, &f.ty)).collect();
            format!("{{{}}}", list.join(" "))
        }
        k => format!("{k:?}"),
    }
}

fn known(u: &Unit, t: &impl Subtyped) -> String {
    match t.id() {
        Some(t) => shown(u, t),
        None => "unknown".into(),
    }
}

trait Subtyped {
    fn id(&self) -> Option<TypeId>;
}

impl Subtyped for Known<TypeId> {
    fn id(&self) -> Option<TypeId> {
        self.known().copied()
    }
}

impl Subtyped for TypeId {
    fn id(&self) -> Option<TypeId> {
        Some(*self)
    }
}

/// The value of the generate parameter in the block that has the object.
fn iteration(u: &Unit, o: &Object) -> Option<i64> {
    match &u.regions[o.region.index()].kind {
        RegionKind::ForGenerate { parameter } => integer(&u.objects[parameter.index()]),
        _ => None,
    }
}

fn integer(o: &Object) -> Option<i64> {
    match &o.init {
        Some(Init::Value(Known::Known(Value::Integer(v)))) => Some(*v),
        _ => None,
    }
}

/// How many subtypes and values were compared, and what is wrong.
fn check(seed: u64) -> (usize, Vec<String>) {
    let (text, wanted, instances) = source(seed);
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text.as_str());
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let mut wrong: Vec<String> = (report.diagnostics.iter())
        .filter(|(_, d)| d.severity == Severity::Error)
        .map(|(_, d)| format!("{} {} at {:?}", d.code, d.message, text.get(d.span.range.clone())))
        .collect();
    let mut compared = 0;
    for mut env in instances {
        let n = env.values["n"];
        let mut units = report.design.units.iter().map(|u| &u.unit);
        let Some(u) = units.find(|u| u.entity.as_str() == "leaf" && integer(&u.objects[0]) == Some(n))
        else {
            wrong.push(format!("no unit for {n}"));
            continue;
        };
        wrong.extend(u.unknowns.iter().map(|x| format!("n = {n}: {} is unknown", x.what)));
        let mut objects: BTreeMap<&str, Vec<&Object>> = BTreeMap::new();
        for o in &u.objects {
            objects.entry(o.name.as_str()).or_default().push(o);
        }
        for w in &wanted {
            let (Wanted::Subtype(name, _) | Wanted::Left(name, _) | Wanted::Right(name, _) | Wanted::Length(name, _)) = w;
            let found = objects.get(name.as_str()).map_or(&[][..], |v| v);
            if found.is_empty() {
                wrong.push(format!("n = {n}: no {name}"));
            }
            for o in found {
                env.values.remove("i");
                if let Some(i) = iteration(u, o) {
                    env.values.insert("i", i);
                }
                let value = || integer(o).map_or("unknown".into(), |v| v.to_string());
                let (has, right) = match w {
                    Wanted::Subtype(_, ty) => (known(u, &o.ty), ty.shown(&env)),
                    Wanted::Left(_, r) => (value(), env.value(r.left).to_string()),
                    Wanted::Right(_, r) => (value(), env.value(r.right).to_string()),
                    Wanted::Length(_, r) => {
                        let (l, r, null) = (env.value(r.left), env.value(r.right), r.null);
                        (value(), if null { 0 } else { (l - r).abs() + 1 }.to_string())
                    }
                };
                compared += 1;
                if has != right {
                    wrong.push(format!("n = {n}, i = {:?}: {name} is {has}, not {right}", env.values.get("i")));
                }
            }
        }
    }
    (compared, wrong)
}

/// `SUBTYPE_SEEDS=N` runs N seeds, `SUBTYPE_SHOW=N` prints the source of seed N.
#[test]
fn subtypes_of_random_objects_and_elements() {
    let number = |name| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    if let Some(seed) = number("SUBTYPE_SHOW") {
        println!("{}", source(seed).0);
    }
    assert!(all(check) > 40 * seeds().len());
}

fn seeds() -> Vec<u64> {
    let some = std::env::var("SUBTYPE_SEEDS").ok().and_then(|v| v.parse().ok());
    (1..=some.unwrap_or(300)).collect()
}

fn rng(seed: u64) -> Rng {
    Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
}

/// Check the sources of all seeds: how many comparisons, and what is wrong.
fn all(check: impl Fn(u64) -> (usize, Vec<String>) + Sync) -> usize {
    let list = pool::map(&seeds(), |s| format!("seed {s}"), || (), |(), s| (*s, check(*s)));
    let compared = list.iter().map(|(_, (n, _))| n).sum();
    let wrong: Vec<String> = (list.iter())
        .filter(|(_, (_, w))| !w.is_empty())
        .map(|(s, (_, w))| format!("seed {s}\n  {}", w.join("\n  ")))
        .collect();
    println!("{} sources, {compared} compared; {} are wrong", list.len(), wrong.len());
    assert!(wrong.is_empty(), "{}", wrong[..wrong.len().min(5)].join("\n"));
    compared
}

/// The unit of `top`, and the errors of the source.
fn design(text: &str) -> (Vec<Arc<Unit>>, Vec<(String, String)>) {
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text);
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let errors = (report.diagnostics.iter())
        .filter(|(_, d)| d.severity == Severity::Error)
        .map(|(_, d)| {
            let at = text.get(d.span.range.clone()).unwrap_or_default();
            (d.code.to_string(), format!("{} {} at {at:?}", d.code, d.message))
        })
        .collect();
    (report.design.units.iter().map(|u| u.unit.clone()).collect(), errors)
}

/// A type that a function declares, over its parameters 0 and 1.
#[derive(Clone)]
enum Local {
    /// The subtype of a parameter.
    Of(usize),
    /// An array as long as a parameter or a number says.
    Array(Result<usize, i64>, Box<Local>),
    /// A record of one element `a`.
    Record(Box<Local>),
}

impl Local {
    /// An expression for a value of it.
    fn value(&self) -> String {
        match self {
            Local::Of(p) => ["x", "y"][*p].into(),
            Local::Array(_, e) => format!("(others => {})", e.value()),
            Local::Record(e) => format!("(a => {})", e.value()),
        }
    }
}

/// Each call of a function elaborates its types (LRM 14.6): one function is
/// called with parameters of several sizes, and calls itself with others before
/// it uses its types.
#[test]
fn types_of_subprograms_are_those_of_the_call() {
    let compared = all(|seed| {
        let mut r = rng(seed);
        let mut types: Vec<(String, Local)> = Vec::new();
        let mut held = String::new();
        let mut objects = String::new();
        let mut uses = String::new();
        // The lengths that the result has, each a digit to the base 11.
        let mut digits: Vec<Result<usize, i64>> = Vec::new();
        for i in 0..2 + r.below(5) {
            let p = r.below(2);
            let x = ["x", "y"][p];
            let (element, of) = match r.below(4) {
                0 => (format!("{x}'subtype"), Local::Of(p)),
                1 => (format!("bit_vector({x}'range)"), Local::Of(p)),
                2 => (format!("bit_vector(1 to {x}'length)"), Local::Of(p)),
                _ if types.is_empty() => (format!("bit_vector({x}'reverse_range)"), Local::Of(p)),
                _ => types[r.below(types.len())].clone(),
            };
            let q = r.below(2);
            let y = ["x", "y"][q];
            let n = 1 + r.below(4) as i64;
            let (text, ty) = match r.below(6) {
                0 => (format!("type t{i} is array (1 to {n}) of {element}"), Local::Array(Err(n), of.into())),
                1 => (format!("type t{i} is array ({y}'range) of {element}"), Local::Array(Ok(q), of.into())),
                2 => (
                    format!("type t{i} is array (integer range 1 to {y}'length) of {element}"),
                    Local::Array(Ok(q), of.into()),
                ),
                3 => (format!("type t{i} is record a : {element}; end record"), Local::Record(of.into())),
                4 => (
                    format!("type u{i} is array (natural range <>) of {element};\n  subtype t{i} is u{i}({y}'range)"),
                    Local::Array(Ok(q), of.into()),
                ),
                _ => (format!("subtype t{i} is {element}"), of),
            };
            let _ = writeln!(held, "  {text};");
            // A value of it, before and after the calls of the function to itself.
            let value = ty.value();
            let first = if r.below(2) == 0 { format!(" := {value}") } else { String::new() };
            let _ = writeln!(objects, "  variable v{i} : t{i}{first};");
            if r.below(2) == 0 {
                let _ = writeln!(uses, "    v{i} := {value};");
            }
            types.push((format!("t{i}"), ty.clone()));
            let (mut path, mut at) = (format!("v{i}"), &ty);
            loop {
                match at {
                    Local::Of(p) => {
                        let x = ["x", "y"][*p];
                        let _ = writeln!(uses, "    {path} := {x};");
                        digits.push(Ok(*p));
                        let _ = writeln!(uses, "    n := (n * 11 + {path}'length) mod 1000003;");
                        break;
                    }
                    Local::Array(l, e) => {
                        digits.push(*l);
                        let _ = writeln!(uses, "    n := (n * 11 + {path}'length) mod 1000003;");
                        path = format!("{path}({path}'right)");
                        at = e;
                    }
                    Local::Record(e) => {
                        path += ".a";
                        at = e;
                    }
                }
            }
        }
        // In a package with a generic, or not.
        let function = "function f(x, y : bit_vector; depth : natural) return natural";
        let body = format!(
            "{function} is\n{held}{objects}  variable n : natural := 0;\nbegin\n\
             \x20 if depth > 0 then\n    n := f(y, x, depth - 1) + f(\"10\", x, depth - 1);\n    n := 0;\n  end if;\n\
             {uses}  return n;\nend function;\n"
        );
        let packed = r.below(2) == 0;
        let mut text = format!(
            "package gp is generic (w : natural); {function}; end package;\n\
             package body gp is\n{body}end package body;\n\
             entity top is end entity;\narchitecture rtl of top is\n"
        );
        text += &if packed { "package gi is new work.gp generic map (1);\n".into() } else { body };
        let mut wanted = Vec::new();
        for c in 0..5 {
            let mut actual = |name: &str| {
                let (low, n) = (r.below(4), 1 + r.below(6));
                let high = low + n - 1;
                let range = if r.below(2) == 0 { format!("{low} to {high}") } else { format!("{high} downto {low}") };
                let _ = writeln!(text, "constant {name}{c} : bit_vector({range}) := (others => '0');");
                n as i64
            };
            let sizes = [actual("x"), actual("y")];
            let f = if packed { "gi.f" } else { "f" };
            let _ = writeln!(text, "constant r{c} : natural := {f}(x{c}, y{c}, {});", r.below(3));
            let length = |d: &Result<usize, i64>| d.map_or_else(|n| n, |p| sizes[p]);
            wanted.push((format!("r{c}"), digits.iter().fold(0, |n, d| (n * 11 + length(d)) % 1_000_003)));
        }
        text += "begin\nend architecture;\n";
        let (units, errors) = design(&text);
        let mut wrong: Vec<String> = errors.into_iter().map(|(_, m)| m).collect();
        for (name, right) in &wanted {
            let has = units.iter().flat_map(|u| &u.objects).find(|o| o.name.as_str() == name).and_then(integer);
            if has != Some(*right) {
                wrong.push(format!("{name} is {has:?}, not {right}"));
            }
        }
        if !wrong.is_empty() {
            wrong.push(text);
        }
        (wanted.len(), wrong)
    });
    assert!(compared >= 5 * seeds().len());
}

/// A slice by each form of a discrete range (LRM 5.3.2.1, 8.5) is no error, and
/// its subtype is unknown or has that range; that of an element is known.
#[test]
fn slices_by_every_form_of_a_range() {
    let compared = all(|seed| {
        let mut r = rng(seed);
        let low = r.below(4);
        let high = low + 1 + r.below(4);
        let (first, last) = (r.below(3), high + r.below(3));
        let first = first.min(low);
        let up = r.below(2) == 0;
        let range = |a: usize, b: usize, up: bool| if up { format!("{a} to {b}") } else { format!("{b} downto {a}") };
        let of = range(low, high, up);
        let mut text = format!(
            "entity top is end entity;\narchitecture rtl of top is\n\
             type words is array (integer range <>) of bit_vector(1 downto 0);\n\
             subtype sub is integer range {of};\nsubtype wide is integer range {};\n\
             type subs is array (0 to 1) of sub;\nsignal k : sub;\nsignal ks : subs;\n\
             signal same : bit_vector({of});\nsignal back : bit_vector({});\n\
             signal two : words({of});\nconstant m : words({}) := (others => \"01\");\n",
            range(first, last, up),
            range(low, high, !up),
            range(first, last, up),
        );
        let forms = [
            "k'subtype".into(),
            "ks'element".into(),
            "ks(0)'subtype".into(),
            "ks'subtype'element".into(),
            "sub".into(),
            "same'range".into(),
            "same'range(1)".into(),
            "back'reverse_range".into(),
            "back'reverse_range(1)".into(),
            "same'subtype'range".into(),
            "two'range".into(),
            of.clone(),
            format!("sub range {of}"),
            format!("wide range {of}"),
            "integer range same'range".into(),
        ];
        let right = format!("[{of}][1 downto 0]bit");
        let length = (high - low + 1) as i64;
        for (i, f) in forms.iter().enumerate() {
            let _ = writeln!(
                text,
                "signal s{i} : m({f})'subtype;\nsignal e{i} : m({f})'element;\n\
                 signal d{i} : m({f})({low})'subtype;\n\
                 constant l{i} : natural := m({f})'length;\n\
                 constant c{i} : m({f})'subtype := (others => \"10\");"
            );
        }
        text += "begin\nend architecture;\n";
        let (units, errors) = design(&text);
        let mut wrong: Vec<String> = errors.into_iter().map(|(_, m)| m).collect();
        let mut compared = 0;
        for (i, f) in forms.iter().enumerate() {
            for (letter, right) in [('s', &*right), ('c', &*right), ('e', "[1 downto 0]bit"), ('d', "[1 downto 0]bit")] {
                let name = format!("{letter}{i}");
                let found = units.iter().find_map(|u| Some((u, u.objects.iter().find(|o| o.name.as_str() == name)?)));
                let has = found.map_or("none".into(), |(u, o)| known(u, &o.ty));
                compared += 1;
                if has != right && has != "unknown" {
                    wrong.push(format!("{name}, by {f}, is {has}, not {right}"));
                }
            }
            let name = format!("l{i}");
            let l = units.iter().flat_map(|u| &u.objects).find(|o| o.name.as_str() == name);
            compared += 1;
            if l.and_then(integer).is_some_and(|n| n != length) {
                wrong.push(format!("the length by {f} is not {length}"));
            }
        }
        if !wrong.is_empty() {
            wrong.push(text);
        }
        (compared, wrong)
    });
    assert!(compared >= 75 * seeds().len());
}

/// Attributes that follow each other on any prefix, an error or not, leave a
/// design: DT0601 is an error of the tool.
#[test]
fn attributes_in_a_row_leave_a_design() {
    let compared = all(|seed| {
        let mut r = rng(seed);
        let mut text = String::from(
            "entity top is end entity;\narchitecture rtl of top is\n\
             type words is array (natural range <>) of bit_vector(1 to 2);\n\
             type pair is record a : words(1 to 2); k : natural; end record;\n\
             subtype sub is words(0 to 3);\nsignal s : bit_vector(1 to 2);\nsignal w : sub;\n\
             signal p : pair;\nsignal k : integer range 0 to 3;\nalias al : words(1 to 4) is w;\n",
        );
        let prefixes = ["s", "w", "p", "p.a", "k", "al", "sub", "words", "natural", "w(0)", "w(k'subtype)", "missing"];
        let some = 6;
        for i in 0..some {
            let mut mark = prefixes[r.below(prefixes.len())].to_string();
            for _ in 0..1 + r.below(4) {
                mark += ["'subtype", "'subtype", "'element", "'element", "'base"][r.below(5)];
            }
            let _ = match r.below(6) {
                0 => writeln!(text, "constant c{i} : natural := {mark}'length;"),
                1 => writeln!(text, "subtype t{i} is {mark};\nsignal c{i} : t{i};"),
                2 => writeln!(text, "type t{i} is array (1 to 2) of {mark};\nsignal c{i} : t{i};"),
                3 => writeln!(text, "signal c{i} : {mark}(1 to 2);"),
                4 => writeln!(text, "function f{i}(x : {mark}) return {mark} is\n  variable v : {mark};\nbegin\n  return v;\nend function;"),
                _ => writeln!(text, "signal c{i} : {mark};"),
            };
        }
        text += "begin\nend architecture;\n";
        let (units, errors) = design(&text);
        let mut wrong: Vec<String> = errors.into_iter().filter(|(c, _)| c == "DT0601").map(|(_, m)| m).collect();
        if units.is_empty() {
            wrong.push("no design".into());
        }
        if !wrong.is_empty() {
            wrong.push(text);
        }
        (some, wrong)
    });
    assert!(compared > 0);
}
