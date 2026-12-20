//! Lossless syntax tree properties: exact reprint, termination under
//! mutation, bounded nesting and agreement with incremental sessions.
use downto::syntax::{SyntaxElement, WalkEvent, dump};
use downto::{Kind, Parsed, Session, Source, SourceId, SyntaxKind, lex, parse};
use std::path::{Path, PathBuf};

fn parsed(text: &str) -> Parsed<'_> {
    parse(Source {
        id: SourceId(3),
        text,
    })
}

/// Every invariant that must hold for any input, valid or not.
fn check_invariants(text: &str) {
    let r = parsed(text);
    assert_eq!(r.tree.text(), text, "reprint differs for {text:?}");
    assert_eq!(r.tree.kind(), SyntaxKind::SourceFile);
    assert_eq!(r.tree.text_range(), 0..text.len());
    // Present tokens are exactly the lexer's tokens, in order.
    let present: Vec<_> = r
        .tree
        .tokens()
        .filter(|t| !t.is_missing())
        .map(|t| (t.kind(), t.text_range()))
        .collect();
    let lexed: Vec<_> = r
        .tokens
        .iter()
        .map(|t| (t.kind, t.span.range.clone()))
        .collect();
    assert_eq!(present, lexed, "token stream differs for {text:?}");
    // Children tile their parent without gaps or overlap.
    for node in r.tree.descendants() {
        let mut at = node.text_range().start;
        for child in node.children_with_tokens() {
            let range = child.text_range();
            assert_eq!(range.start, at, "gap in {node:?} for {text:?}");
            at = range.end;
        }
        assert_eq!(at, node.text_range().end, "{node:?} for {text:?}");
    }
    for d in &r.diagnostics {
        assert!(d.span.range.start <= d.span.range.end && d.span.range.end <= text.len());
        assert!(text.is_char_boundary(d.span.range.start));
    }
    assert!(r.missing.iter().all(|t| t.span.range.is_empty()));
    assert!(r.units.iter().all(|u| u.span.range.end <= text.len()));
    // Deterministic: a second parse prints the same dump.
    assert_eq!(dump(&r.tree), dump(&parsed(text).tree));
}

fn fixtures() -> Vec<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut out = Vec::new();
    let mut dirs = vec![root.join("lit"), root.join("fixtures")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "vhd") {
                let text = std::fs::read_to_string(&path).unwrap();
                out.push((path, text));
            }
        }
    }
    out.sort();
    assert!(out.len() > 100, "fixture corpus too small: {}", out.len());
    out
}

#[test]
fn every_fixture_reprints_exactly() {
    for (path, text) in fixtures() {
        let r = parsed(&text);
        assert_eq!(r.tree.text(), text, "{}", path.display());
        check_invariants(&text);
    }
}

#[test]
fn tree_fixtures_parse_without_unexpected_diagnostics() {
    // Positive tree fixtures run without `not`; they must be clean.
    for (path, text) in fixtures() {
        let tree_stage = path.components().any(|c| c.as_os_str() == "tree");
        if tree_stage && text.contains("-- RUN: downto tree") {
            let r = parsed(&text);
            assert!(
                r.diagnostics.is_empty(),
                "{}: {:?}",
                path.display(),
                r.diagnostics
            );
            // A clean parse also leaves no recovery nodes or markers.
            assert!(!r.tree.has_errors(), "{}", path.display());
        }
        // Fixtures that forbid recovery output in their dump must have none
        // anywhere, not only around the lines they match.
        let r = parsed(&text);
        let dumped = dump(&r.tree);
        if text.contains("-- CHECK-NOT: Error@") {
            assert!(!dumped.contains("Error@"), "{}", path.display());
        }
        if text.contains("-- CHECK-NOT: missing") {
            assert!(!dumped.contains(" missing\n"), "{}", path.display());
            assert!(!dumped.contains("Missing@"), "{}", path.display());
        }
    }
}

/// Small deterministic generator; no external crates.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

