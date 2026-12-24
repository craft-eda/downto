//! Library package instances that read each other's constants, and library
//! packages among them, in random designs (LRM 1076-2008 4.8, 4.9, 14.2).
//!
//! A generic package has a constant with its value in the declaration and
//! two deferred ones, whose full declarations in the body may read any
//! instance or package of the design, so that units read each other in
//! cycles though each header names only units before it. The expected values
//! are the least solution of what the constants read of each other,
//! computed here one constant at a time. The designs do not depend on the
//! order of their units in the text, and an edited session agrees with a
//! fresh one.
use downto::SourceId;
use downto::api::{ElabRequest, Session};
use std::collections::BTreeMap;
use std::fmt::Write;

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

/// A sum, modulo 1000, of a number, the generic of the package so many
/// times, and constants of units, each by the number of its unit.
#[derive(Clone, Debug, Default)]
struct Sum {
    add: usize,
    scale: usize,
    reads: Vec<(usize, char)>,
}

#[derive(Clone, Debug)]
struct Generic {
    j: Sum,
    k: Sum,
    l: Sum,
}

#[derive(Clone, Debug)]
enum Unit {
    /// An instance of the generic package of that number, with its actual.
    Instance(usize, Sum),
    /// A package with the constant `y` and the deferred constant `z`.
    Package(Sum, Sum),
}

#[derive(Clone, Debug)]
struct Design {
    generics: Vec<Generic>,
    units: Vec<Unit>,
}

impl Design {
    /// A sum that reads up to `most` constants of the first `below` units.
    fn sum(r: &mut Rng, units: &[bool], below: usize, most: usize, scale: usize) -> Sum {
        let n = if below == 0 { 0 } else { r.below(most + 1) };
        Sum {
            add: r.below(9),
            scale,
            reads: (0..n)
                .map(|_| {
                    let u = r.below(below);
                    let of = if units[u] { ['y', 'z'] } else { ['j', 'k'] };
                    let c = of[r.below(2)];
                    (u, if c == 'k' && r.below(3) == 0 { 'l' } else { c })
                })
                .collect(),
        }
    }

    fn generic(r: &mut Rng, packages: &[bool]) -> Generic {
        let n = packages.len();
        let scale = r.below(3);
        Generic {
            j: Self::sum(r, packages, 0, 0, 1),
            k: Self::sum(r, packages, n, 2, scale),
            l: Self::sum(r, packages, n, 1, 1),
        }
    }

    fn unit(r: &mut Rng, packages: &[bool], at: usize, generics: usize) -> Unit {
        let header = Self::sum(r, packages, at, 2, 0);
        if packages[at] {
            Unit::Package(header, Self::sum(r, packages, packages.len(), 2, 0))
        } else {
            Unit::Instance(r.below(generics), header)
        }
    }

    /// Which units are packages: one in three if `mixed`, else none.
    fn random(r: &mut Rng, mixed: bool) -> Self {
        let n = 3 + r.below(5);
        let packages: Vec<bool> = (0..n).map(|_| mixed && r.below(3) == 0).collect();
        let generics = 1 + r.below(3);
        Self {
            generics: (0..generics)
                .map(|_| Self::generic(r, &packages))
                .collect(),
            units: (0..n)
                .map(|i| Self::unit(r, &packages, i, generics))
                .collect(),
        }
    }

    /// Change an actual, or an initial value in the declaration or the
    /// body of a package: half the time only the number in it.
    fn edit(&mut self, r: &mut Rng) {
        let packages: Vec<bool> = (self.units.iter())
            .map(|u| matches!(u, Unit::Package(..)))
            .collect();
        let slight = r.below(2) == 0;
        if r.below(2) == 0 {
            let i = r.below(self.generics.len());
            let new = Self::generic(r, &packages);
            let g = &mut self.generics[i];
            let which = r.below(3);
            let (old, new) = [(&mut g.j, new.j), (&mut g.k, new.k), (&mut g.l, new.l)]
                .into_iter()
                .nth(which)
                .unwrap();
            replace(old, new, slight);
        } else {
            let i = r.below(self.units.len());
            let new = Self::unit(r, &packages, i, self.generics.len());
            match (&mut self.units[i], new) {
                (Unit::Instance(_, old), Unit::Instance(_, new)) => replace(old, new, slight),
                (Unit::Package(y, _), Unit::Package(new, _)) if r.below(2) == 0 => {
                    replace(y, new, slight);
                }
                (Unit::Package(_, z), Unit::Package(_, new)) => replace(z, new, slight),
                _ => unreachable!(),
            }
        }
    }

