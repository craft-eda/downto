//! Random generic maps, with the value of every constant (LRM 1076-2008 4.4,
//! 4.9, 6.5.4, 6.5.5, 6.5.7, 6.6.3).
//!
//! A source has generic packages, each with a generic constant, a generic
//! function named by an operator symbol and a generic package inside. They are
//! instantiated by name and through aliases, two deep, in packages, an
//! architecture, blocks, processes, functions and procedures, and their
//! instances are passed on as interface packages. Another package has two
//! generic functions of one designator and a generic associated by elements,
//! and its constants bound types beside its instances. The generator knows what
//! each generic of an instance is and works out the constants from that alone.
use downto::api::{ElabRequest, Session};
use downto::SourceId;
use std::fmt::Write as _;

mod common;
use common::mutate::Rng;
use common::pool;

/// What the generic function of an instance denotes.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    Plus,
    Minus,
    Times,
    /// `work.fns.mix`, which is `2 * l - r`.
    Mix,
}

impl Op {
    fn random(r: &mut Rng) -> Self {
        [Op::Plus, Op::Minus, Op::Times, Op::Mix][r.below(4)]
    }

    fn text(self) -> &'static str {
        match self {
            Op::Plus => "\"+\"",
            Op::Minus => "\"-\"",
            Op::Times => "\"*\"",
            Op::Mix => "work.fns.mix",
        }
    }

    fn of(self, l: i64, r: i64) -> i64 {
        match self {
            Op::Plus => l + r,
            Op::Minus => l - r,
            Op::Times => l * r,
            Op::Mix => 2 * l - r,
        }
    }
}

/// A generic package: `c` is `(a * k) + b`, and that of the package `s` in it
/// `(m * d) + k`, with the generic `"+"`.
#[derive(Clone, Copy, Debug)]
struct Generic {
    a: i64,
    b: i64,
    d: i64,
    /// The defaults of `k` and `m`.
    k: i64,
    m: i64,
    /// Whether the default of `"+"` is `<>`, which is the predefined one.
    open: bool,
}

/// An instance of the generic package `g`, and one of the `s` of `of`.
#[derive(Clone, PartialEq, Debug)]
struct Outer {
    name: String,
    g: usize,
    k: i64,
    op: Op,
}

#[derive(Clone, Debug)]
struct Inner {
    name: String,
    /// The index in the scope of the instance whose `s` it is made of.
    of: usize,
    m: i64,
}

/// The instances visible at a place.
#[derive(Clone, Default, Debug)]
struct Scope {
    outer: Vec<Outer>,
    inner: Vec<Inner>,
}

struct Source {
    r: Rng,
    generics: Vec<Generic>,
    /// Names of each generic package that are visible everywhere.
    names: Vec<Vec<String>>,
    units: Vec<String>,
    want: Vec<(String, i64)>,
    n: usize,
    /// Whether the place is in the design entity, whose generic `gz`, which is
    /// 1, only elaboration knows.
    entity: bool,
}

impl Source {
    fn random(seed: u64) -> Self {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let small = |r: &mut Rng| 1 + r.below(6) as i64;
        let generics: Vec<Generic> = (0..1 + r.below(2))
            .map(|_| Generic {
                a: small(&mut r),
                b: small(&mut r),
                d: small(&mut r),
                k: small(&mut r),
                m: small(&mut r),
                open: r.below(2) == 0,
            })
            .collect();
        let mut s = Self {
            r,
            generics,
            names: Vec::new(),
            units: Vec::new(),
            want: Vec::new(),
            n: 0,
            entity: false,
        };
        s.packages();
        s.top();
        s
    }

    fn fresh(&mut self, prefix: &str) -> String {
        self.n += 1;
        format!("{prefix}{}", self.n)
    }

    fn small(&mut self) -> i64 {
        1 + self.r.below(6) as i64
    }

    /// An actual of the value `v`.
    fn actual(&mut self, v: i64) -> String {
        if self.entity && self.r.below(2) == 0 {
            format!("gz + {}", v - 1)
        } else {
            v.to_string()
        }
    }

