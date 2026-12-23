//! `cargo xtask conform [--jobs N] [--write] [DESIGN[:N] ...]`: compare
//! downto's elaboration of every corpus top with pinned NVC and GHDL.
//!
//! For each top, in parallel across tops ([decision 0046]):
//!
//! 1. downto elaborates the top in process and gives its facts
//!    ([`crate::tool_facts::downto`]).
//! 2. Each tool the design's manifest names analyses the design and
//!    elaborates the top to time 0, and its outputs are read as facts
//!    ([`crate::tool_facts::extract`], decision 0030).
//! 3. The wrapper pass ([`wrapper`]): the tool elaborates a generated
//!    wrapper that reads, through external names, the generics of every
//!    instance the tool's own facts list. A value it reports replaces the
//!    `?` of the tool's dump. A value that differs from a known value of the
//!    dump is listed as a mismatch and the reported one is kept, as it is
//!    the value the design itself reads. The wrapper names a generic by the
//!    tool's own path; a probe the tool rejects, in analysis or elaboration,
//!    is found by bisection and dropped, and its generics stay unknown. A
//!    probe reads the generic constants of an instance whose subtype names
//!    no generic type, subprogram or package, which it cannot declare; a
//!    constant whose subtype names one is listed as skipped.
//! 4. downto's facts are compared with each tool's per fact kind
//!    ([`summary`]).
//!
//! Every output of top N of DESIGN is written to `target/conform/DESIGN-N/`,
//! which is emptied first; the summary of the run to
//! `target/conform/summary.txt`, and every fact that disagrees to
//! `target/conform/disagreements.txt`. When every top runs, the summary is
//! compared with the checked-in `xtask/conform-expected.txt`, and the
//! command exits 1 when they differ, printing the lines that differ;
//! `--write` writes the expected summary instead. A run of selected tops
//! compares the rows of those tops only, with the same exit status; it
//! cannot be written. It needs both tools on
//! `PATH` at the pinned versions, so it is run by hand and not in CI.
//! `--jobs` sets the number of tops run at once (default: the available
//! parallelism); `TIMEOUT` the wall-clock limit of each tool command in
//! seconds (default 120).
//!
//! [decision 0046]: ../../docs/decisions/0046-conformance-run.md
pub mod summary;
pub mod wrapper;

use crate::corpus::library_args;
use crate::tool_facts::downto::{Ours, Unit};
use crate::tool_facts::extract;
use crate::tool_facts::facts::{Facts, Kind, fold};
use crate::util::{Sink, Status, check_versions, env, root, run_logged, tool_version};
use downto::api::UnitKind;
use downto_testdata::corpus::{Design, Top, load};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use summary::{COLUMNS, Counts, KINDS, tally};
use wrapper::{Probe, Root, Show};

/// The most elaborations of a wrapper per top and tool, the first included.
const RUNS: usize = 48;

/// What the wrapper pass of one top and tool gave.
#[derive(Debug, Default, Clone)]
pub struct WrapperOutcome {
    /// The instances with a probe.
    pub probes: usize,
    /// Generic values read.
    pub read: usize,
    /// Of those, values that replaced a `?`.
    pub filled: usize,
    /// Probes the tool rejected, by path, with the error each gave alone.
    pub dropped: Vec<(String, String)>,
    /// Instances without a probe, with the reason.
    pub skipped: Vec<(String, String)>,
    /// Why no wrapper ran, if none did.
    pub failed: Option<String>,
    /// Elaborations of the wrapper.
    pub runs: usize,
    /// `PATH NAME DUMP | WRAPPER` for each value that differs from the dump.
    pub mismatches: Vec<String>,
}

impl WrapperOutcome {
    pub fn describe(&self) -> String {
        let mut s = format!(
            "probes {} read {} filled {} dropped {} skipped {} mismatches {}",
            self.probes,
            self.read,
            self.filled,
            self.dropped.len(),
            self.skipped.len(),
            self.mismatches.len()
        );
        if let Some(f) = &self.failed {
            let _ = write!(s, " failed {f}");
        }
        s
    }
}