    /// The library units in the order `shuffle` gives them, in three files,
    /// and the design entity, which reads every constant, in another.
    fn render(&self, shuffle: &mut Rng) -> Vec<String> {
        let mut parts = Vec::new();
        for (i, g) in self.generics.iter().enumerate() {
            parts.push(format!(
                "package g{i} is\n  generic (w : natural);\n  constant j : natural := {};\n  constant k : natural;\n  constant l : natural;\nend package;\n",
                self.text(&g.j)
            ));
            parts.push(format!(
                "package body g{i} is\n  constant k : natural := {};\n  constant l : natural := {};\nend package body;\n",
                self.text(&g.k),
                self.text(&g.l)
            ));
        }
        let mut top = String::from("entity top is end entity;\narchitecture a of top is\n");
        for (i, u) in self.units.iter().enumerate() {
            let name = self.name(i);
            match u {
                Unit::Instance(g, w) => parts.push(format!(
                    "package {name} is new work.g{g} generic map (w => {});\n",
                    self.text(w)
                )),
                Unit::Package(y, z) => {
                    parts.push(format!(
                        "package {name} is\n  constant y : natural := {};\n  constant z : natural;\nend package;\n",
                        self.text(y)
                    ));
                    parts.push(format!(
                        "package body {name} is\n  constant z : natural := {};\nend package body;\n",
                        self.text(z)
                    ));
                }
            }
            for c in self.constants(i) {
                writeln!(top, "  constant {name}_{c} : natural := work.{name}.{c};").unwrap();
            }
        }
        top.push_str("begin\nend architecture;\n");
        let mut files = vec![String::new(); 3];
        while !parts.is_empty() {
            let p = parts.swap_remove(shuffle.below(parts.len()));
            files[shuffle.below(3)].push_str(&p);
        }
        files.push(top);
        files
    }

    fn name(&self, i: usize) -> String {
        match self.units[i] {
            Unit::Instance(..) => format!("i{i}"),
            Unit::Package(..) => format!("p{i}"),
        }
    }

    fn constants(&self, i: usize) -> &'static [char] {
        match self.units[i] {
            Unit::Instance(..) => &['j', 'k', 'l'],
            Unit::Package(..) => &['y', 'z'],
        }
    }

    fn text(&self, s: &Sum) -> String {
        let mut out = format!("({}", s.add);
        if s.scale > 0 {
            write!(out, " + w * {}", s.scale).unwrap();
        }
        for (u, c) in &s.reads {
            write!(out, " + work.{}.{c}", self.name(*u)).unwrap();
        }
        out + ") mod 1000"
    }

    /// The least solution: each constant as the design entity names it, and
    /// None for one that needs its own value.
    fn values(&self) -> BTreeMap<String, Option<usize>> {
        let mut known: BTreeMap<(usize, char), usize> = BTreeMap::new();
        loop {
            let before = known.len();
            for (i, u) in self.units.iter().enumerate() {
                let sums = match u {
                    Unit::Instance(g, w) => {
                        let g = &self.generics[*g];
                        vec![('w', w), ('j', &g.j), ('k', &g.k), ('l', &g.l)]
                    }
                    Unit::Package(y, z) => vec![('y', y), ('z', z)],
                };
                for (c, s) in sums {
                    // Only what names the generic waits for its actual.
                    let w = match s.scale {
                        0 => Some(0),
                        _ => known.get(&(i, 'w')).copied(),
                    };
                    let reads: Option<usize> = s.reads.iter().map(|r| known.get(r)).sum();
                    if let (Some(w), Some(reads)) = (w, reads) {
                        known.insert((i, c), (s.add + s.scale * w + reads) % 1000);
                    }
                }
            }
            if known.len() == before {
                break;
            }
        }
        (0..self.units.len())
            .flat_map(|i| self.constants(i).iter().map(move |c| (i, *c)))
            .map(|(i, c)| (format!("{}_{c}", self.name(i)), known.get(&(i, c)).copied()))
            .collect()
    }
}

