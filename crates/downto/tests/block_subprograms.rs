//! Random subprograms in the blocks of generate statements, with the value and
//! the errors of every call (LRM 1076-2008 5.2.1, 11.8, 14.5.3, 14.6).
//!
//! Each block of nested for generate statements declares subprograms whose
//! parameter, result and object subtypes end at a bound made of the generate
//! parameters, and calls them and those of the blocks around it. A value past
//! the bound of the block that declares the subprogram is an error there and
//! nowhere else. The generator works that out from the numbers alone.
use downto::SourceId;
use downto::api::{ElabRequest, Session};
use std::collections::BTreeSet;
use std::fmt::Write as _;

mod common;
use common::mutate::Rng;
use common::pool;

/// `at the outer parameter * i + at the inner one * j + c`.
#[derive(Clone, Copy, Debug)]
struct Linear {
    i: i64,
    j: i64,
    c: i64,
}

impl Linear {
    /// One that reads the parameters of the first `depth` statements.
    fn random(r: &mut Rng, depth: usize) -> Self {
        Self {
            i: r.below(3) as i64,
            j: if depth > 1 { r.below(3) as i64 } else { 0 },
            c: r.below(4) as i64,
        }
    }

    fn at(self, i: i64, j: i64) -> i64 {
        self.i * i + self.j * j + self.c
    }

    fn text(self) -> String {
        let j = if self.j == 0 { String::new() } else { format!("{} * j + ", self.j) };
        format!("{} * i + {j}{}", self.i, self.c)
    }
}

/// What the bound of a subprogram applies to.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Parameter,
    Default,
    Result,
    Object,
    Nested,
    Procedure,
    Length,
    Instance,
}

const KINDS: [Kind; 8] = [
    Kind::Parameter,
    Kind::Default,
    Kind::Result,
    Kind::Object,
    Kind::Nested,
    Kind::Procedure,
    Kind::Length,
    Kind::Instance,
];

#[derive(Clone, Copy, Debug)]
struct Subprogram {
    id: usize,
    kind: Kind,
    bound: Linear,
    /// The value of the default expression.
    default: Linear,
}

impl Subprogram {
    fn text(self) -> String {
        let (n, bound) = (self.id, self.bound.text());
        let own = format!("subtype s{n} is integer range 0 to {bound};\n");
        let plain = "is begin return x; end;";
        match self.kind {
            Kind::Parameter => {
                format!("{own}function f{n}(x : s{n}) return integer {plain}\n")
            }
            Kind::Default => format!(
                "{own}function f{n}(x : s{n} := {}) return integer {plain}\n",
                self.default.text()
            ),
            Kind::Result => format!("{own}function f{n}(x : integer) return s{n} {plain}\n"),
            Kind::Object => format!(
                "function f{n}(x : integer) return integer is\nsubtype s{n} is integer range 0 to \
                 {bound};\nvariable y : s{n} := x;\nbegin return y; end;\n"
            ),
            Kind::Nested => format!(
                "{own}function f{n}(x : integer) return integer is\nfunction g(x : s{n}) return s{n} \
                 {plain}\nbegin return g(x); end;\n"
            ),
            Kind::Procedure => format!(
                "{own}procedure p{n}(x : in integer; y : out s{n}) is begin y := x; end;\nfunction \
                 f{n}(x : integer) return integer is\nvariable y : integer;\nbegin p{n}(x, y); return \
                 y; end;\n"
            ),
            Kind::Length => format!(
                "subtype s{n} is bit_vector(1 to {bound});\nfunction g{n}(x : s{n}) return integer is \
                 begin return x'length; end;\nfunction f{n}(x : integer) return integer is\nvariable \
                 v : bit_vector(1 to x);\nbegin return g{n}(v); end;\n"
            ),
            Kind::Instance => format!(
                "package q{n} is new work.gp generic map (n => {bound});\nfunction f{n}(x : integer) \
                 return integer is begin return q{n}.f(x); end;\n"
            ),
        }
    }
}

struct Source {
    text: String,
    /// The line of each constant with its value in the dump, in order.
    values: Vec<(String, Option<i64>)>,
    /// The line of each call that fails, with the place and the message.
    errors: BTreeSet<(usize, String, String)>,
}

/// The body of a generate statement, in the order of its text.
struct Block {
    subprograms: Vec<Subprogram>,
    /// The subprogram each constant calls, with the actual, none for a default.
    calls: Vec<(usize, Subprogram, Option<Linear>, usize)>,
}

