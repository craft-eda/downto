//! Native tests of static evaluation: the corpus and standard library
//! gates with their counts, the reject-corpus gate of the eval stage, and
//! the reuse of evaluated packages across edits of their users.
use downto::SourceId;
use downto::api::{EvalMetrics, EvalReport, Session};
use std::time::Instant;

mod common;
use common::corpus::{Design, designs, files_of};
use common::pool;
use common::reject::{Stage, cases_at, line_of, twins};
use common::session::{Owned, Reused};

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

fn metrics_line(m: &EvalMetrics) -> String {
    format!(
        "constants {} local {} global {} deferred {} {:?} failed {} checked-initial-values {}",
        m.constants,
        m.local,
        m.global,
        m.deferred_total(),
        m.deferred,
        m.failed,
        m.checked
    )
}

fn diagnostics(report: &EvalReport) -> Vec<String> {
    report
        .exprs
        .types
        .diagnostics
        .iter()
        .map(|(path, d)| format!("{path}:{:?}: {}: {}", d.span.range, d.code, d.message))
        .collect()
}

/// Every corpus design evaluates with no diagnostic of any stage. Prints
/// the counts per design and in total, and the time evaluation took.
#[test]
fn corpus_evaluates_cleanly() {
    let mut total = EvalMetrics::default();
    let mut failures = Vec::new();
    let mut table = String::new();
    let designs = designs();
    let mut elapsed = std::time::Duration::ZERO;
    let results = pool::map(&designs, |d| d.name.clone(), Reused::new, |r, design| {
        let s = r.load(&design_files(design));
        // Type first, so the time below is evaluation's alone.
        let _ = s.exprs(false, &[]);
        let start = Instant::now();
        (s.eval(false), start.elapsed())
    });
    for (design, (report, took)) in designs.iter().zip(results) {
        elapsed += took;
        total.add(&report.metrics);
        table.push_str(&format!(
            "{} {}\n",
            design.name,
            metrics_line(&report.metrics)
        ));
        let all = diagnostics(&report);
        if !all.is_empty() {
            failures.push(format!("{}: {all:?}", design.name));
        }
    }
    println!(
        "{table}TOTAL {} designs {}\neval time {:.3}s",
        designs.len(),
        metrics_line(&total),
        elapsed.as_secs_f64()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(designs.len(), 127);
    assert!(total.local > 380 && total.global > 60, "{total:?}");
}

/// STANDARD, TEXTIO, ENV and every bundled IEEE package evaluate with no
/// diagnostic. Prints the counts.
#[test]
fn bundled_libraries_evaluate_cleanly() {
    let s = Session::default();
    let report = s.eval(true);
    println!("bundled {}", metrics_line(&report.bundled_metrics));
    let bundled: Vec<String> = report
        .exprs
        .types
        .bundled
        .iter()
        .map(|(path, d)| format!("{path}:{:?}: {}: {}", d.span.range, d.code, d.message))
        .collect();
    assert!(bundled.is_empty(), "{bundled:#?}");
    assert!(
        report.bundled_metrics.local > 20,
        "{:?}",
        report.bundled_metrics
    );
}

/// The eval-stage reject cases evaluation diagnoses: static range, length
/// and evaluation errors of constants and initial values that literals,
/// constants, predefined operators, the static attributes of scalar
/// subtypes, aggregates and interpreted calls decide, and expressions that
/// are not static, or not locally static, where the language requires it,
/// which typing reports (LRM 9.4). A failed assertion
/// inside a called function is reported at the call, which the manifest
/// records as a site. A generic's default is evaluated only when the
/// generic is left unassociated (LRM 6.5.6.2, 14.3.3.1), and its value is
/// checked against the generic's subtype where the association is
/// elaborated (LRM 14.3.3.2), which elaboration decides, so
/// elab-length-mismatch-generic-default-vector is an elab-stage case.
const EVAL_CAUGHT: &[&str] = &[
    "static-range-violation-natural-negative",
    "static-range-violation-signal-init",
    "static-range-violation-enum-val",
    "static-range-violation-table-index",
    "static-range-violation-subtype-literal",
    "static-range-violation-real-subtype",
    "static-length-mismatch-hex-constant",
    "static-length-mismatch-positional-aggregate",
    "static-length-mismatch-concat-init",
    "static-length-mismatch-record-field-init",
    "static-evaluation-error-divide-zero",
    "static-evaluation-error-power-overflow",
    "static-evaluation-error-mod-zero",
    "static-evaluation-error-succ-last",
    "static-evaluation-error-integer-value",
    "static-evaluation-error-time-overflow",
    "non-static-choice-signal-choice",
    "non-static-choice-generic-choice",
    "non-static-choice-variable-choice",
    "non-static-choice-function-choice",
    "non-static-choice-port-range",
    "non-static-choice-deferred-choice",
    "non-static-choice-record-field",
    "non-static-required-generate-if-condition",
    "non-static-required-generate-range-signal",
    "non-static-required-if-generate-signal",
    "non-static-required-physical-bound",
    "non-static-required-integer-type-bound",
    "non-static-required-disconnect-time",
    "non-static-required-element-range-signal",
    "static-assertion-failure-region-overlap",
    "static-assertion-failure-crc-check-value",
    "static-assertion-failure-rom-checksum",
    "static-assertion-failure-ram-geometry",
    "static-assertion-failure-register-names",
    "static-assertion-failure-link-mode",
];

/// The eval stage gate on the reject corpus: every listed case is rejected
/// on its recorded defect line or site, no eval case gets a diagnostic of
/// this stage elsewhere, and no twin of any stage has a diagnostic.
#[test]
fn eval_stage_reject_cases_are_diagnosed_at_their_defect() {
    let (mut missed, mut elsewhere, mut noisy) = (Vec::new(), Vec::new(), Vec::new());
    let (mut caught, mut pending, mut total) = (Vec::new(), Vec::new(), 0);
    for case in cases_at(Stage::Eval) {
        total += 1;
        let files: Vec<(&str, &str, &str)> = case
            .files
            .iter()
            .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
            .collect();
        let report = {
            // A defect that is a deviation is diagnosed in strict mode only.
            let mut s = session(&files);
            s.set_strict(case.strict);
            s.eval(false)
        };
        let lines: Vec<(&str, usize)> =
            std::iter::once((case.defect_path.as_str(), case.defect_line))
                .chain(case.sites.iter().map(|(p, l)| (p.as_str(), *l)))
                .collect();
        let mut hit = false;
        for (path, d) in &report.exprs.types.diagnostics {
            let Some(f) = case.files.iter().find(|f| f.path == path.as_ref()) else {
                continue;
            };
            let line = line_of(&f.text, d.span.range.start);
            if lines.contains(&(f.path.as_str(), line)) {
                hit = true;
            } else if d.code.starts_with("DT04") {
                elsewhere.push(format!(
                    "{}: {path}:{line}: {}: {}",
                    case.name, d.code, d.message
                ));
            }
        }
        if hit {
            caught.push(case.name.clone());
        } else {
            pending.push(case.name.clone());
        }
        if EVAL_CAUGHT.contains(&case.name.as_str()) && !hit {
            missed.push(format!(
                "{} (line {}): {:?}",
                case.name,
                case.defect_line,
                diagnostics(&report)
            ));
        }
    }
    let twins = twins();
    let reports = pool::map(&twins, |(n, _)| n.clone(), Reused::new, |r, (_, twin)| {
        diagnostics(&r.load(&files_of(&twin.files)).eval(false))
    });
    for ((name, _), all) in twins.iter().zip(reports) {
        if !all.is_empty() {
            noisy.push(format!("{name}: {all:?}"));
        }
    }
    println!(
        "eval gate: {} of {total} rejected at the defect line or a recorded site, {} listed; {} listed cases missed, {} eval diagnostics elsewhere, {} noisy twins\ncaught {caught:#?}\nnot yet caught {pending:#?}",
        caught.len(),
        EVAL_CAUGHT.len(),
        missed.len(),
        elsewhere.len(),
        noisy.len()
    );
    assert!(
        missed.is_empty() && elsewhere.is_empty() && noisy.is_empty(),
        "missed:\n{}\nelsewhere:\n{}\ntwins:\n{}",
        missed.join("\n"),
        elsewhere.join("\n"),
        noisy.join("\n")
    );
}

const PKG: &str = "package p is
  constant width : natural := 8;
  constant mask : bit_vector(width - 1 downto 0) := x\"0F\";
end package;
";

const USER: &str = "use work.p.all;
entity e is
end entity;
architecture a of e is
  constant top : natural := width * 2;
begin
end architecture;
";

/// An edit inside the architecture re-evaluates its arena alone: the
/// package's evaluated constants are reused, and the user still sees them.
#[test]
fn an_edit_of_a_user_reuses_the_evaluated_package() {
    let mut s = session(&[("p.vhd", "work", PKG), ("e.vhd", "work", USER)]);
    let first = s.eval(false);
    assert!(diagnostics(&first).is_empty(), "{:?}", diagnostics(&first));
    let _ = s.take_executions();
    s.set_file(
        SourceId(1),
        "e.vhd",
        "work",
        USER.replace("width * 2", "width * 3"),
    );
    let second = s.eval(false);
    let runs = s.take_executions();
    let text = downto::dump::eval(&second, Some(("work", "e")));
    assert!(text.contains("constant work.e(a).top = 24"), "{text}");
    let evaluated = runs.get("arena_values").copied().unwrap_or(0);
    assert!(evaluated <= 2, "{runs:?}");
}

/// Every constant the direct evaluator evaluated on the corpus and in the
/// bundled libraries evaluates to the same value when its initial value is
/// lowered with each operand an operation of its own and run by the
/// interpreter.
#[test]
fn lowered_initial_values_agree_with_direct_evaluation() {
    let mut compared = 0;
    let mut mismatches = Vec::new();
    let designs = designs();
    let lowered = pool::map(&designs, |d| d.name.clone(), Reused::new, |r, design| {
        r.load(&design_files(design)).eval_lowered(false)
    });
    for lowered in lowered {
        compared += lowered.compared;
        mismatches.extend(lowered.mismatches);
    }
    let bundled = Session::default().eval_lowered(true);
    println!(
        "compared {compared} corpus and {} bundled constants",
        bundled.compared
    );
    mismatches.extend(bundled.mismatches);
    assert!(mismatches.is_empty(), "{mismatches:#?}");
    assert!(compared > 400 && bundled.compared > 60);
}

const FUNCS: &str = "package f is
  function clog2(n : positive) return natural;
  function twice(n : natural) return natural;
end package;
package body f is
  function clog2(n : positive) return natural is
    variable r : natural := 0;
  begin
    while 2 ** r < n loop
      r := r + 1;
    end loop;
    return r;
  end function;
  function twice(n : natural) return natural is
  begin
    return 2 * n;
  end function;
end package body;
";

const CALLER: &str = "use work.f.all;
entity e is
end entity;
architecture a of e is
  constant bits : natural := clog2(1024);
  constant both : natural := twice(bits);
begin
end architecture;
";

/// An edit inside one subprogram body lowers that body again and no
/// other, and the constants that call it see the new body.
#[test]
fn an_edit_of_a_body_lowers_that_body_alone() {
    let mut s = session(&[("f.vhd", "work", FUNCS), ("e.vhd", "work", CALLER)]);
    let first = s.eval(false);
    assert!(diagnostics(&first).is_empty(), "{:?}", diagnostics(&first));
    let text = downto::dump::eval(&first, Some(("work", "e")));
    assert!(text.contains("constant work.e(a).both = 20"), "{text}");
    let runs = s.take_executions();
    assert_eq!(runs.get("ir_body").copied(), Some(2), "{runs:?}");
    s.set_file(
        SourceId(0),
        "f.vhd",
        "work",
        FUNCS.replace("2 * n", "3 * n"),
    );
    let second = s.eval(false);
    let runs = s.take_executions();
    let text = downto::dump::eval(&second, Some(("work", "e")));
    assert!(text.contains("constant work.e(a).both = 30"), "{text}");
    assert_eq!(runs.get("ir_body").copied(), Some(1), "{runs:?}");
}

/// The sources of a lit fixture: each `-- FILE: NAME` section, in library
/// `work`.
fn lit_files(text: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    for part in text.split("-- FILE: ").skip(1) {
        let (name, body) = part.split_once('\n').unwrap_or((part, ""));
        files.push((name.trim().to_owned(), body.to_owned()));
    }
    files
}

/// Whether one of the diagnostics of the static rules of typing
/// (DT0385–DT0390) overlaps one of evaluation (DT04xx) in the same file.
fn doubled(report: &EvalReport) -> Vec<String> {
    let all = &report.exprs.types.diagnostics;
    let typing = |c: &str| ("DT0385"..="DT0390").contains(&c);
    let mut out = Vec::new();
    for (p, t) in all.iter().filter(|(_, d)| typing(d.code)) {
        for (q, e) in all.iter().filter(|(_, d)| d.code.starts_with("DT04")) {
            let (a, b) = (&t.span.range, &e.span.range);
            if p == q && a.start < b.end.max(b.start + 1) && b.start < a.end.max(a.start + 1) {
                out.push(format!("{p}:{a:?} {} and {b:?} {}", t.code, e.code));
            }
        }
    }
    out
}

/// An expression that typing reports as not static enough for its place,
/// or another rule of LRM 9.4 and the protected and access types, is not
/// reported again by evaluation: over every lit fixture and every reject
/// case and twin, no diagnostic of DT0385–DT0390 overlaps one of
/// evaluation.
#[test]
fn static_rule_reports_are_not_repeated_by_evaluation() {
    // Each input with the name its problems are reported under.
    let mut inputs: Vec<(String, Owned)> = Vec::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if path.extension().is_none_or(|x| x != "vhd") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let files = lit_files(&text);
            if files.is_empty() {
                continue;
            }
            let files = files
                .into_iter()
                .map(|(n, t)| (n, "work".to_owned(), t))
                .collect();
            inputs.push((path.display().to_string(), files));
        }
    }
    for case in common::reject::cases() {
        let twin = case.twin();
        let sets = std::iter::once(&case.files).chain(twin.as_ref().map(|t| &t.files));
        for set in sets {
            let files = set
                .iter()
                .map(|f| (f.path.clone(), f.library.clone(), f.text.clone()))
                .collect();
            inputs.push((case.name.clone(), files));
        }
    }
    let doubles = pool::map(&inputs, |(name, _)| name.clone(), Reused::new, |r, (_, files)| {
        let refs: Vec<(&str, &str, &str)> = files
            .iter()
            .map(|(n, l, t)| (n.as_str(), l.as_str(), t.as_str()))
            .collect();
        doubled(&r.load(&refs).eval(false))
    });
    let checked = inputs.len();
    let mut problems = Vec::new();
    for ((name, _), found) in inputs.iter().zip(doubles) {
        for d in found {
            problems.push(format!("{name}: {d}"));
        }
    }
    println!("{checked} fixtures and cases checked");
    assert!(checked > 1000, "{checked}");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
