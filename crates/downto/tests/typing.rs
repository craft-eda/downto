//! Native tests of the type layer: the corpus and standard library gates
//! with metrics, the interface firewall with execution counters,
//! incremental against fresh sessions, determinism under file permutation,
//! robustness on mutated inputs and linear scaling.
use downto::api::{Session, TypeMetrics, TypesReport};
use downto::{SourceId, dump};
use std::collections::BTreeMap;

mod common;
use common::corpus::{Design, designs};
use common::mutate::{Rng, mutations};
use common::reject::{Stage, cases_at};

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

fn design_files(design: &Design) -> Vec<(&str, &str, &str)> {
    design
        .files
        .iter()
        .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
        .collect()
}

fn text(report: &TypesReport) -> String {
    let mut out = dump::types(report, None);
    for (path, d) in &report.diagnostics {
        out.push_str(&format!(
            "{path}:{:?}: {}: {}\n",
            d.span.range, d.code, d.message
        ));
    }
    out
}

fn metrics_line(m: &TypeMetrics) -> String {
    format!(
        "types {} subtypes {} implicit-ops {} declarations {} typed {} untyped {:?}",
        m.types, m.subtypes, m.implicit_ops, m.declarations, m.typed, m.untyped
    )
}

fn typings(runs: &BTreeMap<&'static str, usize>) -> usize {
    runs.get("arena_types").copied().unwrap_or(0)
}

