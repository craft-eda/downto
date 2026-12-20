//! Deterministic token-level mutation of VHDL sources, shared by the
//! syntax and HIR robustness tests.
#![allow(dead_code)]
use downto::{Source, SourceId, lex};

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
