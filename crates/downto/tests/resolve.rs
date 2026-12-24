//! Native tests of name resolution: the corpus gate, incrementality with
//! execution counters, incremental against fresh sessions, determinism
//! under file permutation and robustness on mutated inputs.
use downto::api::{BindReport, Category, Session};
use downto::{SourceId, dump};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

mod common;
use common::corpus::{Design, designs, files_of};
use common::mutate::Rng;
use common::pool;
use common::reject::{Stage, cases_at, line_of, twins};
use common::edits::Steps;
use common::session::Reused;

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

fn text(report: &BindReport) -> String {
    let mut out = dump::bind(report, None, true);
    for (path, d) in &report.diagnostics {
        out.push_str(&format!(
            "{path}:{:?}: {}: {}\n",
            d.span.range, d.code, d.message
        ));
    }
    out
}

fn resolutions(runs: &BTreeMap<&'static str, usize>) -> usize {
    runs.get("resolve_unit").copied().unwrap_or(0) + runs.get("resolve_body").copied().unwrap_or(0)
}

/// Every corpus design resolves with no unresolved name and no resolution
/// diagnostic, on the bundled standard libraries alone.
#[test]
fn corpus_resolves_completely() {
    let mut total = dump::BindCounts::default();
    let mut failures = Vec::new();
    let mut table = String::new();
    let designs = designs();
    let results = pool::map(
        &designs,
        |d| d.name.clone(),
        Reused::new,
        |r, design| {
            let s = r.load(&design_files(design));
            let mut failures = Vec::new();
            let units = s.units();
            if !units.external.is_empty() {
                failures.push(format!(
                    "{}: external units {:?}",
                    design.name, units.external
                ));
            }
            let report = s.resolve(false);
            let counts = dump::BindCounts::of(&report);
            if counts.unresolved > 0 {
                let names: Vec<String> = report
                    .units
                    .iter()
                    .flat_map(|u| u.uses.iter().map(move |r| (u, r)))
                    .filter(|(_, r)| r.category == Category::Unresolved)
                    .map(|(u, r)| format!("{}:{:?} {}", u.path, r.range, r.name))
                    .collect();
                failures.push(format!("{}: unresolved {names:?}", design.name));
            }
            if !report.diagnostics.is_empty() {
                failures.push(format!("{}: {:?}", design.name, report.diagnostics));
            }
            (counts, failures)
        },
    );
    for (design, (counts, f)) in designs.iter().zip(results) {
        total.add(&counts);
        table.push_str(&format!("{} {counts:?}\n", design.name));
        failures.extend(f);
    }
    println!("{table}TOTAL {total:?}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(total.uses > 20_000, "{total:?}");
}

/// The bundled STD and IEEE units resolve completely too.
#[test]
fn bundled_libraries_resolve_completely() {
    let s = Session::default();
    let report = s.resolve(true);
    let counts = dump::BindCounts::of(&report);
    println!("bundled {counts:?}");
    let unresolved: Vec<String> = report
        .units
        .iter()
        .flat_map(|u| u.uses.iter().map(move |r| (u, r)))
        .filter(|(_, r)| r.category == Category::Unresolved)
        .map(|(u, r)| format!("{}:{:?} {}", u.path, r.range, r.name))
        .collect();
    assert!(unresolved.is_empty(), "{unresolved:?}");
    assert!(report.bundled.is_empty(), "{:?}", report.bundled);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    assert!(
        report.units.len() > 20 && counts.uses > 10_000,
        "{counts:?}"
    );
}

const PKG: &str = "package p is
  constant c : integer := 5;
  function f return integer;
  type rec is record a : integer; end record;
end package;
";
const PKG_BODY: &str = "package body p is
  function f return integer is
  begin
    return c + 1;
  end function;
end package body;
";
const USER: &str = "use work.p.all;
entity e is
end entity;
architecture a of e is
  signal s : integer := c;
  signal r : rec;
begin
  process
    variable v : integer;
  begin
    v := f + c;
    s <= r.a;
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

/// An initial value edited in a package re-resolves only that package; a
/// body edited in a package body re-resolves only that body; a body edited
/// in a user re-resolves only that body. Users of the package never re-run.
#[test]
fn edits_inside_a_unit_do_not_reresolve_its_users() {
    let mut s = interface_session();
    let first = s.resolve(false);
    assert!(first.diagnostics.is_empty(), "{:?}", first.diagnostics);
    s.take_executions();

    s.set_file(SourceId(0), "p.vhd", "work", PKG.replace(":= 5", ":= 6"));
    let r = s.resolve(false);
    let runs = s.take_executions();
    assert_eq!(runs.get("resolve_unit"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("resolve_body"), None, "{runs:?}");
    assert!(!runs.contains_key("exports"), "{runs:?}");
    assert_eq!(text(&r), text(&first));

    s.set_file(
        SourceId(1),
        "pb.vhd",
        "work",
        PKG_BODY.replace("c + 1", "c + 2 - 1"),
    );
    s.resolve(false);
    let runs = s.take_executions();
    assert_eq!(runs.get("resolve_unit"), None, "{runs:?}");
    assert_eq!(runs.get("resolve_body"), Some(&1), "{runs:?}");

    s.set_file(SourceId(2), "e.vhd", "work", USER.replace("f + c", "c + f"));
    s.resolve(false);
    let runs = s.take_executions();
    assert_eq!(runs.get("resolve_unit"), None, "{runs:?}");
    assert_eq!(runs.get("resolve_body"), Some(&1), "{runs:?}");
    // Only the edited body's own local table is rebuilt.
    assert!(runs.get("resolve_table") <= Some(&1), "{runs:?}");
}

/// Adding the missing declaration repairs the use and its diagnostic.
#[test]
fn adding_a_missing_declaration_repairs_resolution() {
    let user = USER.replace("f + c", "f + d");
    let mut s = session(&[
        ("p.vhd", "work", PKG),
        ("pb.vhd", "work", PKG_BODY),
        ("e.vhd", "work", &user),
    ]);
    let before = s.resolve(false);
    assert_eq!(before.resolution.len(), 1, "{:?}", before.resolution);
    assert_eq!(before.resolution[0].1.code, "DT0206");
    s.set_file(
        SourceId(0),
        "p.vhd",
        "work",
        PKG.replace("  function f", "  constant d : integer := 1;\n  function f"),
    );
    let after = s.resolve(false);
    assert!(after.diagnostics.is_empty(), "{:?}", after.diagnostics);
    let d = after
        .units
        .iter()
        .flat_map(|u| &u.uses)
        .find(|u| u.name.as_str() == "d");
    assert_eq!(d.map(|u| u.text.as_str()), Some("work.p.d@constant"));
}

/// The new API answers what the name at a position denotes.
#[test]
fn resolution_at_finds_the_declaration() {
    let s = interface_session();
    let at = USER.find("f + c").unwrap();
    let r = s.resolution_at(SourceId(2), at).expect("a use at f");
    assert_eq!(r.text, "work.p.f@function");
    let target = s.declaration_at(SourceId(2), at).expect("a target");
    assert_eq!(target.source, SourceId(0));
    assert_eq!(&PKG[target.range], "f");
    let field = USER.find("r.a").unwrap() + 2;
    assert_eq!(
        s.resolution_at(SourceId(2), field).map(|r| r.text),
        Some("deferred(field)".to_owned())
    );
}

/// Edits that change no declaration re-resolve at most the units and
/// bodies of the edited file, never those of other files.
#[test]
fn body_edits_reresolve_only_the_edited_file() {
    let mut rng = Rng(0xB14D_0000_0000_1235);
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
    let failures: Vec<String> = pool::map(&plans, |(d, _)| d.name.clone(), || (), |_, (design, edits)| {
        let mut failures = Vec::new();
        let mut s = session(&design_files(design));
        s.resolve(false);
        let hir = s.hir();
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
            s.resolve(false);
            let runs = s.take_executions();
            let own: usize = hir
                .units
                .iter()
                .filter(|u| u.file == SourceId(i as u32))
                .map(|u| 1 + count_bodies(&u.bodies))
                .sum();
            if resolutions(&runs) > own {
                failures.push(format!(
                    "{}: editing {} re-resolved {} units and bodies, the file has {own}: {runs:?}",
                    design.name,
                    file.path,
                    resolutions(&runs)
                ));
            }
            s.set_file(
                SourceId(i as u32),
                &file.path,
                &file.library,
                file.text.as_str(),
            );
            s.resolve(false);
            s.take_executions();
        }
        failures
    })
    .concat();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn count_bodies(bodies: &[downto::api::HirBody]) -> usize {
    bodies.iter().map(|b| 1 + count_bodies(&b.nested)).sum()
}

/// After random edits and mutations, an incremental session resolves like
/// a fresh one.
#[test]
fn incremental_resolution_matches_fresh_sessions() {
    let mut rng = Rng(0xFEED_BEEF_0000_0042);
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
        s.resolve(false);
        for (i, texts) in steps {
            let file = &design.files[*i];
            s.set_file(
                SourceId(*i as u32),
                &file.path,
                &file.library,
                texts[*i].as_str(),
            );
            let incremental = s.resolve(false);
            let fresh_files: Vec<_> = design
                .files
                .iter()
                .zip(texts)
                .map(|(f, t)| (f.path.as_str(), f.library.as_str(), t.as_str()))
                .collect();
            let fresh = session(&fresh_files).resolve(false);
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

/// The order in which files are given changes nothing but the file ids in
/// diagnostics, which the dump does not show.
#[test]
fn resolution_is_independent_of_file_order() {
    let mut rng = Rng(0x0DE7_0000_0000_0007);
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
        let expected = text(&session(&files).resolve(false));
        for order in orders {
            let permuted: Vec<_> = order.iter().map(|&k| files[k]).collect();
            let got = text(&session(&permuted).resolve(false));
            assert_eq!(expected, got, "{}", design.name);
        }
    });
}

/// Resolving and dumping never panic on mutated corpus files and fixtures,
/// and each input finishes quickly.
#[test]
fn mutated_inputs_resolve_without_panicking() {
    let mut inputs: Vec<String> = designs()
        .into_iter()
        .flat_map(|d| d.files.into_iter().map(|f| f.text))
        .collect();
    let mut paths = Vec::new();
    common::edits::lit_fixtures(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/bind"),
        &mut paths,
    );
    paths.sort();
    inputs.extend(paths.iter().map(|p| std::fs::read_to_string(p).unwrap()));
    let per_input = 20_000usize.div_ceil(inputs.len());
    let (total, slowest) = common::mutate::each_mutation(
        &inputs,
        0x0DD5_EED5_0000_0B1D,
        per_input,
        Session::default,
        |s, m| {
            s.set_file(SourceId(0), "m.vhd", "work", m);
            let report = s.resolve(false);
            let _ = dump::bind(&report, None, true);
        },
    );
    println!("{total} mutations, the slowest took {slowest:?}");
    assert!(total >= 20_000, "{total}");
    assert!(
        slowest < Duration::from_secs(2),
        "slowest input took {slowest:?}"
    );
}

/// Long chains of names, attributes, calls and operators resolve on a small
/// stack and in linear time.
#[test]
fn long_chains_resolve_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            let deep = 20_000;
            let head = "package p is constant c : integer := 1; \
                        function f (x : integer) return integer; end;\n\
                        use work.p.all;\nentity e is end;\narchitecture a of e is\n";
            let cases = [
                format!("constant s : integer := c{};", " + c".repeat(deep)),
                format!("constant s : integer := work.p.c{};", ".x".repeat(deep)),
                format!("constant s : integer := c{};", "'high".repeat(deep)),
                format!("constant s : integer := f{};", "(1)".repeat(deep)),
            ];
            for case in &cases {
                let src = format!("{head}{case}\nbegin end;\n");
                let start = Instant::now();
                let report = session(&[("e.vhd", "work", &src)]).resolve(false);
                let _ = dump::bind(&report, None, false);
                assert!(
                    start.elapsed() < Duration::from_secs(20),
                    "{:?}",
                    start.elapsed()
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn body_edits_end_without_places_to_edit() {
    let mut rng = common::mutate::Rng(7);
    for text in ["", "entity e is end;", "package p is end;"] {
        assert!(common::edits::body_edits(text, &mut rng, 3).is_empty());
    }
    let some = common::edits::body_edits("entity e is end;\nentity f is end;\n", &mut rng, 3);
    assert_eq!(some.len(), 3);
}

/// Many use clauses in one region: each clause is resolved once, against
/// the imports of the clauses before it, and every later name shares one
/// import scan.
#[test]
fn use_clauses_of_one_region_scale_linearly() {
    let n = 10_000;
    let mut src = String::from(
        "package p is constant k : integer := 1; end package;\n\
         entity e is end;\narchitecture a of e is\n",
    );
    for _ in 0..n {
        src.push_str("  use work.p.all;\n");
    }
    for i in 0..100 {
        src.push_str(&format!("  constant c{i} : integer := k;\n"));
    }
    src.push_str("begin end;\n");
    let s = session(&[("e.vhd", "work", &src)]);
    s.take_executions();
    let start = Instant::now();
    let report = s.resolve(false);
    let elapsed = start.elapsed();
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let runs = s.take_executions();
    // The region's clauses once, plus the prefix before them for the
    // names of the clauses' own frames.
    assert!(runs.get("region_imports") <= Some(&8), "{runs:?}");
    assert!(runs.get("imported") <= Some(&8), "{runs:?}");
    assert!(elapsed < Duration::from_secs(10), "{elapsed:?}");
}

/// Use clauses of many distinct packages in one region: each clause's
/// prefix resolves without scanning the packages of the clauses before it,
/// so the work grows linearly with the number of packages.
#[test]
fn use_clauses_of_distinct_packages_scale_linearly() {
    let steps = |n: usize| {
        let mut files = Vec::new();
        let mut user = String::new();
        for i in 0..n {
            files.push((
                format!("p{i}.vhd"),
                format!("package p{i} is constant k{i} : integer := {i}; end package;\n"),
            ));
            user.push_str(&format!("use work.p{i}.all;\n"));
        }
        user.push_str("entity e is end;\narchitecture a of e is\n");
        // A use of every tenth package: the names grow with the packages.
        for i in (0..n).step_by(10) {
            user.push_str(&format!("  constant c{i} : integer := k{i};\n"));
        }
        user.push_str("begin end;\n");
        files.push(("e.vhd".to_owned(), user));
        let list: Vec<(&str, &str, &str)> = files
            .iter()
            .map(|(p, t)| (p.as_str(), "work", t.as_str()))
            .collect();
        let s = session(&list);
        s.take_executions();
        let start = Instant::now();
        let report = s.resolve(false);
        let elapsed = start.elapsed();
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_executions();
        let total: usize = runs.values().sum();
        (total, runs, elapsed)
    };
    let (small, small_runs, _) = steps(500);
    let (large, large_runs, elapsed) = steps(2_000);
    // Four times the packages: about four times the query executions.
    assert!(
        large <= small * 5,
        "{small} executions for 500 packages, {large} for 2000\n{small_runs:?}\n{large_runs:?}"
    );
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
}

/// A chain of aliases, each naming the one before: every lookup visits at
/// most a bounded number of earlier aliases, so the aliases visited grow
/// linearly with the chain.
#[test]
fn alias_chains_scale_linearly() {
    let steps = |n: usize| {
        let mut src = String::from("package pa is\n  constant a0 : integer := 0;\n");
        for i in 1..n {
            src.push_str(&format!("  alias a{i} is a{};\n", i - 1));
        }
        src.push_str(&format!(
            "  constant last : integer := a{};\nend package;\n",
            n - 1
        ));
        let s = session(&[("pa.vhd", "work", &src)]);
        s.take_executions();
        let start = Instant::now();
        let report = s.resolve(false);
        let elapsed = start.elapsed();
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_executions();
        (runs.get("alias scan").copied().unwrap_or(0), elapsed)
    };
    let (small, _) = steps(500);
    let (large, elapsed) = steps(2_000);
    assert!(
        large <= small * 5,
        "{small} aliases visited for 500 aliases, {large} for 2000"
    );
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
}

/// One overload set used many times: the candidates are collected once per
/// region and name, and described once.
#[test]
fn an_overload_set_is_collected_once_per_region() {
    let (set, uses) = (200, 2_000);
    let mut src = String::from("package p is\n");
    for i in 0..set {
        src.push_str(&format!(
            "  type t{i} is range 0 to 1;\n  function f (x : t{i}) return integer;\n"
        ));
    }
    src.push_str("end package;\nuse work.p.all;\nentity e is end;\narchitecture a of e is\n");
    for i in 0..uses {
        src.push_str(&format!("  constant c{i} : integer := f(0);\n"));
    }
    src.push_str("begin end;\n");
    let s = session(&[("e.vhd", "work", &src)]);
    s.take_executions();
    let start = Instant::now();
    let report = s.resolve(false);
    let elapsed = start.elapsed();
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let overloaded = report
        .units
        .iter()
        .flat_map(|u| &u.uses)
        .filter(|u| u.name.as_str() == "f")
        .inspect(|u| assert_eq!(u.candidates.len(), set))
        .count();
    assert_eq!(overloaded, uses);
    let runs = s.take_executions();
    // Scans per region and name, independent of the number of uses: the
    // package's own subprogram regions account for the rest.
    assert!(runs.get("imported") <= Some(&(4 * set)), "{runs:?}");
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
}

/// One overload set of a direct declaration and many imported ones, used
/// many times: every use needs narrowing by profile, and the set is
/// narrowed once per region, not once per use.
#[test]
fn a_mixed_overload_set_is_narrowed_once_per_region() {
    let (set, uses) = (200, 2_000);
    let mut src = String::from("package p is\n");
    for i in 0..set {
        src.push_str(&format!(
            "  type t{i} is range 0 to 1;\n  function f (x : t{i}) return integer;\n"
        ));
    }
    src.push_str(
        "end package;\nuse work.p.all;\nentity e is end;\narchitecture a of e is\n\
         \x20 function f (x : boolean) return integer is begin return 0; end function;\n",
    );
    for i in 0..uses {
        src.push_str(&format!("  constant c{i} : integer := f(0);\n"));
    }
    src.push_str("begin end;\n");
    let s = session(&[("e.vhd", "work", &src)]);
    s.take_executions();
    let start = Instant::now();
    let report = s.resolve(false);
    let elapsed = start.elapsed();
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let overloaded = report
        .units
        .iter()
        .flat_map(|u| &u.uses)
        .filter(|u| u.name.as_str() == "f")
        .inspect(|u| assert_eq!(u.candidates.len(), set + 1))
        .count();
    assert_eq!(overloaded, uses);
    let runs = s.take_executions();
    assert_eq!(runs.get("narrow set"), Some(&1), "{runs:?}");
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
}

/// Declaring something new in a package that its users do not name
/// changes no result they read: their resolution is not repeated. A
/// declaration of a name they do use re-resolves them.
#[test]
fn unrelated_declarations_do_not_reresolve_users() {
    let mut s = interface_session();
    let first = s.resolve(false);
    assert!(first.diagnostics.is_empty(), "{:?}", first.diagnostics);
    s.take_executions();

    let added = PKG.replace(
        "  function f return integer;\n",
        "  constant unrelated : integer := 1;\n  function f return integer;\n",
    );
    s.set_file(SourceId(0), "p.vhd", "work", added.clone());
    let r = s.resolve(false);
    let runs = s.take_executions();
    // The package, whose declarations moved, and its body, which sees the
    // package's declarations directly. The user of the package, which
    // reaches it only through a use clause, does not re-run.
    assert_eq!(runs.get("resolve_unit"), Some(&2), "{runs:?}");
    assert_eq!(runs.get("resolve_body"), None, "{runs:?}");
    let user = |r: &downto::api::BindReport| {
        r.units
            .iter()
            .filter(|u| u.path.as_ref() == "e.vhd")
            .flat_map(|u| u.uses.iter().map(|x| x.text.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(user(&r), user(&first));

    // Without the body, only the package re-runs.
    let mut alone = session(&[("p.vhd", "work", PKG), ("e.vhd", "work", USER)]);
    alone.resolve(false);
    alone.take_executions();
    alone.set_file(SourceId(0), "p.vhd", "work", added);
    alone.resolve(false);
    let runs = alone.take_executions();
    assert_eq!(runs.get("resolve_unit"), Some(&1), "{runs:?}");

    let overload = PKG.replace(
        "  function f return integer;\n",
        "  function f return integer;\n  function f return boolean;\n",
    );
    s.set_file(SourceId(0), "p.vhd", "work", overload);
    s.resolve(false);
    let runs = s.take_executions();
    assert!(runs.get("resolve_body") >= Some(&1), "{runs:?}");
}

/// Disputed cases that name resolution rules on, following the rejecting
/// tool where the LRM text supports it (see docs/spec.md): each is rejected
/// at its defect line. The twin of every disputed case resolves cleanly.
#[test]
fn disputed_bind_rulings_reject_at_the_defect() {
    const RULINGS: &[&str] = &[
        "use-clause-conflict-literal-vs-constant",
        "missing-completion-incomplete-type",
        "generate-misuse-if-alternative-labels",
        "generate-misuse-else-alternative-label",
        "generate-misuse-case-alternative-labels",
        "attribute-specification-misuse-missing-label",
        "attribute-misuse-range-of-scalar-subtype",
        "generic-package-misuse-selected-uninstantiated",
    ];
    let disputed = common::reject::disputed();
    let mut problems = Vec::new();
    for name in RULINGS {
        let case = disputed
            .iter()
            .find(|c| c.name == *name)
            .unwrap_or_else(|| panic!("no disputed case {name}"));
        let report = reject_session(&case.files).resolve(false);
        let hit = report.diagnostics.iter().any(|(path, d)| {
            case.files.iter().any(|f| {
                f.path == path.as_ref()
                    && case.defect_path == f.path
                    && line_of(&f.text, d.span.range.start) == case.defect_line
            })
        });
        if !hit {
            problems.push(format!("{name}: {:?}", report.diagnostics));
        }
    }
    for case in &disputed {
        if let Some(twin) = case.twin() {
            let report = reject_session(&twin.files).resolve(false);
            if !report.diagnostics.is_empty() {
                problems.push(format!("twin {}: {:?}", case.name, report.diagnostics));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

fn reject_session(files: &[common::corpus::File]) -> Session {
    let list: Vec<(&str, &str, &str)> = files
        .iter()
        .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
        .collect();
    session(&list)
}

/// The reject-corpus gate of the bind stage: every bind case is rejected by
/// `downto bind` with a diagnostic on its defect line or on a site the
/// manifest records for it, and the positive twin of every case of every
/// stage resolves with no diagnostic.
#[test]
fn bind_stage_reject_cases_are_diagnosed_at_their_defect() {
    let (mut at_line, mut elsewhere, mut accepted) = (Vec::new(), Vec::new(), Vec::new());
    let (mut clean, mut noisy) = (0, Vec::new());
    let mut cascades = Vec::new();
    let cases: Vec<_> = cases_at(Stage::Bind).collect();
    let reports = pool::map(&cases, |c| c.name.clone(), Reused::new, |r, case| {
        // A defect that is a deviation is diagnosed in strict mode only.
        let s = r.load(&files_of(&case.files));
        s.set_strict(case.strict);
        s.resolve(false)
    });
    for (case, report) in cases.iter().zip(reports) {
        let line = case.defect_line;
        let lines: Vec<(&str, usize)> = std::iter::once((case.defect_path.as_str(), line))
            .chain(case.sites.iter().map(|(p, l)| (p.as_str(), *l)))
            .collect();
        let hit = report.diagnostics.iter().any(|(path, d)| {
            case.files.iter().any(|f| {
                f.path == path.as_ref()
                    && lines.contains(&(f.path.as_str(), line_of(&f.text, d.span.range.start)))
            })
        });
        let all: Vec<String> = report
            .diagnostics
            .iter()
            .map(|(path, d)| format!("{path}:{:?}: {}: {}", d.span.range, d.code, d.message))
            .collect();
        // Each root cause is reported once. These cases have two genuine
        // errors: a use clause selecting a missing name and a use of the
        // name it should have selected; two names used before their
        // declarations.
        const TWO_ERRORS: &[&str] = &[
            "missing-selected-item-use-item",
            "use-before-declaration-signal-type",
        ];
        if all.len() > 1 && !TWO_ERRORS.contains(&case.name.as_str()) {
            cascades.push(format!("{}: {all:?}", case.name));
        }
        if hit {
            at_line.push(case.name.clone());
        } else if all.is_empty() {
            accepted.push(case.name.clone());
        } else {
            elsewhere.push(format!("{} (line {line}): {all:?}", case.name));
        }
    }
    // Twins are legal programs, whatever stage their case is rejected at:
    // every one of them resolves without a diagnostic.
    let twins = twins();
    let reports = pool::map(&twins, |(n, _)| n.clone(), Reused::new, |r, (_, twin)| {
        r.load(&files_of(&twin.files)).resolve(false)
    });
    for ((name, _), report) in twins.iter().zip(reports) {
        if report.diagnostics.is_empty() {
            clean += 1;
        } else {
            let all: Vec<String> = report
                .diagnostics
                .iter()
                .map(|(path, d)| format!("{path}:{:?}: {}: {}", d.span.range, d.code, d.message))
                .collect();
            noisy.push(format!("{name}: {all:?}"));
        }
    }
    println!(
        "bind gate: {} rejected at the defect line or a recorded site, {} rejected elsewhere, {} accepted; twins: {clean} clean, {} with diagnostics",
        at_line.len(),
        elsewhere.len(),
        accepted.len(),
        noisy.len()
    );
    for e in &elsewhere {
        println!("elsewhere {e}");
    }
    for a in &accepted {
        println!("accepted {a}");
    }
    for n in &noisy {
        println!("twin {n}");
    }
    println!("cases with more than one diagnostic: {}", cascades.len());
    for c in &cascades {
        println!("cascade {c}");
    }
    assert!(
        elsewhere.is_empty() && accepted.is_empty() && noisy.is_empty() && cascades.is_empty(),
        "bind gate failures"
    );
}

/// A name used at many places of one declarative part, and in the
/// parameter lists of many subprograms declared there, is looked up once
/// per run of places that see the same declarations, not once per place.
#[test]
fn one_name_at_many_places_is_looked_up_once() {
    let lookups = |n: usize| {
        let mut src = String::from("package p is\n");
        for i in 0..n {
            src.push_str(&format!("  constant c{i} : integer := 0;\n"));
            src.push_str(&format!(
                "  function f{i}(a : integer; b : natural) return integer;\n"
            ));
        }
        src.push_str("end package;\n");
        let s = session(&[("p.vhd", "work", &src)]);
        s.take_executions();
        let report = s.resolve(false);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_executions();
        runs.get("resolve_name").copied().unwrap_or(0)
    };
    let (small, large) = (lookups(10), lookups(200));
    assert!(large == small, "{small} lookups for 10, {large} for 200");
}

/// The same holds after use clauses and aliases in a declarative part, and
/// in regions nested in it: a block with its own use clause and alias, a
/// for-generate in the block and a process, none of which declares the
/// names looked up.
#[test]
fn names_after_use_clauses_and_aliases_in_nested_regions_are_looked_up_once() {
    let lookups = |n: usize| {
        let mut src = String::from(
            "package q is\n  type t is (x, y);\n  constant k : integer := 0;\nend package;\n\
             use work.q.all;\nentity e is end;\narchitecture a of e is\n  \
             alias tt is work.q.t;\n",
        );
        for i in 0..n {
            src.push_str(&format!("  signal s{i} : tt := x;\n"));
            src.push_str(&format!("  constant c{i} : integer := k;\n"));
        }
        src.push_str("begin\n  blk : block\n    use work.q.k;\n    alias u is work.q.t;\n");
        for i in 0..n {
            src.push_str(&format!("    signal b{i} : u := y;\n"));
            src.push_str(&format!("    constant d{i} : integer := k;\n"));
        }
        src.push_str("  begin\n    g : for j in 0 to 1 generate\n");
        for i in 0..n {
            src.push_str(&format!("      signal h{i} : tt := x;\n"));
            src.push_str(&format!("      constant m{i} : integer := k + j;\n"));
        }
        src.push_str("    begin\n    end generate g;\n    process\n");
        for i in 0..n {
            src.push_str(&format!("      variable v{i} : u := y;\n"));
            src.push_str(&format!("      constant w{i} : integer := k;\n"));
        }
        src.push_str("    begin\n      wait;\n    end process;\n  end block blk;\nend;\n");
        let s = session(&[("e.vhd", "work", &src)]);
        s.take_executions();
        let report = s.resolve(false);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let uses: Vec<_> = report.units.iter().flat_map(|u| &u.uses).collect();
        assert!(uses.len() > 8 * n, "{} uses for {n}", uses.len());
        assert!(uses.iter().all(|u| u.text != "unresolved"));
        let runs = s.take_executions();
        runs.get("resolve_name").copied().unwrap_or(0)
    };
    let (small, large) = (lookups(10), lookups(200));
    assert!(large == small, "{small} lookups for 10, {large} for 200");
}

/// Analysing again without an edit collects the kept reports of the units;
/// an edit to one file rebuilds the reports of that file's units only.
#[test]
fn unit_reports_are_kept_across_analyses() {
    let p = "package p is constant k : integer := 1; end package;\n";
    let e = "use work.p.all;\nentity e is end;\narchitecture a of e is\n  \
             constant c : integer := k;\nbegin end;\n";
    let mut s = session(&[("p.vhd", "work", p), ("e.vhd", "work", e)]);
    let first = s.resolve(false);
    assert_eq!(s.take_executions().get("unit bind report"), Some(&3));
    assert_eq!(s.resolve(false), first);
    assert!(s.take_executions().is_empty());
    let edited = e.replace("begin end;", "-- edited\nbegin end;");
    s.set_file(SourceId(1), "e.vhd", "work", edited.as_str());
    s.resolve(false);
    assert_eq!(s.take_executions().get("unit bind report"), Some(&2));
}

/// Edits that add, remove, repeat and reorder declarations, overloads and
/// use clauses leave a session binding exactly what a fresh session over
/// the final texts binds, diagnostics included.
#[test]
fn incremental_binding_after_declaration_edits_matches_fresh_sessions() {
    const P: &str = "package p is\n  type t is (a, b, c);\n  constant k : integer := 1;\n  function f(x : integer) return integer;\nend package;\n";
    const Q: &str = "package q is\n  constant m : integer := 2;\nend package;\n";
    const E: &str = "use work.p.all;\nentity e is end entity;\narchitecture a of e is\n  signal s : t;\n  signal x : integer;\nbegin\n  x <= f(k);\n  s <= b;\nend architecture;\n";
    let steps: [(usize, &str, &str); 8] = [
        (0, "constant k", "constant j : integer := 0;\n  constant k"),
        (0, "function f(x : integer)", "function f(x : t) return t;\n  function f(x : integer)"),
        (2, "begin\n", "  signal s : t;\nbegin\n"),
        (2, "use work.p.all;\n", "use work.p.all;\nuse work.q.all;\n"),
        (2, "x <= f(k);", "x <= f(k) + m;"),
        (0, "type t is (a, b, c);", "type t is (c, b, a, d);"),
        (2, "  signal s : t;\nbegin\n", "begin\n"),
        (0, "constant j : integer := 0;\n  ", ""),
    ];
    let mut texts = [P.to_owned(), Q.to_owned(), E.to_owned()];
    let paths = ["p.vhd", "q.vhd", "e.vhd"];
    let files = |texts: &[String; 3]| -> Vec<(&str, &str, String)> {
        (0..3).map(|i| (paths[i], "work", texts[i].clone())).collect()
    };
    let mut s = Session::default();
    for (i, (path, library, text)) in files(&texts).into_iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, text);
    }
    s.resolve(false);
    for (file, from, to) in steps {
        assert!(texts[file].contains(from), "{from:?} not in file {file}");
        texts[file] = texts[file].replacen(from, to, 1);
        s.set_file(SourceId(file as u32), paths[file], "work", texts[file].clone());
        let incremental = text(&s.resolve(false));
        let fresh_files = files(&texts);
        let fresh_refs: Vec<(&str, &str, &str)> = fresh_files
            .iter()
            .map(|(p, l, t)| (*p, *l, t.as_str()))
            .collect();
        let fresh = text(&session(&fresh_refs).resolve(false));
        assert_eq!(incremental, fresh, "after replacing {from:?} by {to:?}");
    }
}

/// Edits that close and open a cycle of packages instantiating each other,
/// one of them through an alias, and that change what an alias of a
/// component denotes, leave a strict session with the diagnostics and
/// bindings of a fresh one.
#[test]
fn edits_of_instantiations_and_aliases_match_fresh_sessions() {
    let package = |name: &str, body: &str| {
        format!(
            "package {name} is\n  generic (k : integer);\nend package;\npackage body {name} is\n{body}end package body;\n"
        )
    };
    let mut texts = [
        package("a", "  package i is new work.b generic map (k => 1);\n"),
        package("b", "  alias h is work.c;\n  package i is new h generic map (k => 1);\n"),
        package("c", ""),
        "package p is\n  component x is end component;\n  component y is end component;\n  signal s : bit;\n  alias n is x;\nend package;\n".to_owned(),
        "entity e is end entity;\narchitecture r of e is\n  for u : work.p.x use open;\nbegin\n  u : work.p.n;\nend architecture;\n".to_owned(),
    ];
    // The file, the replacement, and the errors after it: the packages on a
    // cycle, and the names that denote no component or another one.
    let steps = [
        (2, "body c is\n", "body c is\n  package i is new work.a generic map (k => 1);\n", 3),
        (1, "alias h is work.c", "alias h is work.a", 2),
        (0, "  package i is new work.b generic map (k => 1);\n", "", 0),
        (3, "alias n is x", "alias n is y", 1),
        (3, "alias n is y", "alias n is s", 1),
        (3, "alias n is s", "alias n is x", 0),
    ];
    let load = |texts: &[String]| {
        let mut s = Session::default();
        s.set_strict(true);
        for (i, t) in texts.iter().enumerate() {
            s.set_file(SourceId(i as u32), &format!("f{i}.vhd"), "work", t.clone());
        }
        s
    };
    let mut s = load(&texts);
    assert_eq!(s.resolve(false).diagnostics.len(), 0);
    for (file, from, to, errors) in steps {
        assert!(texts[file].contains(from), "{from:?} not in file {file}");
        texts[file] = texts[file].replacen(from, to, 1);
        s.set_file(SourceId(file as u32), &format!("f{file}.vhd"), "work", texts[file].clone());
        let (got, want) = (s.resolve(false), load(&texts).resolve(false));
        assert_eq!(got.diagnostics.len(), errors, "{to:?}: {:?}", got.diagnostics);
        assert_eq!(got.diagnostics, want.diagnostics, "after replacing {from:?} by {to:?}");
        assert_eq!(text(&got), text(&want), "after replacing {from:?} by {to:?}");
    }
}