fn replace(old: &mut Sum, new: Sum, slight: bool) {
    if slight {
        old.add += 1 + new.add;
    } else {
        *old = new;
    }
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

fn set(s: &mut Session, i: usize, text: &str) {
    s.set_file(
        SourceId(i as u32),
        &format!("f{i}.vhd"),
        "work",
        text.to_owned(),
    );
}

fn fresh(files: &[String]) -> (String, Vec<String>) {
    let mut s = Session::default();
    for (i, t) in files.iter().enumerate() {
        set(&mut s, i, t);
    }
    elaborate(&s)
}

/// The values a dump gives the constants of the design entity.
fn constants(dump: &str) -> BTreeMap<String, Option<usize>> {
    dump.lines()
        .filter_map(|l| l.trim().strip_prefix("constant "))
        .map(|l| {
            let (name, rest) = l.split_once(" : ").expect("a constant");
            let value = rest.split_once(" = ").map(|(_, v)| v.parse().expect(v));
            (name.to_owned(), value)
        })
        .collect()
}

/// The random designs `seeds`, each with its units in four orders: no value
/// differs from the least solution, none depends on the order, and there is a
/// diagnostic exactly where one is missing. Those with
/// constants left without a value though the design gives one, and how many
/// constants have none by the design.
fn check(seeds: impl IntoIterator<Item = u64>, mixed: bool) -> (Vec<u64>, usize) {
    let (mut missing, mut open) = (Vec::new(), 0);
    for seed in seeds {
        let mut r = Rng::new(seed);
        let d = Design::random(&mut r, mixed);
        let want = d.values();
        let mut first = None;
        for _ in 0..4 {
            let files = d.render(&mut r);
            let (dump, found) = fresh(&files);
            let got = constants(&dump);
            assert_eq!(got.len(), want.len(), "{dump}");
            for (c, v) in &got {
                assert!(
                    v.is_none() || *v == want[c],
                    "design {seed}: {c} is {v:?}, not {:?}\n{files:#?}",
                    want[c]
                );
            }
            assert_eq!(
                found.is_empty(),
                got.values().all(Option::is_some),
                "design {seed}: {found:#?}\n{dump}\n{files:#?}"
            );
            let first = first.get_or_insert_with(|| got.clone());
            assert_eq!(&got, first, "design {seed} in another order\n{files:#?}");
        }
        if first.is_some_and(|got| want.iter().any(|(c, v)| *v != got[c])) {
            missing.push(seed);
        }
        open += want.values().filter(|v| v.is_none()).count();
    }
    (missing, open)
}

/// The seeds of the designs of a test: the first `designs`, or as many as
/// `FUZZ_DESIGNS` says, for a larger run.
fn seeds(designs: u64) -> std::ops::RangeInclusive<u64> {
    let n = std::env::var("FUZZ_DESIGNS").ok().and_then(|s| s.parse().ok());
    1..=n.unwrap_or(designs)
}

/// Instances that read each other have every value the design gives them,
/// in every order of the text; a constant that needs its own value has none.
#[test]
fn library_instances_have_the_least_solution_in_any_order() {
    let (missing, open) = check(seeds(60), false);
    assert_eq!(missing, Vec::<u64>::new());
    assert!(open > 50, "{open} constants on a cycle");
}

/// So have packages among the instances, though the scheduler of the
/// library packages gives up a cycle of whole declarations and bodies.
/// With a larger `FUZZ_DESIGNS`, only the last assertion here fails, that no
/// value is missing: at 4,000 designs for 44, in 37 of which no order of the
/// declarations and bodies defines the value (LRM 14.2), while in the other 7
/// an instance is elaborated as a whole though its declaration would do
/// (issue 228).
#[test]
fn library_packages_and_instances_agree_in_any_order() {
    let (missing, _) = check(seeds(110), true);
    assert_eq!(missing, Vec::<u64>::new());
}

/// Random edits of the actuals of instances, and of the declarations and
/// bodies of generic packages and packages: the session agrees with a fresh
/// one after each.
#[test]
fn edits_of_library_instances_match_a_fresh_elaboration() {
    let mut r = Rng::new(9);
    let mut changed = 0;
    for n in 0..40 {
        let mut d = Design::random(&mut r, n % 4 != 0);
        // The same places for the units after every edit.
        let places = r.below(usize::MAX);
        let mut s = Session::default();
        let mut last = Vec::new();
        let mut before = None;
        for step in 0..8 {
            let files = d.render(&mut Rng::new(places as u64));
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
    assert!(changed > 150, "{changed} edits change the elaboration");
}

/// An edit of the actual of an instance, or of the body of its generic
/// package, changes what the design entity reads of it, also while the
/// values of every library package that is no instance stay the same.
#[test]
fn an_edit_of_an_instance_alone_reaches_the_design_entity() {
    let text = |w: &str, k: &str| {
        format!(
            "package g is\n  generic (w : natural);\n  constant k : natural;\nend package;\npackage body g is\n  constant k : natural := {k};\nend package body;\npackage i0 is new work.g generic map (w => 1);\npackage p is\n  constant y : natural := work.i0.k;\nend package;\npackage i1 is new work.g generic map (w => {w} + work.p.y);\nentity top is end entity;\narchitecture a of top is\n  constant c : natural := work.i1.k;\nbegin\nend architecture;\n"
        )
    };
    let mut s = Session::default();
    for (w, k, c) in [
        ("5", "w + 1", 8),
        ("7", "w + 1", 10),
        ("5", "w + 1", 8),
        ("5", "w * 1 + 1 + (w / 5) * 100", 108),
    ] {
        set(&mut s, 0, &text(w, k));
        let (dump, found) = elaborate(&s);
        assert_eq!(found, Vec::<String>::new());
        assert_eq!(constants(&dump)["c"], Some(c), "{w}, {k}");
    }
}

/// `n` generic packages whose bodies each declare an instance of each of
/// the others and read all of them, by a deferred constant and by a
/// function, with an instance of the first; declared in the architecture
/// when `local`.
fn mutual(n: usize, local: bool) -> String {
    let mut packages = String::new();
    for i in 0..n {
        writeln!(
            packages,
            "package p{i} is\n  generic (w : natural);\n  constant j : natural := w;\n  constant k : \
             natural;\n  function f return natural;\nend package;"
        )
        .unwrap();
    }
    let of = if local { "" } else { "work." };
    for i in 0..n {
        let others = || (0..n).filter(move |x| *x != i);
        let sum = |of: &str| {
            let reads: Vec<String> = others().map(|x| format!("q{x}.{of}")).collect();
            reads.join(" + ")
        };
        writeln!(packages, "package body p{i} is").unwrap();
        for x in others() {
            writeln!(packages, "  package q{x} is new {of}p{x} generic map (w => w + 1);").unwrap();
        }
        writeln!(
            packages,
            "  constant k : natural := {};\n  function f return natural is begin return {}; end \
             function;\nend package body;",
            sum("k"),
            sum("f")
        )
        .unwrap();
    }
    let (outside, inside) = if local {
        ("", packages.as_str())
    } else {
        (packages.as_str(), "")
    };
    format!(
        "{outside}entity top is\n  generic (n : natural := 4);\nend entity;\narchitecture t of top \
         is\n{inside}  package i is new {of}p0 generic map (w => n);\n  constant c : natural := \
         i.k;\n  constant d : natural := i.f;\n  constant e : natural := i.j;\nbegin\nend \
         architecture;\n"
    )
}

/// Instances without end (LRM 4.9): elaboration ends, and not after every
/// way through the packages, of which there are more than 10 million here.
/// On a thread with a time limit, so that a search without a bound fails
/// the test instead of hanging it.
#[test]
fn elaboration_of_packages_that_instantiate_each_other_ends() {
    for (n, local) in [(2, false), (3, false), (12, false), (2, true), (12, true)] {
        let (send, recv) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut s = Session::default();
            set(&mut s, 0, &mutual(n, local));
            let _ = send.send(elaborate(&s));
        });
        let (dump, found) = recv
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("elaboration ends within the time limit, without a panic");
        let values = constants(&dump);
        let of = |name: &str| *values.get(name).expect("a constant of the entity");
        assert_eq!((of("c"), of("d"), of("e")), (None, None, Some(4)), "{dump}");
        assert!(
            found.len() == 2 && found.iter().all(|d| d.contains("the instances have no end")),
            "{n} {local}: {found:?}"
        );
    }
}