    fn packages(&mut self) {
        self.units.push(
            "package fns is\n  function mix(l, r : integer) return integer;\n  function tri(l : integer) \
             return integer;\nend package;\n"
                .into(),
        );
        self.units.push(
            "package body fns is\n  function mix(l, r : integer) return integer is\n  begin\n    \
             return 2 * l - r;\n  end function;\n  function tri(l : integer) return integer is\n  \
             begin\n    return 3 * l;\n  end function;\nend package body;\n"
                .into(),
        );
        let mut functions = [
            "function \"-\"(l : integer) return integer is <>",
            "function \"-\"(l, r : integer) return integer is <>",
        ];
        if self.r.below(2) == 0 {
            functions.reverse();
        }
        self.units.push(format!(
            "package o is\n  generic (k : integer := 9; v : integer_vector(0 to 1) := (0, 0); {});\n  \
             constant c : integer := (100 * k) - 7;\n  constant d : integer := -k;\n  constant e : \
             integer := 2 * k;\nend package;\npackage oa is\n  alias o is work.o;\nend package;\n",
            functions.join("; ")
        ));
        for (i, g) in self.generics.clone().iter().enumerate() {
            let default = if g.open { " is <>" } else { "" };
            self.units.push(format!(
                "package g{i} is\n  generic (k : integer := {}; function \"+\"(l, r : integer) \
                 return integer{default});\n  constant c : integer := ({} * k) + {};\n  package s \
                 is\n    generic (m : integer := {});\n    constant c : integer := (m * {}) + k;\n  \
                 end package;\n  alias t is s;\nend package;\n",
                g.k, g.a, g.b, g.m, g.d,
            ));
            // Aliases in a package, in a generic one, and of an alias.
            self.units.push(format!(
                "package h{i} is\n  alias a is work.g{i};\n  alias b is a;\nend package;\n\
                 package q{i} is\n  generic (z : integer := 0);\n  alias a is work.g{i};\n  alias b \
                 is work.h{i}.b;\nend package;\npackage y{i} is new work.q{i};\n"
            ));
            let names = ["g", "h.a", "h.b", "y.a", "y.b"].map(|n| match n.split_once('.') {
                Some((p, a)) => format!("work.{p}{i}.{a}"),
                None => format!("work.{n}{i}"),
            });
            self.names.push(names.to_vec());
            // Users of the instances, with each form of map.
            self.units.push(format!(
                "package u{i} is\n  generic (package p is new work.g{i} generic map (<>); package r \
                 is new p.s generic map (<>));\n  package x is new p.t generic map (m => 2);\n  \
                 constant c : integer := 1000 * p.c + 10 * r.c + x.c;\nend package;\n"
            ));
            if g.open {
                self.units.push(format!(
                    "package d{i} is\n  generic (package p is new work.h{i}.a generic map \
                     (default));\n  constant c : integer := p.c;\nend package;\n"
                ));
            }
            self.units.push(format!(
                "package e{i} is\n  generic (package p is new work.y{i}.b generic map (\"+\" => \
                 \"*\", k => 3));\n  constant c : integer := p.c;\nend package;\n"
            ));
        }
        let mut text = "package lib is\n".to_owned();
        let mut scope = Scope::default();
        for _ in 0..3 {
            self.instance(&mut text, "  ", &mut scope);
        }
        for o in &scope.outer {
            let name = self.fresh("lc");
            let _ = writeln!(text, "  constant {name} : integer := {}.c;", o.name);
            let v = self.c(o);
            self.want.push((format!("v{name}"), v));
        }
        self.units.push(text + "end package;\n");
    }

    fn c(&self, o: &Outer) -> i64 {
        let g = &self.generics[o.g];
        o.op.of(g.a * o.k, g.b)
    }

    fn inner_c(&self, o: &Outer, m: i64) -> i64 {
        o.op.of(m * self.generics[o.g].d, o.k)
    }

