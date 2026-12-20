//! Stray-end lookahead: a token-read count that must stay linear, and a
//! differential check of the table against the direct forward scan it
//! replaces, over mutated fixtures and corpus designs.
use super::{UNIT_CLOSERS, closed_construct};
use crate::parser::core::{Parser, steps};
use crate::{Kind, Source, SourceId, parse};
use std::cell::Cell;
use std::path::Path;

thread_local! {
    static CHECK: Cell<bool> = const { Cell::new(false) };
    static CHECKED: Cell<usize> = const { Cell::new(0) };
}

/// The forward scan that the table replaces, kept as the reference.
fn scan(p: &Parser<'_>, own: Kind) -> bool {
    let mut n = 2;
    while let Some(k) = p.nth(n) {
        if k == Kind::Library {
            return false;
        }
        if k == Kind::End {
            let next = p.nth(n + 1);
            if closed_construct(next) == Some(own) {
                return true;
            }
            if next.is_some_and(|k| UNIT_CLOSERS.contains(&k))
                || closed_construct(next).is_some_and(|k| p.open.contains(&k))
            {
                return false;
            }
        }
        n += 1;
    }
    false
}

pub(super) fn check_against_scan(p: &Parser<'_>, own: Kind, answer: bool) {
    if CHECK.with(Cell::get) {
        assert_eq!(answer, scan(p, own), "at token {}", p.position());
        CHECKED.with(|c| c.set(c.get() + 1));
    }
}

/// Parse `text` and count its diagnostics, failing as soon as the parser
/// reads more than `budget` tokens.
fn steps_for(text: &str, budget: usize) -> usize {
    let (r, _) = steps::measure(budget, || {
        parse(Source {
            id: SourceId(1),
            text,
        })
    });
    r.diagnostics.len()
}

/// A process holding an open `if` and `n` copies of `body`.
fn in_process(body: &str, n: usize) -> String {
    format!(
        "entity e is end;\narchitecture a of e is begin process begin if c then\n{}end if; wait; end process; end;\n",
        body.repeat(n)
    )
}

/// Token reads allowed per input byte.
const STEPS_PER_BYTE: usize = 4;

#[test]
fn stray_end_lookahead_is_linear() {
    let n = 100_000;
    let shapes = [
        // Runs of stray ends.
        in_process("end loop;\n", n),
        // A nested construct between stray ends (issue 37).
        in_process("loop end case; end loop; end case;\n", n),
        // Alternating nested constructs of several kinds.
        in_process(
            "case x is when others => end loop; end case; for i in 0 to 1 loop end block; end loop;\n",
            n / 2,
        ),
        // Generates holding stray ends, in an architecture.
        format!(
            "entity e is end;\narchitecture a of e is begin\n{}end;\n",
            "g: for i in 0 to 1 generate end loop; end case; end generate;\n".repeat(n / 2)
        ),
        // Extra ends before generate alternatives, and long runs of them.
            format!(
                "entity e is end;\narchitecture a of e is begin\n{}end;\n",
                "g: if c generate end; end; elsif d generate end; end x; else generate end; end generate;\n".repeat(n / 2)
            ),
            format!(
                "entity e is end;\narchitecture a of e is begin\n{}end;\n",
                "g: case x generate when 0 => end; end; when others => end; end; end generate;\n".repeat(n / 2)
            ),
            format!(
                "entity e is end;\narchitecture a of e is begin\ng: if c generate\n{}elsif d generate end generate; end;\n",
                "end;\n".repeat(n)
            ),
            format!(
                "entity e is end;\narchitecture a of e is begin\ng: if c generate\n{}x <= y; end generate; end;\n",
                "end;\n".repeat(n)
            ),
        // Configurations holding stray statement ends.
        format!(
            "configuration c of e is for rtl\n{}end for; end;\n",
            "for g(1) end loop; end for;\n".repeat(n / 2)
        ),
    ];
    for text in &shapes {
        // Every token read counts, so any lookahead that rescans the input
        // exceeds this budget. These shapes take under 2.3 reads per byte.
        assert!(steps_for(text, STEPS_PER_BYTE * text.len()) > 0);
    }
}

