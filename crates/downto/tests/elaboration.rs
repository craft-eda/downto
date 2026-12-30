//! Native tests of elaboration: the corpus gate over every top, the
//! reject-corpus gate of the elab stage, the reuse of elaborated instances
//! across edits, and the cost of elaboration in instances and ports.
use downto::SourceId;
use downto::api::{ArchDefault, ElabMetrics, ElabReport, ElabRequest, Session, Severity};
use std::time::Instant;

mod common;
use common::corpus::{designs, files_of};
use common::pool;
use common::reject::{Stage, cases_at, line_of};
use common::session::Reused;

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

fn diagnostics(report: &ElabReport) -> Vec<String> {
    report
        .diagnostics
        .iter()
        .map(|(path, d)| format!("{path}:{:?}: {}: {}", d.span.range, d.code, d.message))
        .collect()
}

fn request(library: &str, unit: &str, generics: &[(String, String)]) -> ElabRequest {
    let mut req = ElabRequest::new(library, unit);
    req.generics = generics.to_vec();
    // The tools analyse the files in manifest order, so the most recently
    // analysed architecture is the last one in that order (LRM 7.3.3).
    req.arch_default = ArchDefault::LastInFileOrder;
    req
}

fn add(total: &mut ElabMetrics, m: &ElabMetrics) {
    total.instances += m.instances;
    total.generics += m.generics;
    total.unknown_generics += m.unknown_generics;
    total.ports += m.ports;
    total.signals += m.signals;
    total.processes += m.processes;
    total.drivers += m.drivers;
    total.externals += m.externals;
    total.bound_externals += m.bound_externals;
    total.diagnostics += m.diagnostics;
    for (k, v) in &m.pending {
        *total.pending.entry(k).or_default() += v;
    }
}