    /// Declare an instance of a generic package, or of the one in an instance.
    fn instance(&mut self, out: &mut String, pad: &str, scope: &mut Scope) {
        if !scope.outer.is_empty() && self.r.below(2) == 0 {
            let of = self.r.below(scope.outer.len());
            let o = scope.outer[of].clone();
            let name = self.fresh("j");
            let (m, map) = match self.r.below(3) {
                0 => (self.generics[o.g].m, String::new()),
                1 => {
                    let m = self.small();
                    (m, format!(" generic map (m => {})", self.actual(m)))
                }
                _ => {
                    let m = self.small();
                    (m, format!(" generic map ({})", self.actual(m)))
                }
            };
            let s = ["s", "t"][self.r.below(2)];
            let _ = writeln!(out, "{pad}package {name} is new {}.{s}{map};", o.name);
            scope.inner.push(Inner { name, of, m });
            return;
        }
        let g = self.r.below(self.generics.len());
        let of = self.names[g][self.r.below(self.names[g].len())].clone();
        let (name, o) = (self.fresh("i"), Op::random(&mut self.r));
        let generic = self.generics[g];
        let (v, k) = (self.small(), generic.k);
        let t = o.text();
        let x = self.actual(v);
        // Every form with the operator, and those that take its default.
        let (k, op, map) = match self.r.below(if generic.open { 8 } else { 5 }) {
            0 => (v, o, format!("k => {x}, \"+\" => {t}")),
            1 => (v, o, format!("\"+\" => {t}, k => {x}")),
            2 => (v, o, format!("{x}, \"+\" => {t}")),
            3 => (v, o, format!("{x}, {t}")),
            4 => (k, o, format!("\"+\" => {t}")),
            5 => (v, Op::Plus, format!("k => {x}")),
            6 => (v, Op::Plus, format!("\"+\" => open, k => {x}")),
            _ => (k, Op::Plus, String::new()),
        };
        let map = if map.is_empty() {
            map
        } else {
            format!(" generic map ({map})")
        };
        let _ = writeln!(out, "{pad}package {name} is new {of}{map};");
        scope.outer.push(Outer { name, g, k, op });
    }

    /// Declare an instance of the package with two generic functions `"-"`,
    /// read it, and give a type a bound of it.
    fn overloaded(&mut self, out: &mut String, pad: &str) {
        let k = 1 + self.small();
        let (binary, sub): (_, fn(i64, i64) -> i64) = [
            ("work.fns.mix", (|l, r| 2 * l - r) as fn(i64, i64) -> i64),
            ("\"*\"", |l, r| l * r),
            ("\"mod\"", |l, r| l % r),
            ("", |l, r| l - r),
        ][self.r.below(4)];
        let (unary, neg): (_, fn(i64) -> i64) = [
            ("work.fns.tri", (|l| 3 * l) as fn(i64) -> i64),
            ("\"abs\"", |l| l),
            ("", |l| -l),
        ][self.r.below(3)];
        let mut map = vec![format!("k => {} + 1", k - 1)];
        for f in [binary, unary] {
            if !f.is_empty() {
                map.push(format!("\"-\" => {f}"));
            }
        }
        if self.r.below(2) == 0 {
            map.push("v(1) => 4, v(0) => 5".to_owned());
        }
        for i in (1..map.len()).rev() {
            map.swap(i, self.r.below(i + 1));
        }
        let name = self.fresh("o");
        let of = ["work.o", "work.oa.o"][self.r.below(2)];
        let map = map.join(", ");
        let _ = writeln!(out, "{pad}package {name} is new {of} generic map ({map});");
        let t = self.fresh("t");
        let _ = writeln!(out, "{pad}type {t} is range 0 to {name}.e;");
        self.read(out, pad, &format!("{name}.c"), sub(100 * k, 7));
        self.read(out, pad, &format!("{name}.d"), neg(k));
        self.read(out, pad, &format!("{t}'pos({t}'high)"), 2 * k);
    }

    /// Declare a constant that reads `name`.
    fn read(&mut self, out: &mut String, pad: &str, name: &str, v: i64) {
        let c = self.fresh("c");
        let _ = writeln!(out, "{pad}constant {c} : integer := {name};");
        self.want.push((c, v));
    }

