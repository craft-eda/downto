//! Strict mode only adds diagnostics (decision 0033). Every lit fixture,
//! every corpus design, every reject case and its positive twin, and the
//! bundled libraries are analysed in both modes, and every corpus top and
//! elab-stage lit fixture is elaborated in both: the resolutions, types,
//! expressions, static classes, values and hierarchies must be the same, every
//! diagnostic of the default mode must stay in strict mode, raised to an
//! error where its code is a deviation, and every diagnostic strict mode
//! adds must be an error with a code of the deviation table.
mod common;
use common::{corpus, reject};
use downto::api::{ArchDefault, ElabRequest, Intrinsics, Session};
use downto::base::strict::{self, TABLE};
use downto::base::{Diagnostic, Severity};
use downto::{SourceId, dump};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

type Key = (String, usize, usize, &'static str, String);

/// The facts and the diagnostics of one analysis in one mode.
struct Run {
    facts: Vec<String>,
    diagnostics: Vec<(Key, Severity)>,
}

fn key(path: &Arc<str>, d: &Diagnostic) -> (Key, Severity) {
    (
        (
            path.to_string(),
            d.span.range.start,
            d.span.range.end,
            d.code,
            d.message.clone(),
        ),
        d.severity,
    )
}

/// Fixtures on which the static report overflows the stack in both modes,
/// a defect of the static classification that strict mode does not touch:
/// only their other reports are compared.
const NO_STATICS: &[&str] = &["types/diag_circular_through_incomplete_type.vhd"];

fn run(s: &Session, bundled: bool, statics: bool) -> Run {
    let bind = s.resolve(bundled);
    let exprs = s.exprs(bundled, &[]);
    let eval = s.eval(bundled);
    let statics = if statics {
        s.statics()
    } else {
        Default::default()
    };
    let facts = vec![
        dump::bind(&bind, None, false),
        dump::types(&exprs.types, None),
        dump::exprs(&exprs, None),
        dump::exprs(&eval.exprs, None),
        dump::eval(&eval, None),
        dump::exprs(&statics, None),
    ];
    let mut diagnostics = Vec::new();
    for list in [
        &bind.diagnostics,
        &bind.bundled,
        &exprs.types.diagnostics,
        &exprs.types.bundled,
        &eval.exprs.types.diagnostics,
        &eval.exprs.types.bundled,
        &statics.types.diagnostics,
    ] {
        diagnostics.extend(list.iter().map(|(p, d)| key(p, d)));
    }
    diagnostics.sort();
    Run { facts, diagnostics }
}

/// The elaboration of `req`: its dumps and diagnostics, or its usage error.
fn run_elab(s: &Session, req: &ElabRequest) -> Run {
    match s.elab(req) {
        Ok(r) => Run {
            facts: vec![dump::elab(&r), dump::elab_facts(&r)],
            diagnostics: r.diagnostics.iter().map(|(p, d)| key(p, d)).collect(),
        },
        Err(e) => Run {
            facts: vec![e],
            diagnostics: Vec::new(),
        },
    }
}

/// The strict diagnostics of the table, by code, and the violations of the
/// invariant.
#[derive(Default)]
struct Tally {
    counts: BTreeMap<&'static str, usize>,
    problems: Vec<String>,
}

/// Run every action `runs` gives on `s` in the default mode, switch the
/// same session to strict mode, run them again and check the invariant for
/// each action. Switching the mode recomputes only the reports
/// (`toggling_strict_mode_recomputes_only_the_reports`).
fn compare(
    what: &str,
    s: &mut Session,
    tally: &mut Tally,
    runs: impl Fn(&Session) -> Vec<(String, Run)>,
) {
    s.set_strict(false);
    let lenient = runs(s);
    s.set_strict(true);
    let strict_runs = runs(s);
    s.set_strict(false);
    // Each report repeats the diagnostics of the stages before it: count
    // each place of the input once.
    let mut distinct = std::collections::BTreeSet::new();
    for ((action, lenient), (_, strict_run)) in lenient.iter().zip(&strict_runs) {
        let what = format!("{what} ({action})");
        check(&what, lenient, strict_run, &mut tally.problems);
        distinct.extend(strict_run.diagnostics.iter().map(|(k, _)| k));
    }
    for k in distinct {
        if strict::row(k.3).is_some() {
            *tally.counts.entry(k.3).or_default() += 1;
        }
    }
}

fn check(what: &str, lenient: &Run, strict_run: &Run, problems: &mut Vec<String>) {
    if lenient.facts != strict_run.facts {
        problems.push(format!("{what}: the facts differ between the modes"));
    }
    let mut rest: Vec<(Key, Severity)> = strict_run.diagnostics.clone();
    for (k, severity) in &lenient.diagnostics {
        let row = strict::row(k.3);
        if let Some(r) = row
            && r.default != Some(*severity)
        {
            problems.push(format!(
                "{what}: {k:?} has severity {severity:?} by default, its row says {:?}",
                r.default
            ));
        }
        let want = if row.is_some() {
            Severity::Error
        } else {
            *severity
        };
        match rest.iter().position(|(rk, rs)| rk == k && *rs == want) {
            Some(i) => {
                rest.remove(i);
            }
            None => problems.push(format!("{what}: {k:?} is missing in strict mode")),
        }
    }
    for (k, severity) in &rest {
        if strict::row(k.3).is_none() || *severity != Severity::Error {
            problems.push(format!(
                "{what}: strict mode adds {k:?} as {severity:?}, not an error of the table"
            ));
        }
    }
}

/// A session reused for one input after another, so that the bundled
/// libraries are analysed once per worker rather than once per input.
#[derive(Default)]
struct Worker {
    s: Session,
    loaded: u32,
}

impl Worker {
    /// Replace the host's files by `files`, in the default mode and with
    /// intrinsics.
    fn load<'a>(
        &mut self,
        files: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
    ) -> &mut Session {
        for i in 0..self.loaded {
            self.s.remove_file(SourceId(i));
        }
        self.loaded = 0;
        for (path, library, text) in files {
            self.s.set_file(SourceId(self.loaded), path, library, text);
            self.loaded += 1;
        }
        self.s.set_strict(false);
        self.s.set_intrinsics(Intrinsics::On);
        &mut self.s
    }
}