/// Every corpus design types with no diagnostic of any stage, on the
/// bundled standard libraries alone. Prints the metrics per design and in
/// total.
#[test]
fn corpus_types_cleanly() {
    let mut total = TypeMetrics::default();
    let mut failures = Vec::new();
    let mut table = String::new();
    let designs = designs();
    for design in &designs {
        let s = session(&design_files(design));
        let report = s.types(false, &[]);
        total.add(&report.metrics);
        table.push_str(&format!(
            "{} {}\n",
            design.name,
            metrics_line(&report.metrics)
        ));
        if !report.diagnostics.is_empty() {
            failures.push(format!("{}: {:?}", design.name, report.diagnostics));
        }
    }
    println!(
        "{table}TOTAL {} designs {}",
        designs.len(),
        metrics_line(&total)
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(designs.len(), 75);
    assert!(total.typed > 5_000, "{total:?}");
}

/// STANDARD, TEXTIO, ENV and every bundled IEEE package type with no
/// diagnostic. Prints the metrics.
#[test]
fn bundled_libraries_type_cleanly() {
    let s = Session::default();
    let report = s.types(true, &[]);
    println!("bundled {}", metrics_line(&report.bundled_metrics));
    assert!(report.bundled.is_empty(), "{:?}", report.bundled);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let m = &report.bundled_metrics;
    assert!(m.types > 50 && m.typed > 2_000, "{m:?}");
}

/// The types-stage cases of the reject corpus. Reports how many are
/// rejected with a diagnostic of any stage on the recorded defect line, how
/// many with a diagnostic elsewhere only and how many not at all, per class,
/// and how many of them a typing diagnostic rejects at the line. The count
/// is no gate; no positive twin has a typing diagnostic.
#[test]
fn reject_corpus_types_cases_report() {
    let mut classes: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut dirty_twins = Vec::new();
    let mut earlier = Vec::new();
    let mut by_typing = 0;
    let mut total = [0usize; 3];
    for case in cases_at(Stage::Types) {
        let files: Vec<(&str, &str, &str)> = case
            .files
            .iter()
            .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
            .collect();
        let report = session(&files).types(false, &[]);
        let range = case.defect_range();
        let on_line = |path: &str, start: usize, end: usize| {
            path == case.defect_path && start <= range.end && end >= range.start
        };
        let at_line = report
            .diagnostics
            .iter()
            .any(|(p, d)| on_line(p, d.span.range.start, d.span.range.end));
        if report
            .typing
            .iter()
            .any(|(p, d)| on_line(p, d.span.range.start, d.span.range.end))
        {
            by_typing += 1;
        }
        let slot = if at_line {
            0
        } else if report.diagnostics.is_empty() {
            2
        } else {
            1
        };
        if slot == 1 {
            println!(
                "{}: rejected away from line {} ({})",
                case.name, case.defect_line, report.diagnostics[0].1.message
            );
        }
        classes.entry(case.class.clone()).or_default()[slot] += 1;
        total[slot] += 1;
        if let Some(twin) = case.twin() {
            let files: Vec<(&str, &str, &str)> = twin
                .files
                .iter()
                .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
                .collect();
            let report = session(&files).types(false, &[]);
            if !report.typing.is_empty() {
                dirty_twins.push(format!("{}: {:?}", case.name, report.typing));
            } else if !report.diagnostics.is_empty() {
                earlier.push(format!("{}: {:?}", case.name, report.diagnostics));
            }
        }
    }
    for (class, [line, elsewhere, missed]) in &classes {
        println!("{class}: at line {line}, elsewhere {elsewhere}, not rejected {missed}");
    }
    println!(
        "types-stage cases {}: rejected at the recorded line {}, elsewhere only {}, not rejected {}",
        total.iter().sum::<usize>(),
        total[0],
        total[1],
        total[2]
    );
    println!("rejected at the recorded line by a typing diagnostic: {by_typing}");
    for twin in &earlier {
        println!("twin with a diagnostic of an earlier stage: {twin}");
    }
    assert!(dirty_twins.is_empty(), "{}", dirty_twins.join("\n"));
}

const PKG: &str = "package p is
  type state is (idle, busy);
  subtype small is integer range 0 to 7;
  type word is array (natural range <>) of bit;
  constant c : small := 5;
  function f (x : small) return word;
  type rec is record a : small; b : state; end record;
end package;
";
const PKG_BODY: &str = "package body p is
  function f (x : small) return word is
    variable v : word(0 to 3);
  begin
    return v;
  end function;
end package body;
";
const USER: &str = "use work.p.all;
entity e is
  port (s : in state);
end entity;
architecture a of e is
  signal w : word(0 to 7) := f(c);
  signal r : rec;
begin
  process
    variable v : small;
  begin
    v := c + 1;
    wait;
  end process;
end architecture;
";

fn interface_session() -> Session {
    session(&[
        ("p.vhd", "work", PKG),
        ("pb.vhd", "work", PKG_BODY),
        ("e.vhd", "work", USER),
    ])
}

/// The interface firewall: an initial value edited in a package retypes
/// only the package; a body edited in a package body or in a user retypes
/// only that body. Users of the package are never typed again.
#[test]
fn edits_inside_a_unit_do_not_retype_its_users() {
    let mut s = interface_session();
    let first = s.types(false, &[]);
    assert!(first.diagnostics.is_empty(), "{:?}", first.diagnostics);
    s.take_executions();

    s.set_file(
        SourceId(0),
        "p.vhd",
        "work",
        PKG.replace(":= 5", ":= 4 + 2"),
    );
    let r = s.types(false, &[]);
    let runs = s.take_executions();
    assert_eq!(runs.get("arena_types"), Some(&1), "{runs:?}");
    assert_eq!(text(&r), text(&first));

    s.set_file(
        SourceId(1),
        "pb.vhd",
        "work",
        PKG_BODY.replace("return v;", "v := (others => '1');\n    return v;"),
    );
    s.types(false, &[]);
    let runs = s.take_executions();
    // At most the edited body's own declarations.
    assert!(typings(&runs) <= 1, "{runs:?}");

    s.set_file(SourceId(2), "e.vhd", "work", USER.replace("c + 1", "1 + c"));
    s.types(false, &[]);
    let runs = s.take_executions();
    assert!(typings(&runs) <= 1, "{runs:?}");
    assert_eq!(runs.get("decl_type"), None, "{runs:?}");
}

/// Changing a type that users name retypes them, and the change shows.
#[test]
fn interface_edits_retype_users() {
    let mut s = interface_session();
    s.types(false, &[]);
    s.take_executions();
    s.set_file(
        SourceId(0),
        "p.vhd",
        "work",
        PKG.replace("(idle, busy)", "(idle, busy, done)"),
    );
    let r = s.types(false, &[]);
    let runs = s.take_executions();
    assert!(typings(&runs) >= 2, "{runs:?}");
    assert!(text(&r).contains("enumeration (idle, busy, done)"));
}

fn arena_count(s: &Session, file: SourceId) -> usize {
    fn count(bodies: &[downto::api::HirBody]) -> usize {
        bodies.iter().map(|b| 1 + count(&b.nested)).sum()
    }
    s.hir()
        .units
        .iter()
        .filter(|u| u.file == file)
        .map(|u| 1 + count(&u.bodies))
        .sum()
}

/// Edits that change no declaration retype at most the arenas of the
/// edited file, never those of other files.
#[test]
fn body_edits_retype_only_the_edited_file() {
    let mut rng = Rng(0x7E9E_0000_0000_1235);
    let mut failures = Vec::new();
    let mut edits = 0;
    for design in designs().iter().step_by(2) {
        let mut s = session(&design_files(design));
        s.types(false, &[]);
        s.take_executions();
        for _ in 0..4 {
            let i = rng.below(design.files.len());
            let file = &design.files[i];
            let Some(edited) = common::edits::body_edits(&file.text, &mut rng, 1).pop() else {
                continue;
            };
            let own = arena_count(&s, SourceId(i as u32));
            s.take_executions();
            s.set_file(
                SourceId(i as u32),
                &file.path,
                &file.library,
                edited.as_str(),
            );
            s.types(false, &[]);
            let runs = s.take_executions();
            edits += 1;
            if typings(&runs) > own {
                failures.push(format!(
                    "{}: editing {} retyped {} arenas, the file has {own}: {runs:?}",
                    design.name,
                    file.path,
                    typings(&runs)
                ));
            }
            s.set_file(
                SourceId(i as u32),
                &file.path,
                &file.library,
                file.text.as_str(),
            );
            s.types(false, &[]);
            s.take_executions();
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(edits >= 100, "{edits}");
}

/// After random edits and mutations, an incremental session types like a
/// fresh one.
#[test]
fn incremental_typing_matches_fresh_sessions() {
    let mut rng = Rng(0xFEED_7E9E_0000_0042);
    let mut steps = 0;
    for design in designs().iter().step_by(3) {
        let mut s = session(&design_files(design));
        s.types(false, &[]);
        let mut texts: Vec<String> = design.files.iter().map(|f| f.text.clone()).collect();
        for _ in 0..8 {
            let i = rng.below(texts.len());
            let file = &design.files[i];
            texts[i] = match rng.below(3) {
                0 => mutations(&texts[i], &mut rng, 1).remove(0),
                1 => common::edits::body_edits(&texts[i], &mut rng, 1)
                    .pop()
                    .unwrap_or_else(|| texts[i].clone()),
                _ => file.text.clone(),
            };
            s.set_file(
                SourceId(i as u32),
                &file.path,
                &file.library,
                texts[i].as_str(),
            );
            let incremental = s.types(false, &[]);
            let fresh_files: Vec<_> = design
                .files
                .iter()
                .zip(&texts)
                .map(|(f, t)| (f.path.as_str(), f.library.as_str(), t.as_str()))
                .collect();
            let fresh = session(&fresh_files).types(false, &[]);
            assert_eq!(
                text(&incremental),
                text(&fresh),
                "{} after editing {}",
                design.name,
                file.path
            );
            steps += 1;
        }
    }
    assert!(steps >= 200, "{steps}");
}

/// The order in which files are given changes nothing in the dump.
#[test]
fn typing_is_independent_of_file_order() {
    let mut rng = Rng(0x0DE7_7E9E_0000_0007);
    for design in designs().iter().step_by(4) {
        let files = design_files(design);
        let expected = text(&session(&files).types(false, &[]));
        for _ in 0..3 {
            let mut permuted = files.clone();
            for k in (1..permuted.len()).rev() {
                permuted.swap(k, rng.below(k + 1));
            }
            let got = text(&session(&permuted).types(false, &[]));
            assert_eq!(expected, got, "{}", design.name);
        }
    }
}

/// Typing and dumping never panic on mutated corpus files and type
/// fixtures.
#[test]
fn mutated_inputs_type_without_panicking() {
    let mut rng = Rng(0x0DD5_7E9E_0000_0B1D);
    let mut inputs: Vec<String> = designs()
        .into_iter()
        .flat_map(|d| d.files.into_iter().map(|f| f.text))
        .collect();
    let mut paths = Vec::new();
    common::edits::lit_fixtures(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/types"),
        &mut paths,
    );
    paths.sort();
    inputs.extend(paths.iter().map(|p| std::fs::read_to_string(p).unwrap()));
    let per_input = 3_000usize.div_ceil(inputs.len());
    let mut s = Session::default();
    let mut total = 0;
    for text in &inputs {
        for m in mutations(text, &mut rng, per_input) {
            s.set_file(SourceId(0), "m.vhd", "work", m.as_str());
            let report = s.types(false, &["\"=\""]);
            let _ = dump::types(&report, None);
            total += 1;
        }
    }
    assert!(total >= 3_000, "{total}");
}

/// A chain of packages, each naming the previous package's types: every
/// package is typed once and each named declaration is looked up a bounded
/// number of times, so the work grows linearly with the chain.
#[test]
fn package_chains_type_in_linear_work() {
    for n in [50usize, 200] {
        let mut files = Vec::new();
        for i in 0..n {
            let text = if i == 0 {
                "package p0 is type t is range 0 to 9; subtype s is t range 0 to 3; \
                 type a is array (s) of t; end;"
                    .to_owned()
            } else {
                format!(
                    "use work.p0.all; package p{i} is subtype s is work.p{}.s range 0 to 2; \
                     constant c : a := (others => 0); signal x : s; end;",
                    i - 1
                )
            };
            files.push((format!("p{i}.vhd"), text));
        }
        let refs: Vec<(&str, &str, &str)> = files
            .iter()
            .map(|(p, t)| (p.as_str(), "work", t.as_str()))
            .collect();
        let s = session(&refs);
        s.take_executions();
        let report = s.types(false, &[]);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_executions();
        assert_eq!(runs.get("arena_types"), Some(&n), "{runs:?}");
        assert!(
            runs.get("decl_type").copied().unwrap_or(0) <= 8 * n,
            "{n}: {runs:?}"
        );
        assert!(
            runs.get("implicit_ops").copied().unwrap_or(0) <= 4 + n,
            "{n}: {runs:?}"
        );
    }
}

/// Hiding by profile looks up each candidate's homographs once: an
/// operator of many types, and one profile imported from many packages,
/// cost work linear in the candidates.
#[test]
fn hiding_by_profile_is_linear_in_the_candidates() {
    for n in [100usize, 1_000] {
        // `=` of n types, each with its own signature.
        let mut src = String::from("package p is\n");
        for i in 0..n {
            src.push_str(&format!("  type t{i} is (a{i}, b{i});\n"));
        }
        src.push_str("end package;\n");
        let s = session(&[("p.vhd", "work", &src)]);
        s.take_executions();
        let out = text(&s.types(false, &["\"=\""]));
        let visible = out
            .lines()
            .filter(|l| l.trim_start().starts_with("visible"))
            .count();
        assert!(visible > n, "{n}: {visible}");
        let runs = s.take_executions();
        let lookups = runs.get("homograph_lookup").copied().unwrap_or(0);
        assert!(lookups <= n + 64, "{n}: {runs:?}");
        assert!(
            runs.get("implicit_ops").copied().unwrap_or(0) <= n + 64,
            "{n}: {runs:?}"
        );

        // One function profile imported from n packages: n homographs that
        // all stay visible (LRM 12.4 c).
        let mut files = Vec::new();
        let mut user = String::new();
        for i in 0..n {
            files.push((
                format!("q{i}.vhd"),
                format!("package q{i} is function f(x : integer) return integer; end;"),
            ));
            user.push_str(&format!("use work.q{i}.all; "));
        }
        user.push_str("package u is end;");
        files.push(("u.vhd".to_owned(), user));
        let refs: Vec<(&str, &str, &str)> = files
            .iter()
            .map(|(p, t)| (p.as_str(), "work", t.as_str()))
            .collect();
        let s = session(&refs);
        s.take_executions();
        let out = text(&s.types(false, &["f"]));
        assert!(!out.contains("hidden"), "{out}");
        let runs = s.take_executions();
        let lookups = runs.get("homograph_lookup").copied().unwrap_or(0);
        // The probe of `u` sees n candidates; each package sees its own.
        assert!(lookups <= 3 * n, "{n}: {runs:?}");
    }
}

/// Long subtype chains and wide types type in one pass without deep
/// recursion: each declaration is computed once.
#[test]
fn long_declaration_chains_type_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            let n = 5_000;
            let mut src = String::from("package p is\n  subtype s0 is integer range 0 to 9;\n");
            for i in 1..n {
                src.push_str(&format!("  subtype s{i} is s{} range 0 to 9;\n", i - 1));
            }
            src.push_str("  type r is record\n");
            for i in 0..n {
                src.push_str(&format!("    f{i} : s{i};\n"));
            }
            src.push_str("  end record;\nend package;\n");
            let s = session(&[("p.vhd", "work", &src)]);
            s.take_executions();
            let report = s.types(false, &[]);
            assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
            assert_eq!(report.metrics.subtypes, n);
            let runs = s.take_executions();
            // The package, and STANDARD for the class of INTEGER.
            assert_eq!(runs.get("arena_types"), Some(&2), "{runs:?}");
        })
        .unwrap()
        .join()
        .unwrap();
}

/// Starting at `--std=none`, a user `integer` is an ordinary type: the
/// language items stay unset and the operations of a user `boolean` do
/// not include the logical operators.
#[test]
fn language_items_are_found_by_declaration() {
    let mut s = Session::default();
    s.set_std(downto::api::StdLibraries::None);
    s.set_file(
        SourceId(0),
        "p.vhd",
        "work",
        "package p is type boolean is (false, true); type integer is range 0 to 9; end;",
    );
    let r = s.types(false, &[]);
    let dump = dump::types(&r, None);
    assert!(
        dump.contains("type work.p.integer : integer range 0 to 9"),
        "{dump}"
    );
    assert!(!dump.contains("\"and\""), "{dump}");
    assert!(
        dump.contains("\"**\" [work.p.integer, ? return work.p.integer]"),
        "{dump}"
    );
}
