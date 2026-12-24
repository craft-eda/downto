//! Native tests of the type layer: the corpus and standard library gates
//! with metrics, the interface firewall with execution counters,
//! incremental against fresh sessions, determinism under file permutation,
//! robustness on mutated inputs and linear scaling.
use downto::api::{ExprMetrics, Session, TypeMetrics, TypesReport};
use downto::{SourceId, dump};
use std::collections::BTreeMap;

mod common;
use common::corpus::{Design, designs, files_of};
use common::mutate::Rng;
use common::pool;
use common::reject::{Case, Stage, cases_at, twins};
use common::edits::Steps;
use common::session::Reused;
use std::sync::OnceLock;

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
    let reports = pool::map(&designs, |d| d.name.clone(), Reused::new, |r, design| {
        r.load(&design_files(design)).types(false, &[])
    });
    for (design, report) in designs.iter().zip(reports) {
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
    assert_eq!(designs.len(), 127);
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

fn expr_line(m: &ExprMetrics) -> String {
    format!(
        "expressions typed {} deferred {} {:?} resolved overloads {} errors {}",
        m.typed,
        m.deferred_total(),
        m.deferred,
        m.resolved,
        m.errors
    )
}

/// Every expression of every corpus design is typed or deferred for a
/// recorded reason, with no diagnostic. Prints the expression metrics per
/// design and in total.
#[test]
fn corpus_expressions_type_cleanly() {
    let mut total = ExprMetrics::default();
    let mut failures = Vec::new();
    let mut table = String::new();
    let designs = designs();
    let reports = pool::map(&designs, |d| d.name.clone(), Reused::new, |r, design| {
        r.load(&design_files(design)).exprs(false, &[])
    });
    for (design, report) in designs.iter().zip(reports) {
        total.add(&report.metrics);
        table.push_str(&format!("{} {}\n", design.name, expr_line(&report.metrics)));
        if !report.types.diagnostics.is_empty() {
            failures.push(format!("{}: {:?}", design.name, report.types.diagnostics));
        }
    }
    println!("{table}TOTAL {}", expr_line(&total));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(total.errors, 0, "{total:?}");
    // Within about two percent of the counts at the last reviewed change
    // (70550 typed, 21806 resolved): a loss beyond that fails.
    assert!(
        total.typed >= 69_100 && total.resolved >= 21_350,
        "{total:?}"
    );
}

/// Every expression in the bodies and declarations of the bundled STD and
/// IEEE libraries is typed or deferred, with no diagnostic. Prints the
/// expression metrics.
#[test]
fn bundled_expressions_type_cleanly() {
    let report = Session::default().exprs(true, &[]);
    let m = &report.bundled_metrics;
    println!("bundled {}", expr_line(m));
    assert!(
        report.types.bundled.is_empty(),
        "{:?}",
        report.types.bundled
    );
    assert_eq!(m.errors, 0, "{m:?}");
    // Within about two percent of the counts at the last reviewed change
    // (45158 typed, 12520 resolved): a loss beyond that fails.
    assert!(m.typed >= 44_200 && m.resolved >= 12_250, "{m:?}");
}

/// The type reports of the reject corpus, computed once for the report and
/// the gate below: of each types-stage case, and of the twin of every case
/// of every stage.
struct RejectReports {
    cases: Vec<(Case, TypesReport)>,
    twins: Vec<(String, TypesReport)>,
}

fn reject_reports() -> &'static RejectReports {
    static REPORTS: OnceLock<RejectReports> = OnceLock::new();
    REPORTS.get_or_init(|| {
        let cases: Vec<Case> = cases_at(Stage::Types).collect();
        let reports = pool::map(&cases, |c| c.name.clone(), Reused::new, |r, case| {
            let s = r.load(&files_of(&case.files));
            // A defect that is a deviation is diagnosed in strict mode only
            // (decision 0033).
            s.set_strict(case.strict);
            s.types(false, &[])
        });
        let twins = twins();
        let twin_reports = pool::map(&twins, |(n, _)| n.clone(), Reused::new, |r, (_, twin)| {
            r.load(&files_of(&twin.files)).types(false, &[])
        });
        RejectReports {
            cases: cases.into_iter().zip(reports).collect(),
            twins: twins.into_iter().map(|(n, _)| n).zip(twin_reports).collect(),
        }
    })
}

