//! Native tests of static evaluation: the corpus and standard library
//! gates with their counts, the reject-corpus gate of the eval stage, and
//! the reuse of evaluated packages across edits of their users.
use downto::SourceId;
use downto::api::{EvalMetrics, EvalReport, Session};
use std::time::Instant;

mod common;
use common::corpus::{Design, designs};
use common::reject::{Stage, cases_at, line_of};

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
    for design in &designs {
        let s = session(&design_files(design));
        // Type first, so the time below is evaluation's alone.
        let _ = s.exprs(false, &[]);
        let start = Instant::now();
        let report = s.eval(false);
        elapsed += start.elapsed();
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
    assert!(total.local > 250, "{total:?}");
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

/// The eval-stage reject cases this slice diagnoses: static range,
/// length and evaluation errors of constants and initial values that
/// literals, constants, predefined operators and the static attributes of
/// scalar subtypes decide, and expressions that are not static, or not
/// locally static, where the language requires it, which typing reports
/// (LRM 9.4). static-length-mismatch-generic-default-vector
/// is not among them: a generic's default is evaluated only when the
/// generic is left unassociated (LRM 6.5.6.2, 14.3.3.1), which elaboration
/// decides.
const EVAL_CAUGHT: &[&str] = &[
    "static-range-violation-natural-negative",
    "static-range-violation-signal-init",
    "static-range-violation-enum-val",
    "static-range-violation-subtype-literal",
    "static-length-mismatch-hex-constant",
    "static-length-mismatch-concat-init",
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
        let report = session(&files).eval(false);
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
    for case in common::reject::cases() {
        if let Some(twin) = case.twin() {
            let files: Vec<(&str, &str, &str)> = twin
                .files
                .iter()
                .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
                .collect();
            let report = session(&files).eval(false);
            let all = diagnostics(&report);
            if !all.is_empty() {
                noisy.push(format!("{}: {all:?}", case.name));
            }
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