/// The facts of `top` from `tool`: its first elaboration, with the generic
/// values its wrapper reads when `ours` gives the units of the design.
pub fn tool_facts(
    tool: &str,
    design: &Design,
    top: &Top,
    corpus: &Path,
    out: &Path,
    limit: Duration,
    ours: Option<&Ours>,
) -> Result<(Facts, WrapperOutcome), String> {
    let units = ours.map_or(&[][..], |o| o.units.as_slice());
    let x = extract(tool, design, top, corpus, out, limit, units)?;
    let mut facts = x.facts.clone();
    let mut outcome = WrapperOutcome::default();
    let Some(ours) = ours else {
        outcome.failed = Some("downto gave no units".into());
        return Ok((facts, outcome));
    };
    let mut plan = plan(&ours.units, top, &ours.facts, &x.facts);
    if let Some(root) = &plan.root
        && let Some(entity) = root_entity_name(&ours.units, root)
        && names_root(design, &entity)
    {
        plan.why = format!("the design names its root {entity} in an absolute pathname");
        plan.root = None;
    }
    outcome.probes = plan.probes.len();
    outcome.skipped = plan.skipped;
    let Some(root) = plan.root else {
        outcome.failed = Some(plan.why);
        return Ok((facts, outcome));
    };
    let dir = out.join(format!("{tool}-wrapper"));
    let _ = std::fs::create_dir_all(&dir);
    // Why each probe failed when it ran alone.
    let mut alone: BTreeMap<usize, String> = BTreeMap::new();
    let mut runner = |subset: &[usize]| {
        let got = run_wrapper(
            tool,
            &x.libraries,
            x.work.path(),
            &root,
            &plan.probes,
            subset,
            &dir,
            limit,
        );
        if let (Err(e), [i]) = (&got, subset) {
            let cause = e.split_once("): ").map_or(e.as_str(), |(_, c)| c);
            alone.insert(*i, cause.to_string());
        }
        got
    };
    let all: Vec<usize> = (0..plan.probes.len()).collect();
    let mut values = Vec::new();
    let mut runs = 1;
    let mut failed_probes = Vec::new();
    match runner(&all) {
        Ok(v) => values = v,
        Err(_) => {
            // Without probes, a failure is the wrapper's own.
            runs += 1;
            match runner(&[]) {
                Err(e) => outcome.failed = Some(e),
                Ok(_) => bisect(&mut runner, all, &mut values, &mut failed_probes, &mut runs),
            }
        }
    }
    outcome.runs = runs;
    outcome.dropped = failed_probes
        .iter()
        .map(|&i| {
            let cause = alone
                .get(&i)
                .cloned()
                .unwrap_or_else(|| format!("not run alone within {RUNS} elaborations"));
            (plan.probes[i].path.clone(), cause)
        })
        .collect();
    outcome.dropped.sort();
    outcome.read = values.len();
    for (path, name, value) in values {
        if value.contains('?') {
            continue;
        }
        match facts.get(Kind::Generic, &path, &name) {
            Some(old) if old.contains('?') => {
                outcome.filled += 1;
                facts.add(Kind::Generic, &path, &name, &value);
            }
            Some(old) if old != value => {
                outcome
                    .mismatches
                    .push(format!("{path} {name} {old} | {value}"));
                facts.add(Kind::Generic, &path, &name, &value);
            }
            _ => {}
        }
    }
    Ok((facts, outcome))
}

/// Splits the probes `set`, which fail together, until each failing probe
/// is alone; the values of the others go to `values`. Stops at [`RUNS`]
/// elaborations and counts the probes not yet run as failed.
fn bisect<F>(
    run: &mut F,
    set: Vec<usize>,
    values: &mut Vec<(String, String, String)>,
    failed: &mut Vec<usize>,
    runs: &mut usize,
) where
    F: FnMut(&[usize]) -> Result<Vec<(String, String, String)>, String>,
{
    if set.len() <= 1 {
        failed.extend(set);
        return;
    }
    let (a, b) = set.split_at(set.len() / 2);
    for half in [a.to_vec(), b.to_vec()] {
        if *runs >= RUNS {
            failed.extend(half);
            continue;
        }
        *runs += 1;
        match run(&half) {
            Ok(v) => values.extend(v),
            Err(_) => bisect(run, half, values, failed, runs),
        }
    }
}

/// The wrapper and probes for one top and tool.
struct Plan {
    root: Option<Root>,
    /// Why there is no root.
    why: String,
    probes: Vec<Probe>,
    skipped: Vec<(String, String)>,
}

/// The entity named `name` whose architecture `arch` the design holds; a
/// unique match by name alone if no architecture is given.
fn entity<'u>(units: &'u [Unit], name: &str, arch: Option<&str>) -> Result<&'u Unit, String> {
    let named: Vec<&Unit> = units
        .iter()
        .filter(|u| u.kind == UnitKind::Entity && fold(&u.name) == fold(name))
        .collect();
    let with_arch: Vec<&Unit> = match arch {
        Some(a) => named
            .iter()
            .copied()
            .filter(|e| {
                units.iter().any(|u| {
                    u.kind == UnitKind::Architecture
                        && u.library == e.library
                        && fold(&u.name) == fold(&e.name)
                        && u.secondary.as_deref().map(fold).as_deref() == Some(&fold(a))
                })
            })
            .collect(),
        None => named.clone(),
    };
    match (with_arch.as_slice(), named.as_slice()) {
        ([e], _) => Ok(e),
        ([], []) => Err(format!("no entity {name}")),
        _ => Err(format!("entity {name} in more than one library")),
    }
}

/// The value form of generic `name` at `path`, from downto or the tool.
fn known<'a>(ours: &'a Facts, theirs: &'a Facts, path: &str, name: &str) -> &'a str {
    match ours.get(Kind::Generic, path, name) {
        Some(v) if !v.contains('?') => v,
        _ => theirs.get(Kind::Generic, path, name).unwrap_or(""),
    }
}

