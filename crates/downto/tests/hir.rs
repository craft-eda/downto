//! Native tests of HIR lowering: source-map totality over the corpus, item
//! tree stability under body and trivia edits, incremental agreement with
//! fresh sessions, robustness under mutation and determinism.
use downto::api::{HirBody, HirReport, Session};
use downto::hir::SourceMap;
use downto::{Kind, Source, SourceId, SyntaxKind, SyntaxNode, dump, parse};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

mod common;
use common::corpus::{Design, designs};
use common::mutate::{Rng, mutations};
use common::pool;

type K = SyntaxKind;
type Key = (usize, usize, SyntaxKind);

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

fn design_session(design: &Design) -> Session {
    let files: Vec<_> = design
        .files
        .iter()
        .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
        .collect();
    session(&files)
}

fn tree(text: &str) -> SyntaxNode {
    parse(Source {
        id: SourceId(0),
        text,
    })
    .tree
}

/// Every source map of a report, by file.
fn maps(report: &HirReport) -> BTreeMap<SourceId, Vec<Arc<SourceMap>>> {
    fn walk(body: &HirBody, out: &mut Vec<Arc<SourceMap>>) {
        out.push(body.map.clone());
        for nested in &body.nested {
            walk(nested, out);
        }
    }
    let mut out: BTreeMap<SourceId, Vec<_>> = BTreeMap::new();
    for unit in &report.units {
        let maps = out.entry(unit.file).or_default();
        maps.push(unit.map.clone());
        for body in &unit.bodies {
            walk(body, maps);
        }
    }
    out
}

const EXPRESSIONS: &[SyntaxKind] = &[
    K::Literal,
    K::PhysicalLiteral,
    K::SimpleName,
    K::OperatorSymbol,
    K::SelectedName,
    K::AttributeName,
    K::Application,
    K::QualifiedExpr,
    K::ExternalName,
    K::ParenExpr,
    K::Aggregate,
    K::Allocator,
    K::PrefixExpr,
    K::BinaryExpr,
    K::RangeExpr,
    K::SubtypeIndication,
];

const STATEMENTS: &[SyntaxKind] = &[
    K::WaitStatement,
    K::AssertionStatement,
    K::ReportStatement,
    K::SimpleSignalAssignment,
    K::ConditionalSignalAssignment,
    K::SelectedSignalAssignment,
    K::SimpleForceAssignment,
    K::ConditionalForceAssignment,
    K::SelectedForceAssignment,
    K::SimpleReleaseAssignment,
    K::SimpleVariableAssignment,
    K::ConditionalVariableAssignment,
    K::SelectedVariableAssignment,
    K::ProcedureCallStatement,
    K::IfStatement,
    K::CaseStatement,
    K::LoopStatement,
    K::NextStatement,
    K::ExitStatement,
    K::ReturnStatement,
    K::NullStatement,
    K::BlockStatement,
    K::ProcessStatement,
    K::ConcurrentProcedureCall,
    K::ConcurrentAssertion,
    K::ConcurrentSimpleSignalAssignment,
    K::ConcurrentConditionalSignalAssignment,
    K::ConcurrentSelectedSignalAssignment,
    K::ComponentInstantiation,
    K::AmbiguousInstantiationOrCall,
    K::ForGenerate,
    K::IfGenerate,
    K::CaseGenerate,
    K::PslDirective,
];