    /// Declare instances, and read them and the packages made with them.
    fn declarations(&mut self, out: &mut String, pad: &str, scope: &mut Scope, n: usize) {
        for _ in 0..n {
            self.instance(out, pad, scope);
        }
        self.overloaded(out, pad);
        for o in &scope.outer {
            let v = self.c(o);
            self.read(out, pad, &format!("{}.c", o.name), v);
            let g = &self.generics[o.g];
            let mut users = Vec::new();
            if g.open && o.k == g.k && o.op == Op::Plus {
                users.push("d");
            }
            if o.k == 3 && o.op == Op::Times {
                users.push("e");
            }
            for u in users {
                let name = self.fresh("w");
                let (u, p) = (format!("work.{u}{}", o.g), &o.name);
                let _ = writeln!(out, "{pad}package {name} is new {u} generic map (p => {p});");
                self.read(out, pad, &format!("{name}.c"), v);
            }
        }
        for j in &scope.inner {
            let o = &scope.outer[j.of];
            let v = self.inner_c(o, j.m);
            self.read(out, pad, &format!("{}.c", j.name), v);
            let u = self.fresh("w");
            let maps = [
                format!("p => {}, r => {}", o.name, j.name),
                format!("r => {}, p => {}", j.name, o.name),
                format!("{}, {}", o.name, j.name),
            ];
            let map = &maps[self.r.below(3)];
            let _ = writeln!(out, "{pad}package {u} is new work.u{} generic map ({map});", o.g);
            let all = 1000 * self.c(o) + 10 * v + self.inner_c(o, 2);
            self.read(out, pad, &format!("{u}.c"), all);
            // A generic package here, with an interface package for it.
            let (t, u) = (self.fresh("t"), self.fresh("w"));
            let _ = write!(
                out,
                "{pad}package {t} is\n{pad}  generic (package r is new {}.s generic map (<>));\n\
                 {pad}  constant c : integer := r.c;\n{pad}end package;\n\
                 {pad}package {u} is new {t} generic map (r => {});\n",
                o.name, j.name
            );
            self.read(out, pad, &format!("{u}.c"), v);
        }
    }

    /// A function or procedure that declares an instance, and one of the
    /// package in it, and a constant that calls it.
    fn subprogram(&mut self, out: &mut String, pad: &str, scope: &Scope) {
        let mut inside = Scope::default();
        let (name, mut text) = (self.fresh("f"), String::new());
        let more = format!("{pad}  ");
        while inside.outer.is_empty() || inside.inner.is_empty() {
            self.instance(&mut text, &more, &mut inside);
        }
        // Instances around it are visible too.
        let around = scope.outer.first().cloned();
        let (o, j) = (inside.outer.last().unwrap().clone(), &inside.inner[0]);
        let mut sum = format!("100 * {}.c + {}.c", o.name, j.name);
        let mut v = 100 * self.c(&o) + self.inner_c(&inside.outer[j.of], j.m);
        if let Some(a) = around {
            let _ = write!(sum, " + 10000 * {}.c", a.name);
            v += 10000 * self.c(&a);
        }
        if self.r.below(2) == 0 {
            let _ = write!(
                out,
                "{pad}function {name} return integer is\n{text}{pad}begin\n{pad}  return {sum};\n\
                 {pad}end function;\n"
            );
        } else {
            let _ = write!(
                out,
                "{pad}procedure p{name}(r : out integer) is\n{text}{pad}begin\n{pad}  r := {sum};\n\
                 {pad}end procedure;\n{pad}function {name} return integer is\n{pad}  variable r : \
                 integer;\n{pad}begin\n{pad}  p{name}(r);\n{pad}  return r;\n{pad}end function;\n"
            );
        }
        self.read(out, pad, &name, v);
        // A generic function with an operator symbol.
        let (g, i, op, k) = (
            self.fresh("g"),
            self.fresh("f"),
            Op::random(&mut self.r),
            self.small(),
        );
        let t = op.text();
        let map = [
            format!("\"+\" => {t}, n => {k}"),
            format!("n => {k}, \"+\" => {t}"),
            format!("{k}, {t}"),
        ];
        let map = &map[self.r.below(3)];
        let _ = write!(
            out,
            "{pad}function {g}\n{pad}  generic (n : integer; function \"+\"(l, r : integer) return \
             integer)\n{pad}  parameter (a : integer) return integer is\n{pad}begin\n{pad}  return \
             a + n;\n{pad}end function;\n{pad}function {i} is new {g} generic map ({map});\n"
        );
        self.read(out, pad, &format!("{i}(7)"), op.of(7, k));
    }