fn plan(units: &[Unit], top: &Top, ours: &Facts, theirs: &Facts) -> Plan {
    let mut plan = Plan {
        root: None,
        why: String::new(),
        probes: Vec::new(),
        skipped: Vec::new(),
    };
    // Instances by path, from the tool's own facts.
    let instances: Vec<(&str, &str)> = theirs
        .iter()
        .filter(|(k, _, _, v)| *k == Kind::Instance && *v != "unbound")
        .map(|(_, p, _, v)| (p, v))
        .collect();
    let Some(&(root_path, root_binding)) = instances.iter().find(|(p, _)| !p[1..].contains(':'))
    else {
        plan.why = "the tool gives no root instance".into();
        return plan;
    };
    // The root: an entity, or a configuration of one.
    let top_unit = units.iter().find(|u| {
        fold(&u.library) == fold(&top.library)
            && fold(&u.name) == fold(&top.unit)
            && matches!(u.kind, UnitKind::Entity | UnitKind::Configuration)
    });
    let (root_arch, _) = split_binding(root_binding);
    let root_entity = match top_unit {
        None => Err(format!("no unit {}.{}", top.library, top.unit)),
        Some(u) if u.kind == UnitKind::Entity => Ok(u),
        Some(u) => match &u.target {
            Some((l, e)) => units
                .iter()
                .find(|v| v.kind == UnitKind::Entity && v.library == *l && v.name == *e)
                .ok_or(format!("no entity {l}.{e}")),
            None => Err("a configuration of no entity".into()),
        },
    };
    match root_entity {
        Err(e) => plan.why = e,
        Ok(e) => match wrapper::header(&e.text) {
            None => plan.why = format!("cannot read the header of {}", e.name),
            Some(header) if !header.objects_only() => {
                plan.why = "the top has a generic that is no constant".into()
            }
            Some(header) => {
                let values = top
                    .generics
                    .iter()
                    .map(|(g, v)| {
                        let g = fold(g);
                        let form = known(ours, theirs, root_path, &g);
                        let value = wrapper::override_value(v, form);
                        (g, value)
                    })
                    .collect();
                plan.root = Some(Root {
                    library: top.library.clone(),
                    unit: top.unit.clone(),
                    configuration: top_unit.is_some_and(|u| u.kind == UnitKind::Configuration),
                    architecture: Some(root_arch.to_string()).filter(|a| !a.is_empty()),
                    context: e.context.clone(),
                    header,
                    values,
                });
            }
        },
    }
    for &(path, binding) in &instances {
        let (arch, name) = split_binding(binding);
        let arch = Some(arch).filter(|a| !a.is_empty());
        let e = match entity(units, name, arch) {
            Ok(e) => e,
            Err(why) => {
                plan.skipped.push((path.to_string(), why));
                continue;
            }
        };
        let Some(header) = wrapper::header(&e.text) else {
            plan.skipped.push((
                path.to_string(),
                format!("cannot read the header of {name}"),
            ));
            continue;
        };
        // Constants whose subtype names a generic type, subprogram or
        // package cannot be declared in the probe; the others are read.
        let (generics, excluded) = header.declarable();
        for n in &excluded {
            if theirs.get(Kind::Generic, path, n).is_some()
                && Show::of(known(ours, theirs, path, n)).is_some()
            {
                plan.skipped.push((
                    format!("{path} {n}"),
                    "its subtype names a generic that is no constant".into(),
                ));
            }
        }
        let mut show = BTreeMap::new();
        for g in &generics {
            for n in &g.names {
                if theirs.get(Kind::Generic, path, n).is_none() {
                    continue;
                }
                if let Some(s) = Show::of(known(ours, theirs, path, n)) {
                    show.insert(n.clone(), s);
                }
            }
        }
        if show.is_empty() {
            continue;
        }
        plan.probes.push(Probe {
            path: path.to_string(),
            library: e.library.clone(),
            context: e.context.clone(),
            generics,
            show,
        });
    }
    plan
}

/// The name of the entity at the root: the top, or the entity its
/// configuration configures.
fn root_entity_name(units: &[Unit], root: &Root) -> Option<String> {
    if !root.configuration {
        return Some(root.unit.clone());
    }
    units
        .iter()
        .find(|u| u.kind == UnitKind::Configuration && fold(&u.name) == fold(&root.unit))
        .and_then(|u| u.target.as_ref().map(|(_, e)| e.clone()))
}

/// Whether a file of the design holds an absolute pathname (LRM 8.7) whose
/// first element is the root entity `entity`. Inside the wrapper the root
/// is the wrapper, so such a name denotes nothing there.
fn names_root(design: &Design, entity: &str) -> bool {
    let Ok(pattern) = regex::Regex::new(&format!(
        r"(?i)<<\s*(constant|signal|variable)\s+\.\s*{}\s*\.",
        regex::escape(entity)
    )) else {
        return false;
    };
    design
        .files
        .iter()
        .any(|f| pattern.is_match(&wrapper::strip_comments(f.text.as_str())))
}

/// `(arch, entity)` of an `instance` fact value `entity(arch)`.
fn split_binding(binding: &str) -> (&str, &str) {
    match binding.find('(') {
        Some(i) if binding.ends_with(')') => (&binding[i + 1..binding.len() - 1], &binding[..i]),
        _ => ("", binding),
    }
}

