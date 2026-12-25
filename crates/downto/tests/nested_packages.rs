//! Generic packages declared in generic packages, in random designs (LRM
//! 1076-2008 4.7, 4.9, 6.5.5, 14.4.2.9).
//!
//! A generic package declares a generic package, which declares another. The
//! constants of each read the generics and constants of those around it, in
//! the declaration and in the body. Instances are made of each level, in the
//! packages, as library units, in an architecture with static actuals and with
//! actuals that wait for a generic of the design entity. The expected values
//! are computed here. They do not depend on the order of the units in the
//! text, and an edited session agrees with a fresh one.
use downto::SourceId;
use downto::api::{ElabRequest, Session};
use std::collections::BTreeMap;

/// A xorshift generator.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// A number and names, each so many times.
#[derive(Clone, Debug)]
struct Sum(usize, Vec<(&'static str, usize)>);

type Values = BTreeMap<String, usize>;

impl Sum {
    fn random(r: &mut Rng, names: &[&'static str]) -> Self {
        let mut terms = Vec::new();
        for n in names {
            let k = r.below(4);
            if k > 0 {
                terms.push((*n, k));
            }
        }
        Self(r.below(9), terms)
    }

    fn text(&self) -> String {
        let mut out = format!("({}", self.0);
        for (n, k) in &self.1 {
            out.push_str(&format!(" + {n} * {k}"));
        }
        out + ") mod 1000"
    }

    fn value(&self, known: &Values) -> usize {
        self.1
            .iter()
            .fold(self.0, |a, (n, k)| a + known[*n] * k)
            .rem_euclid(1000)
    }
}

/// The constants of a generic package `a` with the generic `n`, of the
/// package `h` with the generic `m` it declares, and of the package `e` with
/// the generic `q` that `h` declares.
#[derive(Clone, Debug)]
struct Generic {
    /// `c` of `a`, and `b` of its body.
    c: Sum,
    b: Sum,
    /// `v` of `h`, its deferred constant `d` and what its function returns.
    v: Sum,
    d: Sum,
    f: Sum,
    /// `u` of `e` and what its function returns.
    u: Sum,
    w: Sum,
    /// The actual of the instance `hi` that `a` declares of `h`, and that of
    /// the instance `ei` that `h` declares of `e`.
    hi: Sum,
    ei: Sum,
    /// `x` of `a`, which reads those of `hi`.
    x: Sum,
}

impl Generic {
    fn random(r: &mut Rng) -> Self {
        Self {
            c: Sum::random(r, &["n"]),
            b: Sum::random(r, &["n", "c"]),
            v: Sum::random(r, &["m", "n", "c"]),
            d: Sum::random(r, &["m", "n", "v"]),
            f: Sum::random(r, &["m", "n", "v", "b", "d"]),
            u: Sum::random(r, &["q", "m", "n", "v"]),
            w: Sum::random(r, &["q", "m", "n", "v", "u", "b", "d"]),
            hi: Sum::random(r, &["n", "c"]),
            ei: Sum::random(r, &["m", "n", "v"]),
            x: Sum::random(r, &["hi.v", "hi.ei.u", "n"]),
        }
    }

    fn text(&self, name: &str) -> [String; 2] {
        [
            format!(
                "package {name} is\n  generic (n : natural);\n  constant c : natural := {};\n  \
                 package h is\n    generic (m : natural);\n    constant v : natural := {};\n    \
                 constant d : natural;\n    function f return natural;\n    package e is\n      \
                 generic (q : natural);\n      constant u : natural := {};\n      \
                 function w return natural;\n    end package;\n    \
                 package ei is new e generic map (q => {});\n  end package;\n  \
                 package hi is new h generic map (m => {});\n  constant x : natural := {};\n\
                 end package;\n",
                self.c.text(),
                self.v.text(),
                self.u.text(),
                self.ei.text(),
                self.hi.text(),
                self.x.text(),
            ),
            format!(
                "package body {name} is\n  constant b : natural := {};\n  package body h is\n    \
                 constant d : natural := {};\n    function f return natural is\n    begin\n      \
                 return {};\n    end function;\n    package body e is\n      \
                 function w return natural is\n      begin\n        return {};\n      \
                 end function;\n    end package body;\n  end package body;\nend package body;\n",
                self.b.text(),
                self.d.text(),
                self.f.text(),
                self.w.text(),
            ),
        ]
    }

    /// The constants of an instance of `a`, those of its `hi` with a prefix.
    fn outer(&self, n: usize) -> Values {
        let mut k = Values::from([("n".to_owned(), n)]);
        k.insert("c".to_owned(), self.c.value(&k));
        k.insert("b".to_owned(), self.b.value(&k));
        for (x, v) in self.middle(&k, self.hi.value(&k)) {
            k.insert(format!("hi.{x}"), v);
        }
        k.insert("x".to_owned(), self.x.value(&k));
        k
    }

    /// The constants of an instance of `h` seen through `around`.
    fn middle(&self, around: &Values, m: usize) -> Values {
        let mut k = around.clone();
        k.insert("m".to_owned(), m);
        k.insert("v".to_owned(), self.v.value(&k));
        k.insert("d".to_owned(), self.d.value(&k));
        k.insert("f".to_owned(), self.f.value(&k));
        for (x, v) in self.inner(&k, self.ei.value(&k)) {
            k.insert(format!("ei.{x}"), v);
        }
        k
    }

    /// The constants of an instance of `e` seen through `around`.
    fn inner(&self, around: &Values, q: usize) -> Values {
        let mut k = around.clone();
        k.insert("q".to_owned(), q);
        k.insert("u".to_owned(), self.u.value(&k));
        k.insert("w".to_owned(), self.w.value(&k));
        k
    }
}

/// Generic packages, and chains of an instance of one, of its `h` through that
/// instance, and of the `e` of that one: the package and the three actuals.
/// Each chain is written as library units, in the architecture, and there with
/// the generic `g` of the design entity added to each actual.
#[derive(Clone, Debug)]
struct Design {
    generics: Vec<Generic>,
    chains: Vec<(usize, [usize; 3])>,
}

/// The value of the generic of the design entity.
const G: usize = 3;
/// The actual of the instance a design entity makes of the `h` of its generic
/// package.
const M: usize = 5;

impl Design {
    fn random(r: &mut Rng) -> Self {
        let n = 1 + r.below(2);
        Self {
            generics: (0..n).map(|_| Generic::random(r)).collect(),
            chains: (0..1 + r.below(2))
                .map(|_| (r.below(n), [r.below(9), r.below(9), r.below(9)]))
                .collect(),
        }
    }

    /// Change a constant, an actual written in a package, or one of a chain.
    fn edit(&mut self, r: &mut Rng) {
        if r.below(3) == 0 {
            let i = r.below(self.chains.len());
            self.chains[i].1[r.below(3)] += 1;
            return;
        }
        let i = r.below(self.generics.len());
        let new = Generic::random(r);
        let g = &mut self.generics[i];
        let all = [
            (&mut g.c, new.c),
            (&mut g.b, new.b),
            (&mut g.v, new.v),
            (&mut g.d, new.d),
            (&mut g.f, new.f),
            (&mut g.u, new.u),
            (&mut g.w, new.w),
            (&mut g.hi, new.hi),
            (&mut g.ei, new.ei),
            (&mut g.x, new.x),
        ];
        let which = r.below(all.len());
        let (old, new) = all.into_iter().nth(which).expect("one of them");
        *old = new;
    }

    /// The instances of chain `i`, where `work` says what is before the names
    /// of units and `add` what is added to each actual.
    fn chain(&self, i: usize, prefix: &str, work: &str, add: &str) -> [String; 3] {
        let (g, [n, m, q]) = self.chains[i];
        let p = prefix;
        [
            format!("package {p}a{i} is new work.a{g} generic map (n => {n}{add});\n"),
            format!("package {p}h{i} is new {work}{p}a{i}.h generic map (m => {m}{add});\n"),
            format!("package {p}e{i} is new {work}{p}h{i}.e generic map (q => {q}{add});\n"),
        ]
    }

    /// The library units in the order `shuffle` gives them, in three files,
    /// and the design entity, which reads every constant, in another.
    fn render(&self, shuffle: &mut Rng) -> Vec<String> {
        let mut parts = Vec::new();
        for (i, g) in self.generics.iter().enumerate() {
            parts.extend(g.text(&format!("a{i}")));
        }
        // A design entity for each instance of `a`, which takes it as its
        // generic package and makes another instance of the package's `h`.
        let values = self.values();
        let mut uses = String::new();
        for (i, (g, _)) in self.chains.iter().enumerate() {
            for (p, work) in [("l", "work."), ("s", ""), ("d", "")] {
                let mut text = format!(
                    "entity x{p}{i} is\n  generic (package p is new work.a{g} generic map \
                     (<>));\nend entity;\narchitecture t of x{p}{i} is\n  package ph is new p.h \
                     generic map (m => {M});\n"
                );
                for (name, (read, _)) in &values {
                    if name.starts_with(&format!("x{p}{i}_")) {
                        text.push_str(&format!("  constant {name} : natural := {read};\n"));
                    }
                }
                parts.push(text + "begin\nend architecture;\n");
                uses.push_str(&format!(
                    "  u{p}{i} : entity work.x{p}{i} generic map (p => {work}{p}a{i});\n"
                ));
            }
        }
        let mut top = format!(
            "entity top is\n  generic (g : natural := {G});\nend entity;\narchitecture t of top is\n"
        );
        for i in 0..self.chains.len() {
            parts.extend(self.chain(i, "l", "work.", ""));
            top.extend(self.chain(i, "s", "", ""));
            top.extend(self.chain(i, "d", "", " + g"));
        }
        for (name, (read, _)) in &values {
            if !name.starts_with('x') {
                top.push_str(&format!("  constant {name} : natural := {read};\n"));
            }
        }
        top.push_str(&format!("begin\n{uses}end architecture;\n"));
        let mut files = vec![String::new(); 3];
        while !parts.is_empty() {
            let p = parts.swap_remove(shuffle.below(parts.len()));
            files[shuffle.below(3)].push_str(&p);
        }
        files.push(top);
        files
    }

    /// Each constant of the design entity, with the name it reads and its
    /// value.
    fn values(&self) -> BTreeMap<String, (String, usize)> {
        let mut out = BTreeMap::new();
        for (i, (g, [n, m, q])) in self.chains.iter().enumerate() {
            let g = &self.generics[*g];
            for (p, work, add) in [("l", "work.", 0), ("s", "", 0), ("d", "", G)] {
                let a = g.outer(n + add);
                let h = g.middle(&a, m + add);
                let e = g.inner(&h, q + add);
                for (level, values, names) in [
                    (
                        "a",
                        &a,
                        &["c", "x", "hi.v", "hi.d", "hi.f", "hi.ei.u", "hi.ei.w"][..],
                    ),
                    ("h", &h, &["v", "d", "f", "ei.u", "ei.w"]),
                    ("e", &e, &["u", "w"]),
                ] {
                    for x in names {
                        out.insert(
                            format!("{p}{level}{i}_{}", x.replace('.', "_")),
                            (format!("{work}{p}{level}{i}.{x}"), values[*x]),
                        );
                    }
                }
                let ph = g.middle(&a, M);
                for (level, values, names) in [
                    ("p", &a, &["c", "x", "hi.v", "hi.d", "hi.ei.u"][..]),
                    ("ph", &ph, &["v", "d", "ei.u"]),
                ] {
                    for x in names {
                        out.insert(
                            format!("x{p}{i}_{level}_{}", x.replace('.', "_")),
                            (format!("{level}.{x}"), values[*x]),
                        );
                    }
                }
            }
        }
        out
    }
}

fn set(s: &mut Session, i: usize, text: &str) {
    let name = format!("f{i}.vhd");
    s.set_file(SourceId(i as u32), &name, "work", text.to_owned());
}

/// The dump and the diagnostics of the design entity.
fn elaborate(s: &Session) -> (String, Vec<String>) {
    let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
    let found = report
        .diagnostics
        .iter()
        .map(|(path, d)| format!("{path}:{:?}: {}: {}", d.span.range, d.code, d.message))
        .collect();
    (downto::dump::elab(&report), found)
}

fn fresh(files: &[String]) -> (String, Vec<String>) {
    let mut s = Session::default();
    for (i, t) in files.iter().enumerate() {
        set(&mut s, i, t);
    }
    elaborate(&s)
}

/// Every constant of every instance has its value, without a diagnostic, in
/// every order of the text. `FUZZ_DESIGNS` sets the number of designs for a
/// larger run.
#[test]
fn nested_generic_packages_have_their_values_in_any_order() {
    let designs = std::env::var("FUZZ_DESIGNS").ok();
    let designs = designs.and_then(|s| s.parse().ok()).unwrap_or(40);
    for seed in 1..=designs {
        let mut r = Rng::new(seed);
        let d = Design::random(&mut r);
        let want = d.values();
        for _ in 0..3 {
            let files = d.render(&mut r);
            let (dump, found) = fresh(&files);
            assert_eq!(found, Vec::<String>::new(), "design {seed}\n{files:#?}");
            for (name, (_, v)) in &want {
                let line = format!("  constant {name} : natural = {v}\n");
                assert!(
                    dump.contains(&line),
                    "design {seed}: {line}{dump}\n{files:#?}"
                );
            }
        }
    }
}

/// Random edits of the constants and actuals: the session agrees with a
/// fresh one after each.
#[test]
fn edits_of_nested_generic_packages_match_a_fresh_elaboration() {
    let mut r = Rng::new(5);
    let mut changed = 0;
    for n in 0..20 {
        let mut d = Design::random(&mut r);
        // The same places for the units after every edit.
        let places = r.below(usize::MAX) as u64;
        let mut s = Session::default();
        let mut last = Vec::new();
        let mut before = None;
        for step in 0..8 {
            let files = d.render(&mut Rng::new(places));
            for (i, t) in files.iter().enumerate() {
                if last.get(i) != Some(t) {
                    set(&mut s, i, t);
                }
            }
            let (got, want) = (elaborate(&s), fresh(&files));
            assert_eq!(got, want, "design {n}, edit {step}\n{files:#?}");
            changed += usize::from(before.as_ref().is_some_and(|b| *b != want));
            before = Some(want);
            last = files;
            d.edit(&mut r);
        }
    }
    assert!(changed > 60, "{changed} edits change the elaboration");
}

/// The design units of `text`, each with the lines up to the next.
fn units(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in text.split_inclusive('\n') {
        let starts = ["package ", "entity ", "architecture "];
        if out.is_empty() || starts.iter().any(|s| l.starts_with(s)) {
            out.push(String::new());
        }
        out.last_mut().expect("a unit").push_str(l);
    }
    out
}

/// Designs with a package instance named in a subtype of its own declarative
/// part (LRM 4.9), a cycle of declarations of library packages (LRM 14.2),
/// an interface package mapped in its own header (LRM 4.7), and faults of
/// generic packages (LRM 14.4.2.9): what elaboration gives does not depend on
/// the order of the design units, and after each edit, and after taking it
/// back, a session agrees with a fresh one.
#[test]
fn package_designs_do_not_depend_on_order_or_history() {
    let designs: [(&str, &[(&str, &str)]); 4] = [
        (
            "package g is\n  generic (x : natural; function f(x : natural) return natural);\n  constant y : natural := f(x) + 1;\nend package;\nentity top is end entity;\narchitecture a of top is\n  function tw(x : natural) return natural is begin return 2 * x; end function;\n  package li is new work.g generic map (x => 4, f => tw);\n  constant m : natural := 2;\n  signal s : bit_vector(0 to li.y);\n  signal t : bit_vector(0 to m);\n  constant c : natural := s'length;\nbegin end architecture;\n",
            &[("x => 4", "x => m"), ("f(x) + 1", "f(x)"), ("2 * x", "3 * x"), ("m : natural", "n : natural")],
        ),
        (
            "package p0 is\n  function f return integer;\nend package;\npackage p1 is\n  constant a : integer := 4 + work.p0.f;\n  constant b : integer := 3;\nend package;\npackage p3 is\n  constant a : integer := 5 + work.p1.b;\nend package;\npackage body p0 is\n  function f return integer is begin return 1 + work.p3.a; end function;\nend package body;\nentity top is end entity;\narchitecture a of top is\n  constant c3 : integer := work.p3.a;\n  constant c1 : integer := work.p1.a;\n  constant c2 : integer := work.p1.b;\nbegin end architecture;\n",
            &[("1 + work.p3.a", "1"), ("work.p1.b;\nend", "work.p1.a;\nend"), (":= 3", ":= 8")],
        ),
        (
            "package gp is\n  generic (k : integer);\n  type t is (lo, hi);\n  constant n : integer := k;\nend package;\npackage i1 is new work.gp generic map (k => 1);\npackage i2 is new work.gp generic map (k => 2);\npackage m is\n  generic (package ip is new work.gp generic map (<>));\n  generic map (ip => work.i1);\n  subtype s is ip.t;\n  constant v : integer := ip.n;\nend package;\nentity top is end entity;\narchitecture a of top is\n  constant c : integer := work.m.v;\n  signal x : work.i1.t;\n  signal y : work.m.s;\nbegin\n  x <= y;\nend architecture;\n",
            &[("ip => work.i1", "ip => work.i2"), ("k => 1", "k => 7"), ("n : integer := k", "n : integer := k * 2")],
        ),
        (
            "package g is\n  generic (v : integer);\n  constant z : integer := 10 / v;\nend package;\npackage h is\n  generic (n : integer);\n  package j is new work.g generic map (v => n);\n  constant r : integer := j.z;\nend package;\npackage o is new work.h generic map (n => 2);\npackage b is new work.h generic map (n => 0);\nentity top is end entity;\narchitecture a of top is\n  constant c : integer := work.o.r;\nbegin end architecture;\n",
            &[("n => 0", "n => 1"), ("n => 2", "n => 0"), ("10 / v", "10 / (5 - 5)"), ("v => n", "v => 0")],
        ),
    ];
    for (text, edits) in designs {
        let base = units(text);
        let first = fresh(&base);
        let mut s = Session::default();
        for (i, t) in base.iter().enumerate() {
            set(&mut s, i, t);
        }
        for (old, new) in edits {
            let edited = text.replacen(old, new, 1);
            assert_ne!(edited, text, "{old}");
            let edited = units(&edited);
            assert_eq!(edited.len(), base.len());
            let want = fresh(&edited);
            assert_ne!(want, first, "{old} to {new} changes the elaboration");
            for (files, want) in [(&edited, &want), (&base, &first)] {
                for (i, t) in files.iter().enumerate() {
                    set(&mut s, i, t);
                }
                assert_eq!(&elaborate(&s), want, "{old} to {new}");
            }
            for k in 1..edited.len() {
                let mut s = Session::default();
                for i in 0..edited.len() {
                    let i = (i + k) % edited.len();
                    let i = if k % 2 == 0 { edited.len() - 1 - i } else { i };
                    set(&mut s, i, &edited[i]);
                }
                assert_eq!(elaborate(&s), want, "{old} to {new}, order {k}");
            }
        }
    }
}

/// A name of one of the library packages of [`Cyclic`]: the package, and
/// which of its declarations.
type Read = (usize, &'static str);

/// Library packages, each with two constants, a deferred constant and a
/// function, some of them instances of a generic package. A declaration
/// reads packages before its own, as a unit names only units analysed before
/// it (LRM 13.5); a body reads any, so declarations can need themselves.
struct Cyclic {
    /// Whether each is an instance, and what its actual is then.
    actuals: Vec<Option<(usize, Vec<Read>)>>,
    /// What each declaration is the sum of.
    sums: BTreeMap<Read, (usize, Vec<Read>)>,
}

impl Cyclic {
    fn random(r: &mut Rng) -> Self {
        const NAMES: [&str; 4] = ["c0", "c1", "d", "f"];
        let n = 3 + r.below(3);
        let sum = |r: &mut Rng, below: usize, most: usize| {
            let mut reads = Vec::new();
            for _ in 0..r.below(most + 1) {
                if below > 0 {
                    reads.push((r.below(below), NAMES[r.below(4)]));
                }
            }
            (r.below(9), reads)
        };
        let mut out = Self {
            actuals: Vec::new(),
            sums: BTreeMap::new(),
        };
        for i in 0..n {
            let instance = r.below(2) == 0;
            let actual = instance.then(|| sum(r, i, 1));
            out.actuals.push(actual);
            for (x, below) in [("c0", i), ("c1", i), ("d", n), ("f", n)] {
                let mut s = sum(r, below, 2);
                // The body names its own deferred constant too early (LRM 4.8).
                s.1.retain(|x| *x != (i, "d"));
                if x == "c1" && r.below(2) == 0 {
                    s.1.push((i, "c0"));
                }
                out.sums.insert((i, x), s);
            }
        }
        out
    }

    /// The units, and the design entity last.
    fn units(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, actual) in self.actuals.iter().enumerate() {
            let text = |(k, reads): &(usize, Vec<Read>), own: bool| {
                let mut t = k.to_string();
                for (j, x) in reads {
                    t.push_str(&if own && *j == i {
                        format!(" + {x}")
                    } else {
                        format!(" + work.p{j}.{x}")
                    });
                }
                if own && actual.is_some() {
                    t.push_str(" + z");
                }
                format!("({t}) mod 1000")
            };
            let of = |x: &'static str| text(&self.sums[&(i, x)], true);
            let (name, generic) = match actual {
                Some(_) => (format!("g{i}"), "  generic (z : integer);\n"),
                None => (format!("p{i}"), ""),
            };
            out.push(format!(
                "package {name} is\n{generic}  function f return integer;\n  constant c0 : integer \
                 := {};\n  constant c1 : integer := {};\n  constant d : integer;\nend package;\n",
                of("c0"),
                of("c1"),
            ));
            out.push(format!(
                "package body {name} is\n  function f return integer is\n  begin\n    return {};\n  \
                 end function;\n  constant d : integer := {};\nend package body;\n",
                of("f"),
                of("d"),
            ));
            if let Some(a) = actual {
                out.push(format!(
                    "package p{i} is new work.g{i} generic map (z => {});\n",
                    text(a, false)
                ));
            }
        }
        let mut top = "entity top is end entity;\narchitecture a of top is\n".to_owned();
        for (i, x) in self.sums.keys() {
            top.push_str(&format!("  constant v{i}{x} : integer := work.p{i}.{x};\n"));
        }
        out.push(top + "begin\nend architecture;\n");
        out
    }

    /// The value of a declaration, or None when it needs itself.
    fn value(&self, x: Read, open: &mut Vec<Read>) -> Option<usize> {
        if open.contains(&x) {
            return None;
        }
        open.push(x);
        let (k, reads) = &self.sums[&x];
        let add = |k: usize, reads: &[Read], open: &mut Vec<Read>| {
            let mut s = k;
            for r in reads {
                s += self.value(*r, open)?;
            }
            Some(s)
        };
        let all = add(*k, reads, open).and_then(|s| match &self.actuals[x.0] {
            Some((k, reads)) => Some(s + add(*k, reads, open)? % 1000),
            None => Some(s),
        });
        open.pop();
        all.map(|v| v % 1000)
    }
}

/// Library packages and instances that wait for each other through their
/// bodies: a constant has its value or none, never another, one that needs
/// itself has none, and where one has none a diagnostic says which read left
/// it so, and only then (LRM 4.8, 14.2, 14.4.1). The order of the units
/// decides nothing. `FUZZ_DESIGNS` sets the number of designs.
#[test]
fn packages_on_cycles_have_their_values_or_a_diagnostic() {
    let designs = std::env::var("FUZZ_DESIGNS").ok();
    let designs = designs.and_then(|s| s.parse().ok()).unwrap_or(150);
    let (mut whole, mut partly) = (0, 0);
    for seed in 1..=designs {
        let mut r = Rng::new(seed);
        let d = Cyclic::random(&mut r);
        let mut files = d.units();
        let (dump, found) = fresh(&files);
        let mut lacking = false;
        for x in d.sums.keys() {
            let name = format!("  constant v{}{} : ", x.0, x.1);
            let line = dump.lines().find_map(|l| l.strip_prefix(&name));
            let got = line.expect("a line for each constant");
            let want = d.value(*x, &mut Vec::new());
            lacking |= got == "?";
            assert!(
                got == "?" || want.is_some_and(|v| got == format!("integer = {v}")),
                "design {seed}: {name}{got}, not {want:?}\n{found:#?}\n{}",
                files.concat()
            );
        }
        assert_eq!(
            lacking,
            !found.is_empty(),
            "design {seed}: {found:#?}\n{dump}\n{}",
            files.concat()
        );
        if lacking {
            partly += 1;
        } else {
            whole += 1;
        }
        for i in (1..files.len()).rev() {
            files.swap(i, r.below(i + 1));
        }
        assert_eq!(fresh(&files).0, dump, "design {seed}, in another order");
    }
    assert!(whole * 5 > designs && partly * 5 > designs, "{whole} {partly}");
}