    /// A block with interface packages for instances of the scope around it.
    fn block(&mut self, out: &mut String, pad: &str, scope: &Scope, depth: usize) {
        let b = self.fresh("b");
        let mut inside = scope.clone();
        let (mut list, mut map) = (Vec::new(), Vec::new());
        for i in 0..scope.outer.len().min(3) {
            let o = &scope.outer[i];
            let p = self.fresh("p");
            let of = self.names[o.g][self.r.below(self.names[o.g].len())].clone();
            list.push(format!("package {p} is new {of} generic map (<>)"));
            map.push(format!("{p} => {}", o.name));
            inside.outer.push(Outer {
                name: p.clone(),
                ..o.clone()
            });
            let at = inside.outer.len() - 1;
            for j in scope.inner.iter().filter(|j| j.of == i).take(2) {
                let r = self.fresh("r");
                list.push(format!("package {r} is new {p}.s generic map (<>)"));
                map.push(format!("{r} => {}", j.name));
                // As one of the interface package, or of its actual.
                let of = if self.r.below(2) == 0 { at } else { i };
                inside.inner.push(Inner {
                    name: r,
                    of,
                    m: j.m,
                });
                // And the instance outside as one of the interface package.
                inside.inner.push(Inner {
                    of: at,
                    ..j.clone()
                });
            }
        }
        let more = format!("{pad}  ");
        let _ = write!(
            out,
            "{pad}{b} : block\n{more}generic ({});\n{more}generic map ({});\n",
            list.join("; "),
            map.join(", ")
        );
        self.region(out, &more, inside, depth);
        let _ = writeln!(out, "{pad}end block;");
    }

    /// The declarations and statements of a block or an architecture.
    fn region(&mut self, out: &mut String, pad: &str, mut scope: Scope, depth: usize) {
        let more = format!("{pad}  ");
        self.declarations(out, pad, &mut scope, 2);
        self.subprogram(out, pad, &scope);
        let _ = writeln!(out, "{}begin", &pad[2..]);
        let p = self.fresh("p");
        let _ = writeln!(out, "{pad}{p} : process");
        self.declarations(out, &more, &mut Scope::default(), 2);
        let _ = writeln!(out, "{pad}begin\n{more}wait;\n{pad}end process;");
        if depth < 2 {
            self.block(out, pad, &scope, depth + 1);
        }
        if let Some(o) = scope.outer.last().cloned() {
            self.component(out, pad, &o);
        }
    }

    /// A design entity with an interface package for `o`, and an instance of
    /// it. A block in it passes the interface package on.
    fn component(&mut self, out: &mut String, pad: &str, o: &Outer) {
        let (e, m) = (self.fresh("e"), self.small());
        let mut text = format!(
            "entity {e} is\n  generic (package p is new work.g{0} generic map (<>); gz : \
             integer);\nend entity;\narchitecture rtl of {e} is\n  package j is new p.s generic map \
             (m => gz + {1});\nbegin\n  b : block\n    generic (package q is new work.h{0}.b \
             generic map (<>); package r is new q.t generic map (<>));\n    generic map (q => p, r \
             => j);\n    package u is new work.u{0} generic map (p, r);\n    package v is new \
             work.u{0} generic map (q, j);\n",
            o.g,
            m - 1
        );
        let (c, i) = (self.c(o), self.inner_c(o, m));
        let all = 1000 * c + 10 * i + self.inner_c(o, 2);
        for (name, v) in [("p.c", c), ("q.c", c), ("r.c", i), ("u.c", all), ("v.c", all)] {
            self.read(&mut text, "    ", name, v);
        }
        self.units
            .push(text + "  begin\n  end block;\nend architecture;\n");
        let _ = writeln!(
            out,
            "{pad}u{e} : entity work.{e} generic map (p => {}, gz => gz);",
            o.name
        );
    }