/// Every top and run line of the corpus elaborates with no diagnostic of
/// any stage, down to the constructs of later slices, which are pending.
/// Prints the counts per top and in total, and the time elaboration took.
#[test]
fn corpus_tops_elaborate_cleanly() {
    let mut total = ElabMetrics::default();
    let mut failures = Vec::new();
    let mut table = String::new();
    let mut tops = 0;
    let mut without_pending = 0;
    let mut elapsed = std::time::Duration::ZERO;
    let designs = designs();
    let elaborated = pool::map(&designs, |d| d.name.clone(), Reused::new, |r, design| {
        let s = r.load(&files_of(&design.files));
        // Evaluate first, so the time below is elaboration's alone.
        let _ = s.eval(false);
        let tops = design.tops.iter().map(|top| {
            let start = Instant::now();
            let report = s.elab(&request(&top.library, &top.unit, &top.generics));
            (report, start.elapsed())
        });
        tops.collect::<Vec<_>>()
    });
    for (design, reports) in designs.iter().zip(elaborated) {
        for (n, (report, took)) in reports.into_iter().enumerate() {
            tops += 1;
            elapsed += took;
            let report = match report {
                Ok(r) => r,
                Err(e) => {
                    failures.push(format!("{} {}: {e}", design.name, n + 1));
                    continue;
                }
            };
            let m = &report.metrics;
            if m.pending.keys().all(|k| *k == "process") {
                without_pending += 1;
            }
            add(&mut total, m);
            table.push_str(&format!(
                "{} {} instances {} generics {} unknown {} ports {} signals {} processes {} drivers {} pending {:?}\n",
                design.name,
                n + 1,
                m.instances,
                m.generics,
                m.unknown_generics,
                m.ports,
                m.signals,
                m.processes,
                m.drivers,
                m.pending
            ));
            let all = diagnostics(&report);
            if !all.is_empty() {
                failures.push(format!("{} {}: {all:#?}", design.name, n + 1));
            }
        }
    }
    println!(
        "{table}TOTAL {tops} tops ({without_pending} without pending blocks or instances): instances {} generics {} unknown {} ports {} signals {} processes {} drivers {} externals {} bound {} pending {:?}\nelab time {:.3}s",
        total.instances,
        total.generics,
        total.unknown_generics,
        total.ports,
        total.signals,
        total.processes,
        total.drivers,
        total.externals,
        total.bound_externals,
        total.pending,
        elapsed.as_secs_f64()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(tops, 438);
    // Configuration declarations, as the root and in bindings, are
    // elaborated (LRM 3.4, 14.2).
    assert_eq!(total.pending.get("configuration"), None, "{:?}", total.pending);
    // Processes and the statements equivalent to them are elaborated with
    // their drivers (LRM 14.5.5, 14.7.2).
    assert_eq!(total.pending.get("process"), None, "{:?}", total.pending);
    assert!(total.processes > 0 && total.drivers > 0);
    // Every external name of the corpus is bound to its object (LRM 8.7).
    assert!(total.externals > 0);
    assert_eq!(total.externals, total.bound_externals);
}

/// The elab-stage reject cases elaboration diagnoses on their defect line:
/// a generic value or an initial value outside its subtype, or of the
/// wrong length, at the association or declaration that has it (LRM
/// 14.3.3.2, 14.4.2.5), also in a generated block; an index outside its
/// range in a generated block; a component whose local generics or ports
/// the default binding cannot associate (LRM 7.3.3); and a binding to an
/// architecture that does not exist (LRM 7.3.2.2); a signal that is not
/// resolved with two sources, at its declaration (LRM 6.4.2.3); and an
/// external name whose pathname names no object, or an object of another
/// class or type, or one of a for generate statement's blocks that does
/// not exist (LRM 8.7). Of these the view longer than its object is a
/// warning: its extra elements match no element of the object, which the
/// text allows (LRM 8.7, 9.2.3).
const ELAB_CAUGHT: &[&str] = &[
    "elab-range-violation-fifo-depth",
    "elab-range-violation-pwm-period",
    "elab-range-violation-settle-time",
    "elab-length-mismatch-reset-image",
    "elab-length-mismatch-header-mask",
    "elab-length-mismatch-record-field",
    "elab-length-mismatch-generic-default-vector",
    "elab-range-violation-fir-taps",
    "elab-range-violation-tree-split",
    "elab-range-violation-chain-overrun",
    "elab-range-violation-mux-split",
    "elab-length-mismatch-lane-slice",
    "misbound-component-instance-architecture",
    "misbound-component-specification-architecture",
    "misbound-component-default-generic",
    "misbound-component-port-name",
    "misbound-component-port-type",
    "misbound-component-extra-generic",
    "misbound-component-generic-type",
    "unresolved-multiple-drivers-ready-two-processes",
    "unresolved-multiple-drivers-lane-state",
    "unresolved-multiple-drivers-port-and-process",
    "unresolved-multiple-drivers-tristate-bus",
    "external-name-mismatch-missing-object",
    "external-name-mismatch-wrong-class",
    "external-name-mismatch-wrong-type",
    "external-name-mismatch-generate-index",
    "external-name-mismatch-length",
    "external-name-mismatch-variable-class",
];

/// The elab-stage reject cases whose defect is a value that is itself of
/// its subtype, or a declaration a binding reads, and whose error shows
/// where an instance uses it: elaboration reports it at the elaborated
/// declaration or association that fails, in the instance (DT-05), not on
/// the defect line. Each entry is the case and the file and line of that
/// report.
const ELAB_AT_USE: &[(&str, &str, usize)] = &[
    (
        "elab-assertion-failure-pow2-depth",
        "elab-assertion-failure/pow2_depth.vhd",
        27,
    ),
    (
        "elab-assertion-failure-baud-tolerance",
        "elab-assertion-failure/baud_tolerance.vhd",
        21,
    ),
    (
        "elab-assertion-failure-port-bound-check",
        "elab-assertion-failure/port_bound_check.vhd",
        28,
    ),
    (
        "elab-assertion-failure-config-table",
        "elab-assertion-failure/config_table.vhd",
        35,
    ),
    (
        "elab-evaluation-error-table-overrun",
        "elab-evaluation-error/table_overrun.vhd",
        28,
    ),
    (
        "elab-evaluation-error-generic-divide",
        "elab-evaluation-error/generic_divide.vhd",
        17,
    ),
    (
        "elab-evaluation-error-loop-overflow",
        "elab-evaluation-error/loop_overflow.vhd",
        18,
    ),
    (
        "elab-evaluation-error-slice-overrun",
        "elab-evaluation-error/slice_overrun.vhd",
        29,
    ),
    (
        "elab-evaluation-error-real-to-integer",
        "elab-evaluation-error/real_to_integer.vhd",
        19,
    ),
    (
        "elab-evaluation-error-null-dereference",
        "elab-evaluation-error/null_dereference.vhd",
        38,
    ),
    (
        "elab-range-violation-mux-default",
        "elab-range-violation/mux_default.vhd",
        18,
    ),
    (
        "elab-range-violation-mode-val",
        "elab-range-violation/mode_val.vhd",
        19,
    ),
    (
        "elab-length-mismatch-port-width",
        "elab-length-mismatch/port_width.vhd",
        41,
    ),
    (
        "elab-length-mismatch-crc-poly",
        "elab-length-mismatch/crc_poly.vhd",
        18,
    ),
    (
        "elab-assertion-failure-generate-check",
        "elab-assertion-failure/generate_check.vhd",
        20,
    ),
    (
        "elab-assertion-failure-fir-component",
        "elab-assertion-failure/fir_component.vhd",
        20,
    ),
    (
        "elab-range-violation-ping-depth",
        "elab-range-violation/ping_depth.vhd",
        20,
    ),
    (
        "elab-range-violation-shrink-step",
        "elab-range-violation/shrink_step.vhd",
        35,
    ),
    (
        "elab-length-mismatch-prefix-level",
        "elab-length-mismatch/prefix_level.vhd",
        22,
    ),
    // The defect is a port missing from the entity; the binding reports
    // it at the component's local port that has no formal (LRM 7.3.3).
    (
        "misbound-component-extra-port",
        "misbound-component/extra_port.vhd",
        54,
    ),
    // The defect is the second source of a signal that is not resolved;
    // the error is reported at the signal's declaration, with each source
    // named and the second one as a related place (LRM 6.4.2.3).
    (
        "unresolved-multiple-drivers-record-field",
        "unresolved-multiple-drivers/record_field.vhd",
        19,
    ),
    (
        "unresolved-multiple-drivers-integer-level",
        "unresolved-multiple-drivers/integer_level.vhd",
        14,
    ),
];

/// Warnings an elab case is expected to get away from its defect line, its
/// recorded sites and its use line: the case, the file, the line, the code
/// and how many. The table is exact: a warning not listed fails the gate,
/// and so does an entry whose count is not met. In both cases here the
/// defect shrinks a port below its actual, whose extra elements are left
/// unconnected (DT0437).
const ELAB_WARNINGS: &[(&str, &str, usize, &str, usize)] = &[
    (
        "elab-range-violation-tree-split",
        "elab-range-violation/tree_split.vhd",
        25,
        "DT0437",
        3,
    ),
    (
        "elab-range-violation-mux-split",
        "elab-range-violation/mux_split.vhd",
        25,
        "DT0437",
        3,
    ),
];

/// The elab stage gate on the reject corpus. Every case of
/// [`ELAB_CAUGHT`] is rejected on its defect line or a recorded site, every
/// case of [`ELAB_AT_USE`] at its listed use, and no other case is; no elab
/// case gets a diagnostic of evaluation or elaboration on any other line
/// beyond the warnings of [`ELAB_WARNINGS`], each of which it gets exactly
/// as often as listed, and no twin of any stage has a diagnostic. Any other case is left to a
/// later slice: a function the evaluator does not run.
#[test]
fn elab_stage_reject_cases_are_diagnosed_at_their_defect() {
    let mut wrong = Vec::new();
    let mut warnings = std::collections::BTreeMap::<(String, String, usize, String), usize>::new();
    let mut noisy = Vec::new();
    let (mut caught, mut at_use, mut pending, mut total) = (Vec::new(), Vec::new(), Vec::new(), 0);
    let run = |r: &mut Reused,
               case_files: &[downto_testdata::File],
               top: &Option<downto_testdata::Top>|
     -> Option<ElabReport> {
        let top = top.as_ref()?;
        r.load(&files_of(case_files))
            .elab(&request(&top.library, &top.unit, &top.generics))
            .ok()
    };
    let cases: Vec<_> = cases_at(Stage::Elab).collect();
    let reports = pool::map(&cases, |c| c.name.clone(), Reused::new, |r, case| {
        run(r, &case.files, &case.top)
    });
    for (case, report) in cases.iter().zip(reports) {
        total += 1;
        let Some(report) = report else {
            wrong.push(format!("{}: the root does not elaborate", case.name));
            continue;
        };
        let lines: Vec<(&str, usize)> =
            std::iter::once((case.defect_path.as_str(), case.defect_line))
                .chain(case.sites.iter().map(|(p, l)| (p.as_str(), *l)))
                .collect();
        let use_line = ELAB_AT_USE
            .iter()
            .find(|(n, ..)| *n == case.name)
            .map(|(_, p, l)| (*p, *l));
        let (mut hit, mut used) = (false, false);
        for (path, d) in &report.diagnostics {
            let Some(f) = case.files.iter().find(|f| f.path == path.as_ref()) else {
                continue;
            };
            let line = line_of(&f.text, d.span.range.start);
            if lines.contains(&(f.path.as_str(), line)) {
                hit = true;
            } else if use_line == Some((f.path.as_str(), line)) {
                used = true;
            } else if d.severity == Severity::Warning
                && ELAB_WARNINGS.iter().any(|(n, p, l, c, _)| {
                    *n == case.name && *p == f.path && *l == line && *c == &*d.code
                })
            {
                *warnings
                    .entry((case.name.clone(), f.path.clone(), line, d.code.to_string()))
                    .or_default() += 1;
            } else if d.code.starts_with("DT04") {
                wrong.push(format!(
                    "{}: {path}:{line}: {}: {}",
                    case.name, d.code, d.message
                ));
            }
        }
        let listed = ELAB_CAUGHT.contains(&case.name.as_str());
        match (hit, used) {
            (true, _) => caught.push(case.name.clone()),
            (false, true) => at_use.push(case.name.clone()),
            (false, false) => pending.push(case.name.clone()),
        }
        if listed != hit || use_line.is_some() != (used && !hit) {
            wrong.push(format!(
                "{}: listed {listed} at-use {} but reported at defect {hit} at use {used}: {:?}",
                case.name,
                use_line.is_some(),
                diagnostics(&report)
            ));
        }
    }
    for (n, p, l, c, count) in ELAB_WARNINGS {
        let key = ((*n).to_owned(), (*p).to_owned(), *l, (*c).to_owned());
        let got = warnings.get(&key).copied().unwrap_or(0);
        if got != *count {
            wrong.push(format!("{n}: {p}:{l}: expected {count} {c}, got {got}"));
        }
    }
    let all_cases = common::reject::cases();
    let reports = pool::map(&all_cases, |c| c.name.clone(), Reused::new, |r, case| {
        let twin = case.twin()?;
        run(r, &twin.files, &case.top).map(|report| diagnostics(&report))
    });
    for (case, all) in all_cases.iter().zip(reports) {
        if let Some(all) = all
            && !all.is_empty()
        {
            noisy.push(format!("{}: {all:?}", case.name));
        }
    }
    println!(
        "elab gate: {} of {total} rejected at the defect line or a recorded site, {} at a use of the defective value; {} wrong, {} noisy twins, {} expected warnings\ncaught {caught:#?}\nat use {at_use:#?}\nnot yet caught {pending:#?}\nexpected warnings {warnings:#?}",
        caught.len(),
        at_use.len(),
        wrong.len(),
        noisy.len(),
        warnings.values().sum::<usize>()
    );
    assert!(
        wrong.is_empty() && noisy.is_empty(),
        "wrong:\n{}\ntwins:\n{}",
        wrong.join("\n"),
        noisy.join("\n")
    );
    assert_eq!((caught.len(), at_use.len(), total), (29, 22, 51));
}

/// Disputed cases that elaboration rules on following the LRM text (see
/// docs/spec.md): a generate specification whose value is outside the
/// range of the generate parameter (LRM 3.4.2), and an incremental binding
/// indication whose entity aspect names another architecture than the
/// primary binding indication (LRM 7.3.2.1). Each is rejected at its
/// defect line; the twin of each, where it has one, elaborates cleanly.
#[test]
fn disputed_elab_rulings_reject_at_the_defect() {
    const RULINGS: &[&str] = &[
        "configuration-mismatch-index-range",
        "configuration-mismatch-spec-rebind",
    ];
    let disputed = common::reject::disputed();
    let mut problems = Vec::new();
    for name in RULINGS {
        let case = disputed
            .iter()
            .find(|c| c.name == *name)
            .unwrap_or_else(|| panic!("no disputed case {name}"));
        let top = case.top.as_ref().expect("a top");
        let elab = |files: &[downto_testdata::File]| {
            let list: Vec<(&str, &str, &str)> = files
                .iter()
                .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
                .collect();
            session(&list)
                .elab(&request(&top.library, &top.unit, &top.generics))
                .unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        let report = elab(&case.files);
        let hit = report.diagnostics.iter().any(|(path, d)| {
            case.files.iter().any(|f| {
                f.path == path.as_ref()
                    && case.defect_path == f.path
                    && line_of(&f.text, d.span.range.start) == case.defect_line
            })
        });
        if !hit {
            problems.push(format!("{name}: {:?}", diagnostics(&report)));
        }
        if let Some(twin) = case.twin() {
            let report = elab(&twin.files);
            if !report.diagnostics.is_empty() {
                problems.push(format!("twin {name}: {:?}", diagnostics(&report)));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

const LEAF_A: &str = "entity leaf_a is
  generic (w : positive := 4);
  port (d : in bit_vector(w - 1 downto 0));
end entity;
architecture a of leaf_a is
  constant k : natural := w * 2;
begin
end architecture;
";

const LEAF_B: &str = "entity leaf_b is
  generic (w : positive := 4);
end entity;
architecture a of leaf_b is
  constant k : natural := w + 1;
begin
end architecture;
";

const TOP: &str = "entity top is
end entity;
architecture a of top is
  signal s : bit_vector(3 downto 0);
begin
  a0 : entity work.leaf_a port map (d => s);
  a1 : entity work.leaf_a port map (d => s);
  b0 : entity work.leaf_b generic map (w => 2);
end architecture;
";

/// Two instances with equal headers share one elaboration and keep their
/// own paths, and an edit inside one architecture elaborates again only
/// the instances of that architecture: the root and the other entity's
/// instances are reused.
#[test]
fn an_edit_of_one_architecture_reelaborates_only_its_instances() {
    let mut s = session(&[
        ("a.vhd", "work", LEAF_A),
        ("b.vhd", "work", LEAF_B),
        ("top.vhd", "work", TOP),
    ]);
    let req = ElabRequest::new("work", "top");
    let first = s.elab(&req).expect("root");
    assert!(diagnostics(&first).is_empty(), "{:?}", diagnostics(&first));
    let runs = s.take_executions();
    // top, leaf_a once for a0 and a1, leaf_b.
    assert_eq!(runs.get("elab_block").copied(), Some(3), "{runs:?}");
    assert!(
        first
            .facts
            .contains(&"instance :top:a0 leaf_a(a)".to_owned())
    );
    assert!(
        first
            .facts
            .contains(&"instance :top:a1 leaf_a(a)".to_owned())
    );
    s.set_file(
        SourceId(1),
        "b.vhd",
        "work",
        LEAF_B.replace("w + 1", "w + 2"),
    );
    let second = s.elab(&req).expect("root");
    let runs = s.take_executions();
    assert_eq!(runs.get("elab_block").copied(), Some(1), "{runs:?}");
    let text = downto::dump::elab(&second);
    assert!(text.contains("constant k : natural = 4"), "{text}");
    assert!(text.contains("constant k : natural = 8"), "{text}");
}

/// The root elaborated with a named architecture, and host values of its
/// generics.
#[test]
fn the_root_takes_a_named_architecture_and_host_generics() {
    let s = session(&[(
        "r.vhd",
        "work",
        "entity r is generic (n : natural := 1); end entity;
architecture one of r is constant c : natural := n; begin end architecture;
architecture two of r is constant c : natural := n * 2; begin end architecture;
",
    )]);
    let mut req = ElabRequest::new("work", "r");
    assert!(s.elab(&req).is_err());
    req.architecture = Some("one".to_owned());
    req.generics = vec![("N".to_owned(), "5".to_owned())];
    let report = s.elab(&req).expect("root");
    let text = downto::dump::elab(&report);
    assert!(text.starts_with("r: work.r(one)\n"), "{text}");
    assert!(text.contains("constant c : natural = 5"), "{text}");
    req.architecture = Some("three".to_owned());
    assert!(s.elab(&req).is_err());
}

#[test]
fn a_root_architecture_analysed_twice_is_refused_with_a_reason() {
    let s = session(&[
        (
            "r.vhd",
            "work",
            "entity r is end entity;\narchitecture a of r is begin end architecture;\narchitecture b of r is begin end architecture;\n",
        ),
        (
            "b.vhd",
            "work",
            "architecture b of r is begin end architecture;\n",
        ),
    ]);
    let mut req = ElabRequest::new("work", "r");
    req.architecture = Some("b".to_owned());
    let err = s.elab(&req).expect_err("ambiguous root");
    assert_eq!(
        err.to_string(),
        "DT0430: entity work.r has more than one architecture b, so it names no single design entity"
    );
    req.architecture = Some("a".to_owned());
    assert!(s.elab(&req).is_ok());
}

fn counting(files: &[(&str, &str, &str)]) -> Session {
    let s = session(files);
    s.count_steps();
    s
}

/// A root with `n` instances of one entity, each with its own generic
/// value and so its own header.
fn many(n: usize) -> String {
    let mut src = String::from(
        "entity leaf is\n  generic (w : positive);\n  port (d : in bit_vector(w - 1 downto 0));\nend entity;\n\
         architecture a of leaf is\n  signal r : bit_vector(w - 1 downto 0);\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\n",
    );
    src.push_str(&format!("  signal s : bit_vector({n} downto 1);\nbegin\n"));
    for i in 1..=n {
        src.push_str(&format!(
            "  u{i} : entity work.leaf generic map (w => {i}) port map (d => s({i} downto 1));\n"
        ));
    }
    src.push_str("end architecture;\n");
    src
}

/// An entity with `p` generics, each depending on the one before, and `p`
/// ports, instantiated once with every association by name.
fn wide(p: usize) -> String {
    let mut src = String::from("entity leaf is\n  generic (\n");
    for i in 0..p {
        let default = if i == 0 {
            "1".to_owned()
        } else {
            format!("g{} + 1", i - 1)
        };
        let sep = if i + 1 == p { ");" } else { ";" };
        src.push_str(&format!("    g{i} : positive := {default}{sep}\n"));
    }
    src.push_str("  port (\n");
    for i in 0..p {
        let sep = if i + 1 == p { ");" } else { ";" };
        src.push_str(&format!(
            "    d{i} : in bit_vector(g{i} - 1 downto 0){sep}\n"
        ));
    }
    src.push_str(
        "end entity;\narchitecture a of leaf is\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\n",
    );
    for i in 0..p {
        src.push_str(&format!("  signal s{i} : bit_vector({i} downto 0);\n"));
    }
    src.push_str("begin\n  u : entity work.leaf\n    generic map (");
    let generics: Vec<String> = (0..p).map(|i| format!("g{i} => {}", i + 1)).collect();
    src.push_str(&generics.join(", "));
    src.push_str(")\n    port map (");
    let ports: Vec<String> = (0..p).map(|i| format!("d{i} => s{i}")).collect();
    src.push_str(&ports.join(", "));
    src.push_str(");\nend architecture;\n");
    src
}

/// The work of elaboration grows linearly in the number of instances and
/// in the number of generics and ports of one instance: each instance with
/// its own header is elaborated once, associations are matched to formals
/// once each, and binding a generic or port never copies the environment
/// of the ones before it.
#[test]
fn elaboration_work_is_linear_in_instances_and_ports() {
    let run = |src: &str| {
        let s = counting(&[("t.vhd", "work", src)]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        let steps = s.take_steps();
        let runs = s.take_executions();
        (
            report.metrics.instances,
            runs.get("elab_block").copied().unwrap_or(0),
            steps.get("elab association").copied().unwrap_or(0),
            steps.get("elab environment copy").copied().unwrap_or(0),
        )
    };
    let (small, large) = (run(&many(20)), run(&many(40)));
    assert_eq!((small.0, small.1), (21, 21), "{small:?}");
    assert_eq!((large.0, large.1), (41, 41), "{large:?}");
    // Per instance: one generic, one port and their two associations.
    assert_eq!((small.2, large.2), (80, 160));
    // Per instance: the entity's and the architecture's declarative parts
    // each start from the instance's generic and port.
    assert_eq!(large.3 - small.3, 20 * 4, "{small:?} {large:?}");
    let (small, large) = (run(&wide(20)), run(&wide(40)));
    assert_eq!((small.2, large.2), (80, 160));
    // The two declarative parts start from the generics and ports; none
    // of the bindings before them copies anything.
    assert_eq!((small.3, large.3), (2 * 40, 2 * 80), "{small:?} {large:?}");
}

/// A root whose for generate statement represents `n` blocks, each with a
/// constant from the parameter, a signal and an instance whose generic
/// depends on the parameter's parity, so two headers in all.
fn generated(n: usize) -> String {
    format!(
        "entity leaf is\n  generic (w : positive);\n  port (d : in bit_vector(w - 1 downto 0));\nend entity;\n\
         architecture a of leaf is\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\n  signal s : bit_vector(1 downto 0);\nbegin\n\
         \x20 g : for i in 0 to {} generate\n    constant w : positive := i mod 2 + 1;\n    signal t : bit;\n  begin\n\
         \x20   u : entity work.leaf generic map (w => w) port map (d => s(w - 1 downto 0));\n  end generate;\nend architecture;\n",
        n - 1
    )
}

/// `n` levels of for generate statements of two values each, nested, so
/// 2 + 4 + ... + 2^n blocks, with a constant in each.
fn nested(n: usize) -> String {
    let mut src = String::from("entity top is\nend entity;\narchitecture a of top is\nbegin\n");
    for l in 0..n {
        src.push_str(&format!(
            "{}g{l} : for i{l} in 0 to 1 generate\n{}constant c{l} : natural := i{l};\n{}begin\n",
            "  ".repeat(l + 1),
            "  ".repeat(l + 2),
            "  ".repeat(l + 1)
        ));
    }
    for l in (0..n).rev() {
        src.push_str(&format!("{}end generate;\n", "  ".repeat(l + 1)));
    }
    src.push_str("end architecture;\n");
    src
}

/// The work of elaborating a for generate statement grows linearly in the
/// blocks it represents, up to 100,000 of them, and that of nested
/// generate statements linearly in their blocks: each block copies the
/// environment of its statement once, and its instances with equal
/// headers share one elaboration.
#[test]
fn generate_work_is_linear_in_blocks() {
    let run = |src: &str| {
        let s = counting(&[("t.vhd", "work", src)]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        let steps = s.take_steps();
        let runs = s.take_executions();
        let total: usize = steps.values().sum();
        (
            report.metrics.blocks,
            report.metrics.instances,
            runs.get("elab_block").copied().unwrap_or(0),
            steps.get("elab environment copy").copied().unwrap_or(0),
            total,
        )
    };
    let (a, b, c) = (
        run(&generated(25_000)),
        run(&generated(50_000)),
        run(&generated(100_000)),
    );
    assert_eq!((a.0, b.0, c.0), (25_000, 50_000, 100_000), "{a:?}");
    assert_eq!((a.1, c.1), (25_001, 100_001), "{a:?} {c:?}");
    // The root and the two headers of the leaf.
    assert_eq!((a.2, c.2), (3, 3), "{a:?} {c:?}");
    // One environment per block, and equal work for each further 25,000
    // and 50,000 blocks.
    assert_eq!(
        (a.3 - a.0, b.3 - b.0),
        (c.3 - c.0, c.3 - c.0),
        "{a:?} {b:?} {c:?}"
    );
    assert_eq!(2 * (b.4 - a.4), c.4 - b.4, "{a:?} {b:?} {c:?}");
    let (x, y, z) = (run(&nested(8)), run(&nested(9)), run(&nested(10)));
    assert_eq!((x.0, y.0, z.0), (510, 1022, 2046));
    // One environment per block, whatever its depth, which it shares with
    // the blocks around it; the rest of the work grows with the source,
    // by as much for each further level.
    assert_eq!((x.3, y.3, z.3), (510, 1022, 2046), "{x:?} {y:?} {z:?}");
    assert_eq!(
        (y.4 - y.3) - (x.4 - x.3),
        (z.4 - z.3) - (y.4 - y.3),
        "{x:?} {y:?} {z:?}"
    );
}

/// The limit on instances bounds the work of the query that elaborates a
/// for generate statement, whatever its range: blocks and the instances in
/// them count together, and the query stops one beyond the limit, so a
/// range of 90 values with an instance in each block, under a limit of
/// 100, generates about half the limit in blocks, not 90, and the walk
/// reports one DT0435.
#[test]
fn the_limit_bounds_the_work_of_a_generate_statement() {
    let s = counting(&[("t.vhd", "work", &generated(90))]);
    let mut req = ElabRequest::new("work", "top");
    req.max_instances = 100;
    let report = s.elab(&req).expect("root");
    let codes: Vec<String> = report
        .diagnostics
        .iter()
        .map(|(_, d)| d.code.to_string())
        .collect();
    assert_eq!(codes, ["DT0435"], "{:?}", diagnostics(&report));
    let steps = s.take_steps();
    let copies = steps.get("elab environment copy").copied().unwrap_or(0);
    // One for each block the query generates, a block and its instance at
    // a time up to one beyond the limit, and a few for the root; 98 when
    // the query counts blocks alone.
    assert!(copies <= 60, "{copies} environment copies: {steps:?}");
    assert_eq!(report.metrics.blocks, 50, "{:?}", report.metrics);
}

const GEN_TOP: &str = "entity top is
end entity;
architecture a of top is
  signal s : bit_vector(3 downto 0);
begin
  ga : for i in 0 to 1 generate
    constant w : positive := 4;
  begin
    u : entity work.leaf_a generic map (w => w) port map (d => s(w - 1 downto 0));
  end generate;
  gb : if true generate
    v : entity work.leaf_b generic map (w => 2);
  end generate;
end architecture;
";

/// An edit inside the body of one generate statement elaborates again the
/// design entity that holds it and the instances whose headers the edit
/// changes, and reuses the others; an edit inside a generate body of an
/// instantiated architecture elaborates again only that architecture's
/// instances.
#[test]
fn an_edit_inside_a_generate_body_reelaborates_only_its_dependents() {
    let leaf_b = LEAF_B.replace(
        "  constant k : natural := w + 1;\nbegin\n",
        "  constant k : natural := w + 1;\nbegin\n  g : for j in 1 to w generate\n    constant m : natural := j + 1;\n  begin\n  end generate;\n",
    );
    let mut s = session(&[
        ("a.vhd", "work", LEAF_A),
        ("b.vhd", "work", &leaf_b),
        ("top.vhd", "work", GEN_TOP),
    ]);
    let req = ElabRequest::new("work", "top");
    let first = s.elab(&req).expect("root");
    assert!(diagnostics(&first).is_empty(), "{:?}", diagnostics(&first));
    let runs = s.take_executions();
    // top, leaf_a once for both blocks, leaf_b.
    assert_eq!(runs.get("elab_block").copied(), Some(3), "{runs:?}");
    // The constant feeding the instance's generic changes: top and the
    // new header of leaf_a; leaf_b is reused.
    s.set_file(
        SourceId(2),
        "top.vhd",
        "work",
        GEN_TOP.replace("constant w : positive := 4;", "constant w : positive := 3;"),
    );
    let second = s.elab(&req).expect("root");
    assert!(
        diagnostics(&second).is_empty(),
        "{:?}",
        diagnostics(&second)
    );
    let runs = s.take_executions();
    assert_eq!(runs.get("elab_block").copied(), Some(2), "{runs:?}");
    let text = downto::dump::elab(&second);
    assert!(text.contains("constant k : natural = 6"), "{text}");
    // An edit inside the generate body of leaf_b: leaf_b alone.
    s.set_file(
        SourceId(1),
        "b.vhd",
        "work",
        leaf_b.replace("j + 1", "j + 2"),
    );
    let third = s.elab(&req).expect("root");
    let runs = s.take_executions();
    assert_eq!(runs.get("elab_block").copied(), Some(1), "{runs:?}");
    let text = downto::dump::elab(&third);
    assert!(text.contains("constant m : natural = 4"), "{text}");
}

/// A root with `n` concurrent signal assignments, each driving its own
/// element of one signal and reading another, and `n` processes, each
/// with a variable and an assignment to an element of a third signal.
fn statements(n: usize) -> String {
    let mut src = format!(
        "entity top is\nend entity;\narchitecture a of top is\n  signal a, s, t : bit_vector(0 to {});\nbegin\n",
        n - 1
    );
    for i in 0..n {
        src.push_str(&format!("  s({i}) <= a({i}) after 1 ns;\n"));
        src.push_str(&format!(
            "  p{i} : process (a) is\n    variable v : bit := '0';\n  begin\n    t({i}) <= v xor a({i});\n  end process;\n"
        ));
    }
    src.push_str("end architecture;\n");
    src
}

/// A root whose for generate statement represents `n` blocks, each with
/// a process that drives its own element of one signal.
fn generated_processes(n: usize) -> String {
    format!(
        "entity top is\nend entity;\narchitecture a of top is\n  signal s : bit_vector(0 to {last});\nbegin\n\
         \x20 g : for i in 0 to {last} generate\n    p : process is\n      variable v : bit := '1';\n    begin\n\
         \x20     s(i) <= v;\n      wait;\n    end process;\n  end generate;\nend architecture;\n",
        last = n - 1
    )
}

/// A root with one unresolved signal that `n` concurrent assignments at
/// `n` places drive.
fn many_sources(n: usize) -> String {
    let mut src = String::from("entity top is\nend entity;\narchitecture a of top is\n  signal s : bit;\nbegin\n");
    for _ in 0..n {
        src.push_str("  s <= '1';\n");
    }
    src.push_str("end architecture;\n");
    src
}

/// The work of elaborating processes grows linearly in the statements: the
/// shape of each process (its sensitivity and the prefixes it drives) is
/// computed once per statement, each process is elaborated once per block
/// with one driver per prefix, and the check of the sources of a signal
/// takes each source once. A process in a generated block shares its
/// shape with the others of its statement. A report of a signal with sources at
/// many places counts each source once.
#[test]
fn process_work_is_linear_in_statements() {
    let run = |src: &str| {
        let s = counting(&[("t.vhd", "work", src)]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        let steps = s.take_steps();
        let runs = s.take_executions();
        let total: usize = steps.values().sum();
        let step = |k: &str| steps.get(k).copied().unwrap_or(0);
        (
            report.metrics.processes,
            report.metrics.drivers,
            step("elab process"),
            step("elab driver"),
            step("elab source"),
            runs.get("process_shape").copied().unwrap_or(0),
            total,
        )
    };
    let (a, b, c) = (
        run(&statements(500)),
        run(&statements(1000)),
        run(&statements(2000)),
    );
    assert_eq!((a.0, b.0, c.0), (1000, 2000, 4000), "{a:?}");
    assert_eq!((a.1, c.1), (1000, 4000), "{a:?} {c:?}");
    assert_eq!((a.2, a.3, a.4), (1000, 1000, 1000), "{a:?}");
    assert_eq!((c.2, c.3, c.4), (4000, 4000, 4000), "{c:?}");
    // One shape query per process statement with a body of its own.
    assert_eq!((a.5, c.5), (500, 2000), "{a:?} {c:?}");
    assert_eq!(2 * (b.6 - a.6), c.6 - b.6, "{a:?} {b:?} {c:?}");
    let (x, y, z) = (
        run(&generated_processes(25_000)),
        run(&generated_processes(50_000)),
        run(&generated_processes(100_000)),
    );
    assert_eq!((x.0, z.0), (25_000, 100_000), "{x:?} {z:?}");
    assert_eq!((x.1, z.1), (25_000, 100_000), "{x:?} {z:?}");
    assert_eq!((x.5, z.5), (1, 1), "{x:?} {z:?}");
    assert_eq!(2 * (y.6 - x.6), z.6 - y.6, "{x:?} {y:?} {z:?}");
    // One report of a signal with sources at many places takes each
    // source once, with every place counted in a map.
    let report = |n: usize| {
        let s = counting(&[("t.vhd", "work", &many_sources(n))]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        let found = diagnostics(&report);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains(&format!("has {n} sources")), "{found:?}");
        let steps = s.take_steps();
        (
            steps.get("elab report source").copied().unwrap_or(0),
            steps.values().sum::<usize>(),
            steps.get("elab report place").copied().unwrap_or(0),
        )
    };
    let (x, y, z) = (report(10_000), report(20_000), report(40_000));
    assert_eq!((x.0, z.0), (10_000, 40_000), "{x:?} {z:?}");
    // Each source is looked up among the places kept so far, and only
    // the four places the notes name are kept: 0, 1, 2 and 3 places for
    // the first sources, then 4 for each other one.
    assert_eq!((x.2, z.2), (39_990, 159_990), "{x:?} {z:?}");
    assert_eq!(2 * (y.2 - x.2), z.2 - y.2, "{x:?} {y:?} {z:?}");
    assert_eq!(2 * (y.1 - x.1), z.1 - y.1, "{x:?} {y:?} {z:?}");
}

/// An edit of the body of one process elaborates again only the
/// instances of its architecture and computes again only the shape of
/// that process; the root, the other entity's instances and their
/// processes are reused, and the drivers the edit adds reach the root's
/// signal.
#[test]
fn an_edit_of_one_process_body_reelaborates_only_its_instances() {
    let leaf_a = "entity leaf_a is
  port (q : out bit);
end entity;
architecture a of leaf_a is
begin
  drive : process is
  begin
    q <= '1';
    wait;
  end process;
end architecture;
";
    let leaf_b = "entity leaf_b is
  port (q : out bit_vector(1 downto 0));
end entity;
architecture a of leaf_b is
begin
  drive : process is
  begin
    q(0) <= '1';
    wait;
  end process;
end architecture;
";
    let top = "entity top is
end entity;
architecture a of top is
  signal x, y : bit;
  signal v, w : bit_vector(1 downto 0);
begin
  a0 : entity work.leaf_a port map (q => x);
  a1 : entity work.leaf_a port map (q => y);
  b0 : entity work.leaf_b port map (q => v);
  b1 : entity work.leaf_b port map (q => w);
end architecture;
";
    let mut s = session(&[
        ("a.vhd", "work", leaf_a),
        ("b.vhd", "work", leaf_b),
        ("top.vhd", "work", top),
    ]);
    let req = ElabRequest::new("work", "top");
    let first = s.elab(&req).expect("root");
    assert!(diagnostics(&first).is_empty(), "{:?}", diagnostics(&first));
    let runs = s.take_executions();
    // top, leaf_a once for a0 and a1, leaf_b once for b0 and b1.
    assert_eq!(runs.get("elab_block").copied(), Some(3), "{runs:?}");
    assert_eq!(runs.get("process_shape").copied(), Some(2), "{runs:?}");
    assert!(
        first
            .facts
            .contains(&"driver :top v :top:b0:drive (0)".to_owned()),
        "{:?}",
        first.facts
    );
    s.set_file(
        SourceId(1),
        "b.vhd",
        "work",
        leaf_b.replace("q(0) <= '1';", "q <= \"10\";"),
    );
    let second = s.elab(&req).expect("root");
    assert!(
        diagnostics(&second).is_empty(),
        "{:?}",
        diagnostics(&second)
    );
    let runs = s.take_executions();
    assert_eq!(runs.get("elab_block").copied(), Some(1), "{runs:?}");
    assert_eq!(runs.get("process_shape").copied(), Some(1), "{runs:?}");
    for fact in ["driver :top v :top:b0:drive", "driver :top w :top:b1:drive"] {
        assert!(
            second.facts.contains(&fact.to_owned()),
            "{fact} {:?}",
            second.facts
        );
    }
}

/// An edit of an index expression in the prefix of a name, and one of the
/// attributes of an implicit signal, give the process the sensitivity a new
/// session finds (LRM 10.2), and compute again the shape of that process
/// alone.
#[test]
fn an_edit_of_an_index_expression_updates_the_sensitivity_of_its_process_alone() {
    let source = |x: &str, y: &str| {
        format!(
            "entity top is
end entity;
architecture a of top is
  type vec is array (0 to 1) of bit_vector(0 to 1);
  signal m : vec;
  signal i, j, k : integer range 0 to 1;
  signal p, q : bit;
begin
  one : process (all) is
  begin
    p <= {x};
  end process;
  two : process (all) is
  begin
    q <= {y};
  end process;
end architecture;
"
        )
    };
    let req = ElabRequest::new("work", "top");
    let nested = "m(0)(1)'delayed(1 ns)'delayed(1 ns)";
    let mut s = session(&[("top.vhd", "work", &source("m(i)(j)", nested))]);
    let first = downto::dump::elab(&s.elab(&req).expect("root"));
    for line in [
        "sensitivity all: m, i, j\n",
        "sensitivity all: m(0)(1)'delayed'delayed\n",
    ] {
        assert!(first.contains(line), "no {line:?} in\n{first}");
    }
    s.take_executions();
    for (x, y, line) in [
        ("m(k)(j)", nested, "sensitivity all: m, k, j\n"),
        (
            "m(k)(j)",
            "m(0)(1)'delayed(1 ns)'transaction",
            "sensitivity all: m(0)(1)'delayed'transaction\n",
        ),
    ] {
        let text = source(x, y);
        s.set_file(SourceId(0), "top.vhd", "work", text.clone());
        let edited = downto::dump::elab(&s.elab(&req).expect("root"));
        assert!(edited.contains(line), "no {line:?} in\n{edited}");
        let runs = s.take_executions();
        assert_eq!(runs.get("process_shape").copied(), Some(1), "{runs:?}");
        let fresh = session(&[("top.vhd", "work", &text)]);
        assert_eq!(
            edited,
            downto::dump::elab(&fresh.elab(&req).expect("root"))
        );
    }
}

/// An edit of a subprogram changes the set of the processes that call it,
/// directly or through others (LRM 4.3, 11.3), and what no process calls
/// changes none. A subprogram that reads the same signals after the edit
/// gives no process a new shape.
#[test]
fn an_edit_of_a_subprogram_updates_the_sensitivity_of_the_processes_that_call_it() {
    let source = |f: &str, h: &str| {
        format!(
            "entity top is
end entity;
architecture a of top is
  signal p, q, r, s : bit;
  impure function h return bit is
  begin
    return {h};
  end function;
  impure function f return bit is
  begin
    return {f};
  end function;
  impure function g return bit is
  begin
    return p xor f;
  end function;
begin
  one : process (all) is
  begin
    assert g = '1';
  end process;
  two : process (all) is
  begin
    assert s = '1';
  end process;
end architecture;
"
        )
    };
    let req = ElabRequest::new("work", "top");
    let mut s = session(&[("top.vhd", "work", &source("q", "q"))]);
    let first = downto::dump::elab(&s.elab(&req).expect("root"));
    assert!(first.contains("sensitivity all: p, q\n"), "{first}");
    s.take_executions();
    for (f, h, line, shapes) in [
        ("r", "q", "sensitivity all: p, r\n", 1),
        ("r", "s", "sensitivity all: p, r\n", 0),
        ("not r", "s", "sensitivity all: p, r\n", 0),
        ("not r and h", "s", "sensitivity all: p, r, s\n", 1),
        ("not r and h", "q", "sensitivity all: p, r, q\n", 1),
    ] {
        let text = source(f, h);
        s.set_file(SourceId(0), "top.vhd", "work", text.clone());
        let edited = downto::dump::elab(&s.elab(&req).expect("root"));
        assert!(edited.contains(line), "no {line:?} in\n{edited}");
        let runs = s.take_executions();
        assert_eq!(
            runs.get("process_shape").copied().unwrap_or(0),
            shapes,
            "{f} {h} {runs:?}"
        );
        let fresh = session(&[("top.vhd", "work", &text)]);
        assert_eq!(
            edited,
            downto::dump::elab(&fresh.elab(&req).expect("root"))
        );
    }
}

/// An edit of what a called subprogram declares, of the generics of a package
/// instance or of the actual of a formal generic subprogram gives the set of a
/// new session (LRM 4.9, 6.5.6.2, 9.4.2).
#[test]
fn an_edit_of_what_a_subprogram_goes_by_updates_the_sensitivity() {
    let source = |k: &str, map: &str| {
        format!(
            "package gp is
  generic (n : natural; impure function f return bit);
  signal own : bit_vector(0 to 7);
  impure function g return bit;
end package;
package body gp is
  impure function g return bit is
  begin
    return own(n) xor f;
  end function;
end package body;
entity top is
end entity;
architecture a of top is
  signal s : bit_vector(0 to 7);
  impure function one return bit is
    constant k : natural := {k};
  begin
    return s(k);
  end function;
  impure function two return bit is
  begin
    return s(7);
  end function;
  package p is new work.gp generic map ({map});
begin
  process (all) is
  begin
    assert p.g = '1';
  end process;
end architecture;
"
        )
    };
    let req = ElabRequest::new("work", "top");
    let mut s = session(&[("top.vhd", "work", &source("1", "1, one"))]);
    s.elab(&req).expect("root");
    for (k, map, set) in [
        ("1", "1, one", "own(1), s(1)"),
        ("2", "1, one", "own(1), s(2)"),
        ("2", "3, one", "own(3), s(2)"),
        ("2", "3, two", "own(3), s(7)"),
        ("4", "3, one", "own(3), s(4)"),
    ] {
        let text = source(k, map);
        s.set_file(SourceId(0), "top.vhd", "work", text.clone());
        let edited = downto::dump::elab(&s.elab(&req).expect("root"));
        let line = format!("sensitivity all: {set}\n");
        assert!(edited.contains(&line), "no {line:?} in\n{edited}");
        let fresh = session(&[("top.vhd", "work", &text)]);
        assert_eq!(
            edited,
            downto::dump::elab(&fresh.elab(&req).expect("root"))
        );
    }
}

/// A root whose environment holds a generic, with `n` processes that each
/// drive one element of a signal through an object alias.
fn aliased_processes(n: usize) -> String {
    let mut src = format!(
        "entity top is\n  generic (w : positive := {n});\nend entity;\narchitecture a of top is\n  signal s : bit_vector(0 to w - 1);\nbegin\n"
    );
    for i in 0..n {
        src.push_str(&format!(
            "  p{i} : process is\n    alias e : bit is s({i});\n  begin\n    e <= '1';\n    wait;\n  end process;\n"
        ));
    }
    src.push_str("end architecture;\n");
    src
}

/// The object alias of a process is bound in an environment of the
/// process's own, so elaborating it copies nothing of the environment of
/// its block: the copies the root makes do not grow with the processes,
/// and each process drives the element its alias names.
#[test]
fn an_alias_of_a_process_copies_no_environment() {
    let run = |n: usize| {
        let s = counting(&[("t.vhd", "work", &aliased_processes(n))]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        assert_eq!(report.metrics.drivers, n, "{:?}", report.metrics);
        let steps = s.take_steps();
        steps.get("elab environment copy").copied().unwrap_or(0)
    };
    let (a, b) = (run(100), run(200));
    assert_eq!(a, b, "{a} and {b} environment copies");
    assert!(a <= 2, "{a} environment copies");
}

/// A root with `m` instances of a leaf, each with its own generic and so
/// its own header, a block whose `n` constants each read a constant of one
/// of them through an external name, and a for generate statement whose
/// `n` blocks each alias a signal of the first one through an external
/// name.
fn externals(n: usize, m: usize) -> String {
    let mut src = String::from(
        "entity leaf is\n  generic (id : natural);\nend entity;\n\
         architecture a of leaf is\n  constant k : natural := id * 2;\n  signal s : bit;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\nbegin\n",
    );
    for i in 0..m {
        src.push_str(&format!(
            "  u{i} : entity work.leaf generic map (id => {i});\n"
        ));
    }
    src.push_str("  b : block\n");
    for j in 0..n {
        src.push_str(&format!(
            "    constant c{j} : natural := << constant .top.u{}.k : natural >>;\n",
            j % m
        ));
    }
    src.push_str("  begin\n  end block;\n");
    src.push_str(&format!(
        "  g : for i in 0 to {} generate\n    alias x is << signal .top.u0.s : bit >>;\n  begin\n  end generate;\nend architecture;\n",
        n - 1
    ));
    src
}

/// Binding external names grows linearly in the names and the instances
/// they name: each name is bound once in each walk of the hierarchy, by
/// steps along its pathname, the walk is repeated a fixed number of times,
/// and an instance finds the bindings of each of its regions without
/// searching those of the others.
#[test]
fn external_name_work_is_linear_in_names_and_instances() {
    let run = |n: usize, m: usize| {
        let s = counting(&[("t.vhd", "work", &externals(n, m))]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        assert_eq!(report.metrics.externals, 2 * n, "{:?}", report.metrics);
        assert_eq!(report.metrics.bound_externals, 2 * n);
        let text = downto::dump::elab(&report);
        assert!(
            text.contains(&format!("constant c{} : natural = {}", n - 1, 2 * ((n - 1) % m))),
            "{text}"
        );
        let steps = s.take_steps();
        let runs = s.take_executions();
        let elab: usize = steps
            .iter()
            .filter(|(k, _)| k.starts_with("elab"))
            .map(|(_, v)| v)
            .sum();
        (
            steps.get("elab external bind").copied().unwrap_or(0),
            steps.get("elab external step").copied().unwrap_or(0),
            runs.get("elab_block").copied().unwrap_or(0),
            elab,
        )
    };
    let (a, b, c) = (run(200, 50), run(400, 100), run(800, 200));
    // Each name bound in each of the same number of walks, by the three
    // steps of its pathname.
    assert_eq!((2 * a.0, 2 * b.0), (b.0, c.0), "{a:?} {b:?} {c:?}");
    assert_eq!((3 * a.0, 3 * b.0), (a.1, b.1), "{a:?} {b:?} {c:?}");
    // Each leaf elaborated once, as the binding changes nothing in its
    // header, and the root once in each of the two walks.
    assert_eq!((a.2, b.2, c.2), (52, 102, 202), "{a:?} {b:?} {c:?}");
    // The rest of the work of elaboration, by as much for each doubling.
    assert_eq!(2 * (b.3 - a.3), c.3 - b.3, "{a:?} {b:?} {c:?}");
}

/// The value of an external constant follows edits of the unit that
/// declares its object and of the unit that names it: after each edit the
/// dump holds the new value, and the instances of a third unit that takes
/// no part are reused.
#[test]
fn an_edit_of_a_named_object_or_of_the_name_is_seen_through_external_names() {
    let target = "entity target is
end entity;
architecture a of target is
  constant k : natural := 4;
  signal s : bit;
begin
end architecture;
";
    let reader = "entity reader is
end entity;
architecture a of reader is
  constant seen : natural := << constant .top.t.k : natural >>;
begin
  watch : process (<< signal .top.t.s : bit >>) is
  begin
  end process;
end architecture;
";
    let other = "entity other is
end entity;
architecture a of other is
  constant c : natural := 1;
begin
end architecture;
";
    let top = "entity top is
end entity;
architecture a of top is
begin
  t : entity work.target;
  r : entity work.reader;
  o : entity work.other;
end architecture;
";
    let mut s = session(&[
        ("target.vhd", "work", target),
        ("reader.vhd", "work", reader),
        ("other.vhd", "work", other),
        ("top.vhd", "work", top),
    ]);
    let req = ElabRequest::new("work", "top");
    let first = s.elab(&req).expect("root");
    assert!(diagnostics(&first).is_empty(), "{:?}", diagnostics(&first));
    let text = downto::dump::elab(&first);
    assert!(text.contains("constant seen : natural = 4"), "{text}");
    s.take_executions();
    s.set_file(
        SourceId(0),
        "target.vhd",
        "work",
        target.replace(":= 4", ":= 6"),
    );
    let second = s.elab(&req).expect("root");
    assert!(diagnostics(&second).is_empty(), "{:?}", diagnostics(&second));
    let text = downto::dump::elab(&second);
    assert!(text.contains("constant seen : natural = 6"), "{text}");
    assert!(text.contains("sensitivity :top:t:s"), "{text}");
    let runs = s.take_executions();
    // The target and the reader, whose binding changed; never the other.
    assert_eq!(runs.get("elab_block").copied(), Some(2), "{runs:?}");
    s.set_file(
        SourceId(1),
        "reader.vhd",
        "work",
        reader.replace(
            "<< constant .top.t.k : natural >>",
            "<< constant .top.t.k : natural >> * 10",
        ),
    );
    let third = s.elab(&req).expect("root");
    assert!(diagnostics(&third).is_empty(), "{:?}", diagnostics(&third));
    let text = downto::dump::elab(&third);
    assert!(text.contains("constant seen : natural = 60"), "{text}");
    let runs = s.take_executions();
    // Only the reader: once in the walk without bindings and once in the
    // walk with them.
    assert_eq!(runs.get("elab_block").copied(), Some(2), "{runs:?}");
    // A name that no longer finds its object is reported where it is.
    s.set_file(
        SourceId(0),
        "target.vhd",
        "work",
        target.replace("constant k", "constant j"),
    );
    let fourth = s.elab(&req).expect("root");
    let d = diagnostics(&fourth);
    assert!(
        d.iter().any(|x| x.starts_with("reader.vhd:") && x.contains("DT0461")),
        "{d:?}"
    );
}

/// Elaboration and its dump never panic on mutated fixtures with external
/// names, in the default mode or in strict mode.
#[test]
fn mutated_external_names_elaborate_without_panicking() {
    let mut paths = Vec::new();
    common::edits::lit_fixtures(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/elab"),
        &mut paths,
    );
    paths.sort();
    let inputs: Vec<String> = paths
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .filter(|t| t.contains("<<"))
        .collect();
    assert!(inputs.len() >= 10, "{}", inputs.len());
    let per_input = 600usize.div_ceil(inputs.len());
    let (total, _) = common::mutate::each_mutation(
        &inputs,
        0x0E87_E2A1_0000_0005,
        per_input,
        Session::default,
        |s, m| {
            s.set_file(SourceId(0), "m.vhd", "work", m);
            // Both modes: strict mode adds the deviations of the table.
            for strict in [false, true] {
                s.set_strict(strict);
                if let Ok(report) = s.elab(&ElabRequest::new("work", "top")) {
                    let _ = downto::dump::elab(&report);
                }
            }
        },
    );
    assert!(total >= 600, "{total}");
}

/// A root with `n` object aliases in its architecture: of a signal, or of
/// an external name of a signal when `external` holds.
fn aliases(n: usize, external: bool) -> String {
    let mut src = String::from(
        "entity top is\nend entity;\narchitecture a of top is\n  signal s : bit;\n",
    );
    for j in 0..n {
        if external {
            src.push_str(&format!("  alias a{j} is << signal .top.s : bit >>;\n"));
        } else {
            src.push_str(&format!("  alias a{j} is s;\n"));
        }
    }
    src.push_str("begin\nend architecture;\n");
    src
}

/// Many object aliases in one region cost work linear in their number:
/// following the name of each alias looks up the resolution of its own
/// expressions and copies nothing of its arena, with or without external
/// names. In a project without external names, elaboration does not
/// follow them at all.
#[test]
fn alias_work_is_linear_in_the_aliases_of_one_region() {
    // An entity elsewhere in the project with an external name.
    let other = "entity other is\nend entity;\narchitecture a of other is\n  \
                 signal t : bit;\n  alias b is << signal .other.t : bit >>;\nbegin\nend architecture;\n";
    for (external, elsewhere) in [(false, false), (false, true), (true, false)] {
        let run = |n: usize| {
            let mut src = aliases(n, external);
            if elsewhere {
                src.push_str(other);
            }
            let s = counting(&[("t.vhd", "work", &src)]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            assert!(
                diagnostics(&report).is_empty(),
                "{:?}",
                diagnostics(&report)
            );
            let steps = s.take_steps();
            let runs = s.take_executions();
            (
                steps.get("infer alias name").copied().unwrap_or(0),
                runs.get("alias_res").copied().unwrap_or(0),
                steps
                    .iter()
                    .filter(|(k, _)| k.starts_with("elab"))
                    .map(|(_, v)| v)
                    .sum::<usize>(),
            )
        };
        let (a, b, c) = (run(1000), run(2000), run(4000));
        // One step for each alias, each time its name is followed.
        assert_eq!((2 * a.0, 2 * b.0), (b.0, c.0), "{external} {a:?} {b:?} {c:?}");
        if external || elsewhere {
            assert!(a.0 >= 1000, "{a:?}");
        } else {
            assert_eq!(c.0, 0, "{c:?}");
        }
        // The resolution of the arena's names is computed once.
        assert!(a.1 <= 2 && c.1 <= 2, "{a:?} {c:?}");
        assert_eq!(2 * (b.2 - a.2), c.2 - b.2, "{external} {a:?} {b:?} {c:?}");
    }
}

/// A hierarchy of chains of `n` external constants, each value one more
/// than the one it reads, in several shapes: instances whose generics read
/// the instance before them, from the root; architectures that read the
/// instance before them, beside them; generics that read an instance two
/// levels down; and `n` architectures that all read one instance.
fn chains(n: usize) -> String {
    let mut src = String::from(
        "entity leaf is\n  generic (g : integer);\nend entity;\n\
         architecture a of leaf is\n  constant c : integer := g;\nbegin\nend architecture;\n\
         entity wrap is\n  generic (g : integer);\nend entity;\n\
         architecture a of wrap is\nbegin\n  v : entity work.leaf generic map (g => g);\nend architecture;\n\
         entity reader is\n  generic (k : integer);\nend entity;\n\
         architecture a of reader is\n  constant c : integer := << constant .top.u0.c : integer >> + k;\nbegin\nend architecture;\n\
         entity e0 is\nend entity;\narchitecture a of e0 is\n  constant c : integer := 1;\nbegin\nend architecture;\n",
    );
    for i in 1..=n {
        src.push_str(&format!(
            "entity e{i} is\nend entity;\narchitecture a of e{i} is\n  constant c : integer := << constant .top.s{}.c : integer >> + 1;\nbegin\nend architecture;\n",
            i - 1
        ));
    }
    src.push_str("entity top is\nend entity;\narchitecture a of top is\nbegin\n");
    src.push_str("  u0 : entity work.leaf generic map (g => 1);\n");
    src.push_str("  w0 : entity work.wrap generic map (g => 1);\n");
    src.push_str("  s0 : entity work.e0;\n");
    for i in 1..=n {
        let p = i - 1;
        src.push_str(&format!(
            "  u{i} : entity work.leaf generic map (g => << constant .top.u{p}.c : integer >> + 1);\n\
             \x20 w{i} : entity work.wrap generic map (g => << constant .top.w{p}.v.c : integer >> + 1);\n\
             \x20 s{i} : entity work.e{i};\n\
             \x20 r{i} : entity work.reader generic map (k => {i});\n"
        ));
    }
    src.push_str("end architecture;\n");
    src
}

/// A chain of external names costs work linear in its length: each value
/// settles in the walk that reaches it, whether an instance reads an
/// instance below it while it elaborates or an instance elaborated before
/// it, so the walks do not repeat once per link.
#[test]
fn external_chain_work_is_linear() {
    let run = |n: usize| {
        let s = counting(&[("t.vhd", "work", &chains(n))]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        let text = downto::dump::elab(&report);
        let last = n + 1;
        for (what, line) in [
            ("generic", format!("  u{n}: work.leaf(a)\n    generic g : integer = {last}\n")),
            ("nested", format!("  w{n}: work.wrap(a)\n    generic g : integer = {last}\n")),
            ("beside", format!("  s{n}: work.e{n}(a)\n    constant c : integer = {last}\n")),
            ("fan-in", format!("  r{n}: work.reader(a)\n    generic k : integer = {n}\n    constant c : integer = {last}\n")),
        ] {
            assert!(text.contains(&line), "{what} {n}:\n{text}");
        }
        let steps = s.take_steps();
        let runs = s.take_executions();
        (
            steps.get("elab external bind").copied().unwrap_or(0),
            runs.get("elab_block").copied().unwrap_or(0),
        )
    };
    let (a, b, c) = (run(20), run(40), run(80));
    // Each name is bound once per walk, in as many walks however long the
    // chains are.
    assert_eq!(2 * (b.0 - a.0), c.0 - b.0, "{a:?} {b:?} {c:?}");
    assert!(c.0 <= 3 * 4 * 80 + 40, "{c:?}");
    // Each instance is elaborated for a bounded number of headers.
    assert!(c.1 <= 4 * 5 * 80, "{a:?} {b:?} {c:?}");
    assert!(c.1 - b.1 <= 2 * (b.1 - a.1) + 20, "{a:?} {b:?} {c:?}");
}

/// `n` library packages in a chain, the first reading an external name in
/// its body and each other one the constant of the one before it through
/// a deferred constant, and `n` instances that each read the last one.
fn library_chain(n: usize) -> String {
    let mut src = String::from(
        "entity leaf is\n  generic (g : integer);\nend entity;\n\
         architecture a of leaf is\n  constant c : integer := g;\nbegin\nend architecture;\n\
         package p0 is\n  constant k : integer;\nend package;\n\
         package body p0 is\n  constant k : integer := << constant .top.u.c : integer >>;\nend package body;\n",
    );
    for i in 1..=n {
        let p = i - 1;
        src.push_str(&format!(
            "package p{i} is\n  constant k : integer;\nend package;\n\
             package body p{i} is\n  constant k : integer := work.p{p}.k + 1;\nend package body;\n"
        ));
    }
    src.push_str(&format!(
        "entity reader is\n  generic (j : integer);\nend entity;\n\
         architecture a of reader is\n  constant r : integer := work.p{n}.k + j;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\nbegin\n\
         \x20 u : entity work.leaf generic map (g => 1);\n"
    ));
    for i in 1..=n {
        src.push_str(&format!("  r{i} : entity work.reader generic map (j => {i});\n"));
    }
    src.push_str("end architecture;\n");
    src
}

/// The values elaboration gives the declarations of library packages cost
/// work linear in the packages and in the instances that read them: each
/// package is elaborated once per walk after those it reads, and every
/// instance shares one set of the values rather than a copy.
#[test]
fn library_package_value_work_is_linear() {
    let run = |n: usize| {
        let s = counting(&[("t.vhd", "work", &library_chain(n))]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        let text = downto::dump::elab(&report);
        let line = format!(
            "  r{n}: work.reader(a)\n    generic j : integer = {n}\n    constant r : integer = {}\n",
            2 * n + 1
        );
        assert!(text.contains(&line), "{n}:\n{text}");
        let steps = s.take_steps();
        let runs = s.take_executions();
        (
            steps
                .iter()
                .filter(|(k, _)| k.starts_with("elab"))
                .map(|(_, v)| v)
                .sum::<usize>(),
            runs.get("elab_block").copied().unwrap_or(0),
        )
    };
    let (a, b, c) = (run(50), run(100), run(200));
    assert!(c.0 - b.0 <= 2 * (b.0 - a.0) + 200, "{a:?} {b:?} {c:?}");
    assert!(c.1 - b.1 <= 2 * (b.1 - a.1) + 20, "{a:?} {b:?} {c:?}");
}

/// `n` library packages whose bodies form one cycle through the calls of
/// their functions, each calling the function of the next, and whose
/// deferred constants form a chain, each read from the body before, every
/// other one through a function of its own body: the constants of each
/// body are elaborated after the body they read.
fn library_body_cycle(n: usize) -> String {
    let mut src = String::from(
        "entity leaf is\n  generic (g : integer);\nend entity;\n\
         architecture a of leaf is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    for i in 0..=n {
        let next = (i + 1) % (n + 1);
        let (own, value) = if i == 0 {
            (String::new(), "<< constant .top.u.c : integer >>".to_string())
        } else if i % 2 == 1 {
            (
                format!(
                    "  function g return integer is begin return work.p{}.d + 1; end function;\n",
                    i - 1
                ),
                "g".to_string(),
            )
        } else {
            (String::new(), format!("work.p{}.d + 1", i - 1))
        };
        src.push_str(&format!(
            "package p{i} is\n  constant d : integer;\n  function f (x : integer) return integer;\nend package;\n\
             package body p{i} is\n{own}  constant d : integer := {value};\n\
             \x20 function f (x : integer) return integer is\n  begin\n    if x <= 0 then\n      return d;\n    end if;\n    return work.p{next}.f(x - 1);\n  end function;\nend package body;\n"
        ));
    }
    src.push_str(&format!(
        "entity reader is\nend entity;\n\
         architecture a of reader is\n  constant r : integer := work.p{n}.d;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\nbegin\n\
         \x20 u : entity work.leaf generic map (g => 1);\n  v : entity work.reader;\nend architecture;\n"
    ));
    src
}

/// Three library packages whose bodies depend on each other, named `x`,
/// `y` and `z` in turn, with the bodies in source order when `forward`
/// holds and in reverse order otherwise. The body of `x` calls its own
/// `g`, which calls `y.f`, which reads the deferred constant of `z`; the
/// body of `z` reads the declaration of `x`, calls its own `zg`, which
/// calls `y.f` only under a condition elaboration does not take, and has
/// a function calling into `x` that elaboration never calls.
fn library_roles(x: &str, y: &str, z: &str, forward: bool) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    src.push_str(&format!(
        "package {x} is\n  constant c1 : integer := << constant .top.u.c : integer >>;\n\
         \x20 function g2 return integer;\n  constant pc : integer;\nend package;\n\
         package {y} is\n  function f return integer;\n  constant qc : integer;\nend package;\n\
         package {z} is\n  constant k : integer;\nend package;\n"
    ));
    let mut bodies = vec![
        format!(
            "package body {x} is\n  function g2 return integer is begin return 1; end function;\n\
             \x20 function g return integer is begin return work.{y}.f; end function;\n\
             \x20 constant pc : integer := g + c1;\nend package body;\n"
        ),
        format!(
            "package body {y} is\n  function f return integer is begin return work.{z}.k; end function;\n\
             \x20 function h return integer is begin return work.{x}.g2; end function;\n\
             \x20 constant qc : integer := work.{x}.c1 + 1;\nend package body;\n"
        ),
        format!(
            "package body {z} is\n\
             \x20 function zg return integer is\n  begin\n    if work.{x}.c1 > 100 then\n      return work.{y}.f;\n    end if;\n    return 0;\n  end function;\n\
             \x20 constant k : integer := work.{x}.c1 * 10 + zg;\n\
             \x20 function h return integer is begin return work.{x}.pc; end function;\nend package body;\n"
        ),
    ];
    if !forward {
        bodies.reverse();
    }
    src.extend(bodies);
    src.push_str(&format!(
        "entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r1 : integer := work.{x}.pc;\n  constant r2 : integer := work.{y}.qc;\n\
         \x20 constant r3 : integer := work.{z}.k;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n"
    ));
    src
}

/// The order of library package bodies follows what their elaboration
/// reads and calls (LRM 14.2, 14.4.2.1), not the names of the packages or
/// the order of the source: every naming and both orders of the bodies
/// give the same values.
#[test]
fn library_body_order_ignores_names_and_source_order() {
    let names = ["pa", "pb", "pc"];
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for [i, j, k] in perms {
        for forward in [true, false] {
            let (x, y, z) = (names[i], names[j], names[k]);
            let s = session(&[("t.vhd", "work", &library_roles(x, y, z, forward))]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            assert!(
                diagnostics(&report).is_empty(),
                "{x} {y} {z} {forward}: {:?}",
                diagnostics(&report)
            );
            let text = downto::dump::elab(&report);
            let want = "    constant r1 : integer = 44\n    constant r2 : integer = 5\n    \
                        constant r3 : integer = 40\n";
            assert!(text.contains(want), "{x} {y} {z} {forward}:\n{text}");
        }
    }
}

/// Two library packages, named `p` and `q` in turn, with the bodies in
/// source order when `forward` holds and in reverse order otherwise. The
/// body of `p` calls its own `pg`, which calls `q.f`; the body of `q` calls
/// its own `qh`, which may call `p.g2` but never does at elaboration, in
/// the form `guard` selects: under an if statement, in a for loop of no
/// iteration, in a case alternative not chosen, as the right operand of a
/// short-circuit operator, as the default of a parameter the call
/// associates, or under an if statement of a subprogram `qh` calls.
fn library_guarded(guard: usize, p: &str, q: &str, forward: bool) -> String {
    let qh = match guard {
        0 => format!(
            "  function qh return integer is\n  begin\n    if work.{p}.c1 > 100 then\n      return work.{p}.g2;\n    end if;\n    return work.{p}.c1 + 1;\n  end function;\n"
        ),
        1 => format!(
            "  function qh return integer is\n  begin\n    for i in 1 to work.{p}.c1 - 10 loop\n      return work.{p}.g2;\n    end loop;\n    return work.{p}.c1 + 1;\n  end function;\n"
        ),
        2 => format!(
            "  function qh return integer is\n  begin\n    case work.{p}.c1 is\n      when 100 => return work.{p}.g2;\n      when others => return work.{p}.c1 + 1;\n    end case;\n  end function;\n"
        ),
        3 => format!(
            "  function qh return integer is\n  begin\n    if work.{p}.c1 < 100 or work.{p}.g2 = 1 then\n      return work.{p}.c1 + 1;\n    end if;\n    return 0;\n  end function;\n"
        ),
        4 => format!(
            "  function qi (x : integer := work.{p}.g2) return integer is\n  begin\n    return work.{p}.c1 + 1 + x;\n  end function;\n\
             \x20 function qh return integer is\n  begin\n    return qi(0);\n  end function;\n"
        ),
        _ => format!(
            "  function qh return integer is\n    function inner return integer is\n    begin\n      if work.{p}.c1 > 100 then\n        return work.{p}.g2;\n      end if;\n      return work.{p}.c1 + 1;\n    end function;\n  begin\n    return inner;\n  end function;\n"
        ),
    };
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    src.push_str(&format!(
        "package {p} is\n  constant c1 : integer := << constant .top.u.c : integer >>;\n\
         \x20 function g2 return integer;\n  constant pc : integer;\nend package;\n\
         package {q} is\n  function f return integer;\n  constant qc : integer;\nend package;\n"
    ));
    let mut bodies = vec![
        format!(
            "package body {p} is\n  function g2 return integer is begin return 1; end function;\n\
             \x20 function pg return integer is begin return work.{q}.f + c1; end function;\n\
             \x20 constant pc : integer := pg;\nend package body;\n"
        ),
        format!(
            "package body {q} is\n  function f return integer is begin return 5; end function;\n\
             {qh}  constant qc : integer := qh;\nend package body;\n"
        ),
    ];
    if !forward {
        bodies.reverse();
    }
    src.extend(bodies);
    src.push_str(&format!(
        "entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r1 : integer := work.{p}.pc;\n  constant r2 : integer := work.{q}.qc;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n"
    ));
    src
}

/// A call elaboration does not make needs nothing: whatever guards it,
/// under every naming of the packages and both orders of their bodies,
/// the body of `q` is elaborated when `p.pg` calls `q.f`, and both
/// constants have their values without a diagnostic (LRM 14.2, 14.4.2.1).
#[test]
fn a_call_elaboration_does_not_make_orders_nothing() {
    for guard in 0..6 {
        for (p, q) in [("pa", "pb"), ("pb", "pa")] {
            for forward in [true, false] {
                let s = session(&[("t.vhd", "work", &library_guarded(guard, p, q, forward))]);
                let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                assert!(
                    diagnostics(&report).is_empty(),
                    "{guard} {p} {q} {forward}: {:?}",
                    diagnostics(&report)
                );
                let text = downto::dump::elab(&report);
                let want = "    constant r1 : integer = 9\n    constant r2 : integer = 5\n";
                assert!(text.contains(want), "{guard} {p} {q} {forward}:\n{text}");
            }
        }
    }
}

/// Three library packages, named `x`, `y` and `z` in turn, whose bodies
/// read each other's deferred constants in a cycle, with the bodies in
/// source order when `forward` holds and in reverse order otherwise.
fn library_deferred_cycle(x: &str, y: &str, z: &str, forward: bool) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    for n in [x, y, z] {
        src.push_str(&format!(
            "package {n} is\n  constant d : integer;\nend package;\n"
        ));
    }
    let mut bodies = vec![
        format!("package body {x} is\n  constant d : integer := work.{y}.d + 1;\nend package body;\n"),
        format!("package body {y} is\n  constant d : integer := work.{z}.d + 1;\nend package body;\n"),
        format!(
            "package body {z} is\n  constant d : integer := work.{x}.d + << constant .top.u.c : integer >>;\nend package body;\n"
        ),
    ];
    if !forward {
        bodies.reverse();
    }
    src.extend(bodies);
    src.push_str(&format!(
        "entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r1 : integer := work.{x}.d;\n  constant r2 : integer := work.{y}.d;\n\
         \x20 constant r3 : integer := work.{z}.d;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n"
    ));
    src
}

/// Bodies that read each other's deferred constants in a cycle have no
/// order of elaboration: under every naming and both orders of the
/// bodies, the cycle is reported once (LRM 4.8, 14.2) and no constant on
/// it has a value.
#[test]
fn a_cycle_of_library_bodies_is_reported_once() {
    let names = ["pa", "pb", "pc"];
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for [i, j, k] in perms {
        for forward in [true, false] {
            let (x, y, z) = (names[i], names[j], names[k]);
            let s = session(&[("t.vhd", "work", &library_deferred_cycle(x, y, z, forward))]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            let found = diagnostics(&report);
            assert_eq!(found.len(), 1, "{x} {y} {z} {forward}: {found:?}");
            assert!(found[0].contains("DT0468"), "{x} {y} {z} {forward}: {found:?}");
            let text = downto::dump::elab(&report);
            let want = "    constant r1 : ?\n    constant r2 : ?\n    constant r3 : ?\n";
            assert!(text.contains(want), "{x} {y} {z} {forward}:\n{text}");
        }
    }
}

/// Two library packages, named `p` and `q`, with the package of `p`
/// declared first when `forward` holds. The declaration of `p` reads the
/// deferred constant of `q` between two constants that read an external
/// name, and the body of `q` reads the second of them, so the declaration
/// waits for the body and the body for a declaration after the read.
fn library_declaration_cycle(p: &str, q: &str, forward: bool) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    let mut units = vec![
        format!(
            "package {p} is\n  constant c1 : integer := << constant .top.u.c : integer >>;\n\
             \x20 constant c2 : integer := work.{q}.d + c1;\n  constant c3 : integer := c1 + 3;\nend package;\n"
        ),
        format!(
            "package {q} is\n  constant d : integer;\nend package;\n\
             package body {q} is\n  constant d : integer := work.{p}.c3 + 1;\nend package body;\n"
        ),
    ];
    if !forward {
        units.reverse();
    }
    src.extend(units);
    src.push_str(&format!(
        "entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r1 : integer := work.{p}.c2;\n  constant r2 : integer := work.{q}.d;\n\
         \x20 constant r3 : integer := work.{p}.c3;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n"
    ));
    src
}

/// A cycle that a read of a declaration not elaborated yet closes: the
/// declaration that waits for a body goes on first, with its read of the
/// deferred constant reported (LRM 4.8, 14.2), and the body then reads the
/// declaration after it, whichever package is named or declared first.
#[test]
fn a_declaration_read_on_a_cycle_waits_for_the_declaration() {
    for (p, q) in [("pa", "pb"), ("pb", "pa")] {
        for forward in [true, false] {
            let s = session(&[("t.vhd", "work", &library_declaration_cycle(p, q, forward))]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            let found = diagnostics(&report);
            assert_eq!(found.len(), 1, "{p} {q} {forward}: {found:?}");
            assert!(
                found[0].contains("DT0468") && found[0].contains(&format!("package @work.{p}")),
                "{p} {q} {forward}: {found:?}"
            );
            let text = downto::dump::elab(&report);
            let want = "    constant r1 : ?\n    constant r2 : integer = 8\n    constant r3 : integer = 7\n";
            assert!(text.contains(want), "{p} {q} {forward}:\n{text}");
        }
    }
}

/// Three library packages in the roles `p`, `q` and `s`, with their units
/// in the source order `order` gives. The declaration of `p` reads the
/// deferred constant of `q`, whose full declaration reads `p`; the
/// declaration of `q` reads the deferred constant of `s`; and the body of
/// `s` reads a declaration of `p` after the read: one cycle through two
/// reads of deferred constants and a read of a declaration.
fn library_three_cycle([p, q, s]: [&str; 3], order: [usize; 3]) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    let units = [
        format!(
            "package {p} is\n  constant c1 : integer := << constant .top.u.c : integer >>;\n\
             \x20 constant c2 : integer := work.{q}.d + c1;\n  constant c3 : integer := c1 + 3;\nend package;\n"
        ),
        format!(
            "package {q} is\n  constant k : integer := work.{s}.d + 1;\n  constant d : integer;\nend package;\n\
             package body {q} is\n  constant d : integer := work.{p}.c1 + 1;\nend package body;\n"
        ),
        format!(
            "package {s} is\n  constant d : integer;\nend package;\n\
             package body {s} is\n  constant d : integer := work.{p}.c3 + 1;\nend package body;\n"
        ),
    ];
    for i in order {
        src.push_str(&units[i]);
    }
    src.push_str(&format!(
        "entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r1 : integer := work.{p}.c2;\n  constant r2 : integer := work.{q}.k;\n\
         \x20 constant r3 : integer := work.{s}.d;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n"
    ));
    src
}

/// A cycle through two reads of deferred constants and a read of a
/// declaration is entered where the hierarchy first uses one of its
/// packages, `p` here (LRM 14.2), and is reported once, at the read that
/// package waits for, with the same values, under every naming of the
/// packages and every source order.
#[test]
fn a_cycle_through_declarations_is_reported_once() {
    let names = ["pa", "pb", "pc"];
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for [i, j, k] in perms {
        let roles = [names[i], names[j], names[k]];
        for order in perms {
            let s = session(&[("t.vhd", "work", &library_three_cycle(roles, order))]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            let found = diagnostics(&report);
            assert_eq!(found.len(), 1, "{roles:?} {order:?}: {found:?}");
            assert!(
                found[0].contains("DT0468") && found[0].contains(&format!("package @work.{}", roles[0])),
                "{roles:?} {order:?}: {found:?}"
            );
            let text = downto::dump::elab(&report);
            let want = "    constant r1 : ?\n    constant r2 : integer = 9\n    constant r3 : integer = 8\n";
            assert!(text.contains(want), "{roles:?} {order:?}:\n{text}");
        }
    }
}

/// Library packages elaborated on demand give, after each edit in one
/// session, what a fresh session gives for the same text: cycles,
/// untaken calls, guarded calls and orders of the source, one after the
/// other.
#[test]
fn library_parts_after_edits_match_a_fresh_elaboration() {
    let texts = [
        library_three_cycle(["pa", "pb", "pc"], [0, 1, 2]),
        library_guarded(0, "pa", "pb", true),
        library_declaration_cycle("pa", "pb", false),
        library_three_cycle(["pc", "pa", "pb"], [2, 0, 1]),
        library_deferred_cycle("pa", "pb", "pc", true),
        library_roles("pa", "pb", "pc", false),
        library_guarded(3, "pb", "pa", false),
        library_three_cycle(["pa", "pb", "pc"], [0, 1, 2]),
    ];
    let req = ElabRequest::new("work", "top");
    let mut s = session(&[("t.vhd", "work", &texts[0])]);
    for (i, text) in texts.iter().enumerate() {
        s.set_file(SourceId(0), "t.vhd", "work", text.as_str());
        let edited = s.elab(&req).expect("root");
        let fresh = session(&[("t.vhd", "work", text)])
            .elab(&req)
            .expect("root");
        assert_eq!(
            downto::dump::elab(&edited),
            downto::dump::elab(&fresh),
            "{i}"
        );
        assert_eq!(diagnostics(&edited), diagnostics(&fresh), "{i}");
    }
}

/// Two library packages in the roles `p1` and `p2`, whose bodies read each
/// other's deferred constants. `p1` reads an external name `a`, and its
/// body gives `b` the value of `p2.d` plus `a`; the body of `p2` gives `e`
/// the value of `p1.b` plus one, and `d` the value 5 before it in shape 1,
/// `p1.a` plus one before it in shape 2, and 5 after it in shape 3. The
/// declarations, the bodies and the reads of the reader are in source
/// order where the flags hold, and reversed otherwise.
fn library_deferred_pair(
    shape: usize,
    [p1, p2]: [&str; 2],
    decls: bool,
    bodies: bool,
    reads: bool,
) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    let mut d = vec![
        format!(
            "package {p1} is\n  constant a : integer := << constant .top.u.c : integer >>;\n\
             \x20 constant b : integer;\nend package;\n"
        ),
        format!("package {p2} is\n  constant d : integer;\n  constant e : integer;\nend package;\n"),
    ];
    let e = format!("  constant e : integer := work.{p1}.b + 1;\n");
    let p2_body = match shape {
        1 => format!("  constant d : integer := 5;\n{e}"),
        2 => format!("  constant d : integer := work.{p1}.a + 1;\n{e}"),
        _ => format!("{e}  constant d : integer := 5;\n"),
    };
    let mut b = vec![
        format!(
            "package body {p1} is\n  constant b : integer := work.{p2}.d + a;\nend package body;\n"
        ),
        format!("package body {p2} is\n{p2_body}end package body;\n"),
    ];
    let mut r = vec![
        format!("  constant r1 : integer := work.{p1}.b;\n"),
        format!("  constant r2 : integer := work.{p2}.e;\n"),
    ];
    for (v, forward) in [(&mut d, decls), (&mut b, bodies), (&mut r, reads)] {
        if !forward {
            v.reverse();
        }
    }
    src.extend(d);
    src.extend(b);
    src.push_str("entity reader is\nend entity;\narchitecture a of reader is\n");
    src.extend(r);
    src.push_str(
        "begin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n",
    );
    src
}

/// A read of a deferred constant has its value once its full declaration
/// is elaborated, whether or not the rest of its body is (LRM 4.8, 14.2):
/// a body that waits at a later declaration for the part that reads goes
/// on after it. A full declaration whose value is static has it whenever
/// it is read. Under both namings and every order of the declarations,
/// the bodies and the reads, `b` is 9 and `e` is 10, with no diagnostic.
#[test]
fn a_deferred_read_after_its_full_declaration_has_its_value() {
    for shape in 1..=3 {
        for names in [["pa", "pb"], ["pb", "pa"]] {
            for flags in 0..8 {
                let (decls, bodies, reads) = (flags & 1 == 0, flags & 2 == 0, flags & 4 == 0);
                let src = library_deferred_pair(shape, names, decls, bodies, reads);
                let s = session(&[("t.vhd", "work", &src)]);
                let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                let at = format!("{shape} {names:?} {decls} {bodies} {reads}");
                assert!(diagnostics(&report).is_empty(), "{at}: {:?}", diagnostics(&report));
                let text = downto::dump::elab(&report);
                for want in ["constant r1 : integer = 9\n", "constant r2 : integer = 10\n"] {
                    assert!(text.contains(want), "{at}:\n{text}");
                }
            }
        }
    }
}

/// Two library packages in the roles `p1` and `p2` on a cycle through a
/// call and a read of a deferred constant: the body of `p1` gives `b` the
/// value of a call of `p2.h` plus the external value `a`, and the body of
/// `p2` gives `e` the value of `p1.b` plus one before the body of `h`. The
/// bodies are in source order where `bodies` holds, and the reader reads
/// `b` first where `reads` holds.
fn library_mixed_cycle([p1, p2]: [&str; 2], bodies: bool, reads: bool) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    src.push_str(&format!(
        "package {p1} is\n  constant a : integer := << constant .top.u.c : integer >>;\n\
         \x20 constant b : integer;\nend package;\n\
         package {p2} is\n  function h return integer;\n  constant e : integer;\nend package;\n"
    ));
    let mut b = vec![
        format!(
            "package body {p1} is\n  constant b : integer := work.{p2}.h + a;\nend package body;\n"
        ),
        format!(
            "package body {p2} is\n  constant e : integer := work.{p1}.b + 1;\n\
             \x20 function h return integer is\n  begin\n    return 7;\n  end function;\nend package body;\n"
        ),
    ];
    let mut r = vec![
        format!("  constant r1 : integer := work.{p1}.b;\n"),
        format!("  constant r2 : integer := work.{p2}.e;\n"),
    ];
    if !bodies {
        b.reverse();
    }
    if !reads {
        r.reverse();
    }
    src.extend(b);
    src.push_str("entity reader is\nend entity;\narchitecture a of reader is\n");
    src.extend(r);
    src.push_str(
        "begin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n",
    );
    src
}

/// A cycle through a call and a read of a deferred constant is reported
/// once, under both namings and both orders of the bodies, at the need of
/// the package the hierarchy uses first: the call, DT0413, where `b` is
/// read first, and the read, DT0468, where `e` is, which leaves `b` its
/// value (LRM 4.8, 14.2, 14.4.2.1).
#[test]
fn a_mixed_cycle_is_reported_once_where_the_hierarchy_enters_it() {
    for names in [["pa", "pb"], ["pb", "pa"]] {
        for bodies in [true, false] {
            for reads in [true, false] {
                let src = library_mixed_cycle(names, bodies, reads);
                let s = session(&[("t.vhd", "work", &src)]);
                let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                let found = diagnostics(&report);
                let at = format!("{names:?} {bodies} {reads}");
                assert_eq!(found.len(), 1, "{at}: {found:?}");
                let (code, r1) = if reads {
                    ("DT0413", "constant r1 : ?\n")
                } else {
                    ("DT0468", "constant r1 : integer = 11\n")
                };
                assert!(found[0].contains(code), "{at}: {found:?}");
                let text = downto::dump::elab(&report);
                assert!(text.contains(r1), "{at}:\n{text}");
                assert!(text.contains("constant r2 : ?\n"), "{at}:\n{text}");
            }
        }
    }
}

/// A library package `p` whose body has one constant that reads the
/// deferred constants of `n` packages, each of whose bodies reads a
/// constant of `p` that reads an external name: one declaration needs `n`
/// parts.
fn library_wide(n: usize) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n\
         package p is\n  constant pa : integer := << constant .top.u.c : integer >>;\n\
         \x20 constant r : integer;\nend package;\n",
    );
    for i in 1..=n {
        src.push_str(&format!(
            "package q{i} is\n  constant b : integer;\nend package;\n\
             package body q{i} is\n  constant b : integer := work.p.pa + {i};\nend package body;\n"
        ));
    }
    let items: Vec<String> = (1..=n).map(|i| format!("work.q{i}.b")).collect();
    src.push_str(&format!(
        "package body p is\n  constant v : integer_vector(1 to {n}) := ({});\n\
         \x20 constant r : integer := v(1) + v({n});\nend package body;\n\
         entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r : integer := work.p.r;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n",
        items.join(", ")
    ));
    src
}

/// As [`library_wide`], but the constant of `p` calls a function of its
/// body that reads the deferred constant of each of the `n` packages in a
/// sequential statement of its own, or, with `locals`, in the initial
/// value of a constant of its own: one call needs `n` parts, each behind
/// a statement before it.
fn library_statements(n: usize, locals: bool) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n\
         package p is\n  constant pa : integer := << constant .top.u.c : integer >>;\n\
         \x20 constant s : integer;\nend package;\n",
    );
    for i in 1..=n {
        src.push_str(&format!(
            "package q{i} is\n  constant b : integer;\nend package;\n\
             package body q{i} is\n  constant b : integer := work.p.pa + {i};\nend package body;\n"
        ));
    }
    src.push_str("package body p is\n  function g return integer is\n    variable s : integer := 0;\n");
    if locals {
        for i in 1..=n {
            src.push_str(&format!("    constant c{i} : integer := work.q{i}.b;\n"));
        }
        src.push_str("  begin\n");
        for i in 1..=n {
            src.push_str(&format!("    s := s + c{i};\n"));
        }
    } else {
        src.push_str("  begin\n");
        for i in 1..=n {
            src.push_str(&format!("    s := s + work.q{i}.b;\n"));
        }
    }
    src.push_str(
        "    return s;\n  end function;\n  constant s : integer := g;\nend package body;\n\
         entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r : integer := work.p.s;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n",
    );
    src
}

/// `n` library packages whose declarations form a chain through constants
/// that read an external name, each reading the one before, and whose
/// bodies form a chain the other way through deferred constants, each
/// reading the one after: whichever part is elaborated first, the parts
/// it needs are elaborated on demand, `n` deep.
fn library_nesting(n: usize) -> String {
    let mut src = String::from(
        "entity leaf is\n  generic (g : integer);\nend entity;\n\
         architecture a of leaf is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    for i in 0..n {
        let e = if i == 0 {
            "<< constant .top.u.c : integer >>".to_string()
        } else {
            format!("work.p{}.e + 1", i - 1)
        };
        let d = if i + 1 == n {
            "e".to_string()
        } else {
            format!("work.p{}.d + 1", i + 1)
        };
        src.push_str(&format!(
            "package p{i} is\n  constant e : integer := {e};\n  constant d : integer;\nend package;\n\
             package body p{i} is\n  constant d : integer := {d};\nend package body;\n"
        ));
    }
    src.push_str(
        "entity reader is\nend entity;\n\
         architecture a of reader is\n  constant r : integer := work.p0.d;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\nbegin\n\
         \x20 u : entity work.leaf generic map (g => 1);\n  v : entity work.reader;\nend architecture;\n",
    );
    src
}

/// `n` library packages, each with four functions whose bodies call the
/// functions of the next three packages, and a deferred constant whose
/// full declaration calls them and reads an external name: each body
/// needs the next ones elaborated first, so the parts are elaborated on
/// demand through a dense graph of calls.
fn library_dense(n: usize) -> String {
    library_dense_reading(n, "1")
}

/// [`library_dense`] with `leaf` as the value each function returns and
/// adds: `base`, a constant of the package body, makes every call read
/// an object of the body of its package.
fn library_dense_reading(n: usize, leaf: &str) -> String {
    let mut src = String::from(
        "entity leaf is\n  generic (g : integer);\nend entity;\n\
         architecture a of leaf is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    for i in 0..n {
        src.push_str(&format!("package p{i} is\n  constant d : integer;\n"));
        for j in 0..4 {
            src.push_str(&format!("  function f{j} (x : integer) return integer;\n"));
        }
        src.push_str(&format!("end package;\npackage body p{i} is\n"));
        src.push_str(
            "  constant base : integer := << constant .top.u.c : integer >>;\n",
        );
        for j in 0..4 {
            let mut calls = Vec::new();
            for step in 1..=3 {
                if i + step < n {
                    calls.push(format!("work.p{}.f{}(x - 1)", i + step, (j + step) % 4));
                }
            }
            let rest = if calls.is_empty() {
                "0".to_string()
            } else {
                calls.join(" + ")
            };
            src.push_str(&format!(
                "  function f{j} (x : integer) return integer is\n  begin\n    if x <= 0 then\n      return {leaf};\n    end if;\n    return {leaf} + {rest};\n  end function;\n"
            ));
        }
        src.push_str("  constant d : integer := f0(1) + base;\nend package body;\n");
    }
    src.push_str(
        "entity reader is\nend entity;\n\
         architecture a of reader is\n  constant r : integer := work.p0.d;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture a of top is\nbegin\n\
         \x20 u : entity work.leaf generic map (g => 1);\n  v : entity work.reader;\nend architecture;\n",
    );
    src
}

/// A library package `p` whose body has a constant that calls a function
/// with `body` for its declarations and statements, where `work.q.b` is 5
/// once the body of `q` is elaborated, and `work.t.e` reads a constant of
/// the body of `p` declared after that call.
fn library_probe(body: &str) -> String {
    format!(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n\
         package p is\n  constant pa : integer := << constant .top.u.c : integer >>;\n\
         \x20 constant s : integer;\n  constant late : integer;\nend package;\n\
         package q is\n  constant b : integer;\nend package;\n\
         package body q is\n  constant b : integer := work.p.pa + 1;\nend package body;\n\
         package t is\n  constant e : integer := work.p.late + 1;\nend package;\n\
         package body p is\n\
         \x20 function id (x : integer) return integer is\n  begin\n    return x;\n  end function;\n\
         \x20 function g return integer is\n{body}  end function;\n\
         \x20 constant s : integer := g;\n  constant late : integer := pa * 2;\nend package body;\n\
         entity reader is\nend entity;\narchitecture a of reader is\n\
         \x20 constant r1 : integer := work.p.s;\n  constant r2 : integer := work.t.e;\nbegin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n"
    )
}

/// Where a statement lacks a value because of a need, the call goes on
/// with the statements after it only while nothing decides on that value:
/// a read under a condition, a loop range, a case selector, a
/// short-circuit operand or a return value that lacks one, or after an
/// assertion that checks one, after an operand that fails, after a call
/// of an impure function, which may write what follows reads, or after a
/// write through an access value, is not reached ahead. Such a read of `t`,
/// which waits for the body of `p`, would start `t` while `p` waits, and
/// set it aside; the parts elaborate as often as with the read left out.
#[test]
fn library_needs_ahead_stop_where_a_lacking_value_decides() {
    let cases: [(&str, &str); 10] = [
        (
            "    variable v : integer := 0;\n  begin\n    v := work.q.b;\n    if v > 100 then\n      TRAP\n    end if;\n    return v;\n",
            "constant r1 : integer = 5",
        ),
        (
            "    variable v : integer := 0;\n  begin\n    for i in 1 to work.q.b - 5 loop\n      TRAP\n    end loop;\n    return v + work.q.b;\n",
            "constant r1 : integer = 5",
        ),
        (
            "    variable v : integer := 0;\n  begin\n    while v < work.q.b - 5 loop\n      TRAP\n    end loop;\n    return work.q.b;\n",
            "constant r1 : integer = 5",
        ),
        (
            "    variable v : integer := 0;\n  begin\n    case work.q.b is\n      when 5 => v := 1;\n      when others => TRAP\n    end case;\n    return v;\n",
            "constant r1 : integer = 1",
        ),
        (
            "    variable v : integer := 0;\n  begin\n    return work.q.b;\n    TRAP\n    return v;\n",
            "constant r1 : integer = 5",
        ),
        (
            "    variable v : integer := 0;\n  begin\n    v := work.q.b;\n    assert v < 3 severity failure;\n    TRAP\n    return v;\n",
            "constant r1 : ?",
        ),
        (
            "    variable v : integer := 0;\n    variable b : boolean;\n  begin\n    b := work.q.b > 100 and id(TRAPV) > 0;\n    return work.q.b;\n",
            "constant r1 : integer = 5",
        ),
        (
            "    variable v : integer := 0;\n  begin\n    v := work.q.b + 100 / v;\n    TRAP\n    return v;\n",
            "constant r1 : ?",
        ),
        (
            "    variable v : integer := 200;\n    impure function h (x : integer) return integer is\n    begin\n      v := 0;\n      return x;\n    end function;\n    variable w : integer;\n  begin\n    w := h(work.q.b);\n    if v > 100 then\n      TRAP\n    end if;\n    return w;\n",
            "constant r1 : integer = 5",
        ),
        (
            "    type ip is access integer;\n    variable p : ip := new integer'(200);\n    variable v : integer := 0;\n  begin\n    p.all := work.q.b;\n    if p.all > 100 then\n      TRAP\n    end if;\n    return p.all;\n",
            "constant r1 : integer = 5",
        ),
    ];
    let run = |src: &str| {
        let s = counting(&[("t.vhd", "work", src)]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        let text = downto::dump::elab(&report);
        let steps = s
            .take_steps()
            .iter()
            .filter(|(k, _)| **k == "elab library parts")
            .map(|(_, v)| *v)
            .sum::<usize>();
        // The places shift with the text left out.
        let found: Vec<String> = report
            .diagnostics
            .iter()
            .map(|(_, d)| format!("{}: {}", d.code, d.message))
            .collect();
        (text, found, steps)
    };
    for (body, r1) in cases {
        let with = run(&library_probe(
            &body
                .replace("TRAP\n", "v := work.t.e;\n")
                .replace("TRAPV", "work.t.e"),
        ));
        let without = run(&library_probe(
            &body.replace("TRAP\n", "null;\n").replace("TRAPV", "0"),
        ));
        assert!(with.0.contains(r1), "{body}\n{}", with.0);
        assert!(with.0.contains("constant r2 : integer = 9"), "{body}\n{}", with.0);
        assert_eq!(with.1, without.1, "{body}");
        assert_eq!(with.2, without.2, "{body}");
    }
}

/// The elaboration of library packages on demand is linear in the
/// packages, up to 3,200 of them: for one declaration that needs `n`
/// parts, along a chain of deferred constants, on parts needed `n` deep,
/// and through a dense graph of calls. Each part is elaborated once, on an
/// explicit stack of the parts waiting, and a declaration is evaluated
/// again once for all the parts one evaluation finds it needs. The work
/// counted includes every read and call of a part checked, so evaluating a
/// declaration again for each part it needs would show.
#[test]
fn library_on_demand_work_is_linear() {
    let run = |shape: &dyn Fn(usize) -> String, n: usize, want: &str| {
        let s = counting(&[("t.vhd", "work", &shape(n))]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{n}: {:?}",
            diagnostics(&report)
        );
        let text = downto::dump::elab(&report);
        assert!(text.contains(want), "{n}:\n{text}");
        s.take_steps()
            .iter()
            .filter(|(k, _)| k.starts_with("elab"))
            .map(|(_, v)| v)
            .sum::<usize>()
    };
    // The full sizes, and the depth of the stack they reach, in the
    // release scaling run; smaller ones keep the check under debug
    // assertions.
    let sizes = if cfg!(debug_assertions) {
        [100, 200, 400]
    } else {
        [800, 1600, 3200]
    };
    let wide: Vec<usize> = sizes
        .iter()
        .map(|&n| {
            run(
                &library_wide,
                n,
                &format!("    constant r : integer = {}\n", n + 9),
            )
        })
        .collect();
    let nesting: Vec<usize> = sizes
        .iter()
        .map(|&n| {
            run(
                &library_nesting,
                n,
                &format!("    constant r : integer = {}\n", 2 * n - 1),
            )
        })
        .collect();
    let dense: Vec<usize> = sizes
        .iter()
        .map(|&n| run(&library_dense, n, "    constant r : integer = 5\n"))
        .collect();
    // The value of `p.s`: 4 from the external name in each of the `n`
    // packages, plus `1 + ... + n`.
    let sum = |n: usize| format!("    constant r : integer = {}\n", 4 * n + n * (n + 1) / 2);
    let statements: Vec<usize> = sizes
        .iter()
        .map(|&n| run(&|n| library_statements(n, false), n, &sum(n)))
        .collect();
    let locals: Vec<usize> = sizes
        .iter()
        .map(|&n| run(&|n| library_statements(n, true), n, &sum(n)))
        .collect();
    for w in [&wide, &nesting, &dense, &statements, &locals] {
        assert!(w[2] - w[1] <= 2 * (w[1] - w[0]) + 400, "{w:?}");
    }
}

/// Library package bodies that depend on each other are ordered in one
/// linear pass: work linear in the packages, and each deferred constant
/// has its value.
#[test]
fn library_body_cycle_work_is_linear() {
    let run = |n: usize| {
        let s = counting(&[("t.vhd", "work", &library_body_cycle(n))]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        let text = downto::dump::elab(&report);
        let line = format!("    constant r : integer = {}\n", n + 1);
        assert!(text.contains(&line), "{n}:\n{text}");
        s.take_steps()
            .iter()
            .filter(|(k, _)| k.starts_with("elab"))
            .map(|(_, v)| v)
            .sum::<usize>()
    };
    let (a, b, c) = (run(50), run(100), run(200));
    assert!(c - b <= 2 * (b - a) + 200, "{a} {b} {c}");
}

/// A random design of library packages with external names, for
/// `random_library_packages_take_the_values_of_dependency_order`: package
/// declarations in file order, each with an external constant `ext`,
/// constants (some deferred) and parameterless functions; then the bodies,
/// with the full declarations of the deferred constants, the function
/// bodies and constants of their own, in random order; then a reader of
/// every constant and function. Each constant is a literal plus up to two
/// reads of constants or calls; each function sums its reads, in a
/// statement per read or in a local constant per read.
struct LibraryDesign {
    /// Per package: constants (name, deferred, literal, refs), the first
    /// being `ext`, functions (literal, reads, locals), and the body order.
    packages: Vec<GenPackage>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum GenRef {
    /// Constant `i` of package `p`.
    Const(usize, usize),
    /// Function `f` of package `p`.
    Call(usize, usize),
}

struct GenConst {
    deferred: bool,
    lit: i64,
    refs: Vec<GenRef>,
}

struct GenFunc {
    lit: i64,
    reads: Vec<(usize, usize)>,
    locals: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum GenEntry {
    /// A constant of the declaration, or the full declaration of a
    /// deferred one in the body.
    Const(usize),
    /// A function declaration, or its body in the body.
    Func(usize),
    /// A constant of the body alone.
    Own(usize),
}

struct GenPackage {
    consts: Vec<GenConst>,
    funcs: Vec<GenFunc>,
    /// The constants of the body alone.
    own: Vec<GenConst>,
    /// The declaration's entries after `ext`, in order.
    decl: Vec<GenEntry>,
    /// The body's entries, in order.
    body: Vec<GenEntry>,
}

fn library_design(rng: &mut common::mutate::Rng) -> LibraryDesign {
    let n = 2 + rng.below(3);
    let mut packages: Vec<GenPackage> = Vec::new();
    for _ in 0..n {
        let nc = 1 + rng.below(4);
        let nf = rng.below(3);
        let mut consts = vec![GenConst {
            deferred: false,
            lit: 0,
            refs: Vec::new(),
        }];
        for _ in 0..nc {
            consts.push(GenConst {
                deferred: rng.below(2) == 0,
                lit: rng.below(10) as i64,
                refs: Vec::new(),
            });
        }
        let funcs: Vec<GenFunc> = (0..nf)
            .map(|_| GenFunc {
                lit: rng.below(10) as i64,
                reads: Vec::new(),
                locals: rng.below(2) == 0,
            })
            .collect();
        let own: Vec<GenConst> = (0..rng.below(3))
            .map(|_| GenConst {
                deferred: false,
                lit: rng.below(10) as i64,
                refs: Vec::new(),
            })
            .collect();
        let mut decl: Vec<GenEntry> = (1..consts.len())
            .map(GenEntry::Const)
            .chain((0..funcs.len()).map(GenEntry::Func))
            .collect();
        shuffle(&mut decl, rng);
        let mut body: Vec<GenEntry> = (1..consts.len())
            .filter(|&i| consts[i].deferred)
            .map(GenEntry::Const)
            .chain((0..funcs.len()).map(GenEntry::Func))
            .chain((0..own.len()).map(GenEntry::Own))
            .collect();
        shuffle(&mut body, rng);
        packages.push(GenPackage {
            consts,
            funcs,
            own,
            decl,
            body,
        });
    }
    // The reads: a declaration reads constants and functions of earlier
    // packages, and constants of its own declared before it that are not
    // deferred; a body and a function read any constant or function, but
    // a deferred constant of their own package only after its full
    // declaration (4.8).
    let mut any: Vec<GenRef> = Vec::new();
    for (p, k) in packages.iter().enumerate() {
        any.extend((0..k.consts.len()).map(|i| GenRef::Const(p, i)));
        any.extend((0..k.funcs.len()).map(|f| GenRef::Call(p, f)));
    }
    for (p, pkg) in packages.iter_mut().enumerate() {
        let decl = pkg.decl.clone();
        for (at, e) in decl.iter().enumerate() {
            let GenEntry::Const(i) = *e else { continue };
            if pkg.consts[i].deferred {
                continue;
            }
            let mut own: Vec<GenRef> = vec![GenRef::Const(p, 0)];
            own.extend(decl[..at].iter().filter_map(|x| match *x {
                GenEntry::Const(j) if !pkg.consts[j].deferred => Some(GenRef::Const(p, j)),
                _ => None,
            }));
            let earlier: Vec<GenRef> = any
                .iter()
                .copied()
                .filter(|r| match *r {
                    GenRef::Const(q, _) | GenRef::Call(q, _) => q < p,
                })
                .chain(own)
                .collect();
            let refs = (0..rng.below(3))
                .map(|_| earlier[rng.below(earlier.len())])
                .collect();
            pkg.consts[i].refs = refs;
        }
        // In the body, a deferred constant of the package is named only
        // after its full declaration (4.8).
        let body = pkg.body.clone();
        for (at, e) in body.iter().enumerate() {
            let named = |r: &GenRef| match *r {
                GenRef::Const(q, i) if q == p && pkg.consts[i].deferred => {
                    body[..at].contains(&GenEntry::Const(i))
                }
                _ => true,
            };
            let refs: Vec<GenRef> = any.iter().copied().filter(named).collect();
            match *e {
                GenEntry::Const(i) => {
                    pkg.consts[i].refs =
                        (0..rng.below(3)).map(|_| refs[rng.below(refs.len())]).collect();
                }
                GenEntry::Own(o) => {
                    pkg.own[o].refs =
                        (0..rng.below(3)).map(|_| refs[rng.below(refs.len())]).collect();
                }
                GenEntry::Func(f) => {
                    let consts: Vec<(usize, usize)> = refs
                        .iter()
                        .filter_map(|r| match *r {
                            GenRef::Const(q, i) => Some((q, i)),
                            GenRef::Call(..) => None,
                        })
                        .collect();
                    pkg.funcs[f].reads = (0..1 + rng.below(3))
                        .map(|_| consts[rng.below(consts.len())])
                        .collect();
                }
            }
        }
    }
    LibraryDesign { packages }
}

fn shuffle<T>(v: &mut [T], rng: &mut common::mutate::Rng) {
    for i in (1..v.len()).rev() {
        v.swap(i, rng.below(i + 1));
    }
}

/// The expression `lit` plus `refs`, written in package `at`: a package
/// names its own declarations by their simple names.
fn gen_expr(at: usize, lit: i64, refs: &[GenRef]) -> String {
    let mut s = lit.to_string();
    for r in refs {
        let name = match *r {
            GenRef::Const(p, i) => gen_read(at, p, i),
            GenRef::Call(p, f) if p == at => format!("f{f}"),
            GenRef::Call(p, f) => format!("work.pk{p}.f{f}"),
        };
        s.push_str(" + ");
        s.push_str(&name);
    }
    s
}

fn gen_read(at: usize, p: usize, i: usize) -> String {
    let name = if i == 0 { "ext".to_string() } else { format!("c{i}") };
    if p == at { name } else { format!("work.pk{p}.{name}") }
}

/// The source of a random design, with the reader's constants in the order
/// of the packages for `order` 0, in the reverse order for 1, and else
/// shuffled by `rng`.
fn library_design_source(d: &LibraryDesign, order: usize, rng: &mut common::mutate::Rng) -> String {
    let mut src = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of cell is\n  constant c : integer := g;\nbegin\nend architecture;\n",
    );
    for (p, k) in d.packages.iter().enumerate() {
        src.push_str(&format!(
            "package pk{p} is\n  constant ext : integer := << constant .top.u.c : integer >>;\n"
        ));
        for e in &k.decl {
            match *e {
                GenEntry::Const(i) if k.consts[i].deferred => {
                    src.push_str(&format!("  constant c{i} : integer;\n"));
                }
                GenEntry::Const(i) => src.push_str(&format!(
                    "  constant c{i} : integer := {};\n",
                    gen_expr(p, k.consts[i].lit, &k.consts[i].refs)
                )),
                GenEntry::Func(f) => src.push_str(&format!("  function f{f} return integer;\n")),
                GenEntry::Own(_) => {}
            }
        }
        src.push_str("end package;\n");
    }
    for (p, k) in d.packages.iter().enumerate() {
        src.push_str(&format!("package body pk{p} is\n"));
        for e in &k.body {
            match *e {
                GenEntry::Const(i) => src.push_str(&format!(
                    "  constant c{i} : integer := {};\n",
                    gen_expr(p, k.consts[i].lit, &k.consts[i].refs)
                )),
                GenEntry::Own(o) => src.push_str(&format!(
                    "  constant o{o} : integer := {};\n",
                    gen_expr(p, k.own[o].lit, &k.own[o].refs)
                )),
                GenEntry::Func(f) => {
                    let g = &k.funcs[f];
                    src.push_str(&format!("  function f{f} return integer is\n"));
                    if g.locals {
                        for (j, &(q, i)) in g.reads.iter().enumerate() {
                            src.push_str(&format!(
                                "    constant l{j} : integer := {};\n",
                                gen_read(p, q, i)
                            ));
                        }
                        src.push_str(&format!("  begin\n    return {}", g.lit));
                        for j in 0..g.reads.len() {
                            src.push_str(&format!(" + l{j}"));
                        }
                        src.push_str(";\n");
                    } else {
                        src.push_str(&format!(
                            "    variable s : integer := {};\n  begin\n",
                            g.lit
                        ));
                        for &(q, i) in &g.reads {
                            src.push_str(&format!("    s := s + {};\n", gen_read(p, q, i)));
                        }
                        src.push_str("    return s;\n");
                    }
                    src.push_str("  end function;\n");
                }
            }
        }
        src.push_str("end package body;\n");
    }
    src.push_str("entity reader is\nend entity;\narchitecture a of reader is\n");
    let mut reads = Vec::new();
    for (p, k) in d.packages.iter().enumerate() {
        for i in 1..k.consts.len() {
            reads.push(format!("  constant r{p}_c{i} : integer := work.pk{p}.c{i};\n"));
        }
        for f in 0..k.funcs.len() {
            reads.push(format!("  constant r{p}_f{f} : integer := work.pk{p}.f{f};\n"));
        }
    }
    match order {
        0 => {}
        1 => reads.reverse(),
        _ => {
            for i in (1..reads.len()).rev() {
                reads.swap(i, rng.below(i + 1));
            }
        }
    }
    src.extend(reads);
    src.push_str(
        "begin\nend architecture;\n\
         entity top is\nend entity;\narchitecture rtl of top is\nbegin\n\
         \x20 u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n",
    );
    src
}

/// A node of the dependencies of a random design: an entry of a
/// declaration or body.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum GenNode {
    Decl(usize, usize),
    Body(usize, usize),
}

/// The values a dependency-order evaluation gives the reader's constants
/// of a random design, by name, for those that need no read on a cycle;
/// the value of each of them by its reads alone, where those reads form
/// no cycle of values; and whether any read is on a cycle. A part
/// elaborates its entries in order, a body after its declaration (LRM
/// 14.2); a read of a constant needs its declaration, or for a deferred
/// one its full declaration (4.8); a call needs the body of the function
/// and the values it reads (14.4.2.1). A read on a cycle of these needs
/// has no value; any other has the value the order gives.
#[allow(clippy::type_complexity)]
fn library_design_values(d: &LibraryDesign) -> (Vec<(String, i64)>, Vec<(String, i64)>, bool) {
    use std::collections::HashMap;
    let mut order: HashMap<GenNode, GenNode> = HashMap::new();
    let mut entry_of: HashMap<(usize, GenEntry, bool), GenNode> = HashMap::new();
    for (p, k) in d.packages.iter().enumerate() {
        let mut prev = GenNode::Decl(p, 0);
        for (at, e) in k.decl.iter().enumerate() {
            let n = GenNode::Decl(p, at + 1);
            order.insert(n, prev);
            entry_of.insert((p, *e, false), n);
            prev = n;
        }
        for (at, e) in k.body.iter().enumerate() {
            let n = GenNode::Body(p, at);
            order.insert(n, prev);
            entry_of.insert((p, *e, true), n);
            prev = n;
        }
    }
    // The node a read of constant (p, i) needs, and its expression.
    let const_node = |p: usize, i: usize| -> GenNode {
        if i == 0 {
            GenNode::Decl(p, 0)
        } else {
            let deferred = d.packages[p].consts[i].deferred;
            entry_of[&(p, GenEntry::Const(i), deferred)]
        }
    };
    let func_node = |p: usize, f: usize| entry_of[&(p, GenEntry::Func(f), true)];
    // The value needs of each node: the nodes it needs at its elaboration.
    let expr_of = |n: GenNode| -> Option<(i64, Vec<GenRef>)> {
        let (p, e) = match n {
            GenNode::Decl(_, 0) => return Some((4, Vec::new())),
            GenNode::Decl(p, at) => (p, d.packages[p].decl[at - 1]),
            GenNode::Body(p, at) => (p, d.packages[p].body[at]),
        };
        let k = &d.packages[p];
        match (n, e) {
            (GenNode::Decl(..), GenEntry::Const(i)) if !k.consts[i].deferred => {
                Some((k.consts[i].lit, k.consts[i].refs.clone()))
            }
            (GenNode::Body(..), GenEntry::Const(i)) => {
                Some((k.consts[i].lit, k.consts[i].refs.clone()))
            }
            (GenNode::Body(..), GenEntry::Own(o)) => Some((k.own[o].lit, k.own[o].refs.clone())),
            _ => None,
        }
    };
    // The edges: order, and each read's needs, a call needing the body of
    // the function and what the function reads.
    let needs_of = |refs: &[GenRef]| -> Vec<GenNode> {
        let mut v = Vec::new();
        for r in refs {
            match *r {
                GenRef::Const(p, i) => v.push(const_node(p, i)),
                GenRef::Call(p, f) => {
                    v.push(func_node(p, f));
                    for &(q, i) in &d.packages[p].funcs[f].reads {
                        v.push(const_node(q, i));
                    }
                }
            }
        }
        v
    };
    let mut nodes: Vec<GenNode> = order.keys().copied().collect();
    for p in 0..d.packages.len() {
        nodes.push(GenNode::Decl(p, 0));
    }
    nodes.sort_by_key(|n| format!("{n:?}"));
    nodes.dedup();
    let edges = |n: GenNode| -> Vec<GenNode> {
        let mut v: Vec<GenNode> = order.get(&n).copied().into_iter().collect();
        if let Some((_, refs)) = expr_of(n) {
            v.extend(needs_of(&refs));
        }
        v
    };
    // Strongly connected components (Tarjan, iterative over small graphs).
    let index: HashMap<GenNode, usize> = nodes.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    let adj: Vec<Vec<usize>> = nodes.iter().map(|&n| edges(n).iter().map(|m| index[m]).collect()).collect();
    let reach = |from: usize| -> Vec<bool> {
        let mut seen = vec![false; nodes.len()];
        let mut stack = vec![from];
        while let Some(x) = stack.pop() {
            for &y in &adj[x] {
                if !seen[y] {
                    seen[y] = true;
                    stack.push(y);
                }
            }
        }
        seen
    };
    let reaches: Vec<Vec<bool>> = (0..nodes.len()).map(reach).collect();
    let cyclic = |a: usize, b: usize| reaches[a][b] && reaches[b][a];
    // A node reads on a cycle when a read need of it is on a cycle with it.
    let risky: Vec<bool> = (0..nodes.len())
        .map(|i| match expr_of(nodes[i]) {
            Some((_, refs)) => needs_of(&refs).iter().any(|m| cyclic(i, index[m])),
            None => false,
        })
        .collect();
    let any_cycle = (0..nodes.len()).any(|i| reaches[i][i]);
    // Values by the read needs alone, None when one reads on a cycle.
    fn value(
        i: usize,
        nodes: &[GenNode],
        memo: &mut Vec<Option<Option<i64>>>,
        risky: &[bool],
        expr: &dyn Fn(GenNode) -> Option<(i64, Vec<GenRef>)>,
        call: &dyn Fn(usize, usize) -> (i64, Vec<(usize, usize)>),
        index: &dyn Fn(usize, usize) -> usize,
    ) -> Option<i64> {
        if let Some(v) = memo[i] {
            return v;
        }
        memo[i] = Some(None);
        let v = if risky[i] {
            None
        } else {
            expr(nodes[i]).and_then(|(lit, refs)| {
                let mut s = lit;
                for r in refs {
                    s += match r {
                        GenRef::Const(p, c) => {
                            value(index(p, c), nodes, memo, risky, expr, call, index)?
                        }
                        GenRef::Call(p, f) => {
                            let (lit, reads) = call(p, f);
                            let mut t = lit;
                            for (q, c) in reads {
                                t += value(index(q, c), nodes, memo, risky, expr, call, index)?;
                            }
                            t
                        }
                    };
                }
                Some(s)
            })
        };
        memo[i] = Some(v);
        v
    }
    let call = |p: usize, f: usize| {
        let g = &d.packages[p].funcs[f];
        (g.lit, g.reads.clone())
    };
    let idx = |p: usize, c: usize| index[&const_node(p, c)];
    let values = |risky: &[bool]| {
        let mut memo = vec![None; nodes.len()];
        let mut out = Vec::new();
        for (p, k) in d.packages.iter().enumerate() {
            for c in 1..k.consts.len() {
                if let Some(v) = value(idx(p, c), &nodes, &mut memo, risky, &expr_of, &call, &idx)
                {
                    out.push((format!("r{p}_c{c}"), v));
                }
            }
            for f in 0..k.funcs.len() {
                // A reader's call needs no read on a cycle of its own: the
                // body and every value it reads have values.
                let (lit, reads) = call(p, f);
                let mut t = Some(lit);
                for (q, c) in reads {
                    t = t.and_then(|t| {
                        value(idx(q, c), &nodes, &mut memo, risky, &expr_of, &call, &idx)
                            .map(|v| t + v)
                    });
                }
                if let Some(v) = t {
                    out.push((format!("r{p}_f{f}"), v));
                }
            }
        }
        out
    };
    (values(&risky), values(&vec![false; nodes.len()]), any_cycle)
}

/// Random designs of library packages with external names, deferred
/// constants and functions that read other packages, in statements or in
/// local constants, on cycles of their parts or not: every constant whose
/// reads need no read on a cycle has the value of a dependency-order
/// evaluation (LRM 4.8, 14.2, 14.4.2.1), any other constant that has a
/// value has the one its reads give, a design without such a cycle
/// has no diagnostic, and the elaboration of library packages never stops
/// for want of progress (DT0469). No design names a deferred constant of
/// its own package before its full declaration (DT0222) or uses a name
/// before its declaration (DT0213), and none trips the checks of names
/// and constants DT0218, DT0223 and DT0224. Each design is elaborated with
/// the reader's constants in the order of the packages, in the reverse
/// order and in two shuffled orders. A small sample runs in debug builds
/// and the full run in release builds.
#[test]
fn random_library_packages_take_the_values_of_dependency_order() {
    let count = if cfg!(debug_assertions) { 60 } else { 6000 };
    let (mut checked, mut cycles) = (0, 0);
    for seed in 1..=count as u64 {
        let mut rng = common::mutate::Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let design = library_design(&mut rng);
        let (values, by_reads, any_cycle) = library_design_values(&design);
        if values.iter().any(|(_, v)| v.abs() > 1_000_000_000) {
            continue;
        }
        checked += 1;
        cycles += usize::from(any_cycle);
        // The reader's constants in the order of the packages, in the
        // reverse order and in two shuffled orders: the part the hierarchy
        // uses first decides no predicted value.
        let mut order = common::mutate::Rng(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
        for reads in 0..4 {
            let src = library_design_source(&design, reads, &mut order);
            let s = session(&[("t.vhd", "work", &src)]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            let diags = diagnostics(&report);
            let at = format!("seed {seed}:\n{src}");
            assert!(
                diags.iter().all(|d| {
                    ["DT0469", "DT0222", "DT0213", "DT0218", "DT0223", "DT0224"]
                        .iter()
                        .all(|c| !d.contains(c))
                }),
                "{at}\n{diags:?}"
            );
            if !any_cycle {
                assert!(diags.is_empty(), "{at}\n{diags:?}");
            }
            let text = downto::dump::elab(&report);
            for (name, v) in &values {
                let want = format!("constant {name} : integer = {v}\n");
                assert!(text.contains(&want), "{at}\nwant {want}{text}\n{diags:?}");
            }
            // A constant whose value is not predicted has none, or the one its
            // reads give.
            for line in text.lines() {
                let Some((name, v)) = line
                    .trim()
                    .strip_prefix("constant ")
                    .and_then(|l| l.split_once(" : integer = "))
                else {
                    continue;
                };
                if !name.starts_with('r') || values.iter().any(|(n, _)| n == name) {
                    continue;
                }
                let want = by_reads.iter().find(|(n, _)| n == name).map(|(_, w)| w.to_string());
                assert_eq!(want.as_deref(), Some(v), "{at}\n{name}\n{text}\n{diags:?}");
            }
        }
    }
    // Most designs are checked, and both kinds are common.
    assert!(checked * 10 >= count * 9, "{checked} of {count}");
    assert!(cycles * 5 >= checked && cycles * 5 <= checked * 4, "{cycles} of {checked}");
}

/// Static evaluation of [`library_dense_reading`], whose functions read an
/// object of their own package body, needs the bodies of the next
/// packages evaluated before each body: whatever the number of packages,
/// they are evaluated on an explicit stack, not one nested in another on
/// the stack of the thread, and the work is linear in the packages (issue
/// 202). The full sizes run in the release scaling run; smaller ones keep
/// the check under debug assertions.
#[test]
fn package_bodies_read_through_calls_evaluate_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(|| {
            let run = |n: usize| {
                let s = counting(&[("t.vhd", "work", &library_dense_reading(n, "base"))]);
                let eval = s.eval(false);
                assert!(
                    eval.exprs.types.diagnostics.is_empty(),
                    "{n}: {:?}",
                    eval.exprs.types.diagnostics
                );
                let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                assert!(
                    diagnostics(&report).is_empty(),
                    "{n}: {:?}",
                    diagnostics(&report)
                );
                let text = downto::dump::elab(&report);
                assert!(text.contains("    constant r : integer = 5\n"), "{n}:\n{text}");
                s.take_executions().values().sum::<usize>()
            };
            let sizes = if cfg!(debug_assertions) {
                [100, 200, 400]
            } else {
                [1500, 3000, 6000]
            };
            let [a, b, c] = sizes.map(run);
            assert!(c - b <= 2 * (b - a) + 400, "{a} {b} {c}");
        })
        .unwrap()
        .join()
        .unwrap();
}

/// A read `work.P.X` of a name of a library package P that has a body,
/// at byte `at` of a design, outside P's own units.
struct ChainSite {
    at: usize,
    len: usize,
    pkg: String,
    name: String,
}

/// The identifier at the start of `s`.
fn ident(s: &str) -> &str {
    let n = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    &s[..n]
}

/// The offset of the line that starts the design unit enclosing `at`, and
/// the package it declares or completes, if it is one.
fn unit_at(src: &str, at: usize) -> (usize, Option<&str>) {
    let mut start = 0;
    let mut pkg = None;
    let mut line = 0;
    for l in src.split_inclusive('\n') {
        if line > at {
            break;
        }
        for (head, is_pkg) in [
            ("package body ", true),
            ("package ", true),
            ("architecture ", false),
            ("entity ", false),
        ] {
            if let Some(rest) = l.strip_prefix(head) {
                start = line;
                pkg = is_pkg.then(|| ident(rest));
                break;
            }
        }
        line += l.len();
    }
    (start, pkg)
}

/// Every read `work.P.X` of `src` that [`chain_rewrite`] can rewrite.
fn chain_sites(src: &str) -> Vec<ChainSite> {
    let mut sites = Vec::new();
    for (at, _) in src.match_indices("work.") {
        let rest = &src[at + 5..];
        let pkg = ident(rest);
        let Some(after) = rest[pkg.len()..].strip_prefix('.') else {
            continue;
        };
        let name = ident(after);
        let len = 5 + pkg.len() + 1 + name.len();
        let next = src[at + len..].chars().next();
        if pkg.is_empty()
            || name.is_empty()
            || matches!(next, Some('(' | '\'' | '.'))
            || !src.contains(&format!("\npackage body {pkg} is\n"))
            || unit_at(src, at).1 == Some(pkg)
        {
            continue;
        }
        sites.push(ChainSite {
            at,
            len,
            pkg: pkg.to_string(),
            name: name.to_string(),
        });
    }
    sites
}

/// `src` with the read at `site` replaced by a sum of `n` operands of a
/// `"+"` declared in its package, whose body, at the end of the package
/// body, reads the name too: a chain of operators if `chain`, else the
/// same calls written as nested function calls.
fn chain_rewrite(src: &str, site: &ChainSite, n: usize, chain: bool) -> String {
    let p = format!("work.{}", site.pkg);
    let first = format!("{p}.dt_t({p}.{})", site.name);
    let sum = if chain {
        let mut s = first;
        for _ in 1..n {
            s.push_str(&format!(" + {p}.dt_zero"));
        }
        s
    } else {
        (1..n).fold(first, |s, _| format!("{p}.\"+\"({s}, {p}.dt_zero)"))
    };
    let decl_at = src.find(&format!("\npackage {} is\n", site.pkg)).unwrap()
        + format!("\npackage {} is\n", site.pkg).len();
    let body = src.find(&format!("\npackage body {} is\n", site.pkg)).unwrap();
    let end = body + 1 + src[body + 1..].find("\nend").unwrap() + 1;
    let mut edits = vec![
        (site.at, site.len, format!("integer({sum})")),
        (
            unit_at(src, site.at).0,
            0,
            format!("use {p}.\"+\";\n"),
        ),
        (
            decl_at,
            0,
            "  type dt_t is range -1000000000 to 1000000000;\n  \
             function \"+\" (l, r : dt_t) return dt_t;\n  \
             constant dt_zero : dt_t := 0;\n"
                .to_string(),
        ),
        (
            end,
            0,
            format!(
                "  function \"+\" (l, r : dt_t) return dt_t is\n  begin\n    \
                 return dt_t(integer(l) + integer(r) + 0 * {});\n  end function;\n",
                site.name
            ),
        ),
    ];
    edits.sort_by_key(|e| std::cmp::Reverse(e.0));
    let mut out = src.to_string();
    for (at, len, text) in edits {
        out.replace_range(at..at + len, &text);
    }
    out
}

/// A family of designs like the lit fixtures of library package bodies
/// that read and call each other, waiting for an external name: `k`
/// packages, each with a deferred constant and a function, in random
/// orders and with random reads of the others.
fn package_web(seed: u64) -> String {
    let mut x = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut next = |m: u64| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) % m
    };
    let k = 2 + next(3) as usize;
    let mut s = String::from(
        "entity cell is\n  generic (g : integer := 1);\nend entity;\narchitecture a of cell is\n  \
         constant c : integer := g;\nbegin\nend architecture;\n",
    );
    for i in 0..k {
        s.push_str(&format!(
            "package p{i} is\n  function f{i} return integer;\n  constant c{i} : integer;\nend package;\n"
        ));
    }
    for i in 0..k {
        let other = |n: &mut dyn FnMut(u64) -> u64| {
            let j = (i + 1 + n(k as u64 - 1) as usize) % k;
            if n(2) == 0 {
                format!("work.p{j}.c{j}")
            } else {
                format!("work.p{j}.f{j}")
            }
        };
        let base = if next(3) > 0 {
            format!("<< constant .top.u.c : integer >> * {}", i + 1)
        } else {
            format!("{}", i + 1)
        };
        let c = format!("  constant c{i} : integer := {} + {i};\n", other(&mut next));
        let read = if next(2) == 0 {
            format!(" + {}", other(&mut next))
        } else {
            String::new()
        };
        let f = format!(
            "  function f{i} return integer is\n  begin\n    return base{read};\n  end function;\n"
        );
        let (a, b) = if next(2) == 0 { (c, f) } else { (f, c) };
        s.push_str(&format!(
            "package body p{i} is\n  constant base : integer := {base};\n{a}{b}end package body;\n"
        ));
    }
    s.push_str("entity reader is\nend entity;\narchitecture a of reader is\n");
    for i in 0..k {
        s.push_str(&format!("  constant r{i} : integer := work.p{i}.c{i};\n"));
    }
    s.push_str(
        "begin\nend architecture;\nentity top is\nend entity;\narchitecture rtl of top is\nbegin\n  \
         u : entity work.cell generic map (g => 4);\n  v : entity work.reader;\nend architecture;\n",
    );
    s
}

/// The output and exit status of `downto elab --top work.top` on `src`,
/// with the spans of diagnostics left out; `None` when it does not finish
/// within 20 seconds.
fn elab_without_spans(src: &str, file: &std::path::Path) -> Option<(String, Option<i32>)> {
    std::fs::write(file, src).unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_downto"))
        .args(["elab", "--top", "work.top"])
        .arg(file)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > std::time::Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned()
        + &String::from_utf8_lossy(&out.stderr);
    let name = file.to_string_lossy().into_owned();
    let text = text
        .lines()
        .map(|l| match l.strip_prefix(&format!("{name}:")) {
            Some(rest) => rest.split_once(": ").map_or(rest, |(_, m)| m).to_string(),
            None => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some((text, out.status.code()))
}

/// A chain of declared operators reads and calls what nested calls do, in
/// the same order and number, also while library package bodies wait for
/// each other: in every lit fixture of library package bodies that read
/// each other, and in a random family of such designs, a read of another
/// package replaced by a chain of 2 to 6 operands of a `"+"` of that
/// package, whose body reads it too, elaborates as the same calls written
/// as nested function calls, in values, diagnostics and exit status, and
/// finishes. Debug builds take a fixed sample.
#[test]
fn declared_operator_chains_elaborate_as_nested_calls() {
    let lit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/elab");
    let mut designs: Vec<(String, String)> = Vec::new();
    let mut names: Vec<_> = std::fs::read_dir(&lit)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "vhd"))
        .collect();
    names.sort();
    for path in names {
        let text = std::fs::read_to_string(&path).unwrap();
        let Some((_, src)) = text.split_once("-- FILE: t.vhd\n") else {
            continue;
        };
        if src.contains("-- FILE:") || src.matches("\npackage body ").count() < 2 {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        // Each package starts a line after another.
        designs.push((name, format!("\n{src}")));
    }
    assert!(designs.len() >= 10, "{} fixtures", designs.len());
    let random = if cfg!(debug_assertions) { 6 } else { 60 };
    for seed in 0..random {
        designs.push((format!("package_web({seed})"), package_web(seed)));
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("chains_as_calls");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("t.vhd");
    let (mut cases, mut sites_seen) = (0, 0);
    for (name, src) in &designs {
        for (i, site) in chain_sites(src).iter().enumerate() {
            sites_seen += 1;
            let lengths: Vec<usize> = if cfg!(debug_assertions) {
                if sites_seen % 3 != 0 {
                    continue;
                }
                vec![2 + (sites_seen / 3) % 5]
            } else {
                (2..=6).collect()
            };
            for n in lengths {
                let chain = chain_rewrite(src, site, n, true);
                let calls = chain_rewrite(src, site, n, false);
                let a = elab_without_spans(&chain, &file);
                let b = elab_without_spans(&calls, &file);
                let what = format!("{name}, read {i} ({}.{}), {n} operands", site.pkg, site.name);
                let Some(b) = b else {
                    panic!("{what}: the nested calls do not finish:\n{calls}");
                };
                let Some(a) = a else {
                    panic!("{what}: the chain does not finish:\n{chain}");
                };
                assert_eq!(a, b, "{what}:\n{chain}");
                cases += 1;
            }
        }
    }
    assert!(cases >= if cfg!(debug_assertions) { 10 } else { 500 }, "{cases} cases");
}

/// A generic package, an instance of it in a block, one in a library, and
/// a design entity that takes one as its generic package.
const PACKAGE_G: &str = "package g is
  generic (w : natural);
  constant k : natural;
  function f return natural;
end package;
package body g is
  constant k : natural := w + 1;
  constant m : natural := k + 1;
  function f return natural is begin return k + m; end function;
end package body;
package gi is new work.g generic map (w => 10);
";
const PACKAGE_LEAF: &str = "entity leaf is
  generic (package p is new work.g generic map (<>));
end entity;
architecture a of leaf is
  constant c : natural := p.k;
  constant d : natural := p.f;
begin
end architecture;
";
const PACKAGE_TOP: &str = "entity top is
  generic (w : natural := 4);
end entity;
architecture a of top is
  package q is new work.g generic map (w => w);
  constant c : natural := work.gi.f;
begin
  u : entity work.leaf generic map (p => q);
  v : entity work.leaf generic map (p => work.gi);
end architecture;
";

/// An edit of the body of a generic package gives the deferred constants
/// and functions of its instances, and the design entities that take one
/// as a generic package, the values a fresh session gives (LRM 4.8, 6.5.5,
/// 14.4.2.9), and so does the edit back.
#[test]
fn edits_of_a_generic_package_body_match_a_fresh_elaboration() {
    let texts = [
        PACKAGE_G.to_owned(),
        PACKAGE_G.replace("w + 1", "w * 3"),
        PACKAGE_G.replace("k + 1", "k - 20"),
        PACKAGE_G.replace("constant k : natural := w + 1;\n", ""),
        PACKAGE_G.replace("is begin return k + m;", "is begin return m;"),
        PACKAGE_G.to_owned(),
    ];
    let files = |g: &str| {
        [
            ("top.vhd", "work", PACKAGE_TOP.to_owned()),
            ("leaf.vhd", "work", PACKAGE_LEAF.to_owned()),
            ("g.vhd", "work", g.to_owned()),
        ]
    };
    let fresh = |g: &str| {
        let f = files(g);
        let f: Vec<_> = f.iter().map(|(p, l, t)| (*p, *l, t.as_str())).collect();
        let report = session(&f)
            .elab(&ElabRequest::new("work", "top"))
            .expect("root");
        (downto::dump::elab(&report), diagnostics(&report))
    };
    let first = fresh(PACKAGE_G);
    assert!(first.1.is_empty(), "{:?}", first.1);
    for line in [
        "  constant c : natural = 23\n",
        "    constant c : natural = 5\n    constant d : natural = 11\n",
        "    constant c : natural = 11\n    constant d : natural = 23\n",
    ] {
        assert!(first.0.contains(line), "{line}: {}", first.0);
    }
    let f = files(PACKAGE_G);
    let f: Vec<_> = f.iter().map(|(p, l, t)| (*p, *l, t.as_str())).collect();
    let mut s = session(&f);
    for g in &texts {
        s.set_file(SourceId(2), "g.vhd", "work", g.clone());
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        let got = (downto::dump::elab(&report), diagnostics(&report));
        assert_eq!(got, fresh(g), "{g}");
    }
}

/// The work of the package instances of a block, each passed to a design
/// entity of its own header, is linear in their number.
#[test]
fn package_instance_work_is_linear() {
    let run = |n: usize| {
        let mut src = format!("{PACKAGE_G}{PACKAGE_LEAF}");
        src.push_str(
            "entity top is\n  generic (w : natural := 4);\nend entity;\narchitecture a of top is\n",
        );
        for i in 0..n {
            src.push_str(&format!(
                "  package q{i} is new work.g generic map (w => w + {i});\n"
            ));
        }
        src.push_str("begin\n");
        for i in 0..n {
            src.push_str(&format!(
                "  u{i} : entity work.leaf generic map (p => q{i});\n"
            ));
        }
        src.push_str("end architecture;\n");
        let s = counting(&[("t.vhd", "work", &src)]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert!(
            diagnostics(&report).is_empty(),
            "{:?}",
            diagnostics(&report)
        );
        let last = format!("    constant c : natural = {}\n", 4 + n);
        assert!(downto::dump::elab(&report).contains(&last), "{last}");
        s.take_steps()
            .iter()
            .filter(|(k, _)| k.starts_with("elab"))
            .map(|(_, v)| v)
            .sum::<usize>()
    };
    let (a, b, c) = (run(20), run(40), run(80));
    assert!(c - b <= 2 * (b - a) + 100, "{a} {b} {c}");
}

/// `n` instances of a design entity that calls `lf` of the block around it
/// through a package instance, among `n` declarations of the architecture:
/// each in a block with a package instance of its own, or all with one.
fn passed_among_declarations(n: usize, own: bool) -> String {
    let mut src = String::from(
        "package h is
  generic (function fn (x : natural) return natural);
  function g (x : natural) return natural;
end package;
package body h is
  function g (x : natural) return natural is begin return fn(x); end function;
end package body;
entity leaf is
  generic (package p is new work.h generic map (<>); n : natural);
end entity;
architecture a of leaf is
  constant c : natural := p.g(n);
begin
end architecture;
entity top is
  generic (q : natural := 3);
end entity;
architecture a of top is
",
    );
    for i in 0..n {
        src.push_str(&format!("  constant z{i} : natural := q + {i};\n"));
    }
    let package = |reads: &str| {
        format!(
            "  function lf (x : natural) return natural is begin return x + {reads}; end function;\n  package l is new work.h generic map (fn => lf);\n"
        )
    };
    let (outer, inner) = match own {
        true => (String::new(), package("z1 + i")),
        false => (package("z1"), String::new()),
    };
    src.push_str(&format!(
        "{outer}begin\n  r : for i in 0 to {} generate\n{inner}  begin\n    u : entity work.leaf generic map (p => l, n => i);\n  end generate;\nend architecture;\n",
        n - 1
    ));
    src
}

/// A package instance passed to a design entity shares the declarations of
/// the blocks around it: the work of passing one, and of calling through
/// it, does not grow with their number.
#[test]
fn passed_package_instances_share_the_declarations_around_them() {
    for own in [true, false] {
        let run = |n: usize| {
            let src = passed_among_declarations(n, own);
            let s = counting(&[("t.vhd", "work", &src)]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            let found = diagnostics(&report);
            assert!(found.is_empty(), "{found:?}");
            // q + 1 + i, and i again for the block that declares it.
            let last = 4 + (n - 1) * if own { 2 } else { 1 };
            let last = format!("constant c : natural = {last}\n");
            assert!(downto::dump::elab(&report).contains(&last), "{last}");
            let steps = s.take_steps();
            ["elab package home", "elab home evaluator"]
                .map(|k| steps.get(k).copied().unwrap_or(0))
                .iter()
                .sum::<usize>()
        };
        let (a, b, c) = (run(50), run(100), run(200));
        assert!(c - b <= 2 * (b - a) + 50, "{own}: {a} {b} {c}");
    }
}

/// `n` library instances of a generic package, each reading what `reads`
/// gives of those before it, by its number, and a design entity that reads
/// the last.
fn library_instances(n: usize, reads: impl Fn(usize) -> String) -> String {
    let mut src = String::from(
        "package g is\n  generic (w : natural);\n  constant k : natural;\nend package;\npackage body g is\n  constant k : natural := (w + 1) mod 1000;\nend package body;\n",
    );
    for i in 0..n {
        src.push_str(&format!(
            "package i{i} is new work.g generic map (w => {});\n",
            reads(i)
        ));
    }
    src.push_str(&format!(
        "entity top is end entity;\narchitecture a of top is\n  constant c : natural := work.i{}.k;\nbegin end architecture;\n",
        n - 1
    ));
    src
}

/// `n` generic packages, each but the last with an instance of the next,
/// whose constant it reads, and an instance of the first: in the
/// architecture, or a library unit when `library`. The constants are
/// deferred when `deferred`.
fn nested_instances(n: usize, library: bool, deferred: bool) -> String {
    let mut src = String::new();
    for i in (0..n).rev() {
        let (held, value) = if i + 1 < n {
            let next = i + 1;
            (
                format!("  package q is new work.g{next} generic map (w => w + 1);\n"),
                "q.k",
            )
        } else {
            (String::new(), "w")
        };
        let full = format!("{held}  constant k : natural := {value};\n");
        let head = format!("package g{i} is\n  generic (w : natural);\n");
        src.push_str(&if deferred {
            format!(
                "{head}  constant k : natural;\nend package;\npackage body g{i} is\n{full}end package body;\n"
            )
        } else {
            format!("{head}{full}end package;\n")
        });
    }
    let instance = "package i is new work.g0 generic map (w => 1);\n";
    let (unit, local, name) = if library {
        (instance, "", "work.i")
    } else {
        ("", instance, "i")
    };
    format!(
        "{src}{unit}entity top is end entity;\narchitecture a of top is\n{local}  constant c : natural := {name}.k;\nbegin end architecture;\n"
    )
}

/// Each instance of a chain of instances declared in each other is
/// elaborated once, as part of the one that declares it and not by itself,
/// and those static evaluation gives every value are not elaborated. The
/// time limit fails a run in which naming an instance costs the square of
/// its depth or more.
#[test]
fn nested_package_instances_are_elaborated_once() {
    let sizes = if cfg!(debug_assertions) {
        [20, 40]
    } else {
        [200, 400]
    };
    for n in sizes {
        for (library, deferred) in [(false, true), (true, true), (false, false), (true, false)] {
            let (send, recv) = std::sync::mpsc::channel();
            std::thread::Builder::new()
                .stack_size(128 << 20)
                .spawn(move || {
                    let src = nested_instances(n, library, deferred);
                    let s = counting(&[("t.vhd", "work", &src)]);
                    let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                    let steps = s.take_steps();
                    let elaborated = steps.get("elab package instance").copied().unwrap_or(0);
                    let _ = send.send((
                        diagnostics(&report),
                        downto::dump::elab(&report),
                        elaborated,
                    ));
                })
                .expect("thread");
            let (found, text, elaborated) = recv
                .recv_timeout(std::time::Duration::from_secs(60))
                .expect("elaboration ends within the time limit, without a panic");
            assert!(found.is_empty(), "{found:?}");
            assert!(
                text.contains(&format!("  constant c : natural = {n}\n")),
                "{text}"
            );
            // Static evaluation gives the last one every value.
            assert_eq!(
                elaborated,
                if deferred { n - 1 } else { 0 },
                "{n} {library} {deferred}"
            );
        }
    }
}

/// Each different instance held by another is evaluated once, however many
/// ways lead to it: each generic package here declares two instances of the
/// one before, so 2 ** n ways lead to the first. With equal actuals there is
/// one different instance for each package, with others about n for each
/// (LRM 4.9, 14.4.2.9). The time limit fails a run that follows each way.
#[test]
fn instances_held_twice_at_each_level_are_evaluated_once() {
    let sizes = if cfg!(debug_assertions) {
        [20, 30]
    } else {
        [40, 80]
    };
    for n in sizes {
        for other in [1, 2] {
            let mut src = "package g0 is\n  generic (z : natural);\n  constant c : natural := z;\nend package;\n".to_owned();
            for i in 1..=n {
                let of = i - 1;
                src.push_str(&format!(
                    "package g{i} is\n  generic (z : natural);\n  package a is new work.g{of} generic map (z => z + 1);\n  \
                     package b is new work.g{of} generic map (z => z + {other});\n  constant c : natural := z + 1;\nend package;\n"
                ));
            }
            src.push_str(&format!(
                "package i is new work.g{n} generic map (z => 0);\nentity top is end entity;\narchitecture a of top is\n  \
                 constant c : natural := work.i.b.b.c;\nbegin end architecture;\n"
            ));
            let (send, recv) = std::sync::mpsc::channel();
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    let s = counting(&[("t.vhd", "work", &src)]);
                    let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                    let runs = s.take_executions();
                    let _ = send.send((
                        diagnostics(&report),
                        downto::dump::elab(&report),
                        runs.get("instance_info").copied().unwrap_or(0),
                    ));
                })
                .expect("thread");
            let (found, text, runs) = recv
                .recv_timeout(std::time::Duration::from_secs(60))
                .expect("elaboration ends within the time limit, without a panic");
            assert!(found.is_empty(), "{found:?}");
            let value = 2 * other + 1;
            assert!(
                text.contains(&format!("  constant c : natural = {value}\n")),
                "{text}"
            );
            // Two are asked for in each different one, and more by the names
            // that lead to them.
            let different = if other == 1 { n } else { n * (n + 3) / 2 };
            assert!(runs <= 4 * different + 8, "{n} {other}: {runs}");
        }
    }
}

/// A chain of packages deep enough to evaluate ahead what the next can read,
/// where a body that a call may run, but does not, leads back to the first:
/// what is on that cycle is not evaluated ahead, so each unit is evaluated
/// once (LRM 14.2).
#[test]
fn what_leads_back_to_an_evaluation_is_not_evaluated_ahead() {
    let n = 20;
    let mut src = String::new();
    for i in 0..n {
        let v = match i + 1 {
            j if j == n => "work.h.g(false)".to_owned(),
            j => format!("work.q{j}.k + 1"),
        };
        src.push_str(&format!(
            "package q{i} is\n  constant k : natural := {v};\nend package;\n"
        ));
    }
    src.push_str(
        "package h is\n  function g(b : boolean) return natural;\nend package;\n\
         package c is\n  constant k : natural := work.q0.k;\nend package;\n\
         package body h is\n  function g(b : boolean) return natural is\n  begin\n    \
         if b then\n      return work.c.k;\n    end if;\n    return 5;\n  end function;\n\
         end package body;\n",
    );
    let s = counting(&[("t.vhd", "work", &src)]);
    let text = downto::dump::eval(&s.eval(false), None);
    assert!(text.contains("constant work.q0.k = 24\n"), "{text}");
    let runs = s.take_executions();
    let runs = runs.get("arena_values").copied().unwrap_or(0);
    // The packages of the design and the body, and those of STANDARD.
    assert!(runs <= n + 6, "{runs}");
}

/// Static evaluation and classification of a chain of package instances take
/// work linear in its length, on a stack of 2 MiB: of instances declared in
/// each other (LRM 4.9), and of instances that each read the one before, as
/// library units in the reverse order of the text or in one architecture. The
/// full sizes run in the release scaling run.
#[test]
fn static_instance_chains_take_linear_work_on_a_small_stack() {
    let nested = |n: usize| nested_instances(n, true, false);
    let library = |n: usize| {
        let mut src = String::new();
        for i in (0..n).rev() {
            let w = match i {
                0 => "1".to_owned(),
                _ => format!("work.i{}.k", i - 1),
            };
            src.push_str(&format!(
                "package i{i} is new work.g generic map (w => {w});\n"
            ));
        }
        format!(
            "{src}package g is\n  generic (w : natural);\n  constant k : natural := (w + 1) mod 1000;\nend package;\nentity top is end entity;\narchitecture a of top is\n  constant c : natural := work.i{}.k;\nbegin end architecture;\n",
            n - 1
        )
    };
    let local = |n: usize| {
        let mut src = String::new();
        for i in 0..n {
            let w = match i {
                0 => "1".to_owned(),
                _ => format!("i{}.k", i - 1),
            };
            src.push_str(&format!(
                "  package i{i} is new work.g generic map (w => {w});\n"
            ));
        }
        format!(
            "package g is\n  generic (w : natural);\n  constant k : natural := (w + 1) mod 1000;\nend package;\nentity top is end entity;\narchitecture a of top is\n{src}  constant c : natural := i{}.k;\nbegin end architecture;\n",
            n - 1
        )
    };
    type Shape<'a> = (&'a str, &'a dyn Fn(usize) -> String, usize);
    let shapes: [Shape<'_>; 3] = [
        ("nested", &nested, 0),
        ("library", &library, 1),
        ("local", &local, 1),
    ];
    let sizes = if cfg!(debug_assertions) {
        [50, 100, 200]
    } else {
        [1600, 3200, 6400]
    };
    for (name, text, first) in shapes {
        let work = sizes.map(|n| {
            let src = text(n);
            std::thread::Builder::new()
                .stack_size(2 << 20)
                .spawn(move || {
                    let s = counting(&[("t.vhd", "work", &src)]);
                    let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                    assert!(
                        diagnostics(&report).is_empty(),
                        "{:?}",
                        diagnostics(&report)
                    );
                    let line = format!("  constant c : natural = {}\n", (n + first) % 1000);
                    let text = downto::dump::elab(&report);
                    assert!(
                        text.contains(&line) || text.contains(&format!("= {}\n", n + first)),
                        "{line}{text}"
                    );
                    assert!(s.statics().types.diagnostics.is_empty());
                    let steps: usize = s.take_steps().values().sum();
                    steps + s.take_executions().values().sum::<usize>()
                })
                .expect("thread")
                .join()
                .expect("values on a small stack")
        });
        let [a, b, c] = work;
        assert!(c - b <= 2 * (b - a) + (b - a) / 4, "{name}: {work:?}");
    }
}

/// A design entity that instantiates itself with a package instance made of
/// its own generic package (LRM 6.5.5, 6.5.7.2, 14.3.3.5) ends at the depth
/// limit or by its generate statement, in work linear in the depth on a stack
/// of 2 MiB: where the instance is of another package than the generic, an
/// error, and where it is of the same, as the root, whose generic package has
/// no actual, and below a design entity that gives it one.
#[test]
fn package_instances_of_own_generics_take_linear_work_on_a_small_stack() {
    let packages = "package k is\n  generic (w : natural);\nend package;\npackage g is\n  generic (package q is new work.k generic map (<>));\nend package;\npackage h is\n  generic (package p is new work.g generic map (<>));\nend package;\n";
    let source = |of: &str, actual: &str, n: usize| {
        format!(
            "{packages}entity mid is\n  generic (package p is new work.g generic map (<>); d : integer := {n});\nend entity;\narchitecture a of mid is\n  constant c : natural := p.q.w;\n  package hh is new work.{of} generic map ({actual});\nbegin\n  r : if d > 0 generate\n    rr : entity work.mid generic map (p => hh, d => d - 1);\n  end generate;\nend architecture;\nentity top is end entity;\narchitecture a of top is\n  package k1 is new work.k generic map (w => 1);\n  package g1 is new work.g generic map (q => k1);\nbegin\n  m : entity work.mid generic map (p => g1);\nend architecture;\n"
        )
    };
    let sizes = if cfg!(debug_assertions) {
        [32, 64, 128]
    } else {
        [250, 500, 1000]
    };
    for (of, actual, errors) in [("g", "q => p.q", 0), ("h", "p => p", 1)] {
        for root in ["mid", "top"] {
            let work = sizes.map(|n| {
                let src = source(of, actual, n);
                std::thread::Builder::new()
                    .stack_size(2 << 20)
                    .spawn(move || {
                        let s = counting(&[("t.vhd", "work", &src)]);
                        let mut request = ElabRequest::new("work", root);
                        // The last instance is one level too deep.
                        request.max_depth = n - usize::from(root == "mid");
                        let report = s.elab(&request).expect("root");
                        let found = diagnostics(&report);
                        let of = |code| found.iter().filter(|d| d.contains(code)).count();
                        assert_eq!(
                            (of("DT0434"), of("DT0350"), found.len()),
                            (1, errors, 1 + errors),
                            "{root}: {found:?}"
                        );
                        let steps: usize = s.take_steps().values().sum();
                        steps + s.take_executions().values().sum::<usize>()
                    })
                    .expect("thread")
                    .join()
                    .expect("an end on a small stack")
            });
            let [a, b, c] = work;
            assert!(
                c - b <= 2 * (b - a) + (b - a) / 4,
                "{of} {root}: {work:?}"
            );
        }
    }
}
/// Interface packages inside the package they name (LRM 4.9, 6.5.5) are not
/// followed: a chain of generic packages, each with one that names itself
/// and one that names the package before, takes work linear in the packages
/// on a stack of 2 MiB, where the last is the generic of a design entity.
/// The errors of the text are the only ones.
#[test]
fn interface_packages_inside_the_package_they_name_take_linear_work() {
    let run = |n: usize| {
        let mut src = String::from(
            "package n is\n  package h0 is\n    generic (k : integer);\n    constant c : integer := k;\n  end package;\n",
        );
        for i in 1..=n {
            src.push_str(&format!(
                "  package h{i} is\n    generic (package a is new h{i} generic map (<>); package b is new h{} generic map (<>));\n    constant c : integer := a.c + b.c;\n  end package;\n",
                i - 1
            ));
        }
        src.push_str(&format!(
            "end package;\nentity sub is\n  generic (package r is new work.n.h{n} generic map (<>));\nend entity;\narchitecture a of sub is\n  constant c : integer := r.c;\nbegin end architecture;\nentity top is end entity;\narchitecture a of top is\n  package l is new work.n.h{n} generic map (a => l, b => l);\nbegin\n  s : entity work.sub generic map (r => l);\nend architecture;\n"
        ));
        std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn(move || {
                let s = counting(&[("t.vhd", "work", &src)]);
                let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
                let found = diagnostics(&report);
                let around = found.iter().filter(|d| d.contains("DT0218")).count();
                // Those of `l`: named in its own generic map, twice.
                assert_eq!((around, found.len()), (n, n + 2), "{found:?}");
                let steps: usize = s.take_steps().values().sum();
                steps + s.take_executions().values().sum::<usize>()
            })
            .expect("thread")
            .join()
            .expect("an end on a small stack")
    };
    let work = if cfg!(debug_assertions) {
        [25, 50, 100]
    } else {
        [200, 400, 800]
    }
    .map(run);
    let [a, b, c] = work;
    assert!(c - b <= 2 * (b - a) + (b - a) / 4, "{work:?}");
}

/// The failure of an instance at the end of a chain of instances declared in
/// each other is one error at the declaration that starts the elaboration of
/// the chain (LRM 14.4.2.9), found in linear work on a stack of 2 MiB.
#[test]
fn a_fault_in_an_instance_deep_in_others_is_reported_once() {
    let n = if cfg!(debug_assertions) { 100 } else { 3200 };
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(move || {
            let src =
                nested_instances(n, true, false).replace("natural := w;", "natural := 1 / (w - w);");
            let s = session(&[("t.vhd", "work", &src)]);
            let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
            let found = diagnostics(&report);
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(found[0].contains("division by zero"), "{found:?}");
        })
        .expect("thread")
        .join()
        .expect("one error");
}

/// Library package instances that read each other's deferred constants are
/// elaborated once each (LRM 4.8, 14.2), however many paths lead to one:
/// in a chain, where each reads the one before, where each reads the two
/// before, and in both shapes with the units in the reverse order. An
/// instance on a cycle is elaborated a bounded number of times. The full
/// sizes run in the release scaling run; smaller ones keep the check under
/// debug assertions. The check has a stack of 2 MiB: static evaluation
/// evaluates the instances an actual names, in whatever order they are
/// written, without one level of it for each.
#[test]
fn library_instance_work_is_linear() {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(library_instance_work)
        .expect("thread")
        .join()
        .expect("linear");
}

fn library_instance_work() {
    let run = |src: &str, value: Option<usize>| {
        let s = counting(&[("t.vhd", "work", src)]);
        let report = s.elab(&ElabRequest::new("work", "top")).expect("root");
        assert_eq!(
            diagnostics(&report).is_empty(),
            value.is_some(),
            "{:?}",
            diagnostics(&report)
        );
        let text = downto::dump::elab(&report);
        let line = match value {
            Some(v) => format!("  constant c : natural = {v}\n"),
            None => "  constant c : ?\n".to_owned(),
        };
        assert!(text.contains(&line), "{line}{text}");
        let instances = s
            .take_executions()
            .get("library_instance")
            .copied()
            .unwrap_or(0);
        let steps: usize = s
            .take_steps()
            .iter()
            .filter(|(k, _)| k.starts_with("elab"))
            .map(|(_, v)| v)
            .sum();
        (instances, steps)
    };
    let last = |n: usize, back: usize| {
        let mut k = Vec::with_capacity(n);
        for i in 0..n {
            let w = if i < back {
                1
            } else {
                k[i - back..].iter().sum()
            };
            k.push((w + 1) % 1000);
        }
        k[n - 1]
    };
    let before = |i: usize, back: usize| {
        if i < back {
            return "1".to_owned();
        }
        let reads: Vec<String> = (1..=back).map(|b| format!("work.i{}.k", i - b)).collect();
        reads.join(" + ")
    };
    // The packages in the reverse order of the text.
    let reversed = |src: &str| {
        let (mut packages, mut rest) = (Vec::new(), String::new());
        for l in src.split_inclusive('\n') {
            if l.starts_with("package i") {
                packages.push(l);
            } else {
                rest.push_str(l);
            }
        }
        packages.reverse();
        packages.concat() + &rest
    };
    let sizes = if cfg!(debug_assertions) {
        [50, 100, 200]
    } else {
        [800, 1600, 3200]
    };
    for back in [1, 2] {
        for reverse in [false, true] {
            let work = sizes.map(|n| {
                let src = library_instances(n, |i| before(i, back));
                let src = if reverse { reversed(&src) } else { src };
                let (instances, steps) = run(&src, Some(last(n, back)));
                assert_eq!(instances, n, "back {back}, reverse {reverse}");
                steps
            });
            let [a, b, c] = work;
            assert!(c - b <= 2 * (b - a) + 100, "{back} {reverse}: {work:?}");
        }
    }
    for n in sizes {
        let src = library_instances(n, |i| format!("work.i{}.k", (i + n - 1) % n));
        let (instances, _) = run(&src, None);
        assert!(instances <= 2 * n + 2, "{instances} of {n}");
    }
}