/// Run `work` on every item, on as many threads as the machine has, each
/// with the stack of a main thread and its own [`Worker`]; the tallies are
/// merged, with the problems sorted.
fn in_parallel<T: Sync>(items: &[T], work: impl Fn(&mut Worker, &T, &mut Tally) + Sync) -> Tally {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .clamp(1, items.len().max(1));
    let tallies: Vec<Tally> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                std::thread::Builder::new()
                    .stack_size(8 << 20)
                    .spawn_scoped(scope, || {
                        let (mut worker, mut tally) = (Worker::default(), Tally::default());
                        while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                            work(&mut worker, item, &mut tally);
                        }
                        tally
                    })
                    .unwrap()
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut all = Tally::default();
    for t in tallies {
        for (code, n) in t.counts {
            *all.counts.entry(code).or_default() += n;
        }
        all.problems.extend(t.problems);
    }
    all.problems.sort();
    all
}

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

fn fixtures(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            fixtures(&path, out);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            out.push(path);
        }
    }
}

/// The split files of a lit fixture, each in library `work`, or the whole
/// fixture as `input.vhd` when it has none.
fn parts(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.split_inclusive('\n') {
        if let Some(name) = line.trim_end().strip_prefix("-- FILE: ") {
            out.push((name.trim().to_owned(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
        }
    }
    if out.is_empty() {
        out.push(("input.vhd".to_owned(), text.to_owned()));
    }
    out
}

fn report(title: &str, tally: &Tally) {
    let rows: Vec<String> = TABLE
        .iter()
        .map(|r| {
            format!(
                "{} {}: {}",
                r.code,
                r.name,
                tally.counts.get(r.code).unwrap_or(&0)
            )
        })
        .collect();
    println!("{title}: {}", rows.join(", "));
}

/// The request, the intrinsics and the files of the `downto elab` RUN line
/// of a lit fixture.
fn elab_run(text: &str) -> Option<(ElabRequest, Intrinsics, Vec<String>)> {
    let line = text.lines().find_map(|l| l.strip_prefix("-- RUN: "))?;
    let line = line.split('|').next()?;
    let mut words = line
        .split_whitespace()
        .skip_while(|w| *w != "downto")
        .skip(1);
    if words.next() != Some("elab") {
        return None;
    }
    let mut req = ElabRequest::new("", "");
    let mut intrinsics = Intrinsics::On;
    let mut files = Vec::new();
    while let Some(w) = words.next() {
        match w {
            "--top" => {
                let top = words.next()?;
                let (unit, arch) = match top.strip_suffix(')').and_then(|t| t.split_once('(')) {
                    Some((u, a)) => (u, Some(a.to_owned())),
                    None => (top, None),
                };
                let (library, name) = unit.split_once('.')?;
                req.library = library.to_owned();
                req.unit = name.to_owned();
                req.architecture = arch;
            }
            "-g" => {
                let (n, v) = words.next()?.split_once('=')?;
                req.generics.push((n.to_owned(), v.to_owned()));
            }
            "--max-depth" => req.max_depth = words.next()?.parse().ok()?,
            "--max-instances" => req.max_instances = words.next()?.parse().ok()?,
            "--arch=last" => req.arch_default = ArchDefault::LastInFileOrder,
            "--no-intrinsics" => intrinsics = Intrinsics::Off,
            "--strict" | "2>&1" => {}
            w if w.starts_with("--format=") => {}
            w if w.ends_with(".vhd") => files.push(w.to_owned()),
            w => panic!("unexpected word {w} in an elab RUN line"),
        }
    }
    Some((req, intrinsics, files))
}

/// Every lit fixture, analysed by every report; an elab-stage fixture is
/// also elaborated as its RUN line asks, on the files the line names.
#[test]
fn strict_mode_only_adds_diagnostics_on_the_lit_fixtures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let mut paths = Vec::new();
    fixtures(&root, &mut paths);
    paths.sort();
    let tally = in_parallel(&paths, |w, path, tally| {
        let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        let files = parts(&text);
        let statics = !NO_STATICS.contains(&name.as_str());
        let s = w.load(files.iter().map(|(n, t)| (n.as_str(), "work", t.as_str())));
        compare(&name, s, tally, |s| {
            vec![("reports".to_owned(), run(s, false, statics))]
        });
        if !name.starts_with("elab/") {
            return;
        }
        let Some((req, intrinsics, names)) = elab_run(&text) else {
            tally.problems.push(format!("{name}: no elab RUN line"));
            return;
        };
        let s = w.load(
            files
                .iter()
                .filter(|(n, _)| names.contains(n))
                .map(|(n, t)| (n.as_str(), "work", t.as_str())),
        );
        s.set_intrinsics(intrinsics);
        compare(&name, s, tally, |s| {
            vec![("elab".to_owned(), run_elab(s, &req))]
        });
    });
    report(&format!("lit fixtures ({})", paths.len()), &tally);
    assert!(tally.problems.is_empty(), "{}", tally.problems.join("\n"));
}

/// Every corpus design, analysed by every report and elaborated from each
/// of its tops in the same session, and the bundled libraries.
#[test]
fn strict_mode_only_adds_diagnostics_on_the_corpus_its_tops_and_the_bundled_libraries() {
    let designs = corpus::designs();
    // `None` stands for the bundled libraries.
    let items: Vec<Option<&corpus::Design>> = std::iter::once(None)
        .chain(designs.iter().map(Some))
        .collect();
    let tops: usize = designs.iter().map(|d| d.tops.len()).sum();
    let tally = in_parallel(&items, |w, design, tally| {
        let Some(design) = design else {
            let mut bundled = Tally::default();
            compare("bundled", w.load([]), &mut bundled, |s| {
                vec![("reports".to_owned(), run(s, true, true))]
            });
            report("bundled libraries", &bundled);
            tally.problems.extend(bundled.problems);
            return;
        };
        let s = w.load(
            design
                .files
                .iter()
                .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str())),
        );
        let requests: Vec<ElabRequest> = design
            .tops
            .iter()
            .map(|top| {
                let mut req = ElabRequest::new(&top.library, &top.unit);
                req.generics = top.generics.clone();
                req.arch_default = ArchDefault::LastInFileOrder;
                req
            })
            .collect();
        compare(&design.name, s, tally, |s| {
            let mut runs = vec![("reports".to_owned(), run(s, false, true))];
            for (n, req) in requests.iter().enumerate() {
                runs.push((format!("top {}", n + 1), run_elab(s, req)));
            }
            runs
        });
    });
    report(
        &format!("corpus ({} designs, {tops} tops)", designs.len()),
        &tally,
    );
    assert!(tally.problems.is_empty(), "{}", tally.problems.join("\n"));
}