/// Writes, analyses and elaborates the wrapper with the probes `subset`.
#[allow(clippy::too_many_arguments)]
fn run_wrapper(
    tool: &str,
    libraries: &str,
    work: &Path,
    root: &Root,
    probes: &[Probe],
    subset: &[usize],
    dir: &Path,
    limit: Duration,
) -> Result<Vec<(String, String, String)>, String> {
    let log = dir.join("run.log");
    let mut files: BTreeMap<&str, String> = BTreeMap::new();
    for &i in subset {
        let p = &probes[i];
        let text = wrapper::probe(i + 1, p).ok_or("a path with no pathname")?;
        let f = files.entry(p.library.as_str()).or_default();
        f.push_str(&text);
        f.push('\n');
    }
    let list: Vec<(usize, &str)> = subset
        .iter()
        .map(|&i| (i + 1, probes[i].library.as_str()))
        .collect();
    let wrap = wrapper::wrapper(root, &list).ok_or("the top's header cannot be declared")?;
    let mut order: Vec<(String, PathBuf)> = Vec::new();
    for (lib, text) in &files {
        let path = dir.join(format!("conform_probes_{lib}.vhd"));
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        order.push((lib.to_string(), path));
    }
    let path = dir.join(format!("{}.vhd", wrapper::WRAP));
    std::fs::write(&path, wrap).map_err(|e| e.to_string())?;
    order.push((root.library.clone(), path));
    // Every run of the bisection is kept in one log.
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .map(|mut f| {
            std::io::Write::write_all(&mut f, format!("# probes {subset:?}\n").as_bytes())
        });
    for (lib, path) in &order {
        let mut args = library_args(tool, libraries, lib);
        let source = path.display().to_string();
        if tool == "nvc" {
            args.extend(["-a".into(), source]);
        } else {
            args.insert(0, "-a".into());
            args.push(source);
        }
        let status = run_logged(tool, &args, work, &log, true, Some(limit));
        if status != Status::Exited(0) {
            return Err(format!("wrapper analysis failed ({status:?})"));
        }
    }
    let mut args = library_args(tool, libraries, &root.library);
    if tool == "nvc" {
        args.extend([
            "-e".into(),
            "--jit".into(),
            wrapper::WRAP.into(),
            "-r".into(),
            "--exit-severity=failure".into(),
            "--stop-time=0fs".into(),
        ]);
    } else {
        args.insert(0, "--elab-run".into());
        args.extend([
            wrapper::WRAP.into(),
            "--stop-time=0fs".into(),
            "--assert-level=none".into(),
        ]);
    }
    let output = dir.join("output.txt");
    let status = run_logged(tool, &args, work, &output, false, Some(limit));
    let text = std::fs::read(&output).map_err(|e| e.to_string())?;
    let _ = std::fs::OpenOptions::new()
        .append(true)
        .open(&log)
        .map(|mut f| std::io::Write::write_all(&mut f, &text));
    if status != Status::Exited(0) {
        let cause = failure_cause(&String::from_utf8_lossy(&text));
        return Err(format!(
            "wrapper elaboration or run failed ({status:?}): {cause}"
        ));
    }
    Ok(wrapper::reports(&String::from_utf8_lossy(&text)))
}

/// The first error a tool printed when it failed on a wrapper, without the
/// names of one design: GHDL's `cannot handle` message without its source
/// location, or else the `raised` line of its crash, or NVC's first
/// `** Error:` or `** Fatal:` line.
fn failure_cause(output: &str) -> String {
    if let Some(line) = output.lines().find(|l| l.contains(": cannot handle ")) {
        return line.split(" (").next().unwrap_or(line).trim().to_string();
    }
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("raised ") {
            return rest.trim().to_string();
        }
        let message = line
            .split_once("** Error: ")
            .or_else(|| line.split_once("** Fatal: "))
            .map(|(_, m)| m.trim());
        if let Some(m) = message {
            return match m.split_once("external name ") {
                Some((head, tail)) => {
                    let tail = tail.split_once(' ').map_or("", |(_, t)| t);
                    format!("{head}external name {tail}")
                }
                None => m.to_string(),
            };
        }
    }
    "no error printed".into()
}

/// The result of one top.
struct TopResult {
    design: String,
    n: usize,
    /// downto's error, if it could not elaborate.
    downto: Option<String>,
    downto_errors: usize,
    tools: Vec<ToolResult>,
    seconds: f64,
}

/// The counts per kind, the disagreements and the wrapper outcome of one
/// tool on one top.
type Compared = (BTreeMap<Kind, Counts>, Vec<String>, WrapperOutcome);

struct ToolResult {
    tool: String,
    /// The comparison, or why there is none: a failure, or the reason of
    /// the exemption when `exempt`.
    outcome: Result<Compared, String>,
    exempt: bool,
    seconds: f64,
}

/// The reason the corpus manifest gives for not running top `n` (1-based)
/// of `design` with `tool`, when the tool crashes on it. Such crashes come
/// and go between runs, which would make the summary differ by chance. A
/// run exempt for a wrong simulation result elaborates to time 0 as
/// usual, and so does a `top` line.
fn exemption<'a>(design: &'a Design, n: usize, tool: &str) -> Option<&'a str> {
    if !design.runs().any(|i| i == n - 1) {
        return None;
    }
    design
        .exemption(tool, n - 1)
        .map(|e| e.reason.as_str())
        .filter(|reason| reason.contains("crash"))
}