    /// The design entity.
    fn top(&mut self) {
        let mut text =
            "entity top is\n  generic (gz : integer := 1);\nend entity;\narchitecture rtl of top is\n"
                .to_owned();
        self.entity = true;
        for (name, _) in self.want.clone() {
            let read = &name[1..];
            let _ = writeln!(text, "  constant {name} : integer := work.lib.{read};");
        }
        // Local aliases of the generic packages.
        for i in 0..self.generics.len() {
            let _ = writeln!(text, "  alias l{i} is work.h{i}.b;");
            self.names[i].push(format!("l{i}"));
        }
        let mut scope = Scope::default();
        self.instance(&mut text, "  ", &mut scope);
        self.region(&mut text, "  ", scope, 0);
        self.units.push(text + "end architecture;\n");
    }
}

fn session(s: &mut Session, units: &[String], order: &[usize]) {
    for &i in order {
        let name = format!("f{i}.vhd");
        s.set_file(SourceId(i as u32), &name, "work", units[i].clone());
    }
}

/// The dumps of the elaboration and the design, with their diagnostics.
fn results(s: &Session) -> [String; 2] {
    let e = s.elab(&ElabRequest::new("work", "top")).expect("root");
    let d = s.design(&ElabRequest::new("work", "top")).expect("root");
    [
        format!("{}{:#?}", downto::dump::elab(&e), e.diagnostics),
        format!("{}{:#?}", downto::dump::design(&d), d.diagnostics),
    ]
}

/// Every constant has its value, without a diagnostic of the elaboration or an
/// unknown in the design, in another order of the units, and in a session that
/// had another source before. `FUZZ_DESIGNS` sets the number of sources for a
/// larger run.
#[test]
fn constants_of_random_generic_maps() {
    let sources = std::env::var("FUZZ_DESIGNS").ok();
    let sources = sources.and_then(|s| s.parse().ok()).unwrap_or(40);
    let seeds: Vec<u64> = (1..=sources).collect();
    let parts: Vec<&[u64]> = seeds.chunks(10).collect();
    let wrong = pool::map(
        &parts,
        |c| format!("seeds from {}", c[0]),
        || (),
        |(), part| {
            let mut used = Session::default();
            let mut held = 0;
            let mut wrong = Vec::new();
            for &seed in *part {
                let mut d = Source::random(seed);
                let mut order: Vec<usize> = (0..d.units.len()).collect();
                let mut s = Session::default();
                session(&mut s, &d.units, &order);
                let first = results(&s);
                for (name, v) in &d.want {
                    let line = format!("constant {name} : integer = {v}\n");
                    if !first[0].contains(&line) {
                        wrong.push(format!("seed {seed}: not {line}"));
                    }
                }
                // The value of a generic associated by elements is not known.
                let unknown = first[1]
                    .lines()
                    .filter(|l| l.trim_start().starts_with("unknown "))
                    .any(|l| !l.contains(": the value of generic v: "));
                if !first[0].ends_with("[]") || unknown {
                    wrong.push(format!("seed {seed}: {}{}", first[0], first[1]));
                }
                for i in (1..order.len()).rev() {
                    order.swap(i, d.r.below(i + 1));
                }
                let mut s = Session::default();
                session(&mut s, &d.units, &order);
                assert_eq!(results(&s), first, "seed {seed} in the order {order:?}");
                session(&mut used, &d.units, &order);
                for i in d.units.len()..held {
                    used.remove_file(SourceId(i as u32));
                }
                held = d.units.len();
                assert_eq!(results(&used), first, "seed {seed} after another source");
                if wrong.len() > 3 {
                    wrong.push(d.units.concat());
                    break;
                }
            }
            wrong
        },
    );
    let wrong = wrong.concat();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