fn source(seed: u64) -> Source {
    let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut text = "entity top is\nend entity;\narchitecture rtl of top is\nbegin\n".to_owned();
    let (outer, inner) = (1 + r.below(4) as i64, 1 + r.below(3) as i64);
    let descends = r.below(2) == 0;
    let mut visible: Vec<Subprogram> = Vec::new();
    let mut blocks = Vec::new();
    let mut n = 0;
    for depth in 1..=2 {
        let (label, range) = match depth {
            1 if descends => ("g : for i", format!("{outer} downto 1")),
            1 => ("g : for i", format!("1 to {outer}")),
            _ => ("h : for j", format!("1 to {inner}")),
        };
        let _ = writeln!(text, "{label} in {range} generate");
        let mut subprograms = Vec::new();
        for _ in 0..1 + r.below(4) {
            n += 1;
            let s = Subprogram {
                id: n,
                kind: KINDS[r.below(KINDS.len())],
                bound: Linear::random(&mut r, depth),
                default: Linear::random(&mut r, depth),
            };
            text.push_str(&s.text());
            subprograms.push(s);
        }
        visible.extend(&subprograms);
        let mut calls = Vec::new();
        for _ in 0..2 + r.below(5) {
            n += 1;
            let s = visible[r.below(visible.len())];
            let actual = Linear::random(&mut r, depth);
            let given = !matches!(s.kind, Kind::Default) || r.below(2) == 0;
            let actual = given.then_some(actual);
            let list = actual.map_or(String::new(), |a| format!("({})", a.text()));
            let line = text.lines().count();
            let _ = writeln!(text, "constant c{n} : integer := f{}{list};", s.id);
            calls.push((n, s, actual, line));
        }
        text.push_str("begin\n");
        blocks.push(Block { subprograms, calls });
    }
    text.push_str("end generate;\nend generate;\nend architecture;\n");
    let mut out = Source {
        text,
        values: Vec::new(),
        errors: BTreeSet::new(),
    };
    let mut shared = BTreeSet::new();
    let mut read = |b: &Block, i: i64, j: i64, path: &str| {
        for (n, s, actual, line) in &b.calls {
            let (v, bound) = (actual.unwrap_or(s.default).at(i, j), s.bound.at(i, j));
            let fails = match s.kind {
                Kind::Length => v != bound,
                _ => v > bound,
            };
            out.values.push((format!("c{n}"), (!fails).then_some(v)));
            if fails {
                let what = match s.kind {
                    Kind::Length => format!("value of length {v} does not match the length {bound} of "),
                    _ => format!("value {v} is outside the range 0 to {bound} of "),
                };
                // Blocks that share a fault report it once, for the first.
                if shared.insert((*line, what.clone())) {
                    out.errors.insert((*line, format!("(in instance {path})"), what));
                }
            }
        }
    };
    let mut order: Vec<i64> = (1..=outer).collect();
    if descends {
        order.reverse();
    }
    for i in order {
        read(&blocks[0], i, 0, &format!(":top:g({i})"));
        for j in 1..=inner {
            read(&blocks[1], i, j, &format!(":top:g({i}):h({j})"));
        }
    }
    assert!(blocks.iter().all(|b| !b.subprograms.is_empty()));
    out
}

const PACKAGE: &str = "package gp is
  generic (n : integer);
  subtype s is integer range 0 to n;
  function f(x : s) return s;
end package;
package body gp is
  function f(x : s) return s is begin return x; end;
end package body;
";

fn results(s: &Session) -> [String; 2] {
    let e = s.elab(&ElabRequest::new("work", "top")).expect("root");
    let d = s.design(&ElabRequest::new("work", "top")).expect("root");
    [
        format!("{}{:#?}", downto::dump::elab(&e), e.diagnostics),
        format!("{}{:#?}", downto::dump::design(&d), d.diagnostics),
    ]
}

/// Every constant of every block has its value, and every block reports its own
/// values out of range and no other, in both orders of the files and in a
/// session that had another source before. `FUZZ_DESIGNS` sets the number of
/// sources for a larger run.
#[test]
fn subprograms_of_random_blocks() {
    let sources = std::env::var("FUZZ_DESIGNS").ok();
    let sources = sources.and_then(|s| s.parse().ok()).unwrap_or(120);
    let seeds: Vec<u64> = (1..=sources).collect();
    let parts: Vec<&[u64]> = seeds.chunks(30).collect();
    let found = pool::map(
        &parts,
        |c| format!("seeds from {}", c[0]),
        || (),
        |(), part| {
            let mut used = Session::default();
            used.set_file(SourceId(1), "gp.vhd", "work", PACKAGE);
            let (mut wrong, mut errors) = (Vec::new(), 0);
            for &seed in *part {
                let d = source(seed);
                errors += d.errors.len();
                let mut s = Session::default();
                s.set_file(SourceId(0), "t.vhd", "work", d.text.clone());
                s.set_file(SourceId(1), "gp.vhd", "work", PACKAGE);
                let e = s.elab(&ElabRequest::new("work", "top")).expect("root");
                let dump = downto::dump::elab(&e);
                let given: Vec<(String, Option<i64>)> = dump
                    .lines()
                    .filter_map(|l| l.trim().strip_prefix("constant c"))
                    .map(|l| {
                        let (name, value) = l.split_once(" : ").expect("a constant");
                        let value = value.strip_prefix("integer = ");
                        (format!("c{name}"), value.map(|v| v.parse().expect("an integer")))
                    })
                    .collect();
                if given != d.values {
                    wrong.push(format!("seed {seed}: {:?} in\n{dump}", d.values));
                }
                let mut left = d.errors.clone();
                for (_, x) in &e.diagnostics {
                    let line = d.text[..x.span.range.start].matches('\n').count();
                    let own = left
                        .iter()
                        .find(|(at, path, what)| {
                            *at == line && x.message.ends_with(path) && x.message.contains(what)
                        })
                        .cloned();
                    match own {
                        Some(o) => left.remove(&o),
                        None => {
                            wrong.push(format!("seed {seed}: line {line}: {}", x.message));
                            true
                        }
                    };
                }
                if !left.is_empty() {
                    wrong.push(format!("seed {seed}: not reported: {left:?}"));
                }
                if wrong.len() > 3 {
                    wrong.push(d.text);
                    break;
                }
                let first = results(&s);
                let mut s = Session::default();
                s.set_file(SourceId(1), "gp.vhd", "work", PACKAGE);
                s.set_file(SourceId(0), "t.vhd", "work", d.text.clone());
                assert_eq!(results(&s), first, "seed {seed} in the other order");
                used.set_file(SourceId(0), "t.vhd", "work", d.text.clone());
                assert_eq!(results(&used), first, "seed {seed} after another source");
            }
            (wrong, errors)
        },
    );
    let errors: usize = found.iter().map(|f| f.1).sum();
    let wrong: Vec<String> = found.into_iter().flat_map(|f| f.0).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(errors > seeds.len(), "{errors} errors");
}