#[test]
fn strict_mode_only_adds_diagnostics_on_the_reject_cases() {
    let cases: Vec<_> = reject::cases()
        .into_iter()
        .chain(reject::disputed())
        .collect();
    let tally = in_parallel(&cases, |w, case, tally| {
        let s = w.load(
            case.files
                .iter()
                .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str())),
        );
        compare(&case.name, s, tally, |s| {
            vec![("reports".to_owned(), run(s, false, true))]
        });
        if let Some(twin) = case.twin() {
            let s = w.load(
                twin.files
                    .iter()
                    .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str())),
            );
            let name = format!("{} (twin)", case.name);
            compare(&name, s, tally, |s| {
                vec![("reports".to_owned(), run(s, false, true))]
            });
        }
    });
    report(&format!("reject cases and twins ({})", cases.len()), &tally);
    assert!(tally.problems.is_empty(), "{}", tally.problems.join("\n"));
}

/// Toggling the mode recomputes no typing, resolution, staticness or
/// evaluation query: only the reports read it, and strict mode adds the
/// literal static classes it needs.
#[test]
fn toggling_strict_mode_recomputes_only_the_reports() {
    let text = "package p is
  type mem is array (0 to 1) of bit_vector(0 to 3);
  constant m : mem := ((others => '0'), x\"A\");
  constant q : bit_vector(0 to 3) := ((others => '0'));
  impure function seed return integer;
  procedure step (n : integer := seed);
end;
package body p is
  impure function seed return integer is begin return 1; end;
  procedure step (n : integer := seed) is begin end;
end;
";
    let mut s = session(&[("t.vhd", "work", text)]);
    let first = run(&s, false, true);
    s.take_executions();
    s.set_strict(true);
    let second = run(&s, false, true);
    let executed = s.take_executions();
    assert_eq!(first.facts, second.facts);
    for query in [
        "infer_arena",
        "resolve_unit",
        "resolve_body",
        "stat_decl",
        "arena_types",
        "arena_values",
        "item_tree",
        "parse",
    ] {
        assert!(
            !executed.contains_key(query),
            "{query} ran again after the mode changed: {executed:?}"
        );
    }
    assert!(second.diagnostics.len() > first.diagnostics.len());
}

/// A reject case marked `strict` has a defect that is a deviation: strict
/// mode reports an error of the table on its defect line, and the default
/// mode reports no error there.
#[test]
fn strict_reject_cases_are_diagnosed_at_their_defect_in_strict_mode_only() {
    let cases: Vec<_> = reject::cases()
        .into_iter()
        .chain(reject::disputed())
        .filter(|c| c.strict)
        .collect();
    let mut problems = Vec::new();
    let (mut lenient_hits, mut strict_hits) = (0, 0);
    for case in &cases {
        let files: Vec<(&str, &str, &str)> = case
            .files
            .iter()
            .map(|f| (f.path.as_str(), f.library.as_str(), f.text.as_str()))
            .collect();
        let mut s = session(&files);
        let errors_at_defect = |s: &Session| -> Vec<&'static str> {
            let r = s.eval(false);
            r.exprs
                .types
                .diagnostics
                .iter()
                .filter(|(p, d)| {
                    d.severity == Severity::Error && case.at_defect(p, d.span.range.clone())
                })
                .map(|(_, d)| d.code)
                .collect()
        };
        let lenient = errors_at_defect(&s);
        s.set_strict(true);
        let strict_codes = errors_at_defect(&s);
        lenient_hits += usize::from(!lenient.is_empty());
        strict_hits += usize::from(!strict_codes.is_empty());
        if !lenient.is_empty() {
            problems.push(format!("{}: default mode reports {lenient:?}", case.name));
        }
        if !strict_codes.iter().any(|c| strict::row(c).is_some()) {
            problems.push(format!(
                "{}: strict mode reports {strict_codes:?}",
                case.name
            ));
        }
    }
    println!(
        "strict reject cases: {} marked; at the defect line {lenient_hits} by default, {strict_hits} in strict mode",
        cases.len()
    );
    assert!(!cases.is_empty());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
