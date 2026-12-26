//! Native tests of static evaluation: the corpus and standard library
//! gates with their counts, the reject-corpus gate of the eval stage, and
//! the reuse of evaluated packages across edits of their users; files the
//! host supplies, collected effects and the growth of a line.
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
    "missing-choice-fsm-state",
    "missing-choice-slv-decoder",
    "missing-choice-int-range",
    "missing-choice-selected-assign",
    "missing-choice-pkg-function",
    "missing-choice-bit-vector",
    "duplicate-choice-fsm-twice",
    "duplicate-choice-overlap-range",
    "duplicate-choice-string-twice",
    "duplicate-choice-selected-dup",
    "duplicate-choice-char-choice",
    "duplicate-choice-constant-alias",
    "missing-choice-matching-no-others",
    "missing-choice-function-result",
    "missing-choice-base-type",
    "duplicate-choice-variable-selected",
    "foreign-choice-beyond-range",
    "foreign-choice-short-literal",
    "foreign-choice-two-lengths",
    "foreign-choice-enum-subrange",
    "foreign-choice-qualified-width",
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

const READER: &str = "\
use std.textio.all;
package r is
  impure function total(name : string) return integer;
  impure function width(name : string) return integer;
end package;
package body r is
  impure function total(name : string) return integer is
    file fi : text open read_mode is name;
    variable l : line;
    variable n, s : integer := 0;
    variable ok : boolean;
  begin
    while not endfile(fi) loop
      readline(fi, l);
      loop
        read(l, n, ok);
        exit when not ok;
        s := s + n;
      end loop;
    end loop;
    return s;
  end function;
  impure function width(name : string) return integer is
    file fi : text open read_mode is name;
    variable l : line;
  begin
    readline(fi, l);
    return l'length;
  end function;