/// Deterministic xorshift generator.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
}

const FRAGMENTS: &[&str] = &[
    "end loop;",
    "end if;",
    "end case;",
    "end case?;",
    "end generate;",
    "end for;",
    "end;",
    "end x;",
    "end block;",
    "end process;",
    "end postponed process;",
    "loop",
    "if c then",
    "case x is when others =>",
    "process begin",
    "b: block begin",
    "g: for i in 0 to 1 generate",
    "g: if c generate",
    "for rtl",
    "for all : c use entity work.e;",
    "begin",
    "library ieee;",
    "end architecture;",
    "end entity;",
    "end function;",
    "wait;",
    "s <= a;",
    "while c loop",
];

fn mutate(text: &str, rng: &mut Rng) -> String {
    let mut words: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    for _ in 0..1 + rng.next() % 6 {
        if words.is_empty() {
            break;
        }
        let i = rng.next() % words.len();
        match rng.next() % 6 {
            0 => {
                let end = (i + 1 + rng.next() % 8).min(words.len());
                words.drain(i..end);
            }
            1 => {
                let end = (i + 1 + rng.next() % 8).min(words.len());
                let copy: Vec<&str> = words[i..end].to_vec();
                let at = rng.next() % (words.len() + 1);
                words.splice(at..at, copy);
            }
            2 => {
                let j = rng.next() % words.len();
                words.swap(i, j);
            }
            _ => {
                let f = FRAGMENTS[rng.next() % FRAGMENTS.len()];
                words.insert(i, f);
                words.insert(i + 1, " ");
            }
        }
    }
    words.concat()
}

/// Random fragments inside an architecture, a process or a configuration.
fn soup(rng: &mut Rng) -> String {
    const OPENINGS: &[&str] = &[
        "entity e is end;\narchitecture a of e is begin ",
        "entity e is end;\narchitecture a of e is begin p: process begin if c then ",
        "entity e is end;\narchitecture a of e is begin g: for i in 0 to 1 generate ",
        "configuration c of e is for rtl ",
        "package body p is procedure q is begin loop ",
    ];
    let mut text = String::from(OPENINGS[rng.next() % OPENINGS.len()]);
    for _ in 0..5 + rng.next() % 40 {
        text.push_str(FRAGMENTS[rng.next() % FRAGMENTS.len()]);
        text.push(' ');
    }
    text
}

fn designs() -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "vhd")
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                out.push(text);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut out = Vec::new();
    for dir in ["lit/tree", "lit/parse", "fixtures", "corpus"] {
        walk(&root.join(dir), &mut out);
    }
    out
}

/// The table answers every stray-end query exactly as the forward scan does,
/// so trees and diagnostics are unchanged. `DOWNTO_STRAY_END_CASES` raises
/// the number of mutated inputs.
#[test]
fn stray_end_table_matches_forward_scan() {
    let cases: usize = std::env::var("DOWNTO_STRAY_END_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4_000);
    let designs = designs();
    assert!(designs.len() > 100, "{} designs", designs.len());
    CHECK.with(|c| c.set(true));
    CHECKED.with(|c| c.set(0));
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for text in &designs {
        steps_for(text, usize::MAX);
    }
    for i in 0..cases {
        // Half mutate real designs, half are random statement soups that
        // always hold open constructs.
        let text = if i % 2 == 0 {
            mutate(&designs[i / 2 % designs.len()], &mut rng)
        } else {
            soup(&mut rng)
        };
        steps_for(&text, usize::MAX);
    }
    CHECK.with(|c| c.set(false));
    let checked = CHECKED.with(Cell::get);
    eprintln!("{checked} stray-end queries matched the scan over {cases} mutated inputs");
    assert!(checked > cases / 4, "only {checked} stray-end queries");
}