fn run_top(
    design: &Design,
    n: usize,
    corpus: &Path,
    out_root: &Path,
    limit: Duration,
) -> TopResult {
    let start = Instant::now();
    let top = &design.tops[n - 1];
    let out = out_root.join(format!("{}-{n}", design.name));
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::create_dir_all(&out);
    let ours = crate::tool_facts::downto::facts(design, top);
    if let Ok(o) = &ours {
        let _ = std::fs::write(
            out.join("downto.facts"),
            o.facts
                .lines()
                .into_iter()
                .chain(o.pending.iter().map(|p| format!("pending {p}")))
                .map(|l| format!("{l}\n"))
                .collect::<String>(),
        );
    }
    let mut tools = Vec::new();
    for tool in &design.tools {
        let t0 = Instant::now();
        if let Some(reason) = exemption(design, n, tool) {
            tools.push(ToolResult {
                tool: tool.clone(),
                outcome: Err(reason.to_string()),
                exempt: true,
                seconds: 0.0,
            });
            continue;
        }
        let got = tool_facts(tool, design, top, corpus, &out, limit, ours.as_ref().ok());
        let outcome = got.and_then(|(theirs, w)| {
            let text: String = theirs.lines().iter().map(|l| format!("{l}\n")).collect();
            let _ = std::fs::write(out.join(format!("{tool}.facts")), text);
            let o = ours.as_ref().map_err(|e| format!("downto: {e}"))?;
            let t = tally(&o.facts, &theirs, &o.pending);
            let _ = std::fs::write(
                out.join(format!("{tool}.compare")),
                t.disagreements
                    .iter()
                    .map(|l| format!("{l}\n"))
                    .collect::<String>(),
            );
            Ok((t.kinds, t.disagreements, w))
        });
        tools.push(ToolResult {
            tool: tool.clone(),
            outcome,
            exempt: false,
            seconds: t0.elapsed().as_secs_f64(),
        });
    }
    TopResult {
        design: design.name.clone(),
        n,
        downto: ours.as_ref().err().cloned(),
        downto_errors: ours.as_ref().map_or(0, |o| o.errors),
        tools,
        seconds: start.elapsed().as_secs_f64(),
    }
}

/// The wrapper outcomes of one tool over all its tops.
#[derive(Debug, Default)]
struct WrapperTotals {
    probes: usize,
    read: usize,
    filled: usize,
    dropped: usize,
    skipped: usize,
    mismatches: usize,
    /// Tops with no wrapper run.
    failed: usize,
}

/// The cause of a wrapper failure without the names of one design.
fn cause_of(reason: &str) -> String {
    match reason.strip_prefix("the design names its root ") {
        Some(rest) => match rest.split_once(' ') {
            Some((_, tail)) => format!("the design names its root {tail}"),
            None => reason.to_string(),
        },
        None => reason.to_string(),
    }
}