/// Whether `node` is a name that is not an expression: a part of a context
/// clause, a unit's own or its entity's name, an entity name list, a block
/// specification, a statement label reference or a record element name.
fn exempt(node: &SyntaxNode) -> bool {
    let parent = node.parent();
    let Some(parent) = parent else { return true };
    let is_first = parent
        .children()
        .next()
        .is_some_and(|c| c.text_range() == node.text_range() && c.kind() == node.kind());
    match parent.kind() {
        K::ArchitectureBody | K::ConfigurationDeclaration if node.kind() != K::DefiningName => {
            return true;
        }
        K::AttributeSpecification if is_first => return true,
        K::InstantiationList | K::EntityNameList => return true,
        K::BlockSpecification if is_first => return true,
        K::NextStatement | K::ExitStatement => {
            // The loop label directly follows the keyword.
            let before = parent
                .children_with_tokens()
                .take_while(|e| e.text_range().start < node.text_range().start)
                .filter_map(|e| e.into_token())
                .filter(|t| !t.kind().is_trivia())
                .last();
            if before.is_some_and(|t| matches!(t.kind(), Kind::Next | Kind::Exit)) {
                return true;
            }
        }
        K::RecordElementResolution | K::RecordElementConstraint if is_first => return true,
        K::EntityAspect | K::InstantiatedUnit if node.kind() == K::SimpleName && !is_first => {
            return true;
        }
        _ => {}
    }
    // Nodes inside error recovery, PSL, verification units and context
    // clauses, and names inside an exempt name.
    if EXPRESSIONS.contains(&parent.kind()) && exempt(&parent) {
        return true;
    }
    parent.ancestors().any(|a| {
        matches!(
            a.kind(),
            K::Error
                | K::PslDirective
                | K::VerificationUnit
                | K::UseClause
                | K::LibraryClause
                | K::ContextReference
        )
    })
}

/// Checks that every expression and statement node of `text` maps to
/// exactly one id across the given maps, and every mapped key is a node.
fn check_totality(
    name: &str,
    text: &str,
    units: &[std::ops::Range<usize>],
    maps: &[Arc<SourceMap>],
    failures: &mut Vec<String>,
) {
    let root = tree(text);
    let mut exprs: BTreeMap<Key, usize> = BTreeMap::new();
    let mut stmts: BTreeMap<Key, usize> = BTreeMap::new();
    for map in maps {
        if map.expr_of.len() != map.exprs.iter().flatten().count() {
            failures.push(format!("{name}: a node is mapped twice within one map"));
        }
        for (&key, &id) in &map.expr_of {
            assert_eq!(map.expr_node(id), Some(key));
            *exprs.entry(key).or_default() += 1;
        }
        for (&key, &id) in &map.stmt_of {
            assert_eq!(map.stmt_node(id), Some(key));
            *stmts.entry(key).or_default() += 1;
        }
    }
    let mut seen = BTreeSet::new();
    for node in root.descendants() {
        let r = node.text_range();
        let key = (r.start, r.end, node.kind());
        let (counts, what) = if EXPRESSIONS.contains(&node.kind()) {
            (&exprs, "expression")
        } else if STATEMENTS.contains(&node.kind()) {
            (&stmts, "statement")
        } else {
            continue;
        };
        seen.insert(key);
        if !units.iter().any(|u| u.start <= r.start && r.end <= u.end) {
            continue;
        }
        let count = counts.get(&key).copied().unwrap_or(0);
        let expected = usize::from(!exempt(&node));
        if count != expected {
            let parent = node.parent().map(|p| p.kind());
            failures.push(format!(
                "{name}: {what} {:?} {r:?} in {parent:?} {:?} mapped {count} times",
                node.kind(),
                &text[r.clone()]
            ));
        }
    }
    for key in exprs.keys().chain(stmts.keys()) {
        if !seen.contains(key) {
            failures.push(format!("{name}: {key:?} maps no node"));
        }
    }
}

/// Every expression and statement node of every corpus file maps to exactly
/// one id, apart from the names [`exempt`] lists.
#[test]
fn source_maps_are_total_over_the_corpus() {
    let mut failures = Vec::new();
    let mut files = 0;
    for design in &designs() {
        let session = design_session(design);
        let report = session.hir();
        assert!(report.diagnostics.is_empty(), "{}", design.name);
        let maps = maps(&report);
        for (i, file) in design.files.iter().enumerate() {
            let maps = maps.get(&SourceId(i as u32)).cloned().unwrap_or_default();
            // Every corpus unit is indexed: check the whole file.
            let whole = std::iter::once(0..file.text.len()).collect::<Vec<_>>();
            check_totality(&file.path, &file.text, &whole, &maps, &mut failures);
            files += 1;
        }
    }
    assert_eq!(files, 443);
    failures.truncate(60);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn lit_fixtures(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            lit_fixtures(&path, out);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            out.push(path);
        }
    }
}