const FRAGMENTS: &[&str] = &[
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
fn mutations(text: &str, rng: &mut Rng, count: usize) -> Vec<String> {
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

#[test]
fn mutated_inputs_reprint_and_terminate() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut total = 0;
    for (_, text) in fixtures() {
        for m in mutations(&text, &mut rng, 30) {
            check_invariants(&m);
            total += 1;
        }
    }
    assert!(total >= 3000, "only {total} mutated inputs");
}

#[test]
fn every_prefix_of_a_design_reprints() {
    let text = include_str!("lit/tree/realistic_design.vhd");
    for end in (0..text.len())
        .filter(|&i| text.is_char_boundary(i))
        .step_by(7)
    {
        check_invariants(&text[..end]);
    }
}

/// Run `f` on a thread with a small stack to show recursion is bounded.
fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

fn codes(r: &Parsed<'_>) -> Vec<&'static str> {
    r.diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn nesting_limit_reports_instead_of_overflowing() {
    on_small_stack(|| {
        let deep = 20_000;
        let cases = [
            format!(
                "package p is constant c : t := {}1{}; end;",
                "(".repeat(deep),
                ")".repeat(deep)
            ),
            format!("package p is constant c : t := {}; end;", "f(".repeat(deep)),
            format!(
                "package p is constant c : t := {}1; end;",
                "- ".repeat(deep)
            ),
            format!(
                "package p is constant c : t := {}1; end;",
                "not ".repeat(deep)
            ),
            format!(
                "package p is constant c : t := 1{}; end;",
                " ** 2".repeat(deep)
            ),
            format!("package p is subtype s is {}r) t; end;", "(".repeat(deep)),
            format!("package p is subtype s is t{}; end;", "(open)".repeat(deep)),
            format!(
                "package p is {} end;",
                "function f return t is ".repeat(deep)
            ),
            format!("package p is {} end;", "package q is ".repeat(deep)),
            format!("package p is type t is {}; end;", "protected ".repeat(deep)),
            format!(
                "package p is constant c : t := {}; end;",
                "<<signal a(".repeat(deep)
            ),
        ];
        for text in &cases {
            let r = parsed(text);
            assert_eq!(r.tree.text(), *text);
            assert!(!r.diagnostics.is_empty());
            let _ = dump(&r.tree);
        }
        // Exactly 63 levels of grouping are accepted; one more is DT0104.
        let ok = format!(
            "package p is constant c : t := {}1{}; end;",
            "(".repeat(63),
            ")".repeat(63)
        );
        assert!(parsed(&ok).diagnostics.is_empty());
        let over = format!(
            "package p is constant c : t := {}1{}; end;",
            "(".repeat(64),
            ")".repeat(64)
        );
        let r = parsed(&over);
        assert_eq!(codes(&r), ["DT0104"]);
        assert_eq!(r.diagnostics[0].span.range, 94..95);
        assert_eq!(r.units.len(), 1);
    });
}

#[test]
fn long_operator_chains_stay_iterative() {
    on_small_stack(|| {
        let text = format!(
            "package p is constant c : integer := {}1; end;",
            "1 + ".repeat(100_000)
        );
        let r = parsed(&text);
        assert!(r.diagnostics.is_empty());
        assert_eq!(r.tree.text(), text);
        let copy = parsed(&text);
        assert_eq!(r.tree, copy.tree);
        let depth = r
            .tree
            .preorder()
            .fold((0usize, 0usize), |(d, max), e| match e {
                WalkEvent::Enter(SyntaxElement::Node(_)) => (d + 1, max.max(d + 1)),
                WalkEvent::Leave(_) => (d - 1, max),
                WalkEvent::Enter(_) => (d, max),
            })
            .1;
        assert!(depth > 100_000);
        assert_eq!(r.units[0].declarations.len(), 1);
        drop(r);
    });
}

#[test]
fn dump_of_extreme_nesting_stays_linear() {
    on_small_stack(|| {
        let levels = 70_000;
        let text = format!(
            "package p is constant c : t := a{}; constant d : t := x{}; end;",
            ".a".repeat(levels),
            "'b".repeat(levels)
        );
        let r = parsed(&text);
        assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
        let out = dump(&r.tree);
        // Indentation is capped, so every line stays short.
        let longest = out.lines().map(str::len).max().unwrap();
        assert!(longest < 200, "{longest}");
        assert!(out.lines().count() > 2 * levels);
        assert!(out.contains(&format!("[{levels}] SelectedName@")));
        assert!(out.contains("AttributeName@"));
        drop(r);
    });
}

#[test]
fn incremental_session_tree_matches_fresh_parse() {
    let mut s = Session::default();
    let id = SourceId(9);
    let base = include_str!("lit/tree/realistic_design.vhd");
    let mut rng = Rng(42);
    let mut edits = vec![base.to_owned()];
    edits.extend(mutations(base, &mut rng, 40));
    edits.push(base.to_owned());
    for text in edits {
        s.set_source(id, text.as_str());
        let snapshot = s.analyze(id).unwrap();
        let fresh = parse(Source { id, text: &text });
        assert_eq!(snapshot.tree(), &fresh.tree);
        assert_eq!(dump(snapshot.tree()), dump(&fresh.tree));
        assert_eq!(snapshot.diagnostics(), fresh.diagnostics);
        assert_eq!(snapshot.units(), fresh.units);
    }
}

#[test]
fn tree_queries_find_roles() {
    use downto::syntax::ast::{AstNode, BinaryExpr, SourceFile};
    let text = "package p is constant c : integer := a + b * c ** d; end;";
    let r = parsed(text);
    let file = SourceFile::cast(r.tree.clone()).unwrap();
    let unit = file.design_units().next().unwrap().library_unit().unwrap();
    assert_eq!(unit.name().unwrap().text(), "p");
    let top = r.tree.descendants().find_map(BinaryExpr::cast).unwrap();
    assert_eq!(top.op().unwrap().kind(), Kind::Plus);
    assert_eq!(top.lhs().unwrap().text(), "a");
    let rhs = BinaryExpr::cast(top.rhs().unwrap()).unwrap();
    assert_eq!(rhs.op().unwrap().kind(), Kind::Star);
    let power = BinaryExpr::cast(rhs.rhs().unwrap()).unwrap();
    assert_eq!(power.op().unwrap().kind(), Kind::Power);
    assert_eq!(power.syntax().text(), "c ** d");
}

/// Nested statement constructs: an opener with a body hole and its closer.
const NESTED: &[(&str, &str, &str)] = &[
    ("process begin ", "if c then ", "end if; "),
    ("process begin ", "loop ", "end loop; "),
    ("process begin ", "case s is when others => ", "end case; "),
    ("process begin ", "l: while c loop ", "end loop l; "),
    ("", "b: block begin ", "end block; "),
    ("", "g: for i in 0 to 1 generate ", "end generate; "),
    ("", "g: if c generate ", "end generate; "),
    ("", "g: case s generate when others => ", "end generate; "),
];

fn nested_design(prefix: &str, open: &str, close: &str, depth: usize) -> String {
    let inner = if prefix.is_empty() {
        "y <= a; "
    } else {
        "wait; "
    };
    let suffix = if prefix.is_empty() {
        ""
    } else {
        "end process; "
    };
    format!(
        "architecture a of e is begin {prefix}{}{inner}{}{suffix}end architecture a; entity next_one is end;",
        open.repeat(depth),
        close.repeat(depth)
    )
}

#[test]
fn nested_statements_within_the_limit_parse_cleanly() {
    on_small_stack(|| {
        for (prefix, open, close) in NESTED {
            let text = nested_design(prefix, open, close, 50);
            let r = parsed(&text);
            assert!(r.diagnostics.is_empty(), "{open}: {:?}", r.diagnostics);
            assert_eq!(r.units.len(), 2, "{open}");
        }
        let config = format!(
            "configuration c of e is {}{}end configuration;",
            "for b ".repeat(60),
            "end for; ".repeat(60)
        );
        assert!(parsed(&config).diagnostics.is_empty());
    });
}

#[test]
fn nested_statements_beyond_the_limit_report_once() {
    on_small_stack(|| {
        for (prefix, open, close) in NESTED {
            let text = nested_design(prefix, open, close, 20_000);
            let r = parsed(&text);
            assert_eq!(r.tree.text(), text);
            assert_eq!(codes(&r), ["DT0104"], "{open}");
            assert_eq!(r.units.len(), 2, "{open}");
            let _ = dump(&r.tree);
        }
        let config = format!(
            "configuration c of e is {}{}end configuration; entity next_one is end;",
            "for b ".repeat(20_000),
            "end for; ".repeat(20_000)
        );
        let r = parsed(&config);
        assert_eq!(codes(&r), ["DT0104"]);
        assert_eq!(r.units.len(), 2);
        // Unbalanced openers end at the next unit and still terminate.
        for (prefix, open, _) in NESTED {
            let text = format!(
                "architecture a of e is begin {prefix}{} entity next_one is end;",
                open.repeat(20_000)
            );
            let r = parsed(&text);
            assert_eq!(r.tree.text(), text);
            assert!(!r.diagnostics.is_empty());
            assert!(r.units.iter().any(|u| u.name == "next_one"), "{open}");
        }
    });
}

#[test]
fn statement_queries_find_roles() {
    use downto::syntax::ast::{
        AstNode, CaseStatement, ComponentInstantiation, IfStatement, ProcessStatement,
        assignment_target, statement_label,
    };
    let text = "architecture a of e is begin \
        p: postponed process (all) begin \
          if x then y <= '1'; elsif z then null; else v := 0; end if; \
          case? s is when \"1-\" => null; end case?; \
        end postponed process; \
        u: entity work.leaf(rtl) port map (a => b); \
        with s select q <= a when '0', b when others; \
        end;";
    let r = parsed(text);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    let process = r
        .tree
        .descendants()
        .find_map(ProcessStatement::cast)
        .unwrap();
    assert!(process.is_postponed());
    assert_eq!(process.label().unwrap().name().unwrap().text(), "p");
    assert!(process.sensitivity_list().unwrap().is_all());
    let branches: Vec<_> = r
        .tree
        .descendants()
        .find_map(IfStatement::cast)
        .unwrap()
        .branches()
        .collect();
    assert_eq!(branches.len(), 3);
    assert_eq!(branches[1].condition().unwrap().text(), "z");
    assert!(branches[2].condition().is_none());
    let first = branches[0]
        .statements()
        .unwrap()
        .statements()
        .next()
        .unwrap();
    assert_eq!(first.kind(), SyntaxKind::SimpleSignalAssignment);
    assert_eq!(assignment_target(&first).unwrap().text(), "y");
    let case = r.tree.descendants().find_map(CaseStatement::cast).unwrap();
    assert!(case.is_matching());
    assert_eq!(case.selector().unwrap().text(), "s");
    assert_eq!(case.alternatives().count(), 1);
    let inst = r
        .tree
        .descendants()
        .find_map(ComponentInstantiation::cast)
        .unwrap();
    let unit = inst.unit().unwrap();
    assert_eq!(unit.keyword(), Some(Kind::Entity));
    assert_eq!(unit.name().unwrap().text(), "work.leaf");
    assert_eq!(unit.architecture().unwrap().text(), "rtl");
    assert!(inst.port_map().is_some() && inst.generic_map().is_none());
    assert_eq!(
        statement_label(inst.syntax())
            .unwrap()
            .name()
            .unwrap()
            .text(),
        "u"
    );
    let selected = r
        .tree
        .descendants()
        .find(|n| n.kind() == SyntaxKind::ConcurrentSelectedSignalAssignment)
        .unwrap();
    assert_eq!(assignment_target(&selected).unwrap().text(), "q");
}

#[test]
fn statement_accessors_answer_only_for_their_kinds() {
    use downto::syntax::ast::{
        AstNode, BlockStatement, IfGenerateBranch, WaitStatement, assignment_target, is_statement,
        statement_label,
    };
    let text = "architecture a of e is begin \
        p: process begin \
          wait; \
          l1: x <= a; \
          y := b; \
          z(1) <= force in c; \
          z(1) <= release; \
          (q, r) := f(1); \
          with s select w <= a when '0', b when others; \
          if c then null; end if; \
          assert c report \"m\"; \
          proc(x); \
          for i in 0 to 1 loop next; end loop; \
          return; \
        end process; \
        b: block is generic (g : integer := 1); begin end block; \
        v <= a when c else b; \
        assert c; \
        cp(x); \
        u: c port map (a => b); \
        n: amb; \
        g: if alt: c generate end generate; \
        end;";
    let r = parsed(text);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    let mut targets = Vec::new();
    for node in r.tree.descendants() {
        let target = assignment_target(&node).map(|t| t.text().to_string());
        if !is_statement(node.kind()) {
            assert!(target.is_none(), "{:?}", node.kind());
            assert!(statement_label(&node).is_none(), "{:?}", node.kind());
            continue;
        }
        let assignment = format!("{:?}", node.kind()).contains("Assignment");
        assert_eq!(target.is_some(), assignment, "{:?}", node.kind());
        if let Some(t) = target {
            targets.push(t);
        }
    }
    assert_eq!(targets, ["x", "y", "z(1)", "z(1)", "(q, r)", "w", "v"]);
    let labels: Vec<_> = r
        .tree
        .descendants()
        .filter_map(|n| statement_label(&n))
        .map(|l| l.name().unwrap().text().to_string())
        .collect();
    assert_eq!(labels, ["p", "l1", "b", "u", "n", "g"]);
    let wait = r.tree.descendants().find_map(WaitStatement::cast).unwrap();
    assert!(wait.sensitivity_list().is_none() && wait.condition().is_none());
    assert!(wait.timeout().is_none());
    let block = r.tree.descendants().find_map(BlockStatement::cast).unwrap();
    assert!(block.guard().is_none() && block.header().is_some());
    let branch = r
        .tree
        .descendants()
        .find_map(IfGenerateBranch::cast)
        .unwrap();
    assert_eq!(branch.condition().unwrap().text(), "c");
    assert_eq!(
        branch.alternative_label().unwrap().name().unwrap().text(),
        "alt"
    );
}

/// Each stray `end` looks ahead for the open statement's own `end`; a run of
/// them must not rescan the rest of the file every time.
#[test]
fn stray_ends_stay_linear() {
    let mut text =
        String::from("entity e is end;\narchitecture a of e is begin process begin if c then\n");
    let strays = 100_000;
    text.push_str(&"end loop;\n".repeat(strays));
    text.push_str("end if; wait; end process; end;\n");
    let start = std::time::Instant::now();
    let r = parsed(&text);
    let elapsed = start.elapsed();
    assert_eq!(r.diagnostics.len(), strays);
    assert!(
        elapsed < std::time::Duration::from_secs(10),
        "{elapsed:?} for {strays} stray ends"
    );
}

/// The corpus of legal VHDL-2008 designs, validated by NVC and GHDL, lands in
/// `tests/corpus`. Every file must parse without a diagnostic and reprint.
#[test]
fn corpus_parses_cleanly_and_reprints() {
    use std::io::Write as _;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    if !root.is_dir() {
        let _ = writeln!(
            std::io::stderr(),
            "note: {} is absent; corpus gate skipped",
            root.display()
        );
        return;
    }
    let mut files = Vec::new();
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "vhd") {
                files.push(path);
            }
        }
    }
    files.sort();
    assert!(!files.is_empty(), "corpus directory holds no .vhd files");
    let mut failures = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).unwrap();
        let r = parsed(&text);
        if r.tree.text() != text {
            failures.push(format!("{}: reprint differs", path.display()));
        }
        for d in &r.diagnostics {
            failures.push(format!(
                "{}:{:?}: {} {}",
                path.display(),
                d.span.range,
                d.code,
                d.message
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} corpus files, {} problems:\n{}",
        files.len(),
        failures.len(),
        failures.join("\n")
    );
}