/// The summary file: deterministic, so that it can be compared with the
/// expected one.
fn summary(results: &[TopResult]) -> Summary {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# cargo xtask conform: downto's facts against each reference tool's (decision 0046).\n\
         # DESIGN N TOOL KIND {COLUMNS}\n\
         # DESIGN N TOOL failed REASON | DESIGN N TOOL exempt REASON\n\
         # DESIGN N TOOL wrapper probes P read R filled F dropped D skipped S mismatches M [failed REASON]\n\
         # DESIGN N downto errors E | downto failed REASON"
    );
    let mut totals: BTreeMap<(String, Kind), Counts> = BTreeMap::new();
    let mut failed: BTreeMap<String, usize> = BTreeMap::new();
    let mut exempt: BTreeMap<String, usize> = BTreeMap::new();
    let mut tops: BTreeMap<String, usize> = BTreeMap::new();
    let mut wrappers: BTreeMap<String, WrapperTotals> = BTreeMap::new();
    let mut causes: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut details = String::new();
    let mut facts = String::new();
    for r in results {
        if let Some(e) = &r.downto {
            let _ = writeln!(s, "{} {} downto failed {e}", r.design, r.n);
        } else if r.downto_errors > 0 {
            let _ = writeln!(s, "{} {} downto errors {}", r.design, r.n, r.downto_errors);
        }
        for t in &r.tools {
            *tops.entry(t.tool.clone()).or_default() += 1;
            match &t.outcome {
                Err(e) if t.exempt => {
                    *exempt.entry(t.tool.clone()).or_default() += 1;
                    let _ = writeln!(s, "{} {} {} exempt {e}", r.design, r.n, t.tool);
                }
                Err(e) => {
                    *failed.entry(t.tool.clone()).or_default() += 1;
                    let _ = writeln!(s, "{} {} {} failed {e}", r.design, r.n, t.tool);
                }
                Ok((kinds, lines, w)) => {
                    for k in KINDS {
                        let c = kinds.get(&k).copied().unwrap_or_default();
                        if c == Counts::default() {
                            continue;
                        }
                        totals.entry((t.tool.clone(), k)).or_default().add(&c);
                        let _ = writeln!(
                            s,
                            "{} {} {} {} {}",
                            r.design,
                            r.n,
                            t.tool,
                            k.word(),
                            c.row()
                        );
                    }
                    let _ = writeln!(
                        s,
                        "{} {} {} wrapper {}",
                        r.design,
                        r.n,
                        t.tool,
                        w.describe()
                    );
                    let sum = wrappers.entry(t.tool.clone()).or_default();
                    sum.probes += w.probes;
                    sum.read += w.read;
                    sum.filled += w.filled;
                    sum.dropped += w.dropped.len();
                    sum.skipped += w.skipped.len();
                    sum.mismatches += w.mismatches.len();
                    let mut cause = |why: String| {
                        *causes.entry((t.tool.clone(), why)).or_default() += 1;
                    };
                    if let Some(f) = &w.failed {
                        sum.failed += 1;
                        cause(format!("wrapper failed, {}", cause_of(f)));
                    }
                    for (_, why) in &w.skipped {
                        cause(format!("probe skipped, {why}"));
                    }
                    for (_, why) in &w.dropped {
                        cause(format!("probe dropped, {why}"));
                    }
                    for line in lines {
                        let _ = writeln!(facts, "{} {} {} {line}", r.design, r.n, t.tool);
                    }
                    for (p, why) in &w.dropped {
                        let _ = writeln!(
                            details,
                            "{} {} {} dropped probe {p}: {why}",
                            r.design, r.n, t.tool
                        );
                    }
                    for (p, why) in &w.skipped {
                        let _ = writeln!(
                            details,
                            "{} {} {} skipped probe {p}: {why}",
                            r.design, r.n, t.tool
                        );
                    }
                    for m in &w.mismatches {
                        let _ = writeln!(
                            details,
                            "{} {} {} wrapper mismatch {m}",
                            r.design, r.n, t.tool
                        );
                    }
                }
            }
        }
    }
    let mut total = String::new();
    let _ = writeln!(total, "# totals: TOOL KIND {COLUMNS}");
    for ((tool, k), c) in &totals {
        let _ = writeln!(
            total,
            "total {tool} {} {} (disagree {})",
            k.word(),
            c.row(),
            c.disagree()
        );
    }
    for (tool, n) in &tops {
        let _ = writeln!(
            total,
            "total {tool} tops {n} failed {} exempt {}",
            failed.get(tool).copied().unwrap_or(0),
            exempt.get(tool).copied().unwrap_or(0)
        );
    }
    if !wrappers.is_empty() {
        let _ = writeln!(
            total,
            "# wrapper totals, `failed` counting tops without a wrapper run, and the tops or probes per cause"
        );
    }
    for (tool, w) in &wrappers {
        let _ = writeln!(
            total,
            "total {tool} wrapper probes {} read {} filled {} dropped {} skipped {} mismatches {} failed {}",
            w.probes, w.read, w.filled, w.dropped, w.skipped, w.mismatches, w.failed
        );
    }
    for ((tool, why), n) in &causes {
        let _ = writeln!(total, "total {tool} {why}: {n}");
    }
    s.push_str(&total);
    s.push_str("# dropped and skipped probes, wrapper mismatches\n");
    s.push_str(&details);
    Summary {
        text: s,
        totals: total,
        disagreements: facts,
    }
}

/// The lines of a summary `text` that belong to the tops `keys` (each
/// `DESIGN N `), in order: their counts, wrapper outcomes, failures and
/// probe details.
fn rows<'a>(text: &'a str, keys: &[String]) -> Vec<&'a str> {
    text.lines()
        .filter(|l| keys.iter().any(|k| l.starts_with(k.as_str())))
        .collect()
}

/// The rows of the tops `keys` that differ between the `expected` summary
/// and the summary `text`: `- ROW` for one only expected, `+ ROW` for one
/// only given, and `~ ROW` for a row both hold in another order. Empty
/// when they are equal.
fn row_diff(expected: &str, text: &str, keys: &[String]) -> Vec<String> {
    let (old, new) = (rows(expected, keys), rows(text, keys));
    if old == new {
        return Vec::new();
    }
    let mut out: Vec<String> = old
        .iter()
        .filter(|l| !new.contains(l))
        .map(|l| format!("- {l}"))
        .chain(
            new.iter()
                .filter(|l| !old.contains(l))
                .map(|l| format!("+ {l}")),
        )
        .collect();
    if out.is_empty() {
        out.push("~ the rows are the same in another order".into());
    }
    out
}

/// The texts of one run: the summary compared with the expected one, its
/// totals, and the facts that disagree, one per line as `DESIGN N TOOL`
/// followed by the compared line (`target/conform/disagreements.txt`).
struct Summary {
    text: String,
    totals: String,
    disagreements: String,
}