/// Totality also holds for every lit fixture of every stage, most of which
/// are small, unusual or erroneous; each fixture is lowered as one file
/// and only its indexed units are checked.
#[test]
fn source_maps_are_total_over_lit_fixtures() {
    let mut paths = Vec::new();
    lit_fixtures(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit"),
        &mut paths,
    );
    paths.sort();
    assert!(paths.len() > 300, "{}", paths.len());
    let mut failures = Vec::new();
    for path in &paths {
        let text = std::fs::read_to_string(path).unwrap();
        let session = session(&[("f.vhd", "work", &text)]);
        let report = session.hir();
        let maps = maps(&report).remove(&SourceId(0)).unwrap_or_default();
        // Only indexed units are lowered.
        let units: Vec<_> = session
            .units()
            .units
            .iter()
            .map(|u| u.range.clone())
            .collect();
        let name = path.display().to_string();
        check_totality(&name, &text, &units, &maps, &mut failures);
    }
    failures.truncate(60);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The item tree of every unit, by unit id and path.
fn trees(report: &HirReport) -> Vec<(String, Arc<downto::hir::ItemTree>)> {
    report
        .units
        .iter()
        .map(|u| (format!("{} {}", u.id, u.path), u.tree.clone()))
        .collect()
}

/// Edits that change no declaration: comments and blank space between
/// lines, other values of decimal literals, and `null;` at the start of a
/// statement sequence.
fn body_edits(text: &str, rng: &mut Rng, count: usize) -> Vec<String> {
    let root = tree(text);
    let mut literals = Vec::new();
    let mut sequences = Vec::new();
    for node in root.descendants() {
        match node.kind() {
            K::Literal => {
                if let Some(t) = node.first_significant_token()
                    && t.kind() == Kind::DecimalLiteral
                    && t.text().bytes().all(|b| b.is_ascii_digit())
                {
                    literals.push(t.text_range());
                }
            }
            K::SequentialStatements if !node.ancestors().any(|a| a.kind() == K::Error) => {
                sequences.push(node.text_range().start);
            }
            _ => {}
        }
    }
    let lines: Vec<usize> = text.match_indices('\n').map(|(i, _)| i + 1).collect();
    let mut out = Vec::new();
    while out.len() < count {
        let mut edited = text.to_string();
        match rng.below(4) {
            0 if !lines.is_empty() => {
                let at = lines[rng.below(lines.len())];
                edited.insert_str(at, "  -- edited\n");
            }
            1 if !lines.is_empty() => {
                let at = lines[rng.below(lines.len())];
                edited.insert_str(at, "\n   \t\n");
            }
            2 if !literals.is_empty() => {
                let r = literals[rng.below(literals.len())].clone();
                let value = format!("{}", 1 + rng.below(1000));
                edited.replace_range(r, &value);
            }
            3 if !sequences.is_empty() => {
                let at = sequences[rng.below(sequences.len())];
                edited.insert_str(at, "null; ");
            }
            _ => continue,
        }
        if edited != text {
            out.push(edited);
        }
    }
    out
}

/// Body and trivia edits leave every item tree equal and do not rerun the
/// queries that read only item trees; renaming a declaration changes its
/// unit's item tree.
#[test]
fn item_trees_survive_body_and_trivia_edits() {
    let mut rng = Rng(0x5EED_1234_ABCD_0001);
    // The edits of each design, drawn in design order, then checked on the
    // workers of the pool.
    let plans: Vec<(Design, Vec<(usize, String)>)> = designs()
        .into_iter()
        .map(|design| {
            let edits = (0..20)
                .map(|_| {
                    let i = rng.below(design.files.len());
                    (i, body_edits(&design.files[i].text, &mut rng, 1).remove(0))
                })
                .collect();
            (design, edits)
        })
        .collect();
    let done = pool::map(&plans, |(d, _)| d.name.clone(), || (), |_, (design, edits)| {
        let mut failures = Vec::new();
        let mut s = design_session(design);
        let before = trees(&s.hir());
        s.take_executions();
        for (i, edited) in edits {
            let i = *i;
            let file = &design.files[i];
            s.set_file(
                SourceId(i as u32),
                &file.path,
                &file.library,
                edited.as_str(),
            );
            let after = trees(&s.hir());
            let runs = s.take_executions();
            if after != before {
                failures.push(format!(
                    "{}: item trees changed after editing {}",
                    design.name, file.path
                ));
            }
            if runs.contains_key("bodies") {
                failures.push(format!(
                    "{}: bodies re-ran after editing {}: {runs:?}",
                    design.name, file.path
                ));
            }
            if !runs.contains_key("lower_unit") {
                failures.push(format!(
                    "{}: {} was not re-lowered: {runs:?}",
                    design.name, file.path
                ));
            }
            // Restore so that every edit is relative to the original.
            s.set_file(
                SourceId(i as u32),
                &file.path,
                &file.library,
                file.text.as_str(),
            );
            s.hir();
            s.take_executions();
        }
        // Renaming the first declaration of a declarative part changes the tree.
        let (i, renamed) = design
            .files
            .iter()
            .enumerate()
            .find_map(|(i, f)| Some((i, rename_first_declaration(&f.text)?)))
            .expect("a declaration to rename");
        let file = &design.files[i];
        s.set_file(
            SourceId(i as u32),
            &file.path,
            &file.library,
            renamed.as_str(),
        );
        if trees(&s.hir()) == before {
            failures.push(format!(
                "{}: renaming a declaration in {} kept every item tree",
                design.name, file.path
            ));
        }
        (failures, edits.len())
    });
    let edits: usize = done.iter().map(|(_, n)| n).sum();
    let mut failures: Vec<String> = done.into_iter().flat_map(|(f, _)| f).collect();
    assert!(edits >= 75 * 20);
    failures.truncate(40);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn rename_first_declaration(text: &str) -> Option<String> {
    let root = tree(text);
    let name = root.descendants().find(|n| {
        // Locals of processes and subprogram bodies belong to bodies.
        n.kind() == K::DefiningName
            && n.ancestors().any(|a| a.kind() == K::DeclarativePart)
            && !n
                .ancestors()
                .any(|a| matches!(a.kind(), K::ProcessStatement | K::SubprogramBody))
    })?;
    let t = name.first_significant_token()?;
    if t.kind() != Kind::Identifier {
        return None;
    }
    let mut edited = text.to_string();
    edited.insert_str(t.text_range().end, "_renamed");
    Some(edited)
}

/// Changing the initial value of a constant changes the declaration's
/// expressions but neither the item tree nor anything that reads only it.
#[test]
fn declaration_expression_edit_keeps_the_item_tree() {
    let text = "package p is\n  constant c : integer := 1;\n  function f return integer;\nend;\n";
    let mut s = session(&[("p.vhd", "work", text)]);
    let before = s.hir();
    s.take_executions();
    s.set_file(
        SourceId(0),
        "p.vhd",
        "work",
        text.replace(":= 1", ":= 2 + 3").as_str(),
    );
    let after = s.hir();
    let runs = s.take_executions();
    assert_eq!(before.units[0].tree, after.units[0].tree);
    assert_ne!(before.units[0].exprs, after.units[0].exprs);
    assert_eq!(runs.get("bodies"), None, "{runs:?}");
    // Adding a declaration changes the tree and reruns its readers.
    s.set_file(
        SourceId(0),
        "p.vhd",
        "work",
        text.replace("end;", "  constant d : integer := 1;\nend;")
            .as_str(),
    );
    let added = s.hir();
    let runs = s.take_executions();
    assert_ne!(after.units[0].tree, added.units[0].tree);
    assert_eq!(runs.get("bodies"), Some(&1), "{runs:?}");
}

/// Bodies are offset-free: an edit that moves a sibling body leaves its
/// lowering equal while its source map follows the move.
#[test]
fn moved_bodies_lower_equal() {
    let text = "\
package body p is
  function f return integer is
  begin
    return 1;
  end;
  function g return integer is
  begin
    return 2;
  end;
end;
";
    let mut s = session(&[("p.vhd", "work", text)]);
    let before = s.hir();
    s.take_executions();
    // The edit moves g without changing it.
    s.set_file(
        SourceId(0),
        "p.vhd",
        "work",
        text.replace("return 1", "return 1 + 1").as_str(),
    );
    let after = s.hir();
    let runs = s.take_executions();
    let (b, a) = (&before.units[0].bodies, &after.units[0].bodies);
    assert_ne!(b[0].body, a[0].body);
    assert_eq!(b[1].body, a[1].body);
    assert_ne!(b[1].map, a[1].map);
    assert_eq!(runs.get("bodies"), None, "{runs:?}");
}

/// Random edit sequences applied to one session give the same HIR and
/// diagnostics as a fresh session over the final texts.
#[test]
fn incremental_lowering_matches_fresh_sessions() {
    let mut rng = Rng(0xFACE_0FF5_1234_5678);
    let designs = designs();
    let mut steps = 0;
    for design in designs.iter().step_by(3) {
        let mut s = design_session(design);
        s.hir();
        let mut texts: Vec<String> = design.files.iter().map(|f| f.text.clone()).collect();
        for _ in 0..8 {
            let i = rng.below(texts.len());
            let file = &design.files[i];
            texts[i] = if rng.below(2) == 0 {
                mutations(&texts[i], &mut rng, 1).remove(0)
            } else {
                body_edits(&texts[i], &mut rng, 1).remove(0)
            };
            s.set_file(
                SourceId(i as u32),
                &file.path,
                &file.library,
                texts[i].as_str(),
            );
            let incremental = s.hir();
            let fresh_files: Vec<_> = design
                .files
                .iter()
                .zip(&texts)
                .map(|(f, t)| (f.path.as_str(), f.library.as_str(), t.as_str()))
                .collect();
            let fresh = session(&fresh_files).hir();
            assert_eq!(
                dump::hir(&incremental, None, true),
                dump::hir(&fresh, None, true),
                "{} after editing {}",
                design.name,
                file.path
            );
            assert_eq!(
                incremental.diagnostics, fresh.diagnostics,
                "{}",
                design.name
            );
            steps += 1;
        }
    }
    assert!(steps >= 200, "{steps}");
}

/// Lowering and dumping never panic on mutated corpus files and fixtures,
/// and each input finishes quickly.
#[test]
fn mutated_inputs_lower_without_panicking() {
    let mut inputs: Vec<String> = designs()
        .into_iter()
        .flat_map(|d| d.files.into_iter().map(|f| f.text))
        .collect();
    let mut paths = Vec::new();
    lit_fixtures(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/hir"),
        &mut paths,
    );
    paths.sort();
    inputs.extend(paths.iter().map(|p| std::fs::read_to_string(p).unwrap()));
    let per_input = 20_000usize.div_ceil(inputs.len());
    let (total, slowest) = common::mutate::each_mutation(
        &inputs,
        0x0DD5_EED5_0000_0001,
        per_input,
        Session::default,
        |s, m| {
            s.set_file(SourceId(0), "m.vhd", "work", m);
            let report = s.hir();
            let _ = dump::hir(&report, None, true);
        },
    );
    println!("{total} mutations, the slowest took {slowest:?}");
    assert!(total >= 20_000, "{total}");
    assert!(
        slowest < Duration::from_secs(2),
        "slowest input took {slowest:?}"
    );
}

/// Run `f` on a thread with a small stack to show lowering is not recursive
/// in the length of name and operator chains.
fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn long_chains_lower_on_a_small_stack() {
    on_small_stack(|| {
        let deep = 20_000;
        let cases = [
            format!(
                "package p is constant c : t := a{}; end;",
                " + a".repeat(deep)
            ),
            format!(
                "package p is constant c : t := a{}; end;",
                ".b".repeat(deep)
            ),
            format!(
                "package p is constant c : t := a{}; end;",
                "'high".repeat(deep)
            ),
            format!(
                "package p is constant c : t := f{}; end;",
                "(1)".repeat(deep)
            ),
            format!(
                "package p is constant c : t := {}1{}; end;",
                "(".repeat(63),
                ")".repeat(63)
            ),
            format!(
                "package p is constant c : t := {}1{}; end;",
                "(x => ".repeat(63),
                ")".repeat(63)
            ),
        ];
        for text in &cases {
            let s = session(&[("p.vhd", "work", text)]);
            let report = s.hir();
            assert_eq!(report.units.len(), 1);
            let _ = dump::hir(&report, None, true);
        }
    });
}

/// Two sessions over the same files produce identical dumps; file order is
/// covered per design in the corpus tests.
#[test]
fn lowering_is_deterministic_across_sessions() {
    for design in designs().iter().step_by(5) {
        let a = dump::hir(&design_session(design).hir(), None, true);
        let b = dump::hir(&design_session(design).hir(), None, true);
        assert_eq!(a, b, "{}", design.name);
    }
}

/// Changing the form of a labelled concurrent statement, adding an
/// unlabelled process or editing a block specification's index are body
/// edits: the item tree stays equal.
#[test]
fn statement_forms_and_unlabelled_processes_leave_the_item_tree() {
    let text = "\
entity e is end;
architecture a of e is
  signal s, c : bit;
begin
  lbl : s <= c;
  process begin wait; end process;
  g : for i in 0 to 3 generate end generate;
end;
configuration cfg of e is
  for a
    for g(1)
    end for;
  end for;
end;
";
    let edits = [
        text.replace("lbl : s <= c;", "lbl : s <= c when c = '1' else '0';"),
        text.replace("lbl : s <= c;", "lbl : assert c = '1';"),
        text.replace(
            "  process begin wait; end process;",
            "  process begin wait; end process;\n  process begin wait; end process;",
        ),
        text.replace("  lbl :", "  process (s) begin end process;\n  lbl :"),
        text.replace("for g(1)", "for g(2)"),
        text.replace("for g(1)", "for g(1 to 2)"),
    ];
    let mut s = session(&[("e.vhd", "work", text)]);
    let before = trees(&s.hir());
    for edited in &edits {
        s.set_file(SourceId(0), "e.vhd", "work", edited.as_str());
        let after = trees(&s.hir());
        assert_eq!(after, before, "{edited}");
        s.set_file(SourceId(0), "e.vhd", "work", text);
        s.hir();
    }
    // The statement form edit reruns nothing that reads only item trees.
    s.take_executions();
    s.set_file(SourceId(0), "e.vhd", "work", edits[0].as_str());
    s.hir();
    let runs = s.take_executions();
    assert!(!runs.contains_key("bodies"), "{runs:?}");
}

/// Time to lower and dump one file.
fn lower_and_dump(text: &str) -> Duration {
    let start = Instant::now();
    let s = session(&[("big.vhd", "work", text)]);
    let report = s.hir();
    assert!(report.diagnostics.is_empty());
    let _ = dump::hir(&report, None, true);
    start.elapsed()
}

/// Lookups by AST id and child regions are indexed, so many processes or
/// subprograms in one unit lower and dump in linear time.
#[test]
fn large_units_lower_in_bounded_time() {
    let processes: String = (0..10_000)
        .map(|i| {
            format!(
                "  p{i} : process begin wait; end process;\n  process begin wait; end process;\n"
            )
        })
        .collect();
    let arch = format!("entity e is end;\narchitecture a of e is\nbegin\n{processes}end;\n");
    let t = lower_and_dump(&arch);
    assert!(t < Duration::from_secs(30), "10k processes took {t:?}");
    let specs: String = (0..100_000)
        .map(|_| "  function f return integer;\n")
        .collect();
    let package = format!("package p is\n{specs}end;\n");
    let t = lower_and_dump(&package);
    assert!(t < Duration::from_secs(60), "100k subprograms took {t:?}");
}