end package body;
use work.r.all;
package u is
  constant sum : integer := total(\"data.txt\");
  constant first : integer := width(\"data.txt\");
end package;
";

/// A file the host supplies is read by evaluation (LRM 6.4.2.5, 16.4): a
/// CR before the LF belongs to the end of the line. Supplying, changing
/// and withdrawing the file evaluates again; without it the constants are
/// deferred with no diagnostic.
#[test]
fn a_supplied_file_is_read_and_its_edits_evaluate_again() {
    let mut s = session(&[("r.vhd", "work", READER)]);
    let dump = |s: &Session| {
        let report = s.eval(false);
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        downto::dump::eval(&report, Some(("work", "u")))
    };
    let text = dump(&s);
    assert!(text.contains("sum : deferred (file)"), "{text}");
    assert!(text.contains("first : deferred (file)"), "{text}");
    s.set_virtual_file("data.txt", Some(b"1 2\r\n30\r\n".as_slice().into()));
    let text = dump(&s);
    assert!(text.contains("sum = 33"), "{text}");
    assert!(text.contains("first = 3"), "{text}");
    s.set_virtual_file("data.txt", Some(b"4 5 6".as_slice().into()));
    let text = dump(&s);
    assert!(text.contains("sum = 15"), "{text}");
    assert!(text.contains("first = 5"), "{text}");
    s.set_virtual_file("data.txt", None);
    let text = dump(&s);
    assert!(text.contains("sum : deferred (file)"), "{text}");
}

const WRITER: &str = "\
use std.textio.all;
package w is
  impure function log(n : natural) return natural;
end package;
package body w is
  impure function log(n : natural) return natural is
    file fo : text open write_mode is \"evaluation_must_not_create_this.txt\";
    variable l : line;
  begin
    for i in 1 to n loop
      write(l, i);
      writeline(fo, l);
      write(l, string'(\"to output \"));
      write(l, i);
      writeline(output, l);
    end loop;
    return n;
  end function;
end package body;
use work.w.all;
package u is
  constant c : natural := log(3);
end package;
";

/// Writes to files and to OUTPUT are collected in order as effects of the
/// declaration, the same on every evaluation, and never performed.
#[test]
fn effects_are_collected_in_order_and_not_performed() {
    let name = "evaluation_must_not_create_this.txt";
    let _ = std::fs::remove_file(name);
    let run = || {
        let s = session(&[("w.vhd", "work", WRITER)]);
        let report = s.eval(false);
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        downto::dump::eval(&report, Some(("work", "u")))
    };
    let text = run();
    let expected = [
        "  constant work.u.c = 3",
        &format!("    effect: open \"{name}\" for writing"),
        &format!("    effect: line \"1\" to \"{name}\""),
        "    effect: line \"to output 1\" to \"STD_OUTPUT\"",
        &format!("    effect: line \"2\" to \"{name}\""),
        "    effect: line \"to output 2\" to \"STD_OUTPUT\"",
        &format!("    effect: line \"3\" to \"{name}\""),
        "    effect: line \"to output 3\" to \"STD_OUTPUT\"",
    ]
    .join("\n");
    assert!(text.contains(&expected), "{text}");
    assert_eq!(text, run());
    assert!(!std::path::Path::new(name).exists());
}

/// WRITE appends to a line in place: a line written one character at a
/// time grows in time linear in its length. Ten times the characters may
/// take at most twenty times as long, which a copy of the line per
/// character exceeds.
#[test]
fn a_line_grows_in_linear_time() {
    let time = |n: usize| {
        let src = format!(
            "use std.textio.all;\n\
             package p is\n  impure function grow(n : natural) return natural;\nend package;\n\
             package body p is\n  impure function grow(n : natural) return natural is\n    \
             variable l : line;\n  begin\n    for i in 1 to n loop\n      write(l, 'x');\n    \
             end loop;\n    return l'length;\n  end function;\nend package body;\n\
             use work.p.all;\npackage u is\n  constant c : natural := grow({n});\nend package;\n"
        );
        let s = session(&[("p.vhd", "work", &src)]);
        let start = Instant::now();
        let report = s.eval(false);
        let elapsed = start.elapsed();
        let text = downto::dump::eval(&report, Some(("work", "u")));
        assert!(text.contains(&format!("c = {n}")), "{text}");
        elapsed
    };
    let _ = time(1000);
    // The small size is timed ten times over, so that both sizes run about
    // as long and meet the same load from other tests: a short run escapes
    // preemption that a long one cannot. Twice ten small runs is the twenty
    // times one small run the bound allows. Of three interleaved rounds the
    // least of each is kept, as load only lengthens a run.
    let (mut small, mut large) = (std::time::Duration::MAX, std::time::Duration::MAX);
    for _ in 0..3 {
        small = small.min((0..10).map(|_| time(50_000)).sum());
        large = large.min(time(500_000));
    }
    assert!(
        large < small * 2,
        "{small:?} for ten runs of 50,000 characters, {large:?} for one of 500,000"
    );
}

/// The dump of package `u` of a single file, and its diagnostics.
fn dump_one(src: &str, files: &[(&str, &[u8])]) -> (String, Vec<String>) {
    let mut s = session(&[("p.vhd", "work", src)]);
    for (name, data) in files {
        s.set_virtual_file(name, Some((*data).into()));
    }
    let report = s.eval(false);
    (
        downto::dump::eval(&report, Some(("work", "u"))),
        diagnostics(&report),
    )
}

const SPAM: &str = "\
use std.textio.all;
package p is
  impure function spam(n : natural) return natural;
  impure function wide(n : natural) return natural;
end package;
package body p is
  impure function spam(n : natural) return natural is
    variable l : line;
  begin
    for i in 1 to n loop
      writeline(output, l);
    end loop;
    return n;
  end function;
  -- Holds 14 copies of the 1,001,000 characters of w.txt open at once,
  -- then writes n lines of 1,000 characters to OUTPUT.
  impure function hog(depth, n : natural) return natural is
    file f : text open read_mode is \"w.txt\";
    variable l : line;
  begin
    if depth > 0 then
      return hog(depth - 1, n);
    end if;
    for i in 1 to n loop
      write(l, string'(1 to 1000 => 'x'));
      writeline(output, l);
    end loop;
    return n;
  end function;
  impure function wide(n : natural) return natural is
    file fo : text open write_mode is \"w.txt\";
    variable l : line;
  begin
    for i in 1 to 1000 loop
      write(l, string'(1 to 1000 => 'x'));
      writeline(fo, l);
    end loop;
    return hog(13, n);
  end function;
end package body;
use work.p.all;
package u is
  constant few : natural := spam(65536);
  constant many : natural := spam(65537);
  constant short : natural := wide(500);
  constant long : natural := wide(1000);
end package;
";

/// Collected effects are bounded: at most 65,536 per declaration, and
/// their text counts against the 2**24 elements of storage, each with a
/// DT0408 at the call that would exceed it.
#[test]
fn collected_effects_are_bounded() {
    let (text, diags) = dump_one(SPAM, &[]);
    assert!(text.contains("constant work.u.few = 65536"), "{diags:?}");
    assert!(text.contains("many : deferred (limit)"), "{diags:?}");
    assert!(text.contains("constant work.u.short = 500"), "{diags:?}");
    assert!(text.contains("long : deferred (limit)"), "{diags:?}");
    assert_eq!(diags.len(), 2, "{diags:?}");
    assert!(
        diags[0].contains("DT0408") && diags[0].contains("more than 65536 effects"),
        "{diags:?}"
    );
    assert!(
        diags[1].contains("DT0408") && diags[1].contains("would hold more than 16777216"),
        "{diags:?}"
    );
}

/// The storage a protected object or a file object holds is given back
/// when the scope that declares it ends: a call that creates one, made
/// more times than the storage limit could hold them all at once,
/// evaluates; holding them all at once stops at the limit.
#[test]
fn protected_and_file_objects_are_released_at_scope_exit() {
    let fields: String = (0..100).map(|i| format!("    f{i} : integer;\n")).collect();
    let src = format!(
        "use std.textio.all;
package p is
  type rec is record
{fields}  end record;
  type box is protected
    impure function get return integer;
  end protected;
  type recs is array (1 to 200) of rec;
  type big is protected
    impure function get return integer;
  end protected;
  impure function make(n : natural) return natural;
  impure function keep(n : natural) return natural;
  impure function open_it(n : natural) return natural;
end package;
package body p is
  type box is protected body
    variable r : rec;
    impure function get return integer is
    begin
      return boolean'pos(r.f0 = integer'left) - 1;
    end function;
  end protected body;
  type big is protected body
    variable r : recs;
    impure function get return integer is
    begin
      return 0;
    end function;
  end protected body;
  impure function one return integer is
    variable b : box;
  begin
    return b.get;
  end function;
  impure function make(n : natural) return natural is
    variable s : natural := 0;
  begin
    for i in 1 to n loop
      s := s + 1 + one;
    end loop;
    return s;
  end function;
  impure function keep(n : natural) return natural is
    variable b : big;
  begin
    if n = 0 then
      return 0;
    end if;
    return keep(n - 1) + 1;
  end function;
  impure function width return natural is
    file f : text open read_mode is \"w.txt\";
    variable l : line;
  begin
    readline(f, l);
    return l'length;
  end function;
  impure function open_it(n : natural) return natural is
    file fo : text open write_mode is \"w.txt\";
    variable l : line;
    variable s : natural := 0;
  begin
    for i in 1 to 1000 loop
      write(l, string'(1 to 1000 => 'x'));
      writeline(fo, l);
    end loop;
    for i in 1 to n loop
      s := s + width;
    end loop;
    return s;
  end function;
end package body;
use work.p.all;
package u is
  constant made : natural := make(200000);
  constant kept : natural := keep(900);
  constant opened : natural := open_it(20);
end package;
"
    );
    let (text, diags) = dump_one(&src, &[]);
    assert!(
        text.contains("constant work.u.made = 200000"),
        "{text}\n{diags:?}"
    );
    assert!(
        text.contains("constant work.u.opened = 20000"),
        "{text}\n{diags:?}"
    );
    assert!(
        text.contains("kept : deferred (limit)"),
        "{text}\n{diags:?}"
    );
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(
        diags[0].contains("would hold more than 16777216"),
        "{diags:?}"
    );
}

/// READ consumes from the front of a line in time linear in what it
/// consumes: reading a line one character at a time stays within the step
/// limit, and twenty times the characters may take at most forty times
/// as long. What is left of the line keeps index range 1 to its length.
#[test]
fn reading_a_line_takes_linear_time() {
    let time = |n: usize| {
        let src = format!(
            "use std.textio.all;
package p is
  impure function eat(n : natural) return natural;
end package;
package body p is
  impure function eat(n : natural) return natural is
    variable l : line;
    variable c : character;
    variable s : natural := 0;
  begin
    write(l, string'(1 to n => 'x'));
    write(l, string'(\"ab\"));
    for i in 1 to n loop
      read(l, c);
      if c = 'x' then
        s := s + 1;
      end if;
    end loop;
    if l'length /= 2 or l(1) /= 'a' or l'right /= 2 then
      return 0;
    end if;
    return s;
  end function;
end package body;
use work.p.all;
package u is
  constant c : natural := eat({n});
end package;
"
        );
        let s = session(&[("p.vhd", "work", &src)]);
        let start = Instant::now();
        let report = s.eval(false);
        let elapsed = start.elapsed();
        let text = downto::dump::eval(&report, Some(("work", "u")));
        assert!(text.contains(&format!("c = {n}")), "{text}");
        elapsed
    };
    let _ = time(1000);
    // The small size is timed twenty times over, so that both sizes run
    // about as long and meet the same load from other tests: a short run
    // escapes preemption that a long one cannot. Forty times one small run
    // is twice the twenty. Of three interleaved rounds the least of each is
    // kept, as load only lengthens a run.
    let (mut small, mut large) = (std::time::Duration::MAX, std::time::Duration::MAX);
    for _ in 0..3 {
        small = small.min((0..20).map(|_| time(20_000)).sum());
        large = large.min(time(400_000));
    }
    assert!(
        large < small * 2,
        "{small:?} for twenty runs of 20,000 characters, {large:?} for one of 400,000"
    );
}

/// VHDL sources by path, and the files supplied to evaluation by name.
type Input = (Vec<(String, String)>, Vec<(String, Vec<u8>)>);

/// Strict mode changes nothing static evaluation computes for access
/// values, protected objects, files and TEXTIO: the evaluated values, the
/// effects, the limits on storage and effects and the deferrals for files
/// are the same in both modes, with the files of the fixtures supplied.
#[test]
fn access_files_and_textio_evaluate_alike_in_both_modes() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/eval");
    let mut inputs: Vec<Input> = [
        "access.vhd",
        "diag_access.vhd",
        "protected.vhd",
        "textio.vhd",
        "diag_textio.vhd",
        "files.vhd",
        "files_not_supplied.vhd",
        "diag_files.vhd",
        "output_file.vhd",
        "to_string.vhd",
    ]
    .iter()
    .map(|name| {
        let text = std::fs::read_to_string(dir.join(name)).unwrap();
        let (vhd, data): (Vec<_>, Vec<_>) = lit_files(&text)
            .into_iter()
            .partition(|(n, _)| n.ends_with(".vhd"));
        let data = data.into_iter().map(|(n, b)| (n, b.into_bytes())).collect();
        (vhd, data)
    })
    .collect();
    for src in [READER, WRITER, SPAM] {
        inputs.push((
            vec![("p.vhd".to_owned(), src.to_owned())],
            vec![("data.txt".to_owned(), b"1 2\r\n30\r\n".to_vec())],
        ));
    }
    let (mut effects, mut limits) = (0, 0);
    for (vhd, data) in inputs {
        let mut s = Session::default();
        for (i, (path, text)) in vhd.iter().enumerate() {
            s.set_file(SourceId(i as u32), path, "work", text.as_str());
        }
        for (name, bytes) in &data {
            s.set_virtual_file(name, Some(bytes.as_slice().into()));
        }
        let lenient = s.eval(false);
        let facts = (downto::dump::eval(&lenient, None), diagnostics(&lenient));
        s.set_strict(true);
        let strict = s.eval(false);
        let strict_facts = (downto::dump::eval(&strict, None), diagnostics(&strict));
        assert_eq!(facts, strict_facts, "{:?}", vhd[0].0);
        effects += facts.0.matches("effect: line").count();
        limits += facts.1.iter().filter(|d| d.contains("DT0408")).count();
    }
    assert!(
        effects > 0 && limits > 0,
        "{effects} effects, {limits} limits"
    );
}

/// No value static evaluation keeps is or contains an access value, a file
/// object or a protected object, which belong to the evaluation that made
/// them: evaluating every lit fixture trips no debug assertion of the
/// evaluator, and the constant of an access type of the fixture defers.
#[test]
fn no_kept_value_holds_an_object() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|e| e == "vhd") {
                out.push(p);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let mut paths = Vec::new();
    walk(&root, &mut paths);
    assert!(paths.len() > 100);
    for path in &paths {
        let text = std::fs::read_to_string(path).unwrap();
        let mut parts: Vec<_> = lit_files(&text)
            .into_iter()
            .filter(|(n, _)| n.ends_with(".vhd"))
            .collect();
        if parts.is_empty() {
            parts.push(("input.vhd".to_owned(), text));
        }
        let mut s = Session::default();
        for (i, (name, body)) in parts.iter().enumerate() {
            s.set_file(SourceId(i as u32), name, "work", body.as_str());
        }
        let report = s.eval(false);
        let dump = downto::dump::eval(&report, None);
        if path.ends_with("eval/diag_access_constant.vhd") {
            assert!(dump.contains("bad_c : deferred (typing)"), "{dump}");
            assert!(dump.contains("bad_read : deferred (typing)"), "{dump}");
        }
    }
}

const GENERIC_PKG: &str = "package gp is
  generic (constant W : natural := 1);
  constant K : natural := W * 10;
end package;
";

/// An edit of the actuals of one package instance evaluates that instance
/// again and leaves the other instance of the same package reused: the
/// queries of an instance are keyed by its instantiation (LRM 4.9).
#[test]
fn an_edit_of_one_instance_evaluates_that_instance_alone() {
    let user = "package u is
  constant a : natural := work.pa.K;
  constant b : natural := work.pb.K;
end package;
";
    let mut s = session(&[
        ("gp.vhd", "work", GENERIC_PKG),
        (
            "pa.vhd",
            "work",
            "package pa is new work.gp generic map (W => 2);\n",
        ),
        (
            "pb.vhd",
            "work",
            "package pb is new work.gp generic map (W => 5);\n",
        ),
        ("u.vhd", "work", user),
    ]);
    let first = s.eval(false);
    assert!(diagnostics(&first).is_empty(), "{:?}", diagnostics(&first));
    let text = downto::dump::eval(&first, Some(("work", "u")));
    assert!(text.contains("constant work.u.a = 20"), "{text}");
    assert!(text.contains("constant work.u.b = 50"), "{text}");
    let _ = s.take_executions();
    s.set_file(
        SourceId(1),
        "pa.vhd",
        "work",
        "package pa is new work.gp generic map (W => 3);\n",
    );
    let second = s.eval(false);
    let runs = s.take_executions();
    let text = downto::dump::eval(&second, Some(("work", "u")));
    assert!(text.contains("constant work.u.a = 30"), "{text}");
    assert!(text.contains("constant work.u.b = 50"), "{text}");
    for (query, most) in [
        ("instance_info", 1),
        ("instance_values", 1),
        ("instance_static", 1),
    ] {
        let n = runs.get(query).copied().unwrap_or(0);
        assert!(n <= most, "{query} ran {n} times: {runs:?}");
    }
}

/// The choices of matching case statements over subtypes of STD_ULOGIC,
/// ranges among them, are legal where an enumeration of the values by LRM
/// 10.9 and the table of `?=` (9.2.3) finds them so: each value other than
/// '-' matches one choice, each choice matches such a value, and no two
/// choices match each other.
#[test]
fn matching_choices_over_std_ulogic_agree_with_an_enumeration() {
    const LITERALS: [char; 9] = ['U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-'];
    let meet = |a: usize, b: usize| {
        let class = |i: usize| match LITERALS[i] {
            '0' | 'L' => 0,
            '1' | 'H' => 1,
            _ => 2,
        };
        LITERALS[a] == '-' || LITERALS[b] == '-' || class(a) != 2 && class(a) == class(b)
    };
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut below = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    let n = if cfg!(debug_assertions) { 300 } else { 6000 };
    let mut src = String::from(
        "library ieee;\nuse ieee.std_logic_1164.all;\nentity e is\n  port (s : in std_ulogic);\n\
         end entity;\narchitecture a of e is\nbegin\n  process (s)\n",
    );
    // The declarations of the subtypes, the statements and what is expected
    // of each.
    let mut statements = String::new();
    let mut expected = Vec::new();
    for i in 0..n {
        let (a, b) = (below(9), below(9));
        // Most of the subtypes are those of the values '0' and '1'.
        let (lo, hi) = match below(3) {
            0 => (a.min(b), a.max(b)),
            _ => (2, 3),
        };
        src.push_str(&format!(
            "    subtype t{i} is std_ulogic range '{}' to '{}';\n",
            LITERALS[lo], LITERALS[hi]
        ));
        let mut choices: Vec<(String, Vec<usize>)> = Vec::new();
        for _ in 0..1 + below(3) {
            let (a, b) = (below(9), below(9));
            choices.push(match below(4) {
                0 | 1 => (format!("'{}'", LITERALS[a]), vec![a]),
                2 => (
                    format!("'{}' to '{}'", LITERALS[a], LITERALS[b]),
                    (a..=b).collect(),
                ),
                _ => (
                    format!("'{}' downto '{}'", LITERALS[a], LITERALS[b]),
                    (b..=a).collect(),
                ),
            });
        }
        let others = below(4) == 0;
        let values: Vec<usize> = (lo..=hi).filter(|&v| v != 8).collect();
        let gives = |c: &[usize], v: usize| c.iter().any(|&x| meet(x, v));
        let legal = choices
            .iter()
            .all(|(_, c)| values.iter().any(|&v| gives(c, v)))
            && choices.iter().enumerate().all(|(i, (_, c))| {
                choices[..i]
                    .iter()
                    .all(|(_, d)| !d.iter().any(|&v| gives(c, v)))
            })
            && (others
                || values
                    .iter()
                    .all(|&v| choices.iter().any(|(_, c)| gives(c, v))));
        statements.push_str(&format!("    case? t{i}'(s) is"));
        for (c, _) in &choices {
            statements.push_str(&format!(" when {c} => null;"));
        }
        if others {
            statements.push_str(" when others => null;");
        }
        statements.push_str(" end case?;\n");
        expected.push(legal);
    }
    src.push_str("  begin\n");
    let first = line_of(&src, src.len());
    src.push_str(&statements);
    src.push_str("  end process;\nend architecture;\n");
    let report = session(&[("t.vhd", "work", &src)]).eval(false);
    let mut legal = vec![true; n];
    for (_, d) in &report.exprs.types.diagnostics {
        assert!(d.code.starts_with("DT04"), "{}: {}", d.code, d.message);
        legal[line_of(&src, d.span.range.start) - first] = false;
    }
    let wrong: Vec<String> = statements
        .lines()
        .zip(legal.iter().zip(&expected))
        .filter(|(_, (a, b))| a != b)
        .map(|(s, (_, legal))| format!("legal {legal}: {s}"))
        .collect();
    let accepted = expected.iter().filter(|&&l| l).count();
    assert!(
        accepted > n / 20 && accepted < n - n / 20,
        "{accepted} of {n} legal"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