/// The types-stage cases of the reject corpus. Reports how many are
/// rejected with a diagnostic of any stage on the recorded defect line, how
/// many with a diagnostic elsewhere only and how many not at all, per class,
/// and how many of them a typing diagnostic rejects at the line. The
/// counts are no gate (`types_stage_reject_cases_are_diagnosed_at_their_defect`
/// is); no positive twin has a diagnostic of any stage.
#[test]
fn reject_corpus_types_cases_report() {
    let mut classes: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut dirty_twins = Vec::new();
    let mut by_typing = 0;
    let mut total = [0usize; 3];
    let reports = reject_reports();
    for (case, report) in &reports.cases {
        let on_line = |path: &str, start: usize, end: usize| case.at_defect(path, start..end);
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
        if let Some((_, report)) = reports.twins.iter().find(|(n, _)| *n == case.name)
            && !report.diagnostics.is_empty()
        {
            dirty_twins.push(format!("{}: {:?}", case.name, report.diagnostics));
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
    assert!(dirty_twins.is_empty(), "{}", dirty_twins.join("\n"));
}

/// Types-stage reject cases the type stage rejects on the recorded defect
/// line. The gate holds each of them there; a case leaves the list only by
/// a reviewed change of this file.
const TYPES_CAUGHT: &[&str] = &[
    "access-file-misuse-allocator-type",
    "access-file-misuse-deallocate-value",
    "access-file-misuse-deref-scalar",
    "access-file-misuse-file-of-access",
    "access-file-misuse-impure-file",
    "access-file-misuse-null-scalar",
    "access-file-misuse-unconstrained-new",
    "access-file-misuse-write-wrong-file",
    "alias-misuse-attribute-name",
    "alias-misuse-element-type",
    "alias-misuse-literal-wrong-type",
    "alias-misuse-signature-mismatch",
    "alias-misuse-signature-on-object",
    "alias-misuse-type-with-subtype",
    "ambiguous-overload-aggregate-argument",
    "ambiguous-overload-bit-string-argument",
    "ambiguous-overload-mask-literals",
    "ambiguous-overload-result-type-only",
    "ambiguous-overload-shared-literal",
    "ambiguous-overload-two-integer-types",
    "attribute-misuse-event-on-variable",
    "attribute-misuse-high-of-record",
    "attribute-misuse-image-of-array",
    "attribute-misuse-length-of-scalar",
    "attribute-misuse-range-of-unconstrained-type",
    "attribute-misuse-succ-of-real",
    "attribute-specification-misuse-design-unit-class",
    "attribute-specification-misuse-duplicate",
    "attribute-specification-misuse-literal-signature",
    "attribute-specification-misuse-subprogram-signature",
    "attribute-specification-misuse-value-type",
    "attribute-specification-misuse-wrong-class",
    "bad-aggregate-dynamic-choice-with-others",
    "bad-aggregate-missing-element",
    "bad-aggregate-others-not-last",
    "bad-aggregate-others-unconstrained",
    "bad-aggregate-positional-then-named",
    "bad-aggregate-unknown-element-choice",
    "bad-constraint-element-already-constrained",
    "bad-constraint-enum-index-constraint",
    "bad-constraint-index-on-scalar",
    "bad-constraint-range-on-array-type",
    "bad-constraint-real-range-on-integer",
    "bad-constraint-reconstrain-byte",
    "bad-indexing-enum-index-into-integer-array",
    "bad-indexing-index-on-integer",
    "bad-indexing-index-on-scalar-port",
    "bad-indexing-one-index-on-matrix",
    "bad-indexing-slice-of-record",
    "bad-indexing-three-indices",
    "bad-subprogram-association-constant-for-out",
    "bad-subprogram-association-expression-for-signal",
    "bad-subprogram-association-formal-twice",
    "bad-subprogram-association-missing-actual",
    "bad-subprogram-association-too-many-actuals",
    "bad-subprogram-association-unknown-formal",
    "driver-scope-violation-architecture-signal",
    "driver-scope-violation-block-outer-signal",
    "driver-scope-violation-generate-local-signal",
    "driver-scope-violation-imported-package-signal",
    "driver-scope-violation-indexed-element",
    "driver-scope-violation-package-signal",
    "driver-scope-violation-record-field",
    "force-misuse-aggregate-target",
    "force-misuse-constant-target",
    "force-misuse-function-force",
    "force-misuse-generic-target",
    "force-misuse-loop-parameter",
    "force-misuse-release-variable",
    "force-misuse-variable-target",
    "generic-map-mismatch-component-formal",
    "generic-map-mismatch-string-actual",
    "generic-map-mismatch-subprogram-signature",
    "generic-map-mismatch-too-many-positional",
    "generic-map-mismatch-twice",
    "generic-map-mismatch-type-actual-value",
    "generic-map-mismatch-unknown-formal",
    "generic-package-misuse-generic-value-wrong-type",
    "generic-package-misuse-missing-actual",
    "generic-package-misuse-not-generic",
    "generic-package-misuse-subprogram-actual",
    "generic-package-misuse-type-actual-object",
    "generic-package-misuse-unknown-formal",
    "generic-package-misuse-use-uninstantiated",
    "guard-misuse-disconnect-delay-type",
    "guard-misuse-no-guard-signal",
    "guard-misuse-unguarded-block",
    "illegal-conversion-bit-of-logic-vector",
    "illegal-conversion-enum-to-enum",
    "illegal-conversion-integer-of-vector",
    "illegal-conversion-qualified-mismatch",
    "illegal-conversion-record-to-record",
    "illegal-conversion-unsigned-of-integer",
    "literal-not-in-type-bit-pattern-with-z",
    "literal-not-in-type-char-for-named-enum",
    "literal-not-in-type-command-string",
    "literal-not-in-type-dont-care-in-bit-string",
    "literal-not-in-type-lowercase-weak-high",
    "literal-not-in-type-release-level",
    "matching-op-misuse-case-integer",
    "matching-op-misuse-condition-boolean",
    "matching-op-misuse-condition-integer",
    "matching-op-misuse-integer-match-eq",
    "matching-op-misuse-mixed-bit-std",
    "matching-op-misuse-ordering-vector",
    "matching-op-misuse-while-condition-real",
    "missing-generic-actual-block-generic",
    "missing-generic-actual-direct-inst",
    "missing-generic-actual-generic-function",
    "missing-generic-actual-package-instance",
    "missing-generic-actual-positional-short",
    "missing-generic-actual-type-generic",
    "missing-port-actual-block-port",
    "missing-port-actual-component-positional",
    "missing-port-actual-omitted-reset",
    "missing-port-actual-open-enable",
    "missing-port-actual-record-config",
    "missing-port-actual-unconstrained-open",
    "no-matching-operator-bit-and-logic",
    "no-matching-operator-logic-and-boolean",
    "no-matching-operator-mixed-signedness",
    "no-matching-operator-real-coefficient",
    "no-matching-operator-record-ordering",
    "no-matching-operator-report-integer",
    "no-matching-operator-slv-increment",
    "no-matching-overload-edge-of-vector",
    "no-matching-overload-parity-unsigned",
    "no-matching-overload-real-to-unsigned",
    "no-matching-overload-resize-slv",
    "no-matching-overload-to-integer-slv",
    "no-matching-overload-user-overloads",
    "object-class-misuse-access-constant",
    "object-class-misuse-access-generic",
    "object-class-misuse-access-record-signal",
    "object-class-misuse-file-port",
    "object-class-misuse-file-signal",
    "object-class-misuse-protected-constant",
    "object-class-misuse-protected-signal",
    "parameter-class-mismatch-constant-to-signal-formal",
    "parameter-class-mismatch-expression-to-signal-formal",
    "parameter-class-mismatch-expression-to-variable-out-formal",
    "parameter-class-mismatch-generate-parameter-variable-actual",
    "parameter-class-mismatch-signal-to-protected-method-variable",
    "parameter-class-mismatch-signal-to-variable-formal",
    "parameter-class-mismatch-variable-to-signal-formal",
    "physical-type-misuse-after-integer",
    "physical-type-misuse-foreign-unit",
    "physical-type-misuse-integer-for-time",
    "physical-type-misuse-integer-ratio-as-time",
    "physical-type-misuse-time-into-integer-signal",
    "physical-type-misuse-time-plus-integer",
    "physical-type-misuse-time-times-time",
    "physical-type-misuse-wait-for-integer",
    "port-map-mismatch-component-port",
    "port-map-mismatch-expression-to-out",
    "port-map-mismatch-formal-twice",
    "port-map-mismatch-generate-parameter-out-actual",
    "port-map-mismatch-too-many-positional",
    "port-map-mismatch-type-mismatch",
    "port-map-mismatch-unknown-formal",
    "port-map-mismatch-whole-and-partial",
    "port-mode-violation-generate-writes-in-port",
    "port-mode-violation-in-port-signal-parameter",
    "port-mode-violation-in-port-variable-update",
    "port-mode-violation-inout-formal-to-in-port",
    "port-mode-violation-linkage-read",
    "port-mode-violation-out-formal-to-in-port",
    "port-mode-violation-record-in-port-element",
    "port-mode-violation-write-in-port",
    "protected-type-misuse-array-element",
    "protected-type-misuse-body-name",
    "protected-type-misuse-compare",
    "protected-type-misuse-in-parameter",
    "protected-type-misuse-missing-method",
    "protected-type-misuse-private-variable",
    "protected-type-misuse-procedure-as-value",
    "purity-violation-alias-signal-in-pure",
    "purity-violation-impure-method-in-pure",
    "purity-violation-outer-signal-read",
    "purity-violation-package-signal-in-pure",
    "purity-violation-port-read-in-function",
    "purity-violation-process-variable-in-pure",
    "purity-violation-pure-calls-impure",
    "purity-violation-shared-variable-in-pure",
    "resolution-function-misuse-binary-profile",
    "resolution-function-misuse-element-type",
    "resolution-function-misuse-procedure-resolver",
    "resolution-function-misuse-scalar-for-composite",
    "resolution-function-misuse-two-dimensional",
    "resolution-function-misuse-wrong-return-type",
    "return-misuse-bare-return-in-function",
    "return-misuse-bare-return-in-protected-function",
    "return-misuse-return-in-process",
    "return-misuse-value-in-generic-procedure",
    "return-misuse-value-in-nested-procedure",
    "return-misuse-value-in-procedure",
    "return-misuse-value-in-protected-procedure",
    "sensitivity-misuse-constant-in-list",
    "sensitivity-misuse-event-attribute-in-list",
    "sensitivity-misuse-function-call-in-list",
    "sensitivity-misuse-generate-parameter",
    "sensitivity-misuse-generic-in-list",
    "sensitivity-misuse-shared-variable-in-list",
    "sensitivity-misuse-type-name-in-list",
    "sensitivity-misuse-wait-on-parameter-constant",
    "sensitivity-misuse-wait-on-variable",
    "shared-variable-not-protected-access-in-block",
    "shared-variable-not-protected-array-in-generate",
    "shared-variable-not-protected-natural-in-architecture",
    "shared-variable-not-protected-natural-in-entity",
    "shared-variable-not-protected-record-in-package",
    "shared-variable-not-protected-vector-in-package-body",
    "target-class-violation-concurrent-to-constant",
    "target-class-violation-constant-threshold",
    "target-class-violation-generate-parameter",
    "target-class-violation-generate-parameter-signal",
    "target-class-violation-generate-parameter-variable",
    "target-class-violation-generic-depth",
    "target-class-violation-in-parameter",
    "target-class-violation-loop-parameter",
    "target-class-violation-record-constant-field",
    "target-class-violation-signal-with-variable-symbol",
    "target-class-violation-variable-with-signal-symbol",
    "type-mismatch-bit-from-std",
    "type-mismatch-foreign-enum",
    "type-mismatch-integer-condition",
    "type-mismatch-packet-header",
    "type-mismatch-popcount-return",
    "type-mismatch-real-generic-default",
    "type-mismatch-uart-divisor",
    "unconstrained-object-function-accumulator",
    "unconstrained-object-generate-local-signal",
    "unconstrained-object-line-buffer-variable",
    "unconstrained-object-memory-of-open-words",
    "unconstrained-object-record-payload",
    "unconstrained-object-shift-register-signal",
    "unknown-record-element-array-of-records",
    "unknown-record-element-function-result-field",
    "unknown-record-element-linked-list-field",
    "unknown-record-element-nested-record",
    "unknown-record-element-port-record-field",
    "unknown-record-element-typo-in-process",
    "wait-misuse-wait-in-architecture-impure-function",
    "wait-misuse-wait-in-function",
    "wait-misuse-wait-in-generate-process",
    "wait-misuse-wait-in-process-all",
    "wait-misuse-wait-in-process-local-function",
    "wait-misuse-wait-in-protected-function",
    "wait-misuse-wait-in-sensitized-process",
    "wait-misuse-waiting-procedure-in-function",
];

/// Cases with more than one genuine error, each reported by both reference
/// tools: an alias of the wrong type and a call on it; a resolution
/// function of the wrong element type and literals of the type it was
/// meant for; string choices of a matching case on an integer selector; a
/// protected type body of a misspelt name, which name resolution reports
/// at the body and at the type left without one. Two more carry a
/// diagnostic of an earlier stage beside their own. A port associated
/// twice where another port of mode in without a default has no actual is
/// two errors of the text (LRM 6.5.7.3, 6.5.6.3); NVC reports both, GHDL
/// the first.
const TYPES_MANY_ERRORS: &[&str] = &[
    "protected-type-misuse-body-name",
    "alias-misuse-element-type",
    "resolution-function-misuse-element-type",
    "matching-op-misuse-case-integer",
    "protected-type-misuse-in-parameter",
    "resolution-function-misuse-constrained-parameter",
    "port-map-mismatch-formal-twice",
];

/// The list of caught cases is sorted, without repeats, so that slices
/// adding to it in parallel merge without reordering it.
#[test]
fn types_caught_is_sorted() {
    let unsorted: Vec<_> = TYPES_CAUGHT
        .windows(2)
        .filter(|w| w[0] >= w[1])
        .map(|w| format!("{} before {}", w[0], w[1]))
        .collect();
    assert!(unsorted.is_empty(), "{unsorted:#?}");
}

/// The type stage gate on the reject corpus: every listed case is rejected
/// on its recorded defect line, no types-stage case has more diagnostics
/// than root causes, and no twin of any stage has a diagnostic.
#[test]
fn types_stage_reject_cases_are_diagnosed_at_their_defect() {
    let (mut missed, mut cascades, mut noisy) = (Vec::new(), Vec::new(), Vec::new());
    let mut caught = 0;
    let reports = reject_reports();
    for (case, report) in &reports.cases {
        let at_line = report
            .diagnostics
            .iter()
            .any(|(p, d)| case.at_defect(p, d.span.range.clone()));
        let all: Vec<String> = report
            .diagnostics
            .iter()
            .map(|(path, d)| format!("{path}:{:?}: {}: {}", d.span.range, d.code, d.message))
            .collect();
        if at_line {
            caught += 1;
        }
        if TYPES_CAUGHT.contains(&case.name.as_str()) && !at_line {
            missed.push(format!(
                "{} (line {}): {all:?}",
                case.name, case.defect_line
            ));
        }
        if all.len() > 1 && !TYPES_MANY_ERRORS.contains(&case.name.as_str()) {
            cascades.push(format!("{}: {all:?}", case.name));
        }
    }
    for (name, report) in &reports.twins {
        if !report.diagnostics.is_empty() {
            noisy.push(format!("{name}: {:?}", report.diagnostics));
        }
    }
    println!(
        "types gate: {caught} rejected at the defect line, {} listed; {} listed cases missed, {} cascades, {} noisy twins",
        TYPES_CAUGHT.len(),
        missed.len(),
        cascades.len(),
        noisy.len()
    );
    assert!(
        missed.is_empty() && cascades.is_empty() && noisy.is_empty(),
        "missed:\n{}\ncascades:\n{}\ntwins:\n{}",
        missed.join("\n"),
        cascades.join("\n"),
        noisy.join("\n")
    );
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

/// Expressions are typed per arena: an edit inside a subprogram body
/// retypes that body's expressions alone, an edit inside a process those of
/// the process alone, and the expression dump is what a fresh session
/// prints.
#[test]
fn edits_inside_a_body_retype_only_its_expressions() {
    let mut s = interface_session();
    let first = s.exprs(false, &[]);
    assert!(
        first.types.diagnostics.is_empty(),
        "{:?}",
        first.types.diagnostics
    );
    assert!(first.metrics.typed > 10, "{:?}", first.metrics);
    s.take_executions();

    let body = PKG_BODY.replace("return v;", "v := (others => '1');\n    return v;");
    s.set_file(SourceId(1), "pb.vhd", "work", body.clone());
    let edited = s.exprs(false, &[]);
    let runs = s.take_executions();
    assert_eq!(runs.get("infer_arena"), Some(&1), "{runs:?}");

    let user = USER.replace("v := c + 1;", "v := 1 + c;");
    s.set_file(SourceId(2), "e.vhd", "work", user.clone());
    let again = s.exprs(false, &[]);
    let runs = s.take_executions();
    assert_eq!(runs.get("infer_arena"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("decl_type"), None, "{runs:?}");

    let fresh = session(&[
        ("p.vhd", "work", PKG),
        ("pb.vhd", "work", &body),
        ("e.vhd", "work", &user),
    ])
    .exprs(false, &[]);
    assert_eq!(dump::exprs(&again, None), dump::exprs(&fresh, None));
    assert_ne!(dump::exprs(&edited, None), dump::exprs(&first, None));
}

/// Procedures whose summaries the statement rules read: a chain
/// `top -> mid -> leaf`, a three-way recursion `ra -> rb -> rc -> ra` whose
/// `ra` waits, and `other`, all called from a process with a sensitivity
/// list.
const CALLS: &str = "\
entity e is
end entity e;

architecture a of e is
  signal s : bit;
  procedure leaf(n : natural) is
    variable x : natural;
  begin
    x := n;
  end procedure;
  procedure mid(n : natural) is
  begin
    leaf(n);
  end procedure;
  procedure top(n : natural) is
  begin
    mid(n);
  end procedure;
  procedure ra(n : natural);
  procedure rc(n : natural) is
  begin
    if n > 0 then
      ra(n - 1);
    end if;
  end procedure;
  procedure rb(n : natural) is
  begin
    rc(n);
  end procedure;
  procedure ra(n : natural) is
  begin
    rb(n);
    wait for 1 ns;
  end procedure;
  procedure other is
    variable y : natural;
  begin
    y := 1;
  end procedure;
begin
  p : process (s) is
  begin
    top(1);
    ra(2);
    other;
  end process p;
end architecture a;
";

fn wait_messages(r: &downto::api::ExprsReport) -> Vec<String> {
    r.types
        .diagnostics
        .iter()
        .map(|(_, d)| format!("{} {}", d.code, d.message))
        .collect()
}

/// A procedure's summary is recomputed when its body changes, and its
/// callers' summaries only when it comes out different: an edit that
/// keeps a leaf's summary recomputes the leaf alone, a wait added to the
/// leaf recomputes it and its two callers, and an edit of a body no
/// summary depends on recomputes that body alone. Recursion through three
/// procedures converges, and removing its wait clears the diagnostic.
#[test]
fn edits_inside_a_procedure_recompute_only_the_summaries_that_change() {
    let mut s = session(&[("t.vhd", "work", CALLS)]);
    let first = s.exprs(false, &[]);
    let waits = wait_messages(&first);
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert!(waits[0].contains("procedure ra"), "{waits:?}");
    s.take_executions();

    let edit = |s: &mut Session, text: String| {
        s.set_file(SourceId(0), "t.vhd", "work", text);
        let r = s.exprs(false, &[]);
        (r, s.take_executions())
    };

    let (r, runs) = edit(&mut s, CALLS.replace("x := n;", "x := n + 0;"));
    assert_eq!(runs.get("effects"), Some(&1), "{runs:?}");
    assert_eq!(wait_messages(&r), waits);

    let (r, runs) = edit(
        &mut s,
        CALLS.replace("x := n;", "x := n;\n    wait for 1 ns;"),
    );
    assert_eq!(runs.get("effects"), Some(&3), "{runs:?}");
    let now = wait_messages(&r);
    assert_eq!(now.len(), 2, "{now:?}");
    assert!(
        now.iter()
            .any(|m| m.contains("procedure top, through procedure leaf")),
        "{now:?}"
    );

    let (r, _) = edit(&mut s, CALLS.to_string());
    assert_eq!(wait_messages(&r), waits);

    let (r, runs) = edit(&mut s, CALLS.replace("y := 1;", "y := 2;"));
    assert_eq!(runs.get("effects"), Some(&1), "{runs:?}");
    assert_eq!(wait_messages(&r), waits);

    let (r, _) = edit(
        &mut s,
        CALLS.replace("    rb(n);\n    wait for 1 ns;", "    rb(n);"),
    );
    assert!(wait_messages(&r).is_empty(), "{:?}", wait_messages(&r));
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
    // The edits of each design, drawn in design order, then checked on the
    // workers of the pool.
    let plans: Vec<(Design, Vec<(usize, String)>)> = designs()
        .into_iter()
        .step_by(2)
        .map(|design| {
            let edits = (0..4)
                .filter_map(|_| {
                    let i = rng.below(design.files.len());
                    common::edits::body_edits(&design.files[i].text, &mut rng, 1)
                        .pop()
                        .map(|e| (i, e))
                })
                .collect();
            (design, edits)
        })
        .collect();
    let done = pool::map(&plans, |(d, _)| d.name.clone(), || (), |_, (design, edits)| {
        let mut failures = Vec::new();
        let mut s = session(&design_files(design));
        s.types(false, &[]);
        s.take_executions();
        for (i, edited) in edits {
            let i = *i;
            let file = &design.files[i];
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
        (failures, edits.len())
    });
    let edits: usize = done.iter().map(|(_, n)| n).sum();
    let failures: Vec<String> = done.into_iter().flat_map(|(f, _)| f).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(edits >= 100, "{edits}");
}

/// After random edits and mutations, an incremental session types like a
/// fresh one.
#[test]
fn incremental_typing_matches_fresh_sessions() {
    let mut rng = Rng(0xFEED_7E9E_0000_0042);
    // The texts after each step, drawn in design order, then compared on
    // the workers of the pool.
    let plans: Vec<(Design, Steps)> = designs()
        .into_iter()
        .step_by(3)
        .map(|design| {
            let steps = common::edits::edit_steps(&design, &mut rng, 8);
            (design, steps)
        })
        .collect();
    let steps: usize = pool::map(&plans, |(d, _)| d.name.clone(), || (), |_, (design, steps)| {
        let mut s = session(&design_files(design));
        s.types(false, &[]);
        for (i, texts) in steps {
            let file = &design.files[*i];
            s.set_file(
                SourceId(*i as u32),
                &file.path,
                &file.library,
                texts[*i].as_str(),
            );
            let incremental = s.types(false, &[]);
            let fresh_files: Vec<_> = design
                .files
                .iter()
                .zip(texts)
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
        }
        steps.len()
    })
    .into_iter()
    .sum();
    assert!(steps >= 200, "{steps}");
}

/// The order in which files are given changes nothing in the dump.
#[test]
fn typing_is_independent_of_file_order() {
    let mut rng = Rng(0x0DE7_7E9E_0000_0007);
    // The permutations of each design, drawn in design order, then compared
    // on the workers of the pool.
    let plans: Vec<(Design, Vec<Vec<usize>>)> = designs()
        .into_iter()
        .step_by(4)
        .map(|design| {
            let orders = common::edits::permutations(design.files.len(), &mut rng, 3);
            (design, orders)
        })
        .collect();
    pool::map(&plans, |(d, _)| d.name.clone(), || (), |_, (design, orders)| {
        let files = design_files(design);
        let expected = text(&session(&files).types(false, &[]));
        for order in orders {
            let permuted: Vec<_> = order.iter().map(|&k| files[k]).collect();
            let got = text(&session(&permuted).types(false, &[]));
            assert_eq!(expected, got, "{}", design.name);
        }
    });
}

/// Typing and dumping never panic on mutated corpus files and type
/// fixtures.
#[test]
fn mutated_inputs_type_without_panicking() {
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
    let (total, _) = common::mutate::each_mutation(
        &inputs,
        0x0DD5_7E9E_0000_0B1D,
        per_input,
        Session::default,
        |s, m| {
            s.set_file(SourceId(0), "m.vhd", "work", m);
            let report = s.types(false, &["\"=\""]);
            let _ = dump::types(&report, None);
        },
    );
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

/// An instance of a generic package is typed by substitution: the
/// uninstantiated package and its body are typed once whatever the number
/// of instances, and each instance costs one query for its actuals and one
/// per member its users name. Prints the cost of typing a design that
/// uses IEEE.FIXED_PKG.
#[test]
fn instances_are_typed_by_substitution() {
    const GENERIC: &str = "package ring_gpkg is
  generic (type element_t; DEPTH : positive; function \"+\"(l, r : element_t) return element_t is <>);
  type ring_t is array (0 to DEPTH - 1) of element_t;
  function first(r : ring_t) return element_t;
  function sum(r : ring_t) return element_t;
end package;
package body ring_gpkg is
  function first(r : ring_t) return element_t is
  begin
    return r(0);
  end function;
  function sum(r : ring_t) return element_t is
    variable acc : element_t := r(0);
  begin
    for i in 1 to DEPTH - 1 loop
      acc := acc + r(i);
    end loop;
    return acc;
  end function;
end package body;
";
    let runs_for = |n: usize| {
        let mut user = String::from("entity e is end;\narchitecture a of e is\n");
        for i in 0..n {
            user.push_str(&format!(
                "  package p{i} is new work.ring_gpkg generic map (element_t => integer, DEPTH => {});\n  \
                 signal r{i} : p{i}.ring_t;\n  constant c{i} : integer := p{i}.sum(r{i}) + p{i}.first(r{i});\n",
                i + 2
            ));
        }
        user.push_str("begin\nend;\n");
        let s = session(&[("g.vhd", "work", GENERIC), ("u.vhd", "work", &user)]);
        s.take_executions();
        let report = s.exprs(false, &[]);
        assert!(
            report.types.diagnostics.is_empty(),
            "{:?}",
            report.types.diagnostics
        );
        assert_eq!(report.metrics.deferred_total(), 0, "{:?}", report.metrics);
        s.take_executions()
    };
    let one = runs_for(1);
    let eight = runs_for(8);
    for q in ["arena_types", "infer_arena"] {
        assert_eq!(one.get(q), eight.get(q), "{q}: {one:?} {eight:?}");
    }
    assert_eq!(eight.get("instance_types"), Some(&8), "{eight:?}");
    let per = |r: &BTreeMap<&str, usize>| r.get("decl_type").copied().unwrap_or(0);
    assert!(per(&eight) - per(&one) <= 7 * 12, "{one:?} {eight:?}");

    let user = "library ieee; use ieee.fixed_pkg.all;
entity f is end;
architecture a of f is
  constant x : sfixed(3 downto -4) := to_sfixed(1.5, 3, -4);
  constant y : sfixed(4 downto -4) := x + x;
  constant z : real := to_real(y);
begin
end;
";
    let s = session(&[("f.vhd", "work", user)]);
    s.take_executions();
    let start = std::time::Instant::now();
    let report = s.exprs(false, &[]);
    let elapsed = start.elapsed();
    assert!(
        report.types.diagnostics.is_empty(),
        "{:?}",
        report.types.diagnostics
    );
    let runs = s.take_executions();
    println!("fixed_pkg user: {elapsed:?} {runs:?}");
    assert_eq!(runs.get("instance_types"), Some(&1), "{runs:?}");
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

/// A long operator chain and calls nested to the parser's limit type on a
/// small stack: every operator and literal of the chain is typed, as the
/// sum is locally static whatever its length (LRM 9.4.1, 9.4.2 a), and the
/// nested calls are typed.
#[test]
fn long_expressions_type_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            let n = 3_000;
            let sum = vec!["1"; n].join(" + ");
            let mut nested = String::from("0");
            for _ in 0..60 {
                nested = format!("f({nested})");
            }
            let src = format!(
                "package p is\n  function f (x : integer) return integer;\n  constant a : integer := {sum};\n  constant b : integer := {nested};\nend package;\n"
            );
            let report = session(&[("p.vhd", "work", &src)]).exprs(false, &[]);
            assert!(report.types.diagnostics.is_empty(), "{:?}", report.types.diagnostics);
            let m = &report.metrics;
            assert_eq!(m.errors, 0, "{m:?}");
            // The operators and literals of the chain, the 60 calls and
            // their innermost literal.
            assert_eq!(m.typed, 2 * n - 1 + 61, "{m:?}");
            assert!(m.deferred.is_empty(), "{m:?}");
            // The operators of the chain and the calls.
            assert_eq!(m.resolved, n - 1 + 60, "{m:?}");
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

/// A record aggregate naming thousands of elements and an array aggregate
/// of thousands of values type in one pass on a small stack: every value
/// is typed, and nothing is deferred or diagnosed.
#[test]
fn wide_aggregates_type_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            let n = 4_000;
            let mut src = String::from("package p is\n  type r is record\n");
            for i in 0..n {
                src.push_str(&format!("    f{i} : integer;\n"));
            }
            src.push_str("  end record;\n  constant c : r := (");
            let named: Vec<String> = (0..n).rev().map(|i| format!("f{i} => {i}")).collect();
            src.push_str(&named.join(", "));
            src.push_str(&format!(
                ");\n  constant v : integer_vector(0 to {}) := ({});\nend package;\n",
                n - 1,
                vec!["1"; n].join(", ")
            ));
            let report = session(&[("p.vhd", "work", &src)]).exprs(false, &[]);
            assert!(
                report.types.diagnostics.is_empty(),
                "{:?}",
                report.types.diagnostics
            );
            let m = &report.metrics;
            assert_eq!(m.deferred_total(), 0, "{m:?}");
            assert_eq!(m.errors, 0, "{m:?}");
            // Two aggregates, their 2n values, and the index range with
            // its bounds.
            assert_eq!(m.typed, 2 * n + 5, "{m:?}");
        })
        .unwrap()
        .join()
        .unwrap();
}

const STATIC_PKG: &str = "package sp is
  constant c1 : integer := 1;
  constant c2 : integer := 2;
end;
";

const STATIC_USER: &str = "use work.sp.all;
entity su is
end;
architecture a of su is
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when c1 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
";

const STATIC_READER: &str = "use work.sp.all;
entity sr is
end;
architecture a of sr is
  constant k : integer := c2;
begin
end;
";

/// The static class of a package constant is read declaration by
/// declaration: a structural edit of the package that leaves the classes
/// of the constants its users read unchanged types the package again and
/// none of its users.
#[test]
fn a_package_edit_keeps_the_users_of_its_unchanged_constants() {
    let edits = [
        STATIC_PKG.replace("end;", "  constant zz : integer := 5;\nend;"),
        STATIC_PKG.replace(
            "package sp is\n",
            "package sp is\n  constant z0 : integer := 0;\n",
        ),
        STATIC_PKG.replace("end;", "  impure function f return integer;\nend;"),
    ];
    for edit in edits {
        let mut s = session(&[
            ("p.vhd", "work", STATIC_PKG),
            ("u.vhd", "work", STATIC_USER),
            ("r.vhd", "work", STATIC_READER),
        ]);
        let first = s.exprs(false, &[]);
        assert!(
            first.types.diagnostics.is_empty(),
            "{:?}",
            first.types.diagnostics
        );
        s.take_executions();
        s.set_file(SourceId(0), "p.vhd", "work", edit.as_str());
        let edited = s.exprs(false, &[]);
        assert!(
            edited.types.diagnostics.is_empty(),
            "{:?}",
            edited.types.diagnostics
        );
        let runs = s.take_executions();
        assert_eq!(runs.get("infer_arena"), Some(&1), "{edit}\n{runs:?}");
    }
}

/// A record port associated element by element types each association
/// without copying the record's definition: the copies do not grow with
/// the number of elements, so the work stays linear in the associations.
#[test]
fn individual_associations_of_a_record_do_not_copy_it() {
    let mut copies = Vec::new();
    for n in [100usize, 1_000] {
        let mut src = String::from("package p is\n  type r is record\n");
        for i in 0..n {
            src.push_str(&format!("    e{i} : bit;\n"));
        }
        src.push_str("  end record;\nend package;\n");
        src.push_str("use work.p.all;\nentity e is port (o : out r; i : in r); end entity;\n");
        src.push_str("architecture a of e is begin end architecture;\n");
        src.push_str("use work.p.all;\nentity top is end entity;\narchitecture a of top is\n");
        src.push_str("  signal s : bit;\n  signal v : r;\nbegin\n  u : entity work.e port map (");
        let assocs: Vec<String> = (0..n)
            .map(|i| format!("o.e{i} => s"))
            .chain((0..n).map(|i| format!("i.e{i} => v.e{i}")))
            .collect();
        src.push_str(&assocs.join(", "));
        src.push_str(");\nend architecture;\n");
        let s = session(&[("t.vhd", "work", &src)]);
        s.take_executions();
        let out = text(&s.types(false, &[]));
        assert!(!out.contains(": DT0"), "{n}: {out}");
        let runs = s.take_executions();
        copies.push(runs.get("record_def_copy").copied().unwrap_or(0));
    }
    assert!(copies[1] <= copies[0] + 8, "{copies:?}");
}
