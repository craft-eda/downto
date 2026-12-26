//! Deterministic token-level mutation of VHDL sources, shared by the
//! syntax and HIR robustness tests.
#![allow(dead_code)]
use super::pool;
use downto::{Kind, Source, SourceId, lex};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

/// Small deterministic generator; no external crates.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

pub const FRAGMENTS: &[&str] = &[
    "end",
    "begin",
    "is",
    ";",
    "(",
    ")",
    "=>",
    ",",
    "process",
    "if",
    "then",
    "generate",
    "loop",
    "function",
    "procedure",
    "package",
    "body",
    "entity",
    "architecture",
    "of",
    "type",
    "record",
    "units",
    "protected",
    "<<",
    ">>",
    "'",
    "\"",
    "--",
    "/*",
    "range",
    "<>",
    "others",
    "new",
    "component",
    "case",
    "when",
    "for",
    "else",
    "elsif",
    "library",
    "use",
    "all",
    ".",
    ":=",
    "signal",
    "x",
    "1",
    "**",
    "and",
    "or",
    "??",
    "[",
    "]",
    "@",
    "^",
    "\\",
    "#",
    "`",
    "wait",
    "<=",
    "block",
    "with",
    "select",
    "?",
    "postponed",
    "configuration",
    "assert",
    "{",
    "}",
    "|",
    "force",
    "release",
    "unaffected",
    "guarded",
    "port map (",
    "generic map (",
    "end for;",
    "end generate;",
    "end process;",
    "label :",
];

/// Token-level mutations of `text`: truncation, deletion, duplication,
/// swapping, shuffling and insertion of fragments.
pub fn mutations(text: &str, rng: &mut Rng, count: usize) -> Vec<String> {
    let tokens: Vec<&str> = lex(Source {
        id: SourceId(0),
        text,
    })
    .tokens
    .iter()
    .map(|t| &text[t.span.range.clone()])
    .collect();
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let mut t: Vec<&str> = tokens.clone();
        let n = t.len().max(1);
        match rng.below(6) {
            0 => t.truncate(rng.below(n)),
            1 => {
                for _ in 0..=rng.below(4) {
                    if !t.is_empty() {
                        let i = rng.below(t.len());
                        t.remove(i);
                    }
                }
            }
            2 => {
                let i = rng.below(n);
                let j = (i + rng.below(8)).min(t.len());
                let copy: Vec<_> = t.get(i..j).unwrap_or(&[]).to_vec();
                for (k, s) in copy.into_iter().enumerate() {
                    t.insert(j + k, s);
                }
            }
            3 => {
                if t.len() > 1 {
                    let i = rng.below(t.len() - 1);
                    t.swap(i, i + 1);
                }
            }
            4 => {
                // Shuffle a window of significant tokens.
                let i = rng.below(n);
                let j = (i + 2 + rng.below(10)).min(t.len());
                for k in (i + 1..j).rev() {
                    let r = i + rng.below(k - i + 1);
                    t.swap(k, r);
                }
            }
            _ => {
                for _ in 0..=rng.below(3) {
                    let i = rng.below(t.len() + 1);
                    t.insert(i, FRAGMENTS[rng.below(FRAGMENTS.len())]);
                    t.insert(i, " ");
                }
            }
        }
        out.push(t.concat());
    }
    out
}

/// Mutations of `text` that put one name or literal of it in the place of
/// another, once or twice: most still parse, and are wrong in their meaning.
pub fn renamings(text: &str, rng: &mut Rng, count: usize) -> Vec<String> {
    let lexed = lex(Source {
        id: SourceId(0),
        text,
    });
    let places: Vec<_> = lexed
        .tokens
        .iter()
        .filter(|t| (Kind::Identifier..=Kind::BitStringLiteral).contains(&t.kind))
        .map(|t| t.span.range.clone())
        .collect();
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let mut m = text.to_owned();
        let mut at: Vec<usize> = (0..=rng.below(2))
            .map(|_| rng.below(places.len()))
            .collect();
        at.sort_unstable();
        at.dedup();
        for i in at.into_iter().rev() {
            let from = places.get(rng.below(places.len())).cloned();
            if let (Some(to), Some(from)) = (places.get(i), from) {
                m.replace_range(to.clone(), &text[from]);
            }
        }
        out.push(m);
    }
    out
}

/// Run `check` on `per_input` mutations of every input, drawn from one
/// generator seeded with `seed` in input order, as a sequential loop over
/// one state would, on the workers of the pool. The inputs are split into
/// runs; each run starts from a new state from `init` that has checked the
/// last mutation of the input before the run first, so every mutation is
/// checked right after the same one as in the sequential loop. A panic
/// names the input and the mutation. Returns the number of mutations
/// checked and the time the slowest took.
pub fn each_mutation<S>(
    inputs: &[String],
    seed: u64,
    per_input: usize,
    init: impl Fn() -> S + Sync,
    check: impl Fn(&mut S, &str) + Sync,
) -> (usize, Duration) {
    each_mutation_by(mutations, inputs, seed, per_input, init, check)
}

/// [`each_mutation`] with the mutations that `make` gives.
pub fn each_mutation_by<S>(
    make: impl Fn(&str, &mut Rng, usize) -> Vec<String> + Sync,
    inputs: &[String],
    seed: u64,
    per_input: usize,
    init: impl Fn() -> S + Sync,
    check: impl Fn(&mut S, &str) + Sync,
) -> (usize, Duration) {
    // The generator's state at the start of each input.
    let mut rng = Rng(seed);
    let starts: Vec<u64> = inputs
        .iter()
        .map(|text| {
            let start = rng.0;
            make(text, &mut rng, per_input);
            start
        })
        .collect();
    let of = |k: usize| make(&inputs[k], &mut Rng(starts[k]), per_input);
    let runs = pool::chunks(inputs.len(), 4 * pool::workers());
    let done = pool::map(
        &runs,
        |r| format!("mutations of inputs {r:?}"),
        || (),
        |_, run| {
            let mut state = init();
            if let Some(last) = run.start.checked_sub(1).and_then(|k| of(k).pop()) {
                check(&mut state, &last);
            }
            let (mut total, mut slowest) = (0, Duration::ZERO);
            for k in run.clone() {
                for (j, m) in of(k).iter().enumerate() {
                    let start = Instant::now();
                    if let Err(payload) = catch_unwind(AssertUnwindSafe(|| check(&mut state, m))) {
                        let message = payload
                            .downcast_ref::<&str>()
                            .map(|s| s.to_string())
                            .or_else(|| payload.downcast_ref::<String>().cloned())
                            .unwrap_or_default();
                        panic!("input {k}, mutation {j}: {message}\n{m}");
                    }
                    slowest = slowest.max(start.elapsed());
                    total += 1;
                }
            }
            (total, slowest)
        },
    );
    done.into_iter()
        .fold((0, Duration::ZERO), |(n, s), (m, t)| (n + m, s.max(t)))
}