pub fn main(args: &[String]) -> i32 {
    let mut jobs = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut write = false;
    let mut selected: Vec<String> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--write" => write = true,
            "--jobs" => match it.next().and_then(|n| n.parse::<usize>().ok()) {
                Some(n) if n >= 1 => jobs = n,
                _ => {
                    eprintln!("conform: --jobs needs a positive number");
                    return 2;
                }
            },
            _ => selected.push(a.clone()),
        }
    }
    if write && !selected.is_empty() {
        eprintln!("conform: --write records a full run only");
        return 2;
    }
    let limit = match env("TIMEOUT").map(|t| t.parse::<u64>()) {
        None => Duration::from_secs(120),
        Some(Ok(s)) => Duration::from_secs(s),
        Some(Err(_)) => {
            eprintln!("conform: TIMEOUT must be a number of seconds");
            return 2;
        }
    };
    let corpus = root().join("crates/downto/tests/corpus");
    let designs = match load(&corpus.join("manifest.txt"), &corpus) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let mut work: Vec<(&Design, usize)> = Vec::new();
    for d in &designs {
        for n in 1..=d.tops.len() {
            let wanted = selected.is_empty()
                || selected
                    .iter()
                    .any(|s| *s == d.name || *s == format!("{}:{n}", d.name));
            if wanted {
                work.push((d, n));
            }
        }
    }
    for s in &selected {
        if !designs
            .iter()
            .any(|d| *s == d.name || (1..=d.tops.len()).any(|n| *s == format!("{}:{n}", d.name)))
        {
            eprintln!("conform: unknown design or top {s}");
            return 2;
        }
    }
    let mut sink = Sink::terminal();
    if check_versions(&["nvc", "ghdl"], &tool_version, &mut sink).is_err() {
        return 2;
    }
    let out_root = root().join("target/conform");
    let _ = std::fs::create_dir_all(&out_root);
    let start = Instant::now();
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<TopResult>>> =
        Mutex::new((0..work.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..jobs.min(work.len()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(design, n)) = work.get(i) else {
                        break;
                    };
                    let r = run_top(design, n, &corpus, &out_root, limit);
                    let k = done.fetch_add(1, Ordering::Relaxed) + 1;
                    eprintln!(
                        "[{k}/{}] {} {n}: {:.1} s{}",
                        work.len(),
                        design.name,
                        r.seconds,
                        r.tools
                            .iter()
                            .map(|t| format!(
                                ", {} {:.1} s{}",
                                t.tool,
                                t.seconds,
                                if t.exempt {
                                    " exempt"
                                } else if t.outcome.is_err() {
                                    " failed"
                                } else {
                                    ""
                                }
                            ))
                            .collect::<String>()
                    );
                    results.lock().unwrap()[i] = Some(r);
                }
            });
        }
    });
    let results: Vec<TopResult> = results
        .into_inner()
        .unwrap()
        .into_iter()
        .flatten()
        .collect();
    let Summary {
        text,
        totals,
        disagreements,
    } = summary(&results);
    let _ = std::fs::write(out_root.join("summary.txt"), &text);
    let _ = std::fs::write(out_root.join("disagreements.txt"), &disagreements);
    sink.out(totals.as_bytes());
    sink.outln(format!(
        "# {} tops in {:.0} s with {jobs} jobs; summary in {}",
        results.len(),
        start.elapsed().as_secs_f64(),
        out_root.join("summary.txt").display()
    ));
    let expected_path = root().join("xtask/conform-expected.txt");
    if !selected.is_empty() {
        let expected = std::fs::read_to_string(&expected_path).unwrap_or_default();
        let keys: Vec<String> = work
            .iter()
            .map(|(d, n)| format!("{} {n} ", d.name))
            .collect();
        let diff = row_diff(&expected, &text, &keys);
        if diff.is_empty() {
            sink.outln(format!(
                "# the {} rows of the selected tops equal the expected summary",
                rows(&text, &keys).len()
            ));
            return 0;
        }
        for l in diff {
            sink.outln(l);
        }
        sink.outln(format!(
            "# the rows of the selected tops differ from {}",
            expected_path.display()
        ));
        return 1;
    }
    if write {
        if std::fs::write(&expected_path, &text).is_err() {
            eprintln!("conform: cannot write {}", expected_path.display());
            return 1;
        }
        sink.outln(format!("# wrote {}", expected_path.display()));
        return 0;
    }
    let expected = std::fs::read_to_string(&expected_path).unwrap_or_default();
    if expected == text {
        sink.outln("# summary equals the expected summary");
        return 0;
    }
    let old: std::collections::BTreeSet<&str> = expected.lines().collect();
    let new: std::collections::BTreeSet<&str> = text.lines().collect();
    for l in old.difference(&new) {
        sink.outln(format!("- {l}"));
    }
    for l in new.difference(&old) {
        sink.outln(format!("+ {l}"));
    }
    sink.outln(format!(
        "# summary differs from {}",
        expected_path.display()
    ));
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bisection finds each failing probe and keeps the values of the
    /// others.
    #[test]
    fn bisection_drops_each_failing_probe() {
        let bad = [2usize, 5];
        let mut calls = 0;
        let mut run = |set: &[usize]| {
            calls += 1;
            if set.iter().any(|i| bad.contains(i)) {
                Err("fails".to_string())
            } else {
                Ok(set
                    .iter()
                    .map(|i| (format!(":t:u{i}"), "n".to_string(), i.to_string()))
                    .collect())
            }
        };
        let mut values = Vec::new();
        let mut failed = Vec::new();
        let mut runs = 0;
        bisect(
            &mut run,
            (0..8).collect(),
            &mut values,
            &mut failed,
            &mut runs,
        );
        failed.sort();
        assert_eq!(failed, bad);
        let mut read: Vec<String> = values.into_iter().map(|v| v.2).collect();
        read.sort();
        assert_eq!(read, ["0", "1", "3", "4", "6", "7"]);
        assert_eq!(runs, calls);
        assert!(runs <= 10, "{runs}");
    }

    /// The run limit stops the bisection and counts the rest as failed.
    #[test]
    fn bisection_stops_at_the_run_limit() {
        let mut run = |_: &[usize]| Err::<Vec<(String, String, String)>, _>("fails".to_string());
        let mut values = Vec::new();
        let mut failed = Vec::new();
        let mut runs = 0;
        bisect(
            &mut run,
            (0..1000).collect(),
            &mut values,
            &mut failed,
            &mut runs,
        );
        assert_eq!(runs, RUNS);
        assert_eq!(failed.len(), 1000);
    }

    /// A run of selected tops compares their rows only, and fails when one
    /// of them changes.
    #[test]
    fn selected_rows_are_compared_with_the_expected_summary() {
        let expected = "# header\n\
            fifo_sync 1 ghdl scope 9 0 0 0 0 0 0\n\
            fifo_sync 10 ghdl scope 4 0 0 0 0 0 0\n\
            fifo_sync 2 ghdl scope 7 0 0 0 0 0 0\n\
            total ghdl scope 20 0 0 0 0 0 0 (disagree 0)\n\
            # dropped and skipped probes, wrapper mismatches\n\
            fifo_sync 1 ghdl dropped probe :t:u\n";
        let keys = ["fifo_sync 1 ".to_string()];
        assert_eq!(
            rows(expected, &keys),
            [
                "fifo_sync 1 ghdl scope 9 0 0 0 0 0 0",
                "fifo_sync 1 ghdl dropped probe :t:u"
            ]
        );
        // Other tops and the totals of a selected run do not count.
        let run = "fifo_sync 1 ghdl scope 9 0 0 0 0 0 0\n\
            total ghdl scope 9 0 0 0 0 0 0 (disagree 0)\n\
            fifo_sync 1 ghdl dropped probe :t:u\n";
        assert!(row_diff(expected, run, &keys).is_empty());
        let changed = run.replace("scope 9", "scope 8");
        assert_eq!(
            row_diff(expected, &changed, &keys),
            [
                "- fifo_sync 1 ghdl scope 9 0 0 0 0 0 0",
                "+ fifo_sync 1 ghdl scope 8 0 0 0 0 0 0"
            ]
        );
        let lost = "fifo_sync 1 ghdl scope 9 0 0 0 0 0 0\n";
        assert_eq!(
            row_diff(expected, lost, &keys),
            ["- fifo_sync 1 ghdl dropped probe :t:u"]
        );
        let swapped = "fifo_sync 1 ghdl dropped probe :t:u\nfifo_sync 1 ghdl scope 9 0 0 0 0 0 0\n";
        assert_eq!(row_diff(expected, swapped, &keys).len(), 1);
    }

    /// Recorded wrapper failures: GHDL 6.1.0 through a case generate
    /// (line_coder) and into an architecture with a use clause
    /// (context_lib), NVC 1.23.1 through an if generate by its statement
    /// label (soc_config).
    #[test]
    fn wrapper_failures_name_their_cause() {
        assert_eq!(
            failure_cause(include_str!("conform/testdata/fail_case_generate.ghdl.txt")),
            "synth_pathname(2a): cannot handle IIR_KIND_CASE_GENERATE_STATEMENT"
        );
        assert_eq!(
            failure_cause(include_str!("conform/testdata/fail_use_clause.ghdl.txt")),
            "ADA.ASSERTIONS.ASSERTION_ERROR : no field Identifier"
        );
        assert_eq!(
            failure_cause(include_str!("conform/testdata/fail_generate_label.nvc.txt")),
            "(init): external name not found"
        );
        assert_eq!(failure_cause(""), "no error printed");
    }

    #[test]
    fn wrapper_failures_are_counted_by_cause() {
        assert_eq!(
            cause_of("the design names its root probe_tb in an absolute pathname"),
            "the design names its root in an absolute pathname"
        );
        assert_eq!(cause_of("downto gave no units"), "downto gave no units");
    }

    #[test]
    fn bindings_split_into_entity_and_architecture() {
        assert_eq!(split_binding("rotator(rtl)"), ("rtl", "rotator"));
        assert_eq!(split_binding("x"), ("", "x"));
    }

    /// A run the corpus manifest exempts a tool from is not run, as its
    /// crash is intermittent; a top that is no run, and other tools, are.
    #[test]
    fn manifest_exemptions_skip_runs_only() {
        let corpus = root().join("crates/downto/tests/corpus");
        let designs = load(&corpus.join("manifest.txt"), &corpus).expect("manifest");
        let find = |name: &str| designs.iter().find(|d| d.name == name).expect(name);
        let bus = find("resolved_bus");
        assert!(exemption(bus, 1, "nvc").is_some());
        assert!(exemption(bus, 2, "nvc").is_some());
        assert!(exemption(bus, 3, "nvc").is_none());
        assert!(exemption(bus, 1, "ghdl").is_none());
        let guarded = find("guarded_blocks");
        assert!(exemption(guarded, 1, "nvc").is_some());
        assert!(exemption(guarded, 3, "nvc").is_none());
        // Exempt for a wrong simulation result, not a crash: elaborated.
        assert!(exemption(find("soc_config"), 1, "nvc").is_none());
        assert!(exemption(find("aggregates_slices"), 1, "ghdl").is_none());
    }
}
