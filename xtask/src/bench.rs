//! `cargo xtask bench`: wall time and peak memory of each analysis stage
//! over the bundled standard libraries and the positive corpus, and the
//! cost of re-analysis after a one-line edit.
//!
//! The command builds xtask in release mode and measures every sample in a
//! fresh child process of that build (`xtask bench-child`), so that each
//! sample starts cold and its peak resident memory is its own. The child
//! times its work with [`Instant`] and, on Linux, reads its own peak
//! resident set (`VmHWM`) from `/proc/self/status`; on macOS the parent runs
//! it under `/usr/bin/time -l`, which reports the child's maximum resident
//! set size, and the instructions the child retired, which unlike its time
//! do not depend on the load of the machine. Elsewhere neither is reported.
//!
//! Each row of [`STAGES`] runs every stage up to and including itself, as a
//! host asking for that stage's result would; the timings are cumulative.
//! Nothing is compared with a threshold.
use crate::util::root;
use downto::api::{ArchDefault, ElabRequest, Session, StdLibraries, WordLimits};
use downto::{Kind, Source, SourceId, SyntaxKind};
use downto_testdata::Top;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

/// What a stage does with one input set; it returns the number of
/// diagnostics, which is 0 on both sets but for the design and word stages, so that a
/// stage that silently does no work is visible.
#[derive(Clone, Copy)]
enum Work {
    /// Applied to each file on its own.
    Text(fn(Source) -> usize),
    /// Applied to a session holding one design (the corpus) or all bundled
    /// files (the standard libraries), with the tops of the design.
    Project(fn(&Session, &[Top]) -> usize),
}

#[derive(Clone, Copy)]
struct Stage {
    name: &'static str,
    work: Work,
}

/// The measured stages in pipeline order. A later stage is one more line.
/// The incremental measurement re-analyses with the eval stage.
const STAGES: &[Stage] = &[
    Stage {
        name: "lex",
        work: Work::Text(|s| downto::lex(s).diagnostics.len()),
    },
    Stage {
        name: "parse",
        work: Work::Text(|s| downto::parse(s).diagnostics.len()),
    },
    Stage {
        name: "units",
        work: Work::Project(|s, _| s.units().diagnostics.len()),
    },
    Stage {
        name: "hir",
        work: Work::Project(|s, _| s.hir().diagnostics.len()),
    },
    Stage {
        name: "bind",
        work: Work::Project(|s, _| s.resolve(false).diagnostics.len()),
    },
    Stage {
        name: "types",
        work: Work::Project(|s, _| s.types(false, &[]).diagnostics.len()),
    },
    Stage {
        name: "eval",
        work: Work::Project(|s, _| s.eval(false).exprs.types.diagnostics.len()),
    },
    // Every top of the design, as the corpus gate elaborates them.
    Stage {
        name: "elab",
        work: Work::Project(|s, tops| {
            let mut n = s.eval(false).exprs.types.diagnostics.len();
            for top in tops {
                let mut req = ElabRequest::new(&top.library, &top.unit);
                req.generics = top.generics.clone();
                req.arch_default = ArchDefault::LastInFileOrder;
                n += s.elab(&req).map_or(1, |r| r.diagnostics.len());
            }
            n
        }),
    },
    // The same tops; the diagnostics are the warnings about what a design
    // lacks.
    Stage {
        name: "design",
        work: Work::Project(|s, tops| {
            let mut n = s.eval(false).exprs.types.diagnostics.len();
            for top in tops {
                let mut req = ElabRequest::new(&top.library, &top.unit);
                req.generics = top.generics.clone();
                req.arch_default = ArchDefault::LastInFileOrder;
                n += s.design(&req).map_or(1, |r| r.diagnostics.len());
            }
            n
        }),
    },
    // The same tops; the diagnostics are those of the design and a warning
    // for each process that is refused.
    Stage {
        name: "word",
        work: Work::Project(|s, tops| {
            let mut n = s.eval(false).exprs.types.diagnostics.len();
            for top in tops {
                let mut req = ElabRequest::new(&top.library, &top.unit);
                req.generics = top.generics.clone();
                req.arch_default = ArchDefault::LastInFileOrder;
                n += s
                    .word(&req, WordLimits::default())
                    .map_or(1, |r| r.diagnostics.len());
            }
            n
        }),
    },
];

/// The self-test's stage: it holds 64 MiB, so the measured peak must reach
/// that much.
const FAKE: Stage = Stage {
    name: "fake",
    work: Work::Text(|s| {
        let held = std::hint::black_box(vec![1u8; FAKE_BYTES]);
        usize::from(held.len() != FAKE_BYTES) + usize::from(s.text.is_empty())
    }),
};
const FAKE_BYTES: usize = 64 << 20;

/// The input sets in report order.
const SETS: [&str; 2] = ["stdlib", "corpus"];

const USAGE: &str = "usage: cargo xtask bench [--runs N] [--json PATH] [STAGE ...]
       cargo xtask bench --self-test [--json PATH]";

/// One source file of an input set.
struct InputFile {
    path: String,
    library: String,
    text: String,
}

/// An input set: designs, each analysed in its own session.
struct Input {
    std: StdLibraries,
    designs: Vec<Vec<InputFile>>,
    /// The tops of each design.
    tops: Vec<Vec<Top>>,
}

impl Input {
    fn files(&self) -> impl Iterator<Item = &InputFile> {
        self.designs.iter().flatten()
    }
    fn lines(&self) -> usize {
        self.files().map(|f| f.text.lines().count()).sum()
    }
}

fn corpus_dir() -> PathBuf {
    root().join("crates/downto/tests/corpus")
}

fn load(set: &str) -> Result<Input, String> {
    match set {
        // The bundled sources as host files with the bundled libraries off,
        // so that every stage analyses them like any other source.
        "stdlib" => Ok(Input {
            std: StdLibraries::None,
            designs: vec![
                downto_stdlib::std_2008()
                    .iter()
                    .chain(downto_stdlib::ieee_2008())
                    .chain(downto_stdlib::ieee_contexts_2008())
                    .map(|s| InputFile {
                        path: s.path.to_string(),
                        library: s.library.to_string(),
                        text: s.text.to_string(),
                    })
                    .collect(),
            ],
            tops: vec![Vec::new()],
        }),
        "corpus" => {
            let dir = corpus_dir();
            let designs = downto_testdata::corpus::load(&dir.join("manifest.txt"), &dir)
                .map_err(|e| e.to_string())?;
            let tops = designs.iter().map(|d| d.tops.clone()).collect();
            Ok(Input {
                std: StdLibraries::Bundled,
                tops,
                designs: designs
                    .into_iter()
                    .map(|d| {
                        d.files
                            .into_iter()
                            .map(|f| InputFile {
                                path: f.path,
                                library: f.library,
                                text: f.text,
                            })
                            .collect()
                    })
                    .collect(),
            })
        }
        "fake" => Ok(Input {
            std: StdLibraries::None,
            designs: vec![vec![InputFile {
                path: "fake.vhd".into(),
                library: "work".into(),
                text: "entity e is\nend entity;\n".into(),
            }]],
            tops: vec![Vec::new()],
        }),
        _ => Err(format!("unknown input set {set}")),
    }
}

fn session(input: &Input, design: &[InputFile]) -> Session {
    let mut session = Session::default();
    session.set_std(input.std);
    for (id, file) in design.iter().enumerate() {
        session.set_file(
            SourceId(id as u32),
            &file.path,
            &file.library,
            file.text.as_str(),
        );
    }
    session
}

/// Run `stage` over `input`: seconds, diagnostics and the query bodies it
/// executed, by query name.
fn run_stage(stage: &Stage, input: &Input) -> (f64, usize, downto::api::Executions) {
    let start = Instant::now();
    let mut diagnostics = 0;
    let mut executions = downto::api::Executions::new();
    match stage.work {
        Work::Text(f) => {
            for (id, file) in input.files().enumerate() {
                diagnostics += f(Source {
                    id: SourceId(id as u32),
                    text: &file.text,
                });
            }
        }
        Work::Project(f) => {
            for (design, tops) in input.designs.iter().zip(&input.tops) {
                let session = session(input, design);
                diagnostics += f(&session, tops);
                for (query, count) in session.take_executions() {
                    *executions.entry(query).or_default() += count;
                }
            }
        }
    }
    (start.elapsed().as_secs_f64(), diagnostics, executions)
}

/// This process's peak resident set in bytes, where the system reports it
/// to the process itself.
fn own_peak_rss() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib * 1024)
}

fn find_stage(name: &str) -> Option<Stage> {
    STAGES
        .iter()
        .copied()
        .chain([FAKE])
        .find(|s| s.name == name)
}

/// `xtask bench-child SET STAGE` and `xtask bench-child SET incremental`:
/// one sample, printed as `key=value` fields separated by line breaks or
/// tabs.
pub fn child(args: &[String]) -> i32 {
    let [set, what] = args else {
        eprintln!("usage: xtask bench-child SET STAGE|incremental");
        return 2;
    };
    let input = match load(set) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    if what == "incremental" {
        return match incremental(&input) {
            Ok(text) => {
                print!("{text}");
                0
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        };
    }
    let Some(stage) = find_stage(what) else {
        eprintln!("unknown stage {what}");
        return 2;
    };
    let (seconds, diagnostics, executions) = run_stage(&stage, &input);
    println!("files={}", input.files().count());
    println!("lines={}", input.lines());
    println!("seconds={seconds}");
    println!("diagnostics={diagnostics}");
    println!("executions={}", executions.values().sum::<usize>());
    let queries: Vec<String> = executions.iter().map(|(q, n)| format!("{q}:{n}")).collect();
    // On a line of its own: query names may contain spaces.
    println!("queries={}", queries.join(","));
    if let Some(bytes) = own_peak_rss() {
        println!("peak_rss={bytes}");
    }
    0
}

/// The file the incremental measurement edits: the largest one that has
/// both a comment and a sequence of statements, with its design index,
/// file index, the offset just after the comment's `--` and the start of
/// the statement sequence.
fn edit_target(input: &Input) -> Option<(usize, usize, usize, usize)> {
    let mut best: Option<(usize, (usize, usize, usize, usize))> = None;
    for (d, design) in input.designs.iter().enumerate() {
        for (f, file) in design.iter().enumerate() {
            let source = Source {
                id: SourceId(0),
                text: &file.text,
            };
            let comment = downto::lex(source)
                .tokens
                .into_iter()
                .find(|t| {
                    t.kind == Kind::Comment && file.text[t.span.range.clone()].starts_with("--")
                })
                .map(|t| t.span.range.start + 2);
            let tree = downto::parse(source).tree;
            let sequence = tree
                .descendants()
                .find(|n| n.kind() == SyntaxKind::SequentialStatements)
                .map(|n| n.text_range().start);
            if let (Some(c), Some(s)) = (comment, sequence)
                && best.is_none_or(|(size, _)| file.text.len() > size)
            {
                best = Some((file.text.len(), (d, f, c, s)));
            }
        }
    }
    best.map(|(_, target)| target)
}

/// Load every design into its own session, analyse all of them with the
/// eval stage, edit one file and analyse all of them again. Each
/// step reports the time for all designs and for the edited design alone,
/// and the query executions it caused.
fn incremental(input: &Input) -> Result<String, String> {
    let eval = STAGES
        .iter()
        .find_map(|s| match s.work {
            Work::Project(f) if s.name == "eval" => Some(f),
            _ => None,
        })
        .ok_or("no eval stage")?;
    let analyse = |s: &Session| eval(s, &[]);
    let (d, f, comment, sequence) = edit_target(input).ok_or("no file to edit")?;
    let file = &input.designs[d][f];
    let mut sessions: Vec<Session> = Vec::new();
    let mut out = format!("file={}\n", file.path);
    let mut step = |name: &str, sessions: &mut Vec<Session>, edit: Option<String>| {
        let start = Instant::now();
        if sessions.is_empty() {
            sessions.extend(input.designs.iter().map(|design| session(input, design)));
        }
        if let Some(text) = edit {
            sessions[d].set_file(SourceId(f as u32), &file.path, &file.library, text);
        }
        // The edited design first, so that its own latency is visible.
        let design_start = Instant::now();
        let mut diagnostics = analyse(&sessions[d]);
        let design = design_start.elapsed().as_secs_f64();
        diagnostics += sessions
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != d)
            .map(|(_, s)| analyse(s))
            .sum::<usize>();
        let seconds = start.elapsed().as_secs_f64();
        let mut executions = 0;
        let mut queries = std::collections::BTreeMap::new();
        for s in sessions.iter() {
            for (query, count) in s.take_executions() {
                executions += count;
                *queries.entry(query).or_insert(0) += count;
            }
        }
        let queries: Vec<String> = queries.iter().map(|(q, n)| format!("{q}:{n}")).collect();
        let _ = writeln!(
            out,
            // Tabs separate the fields: query names may contain spaces.
            "step={name}\tseconds={seconds}\tdesign={design}\texecutions={executions}\tdiagnostics={diagnostics}\tqueries={}",
            queries.join(",")
        );
    };
    let mut commented = file.text.clone();
    commented.insert_str(comment, " edited");
    let mut body = file.text.clone();
    body.insert_str(sequence, "null; ");
    step("cold", &mut sessions, None);
    step("unchanged", &mut sessions, None);
    step("comment", &mut sessions, Some(commented));
    // Back to the original text, not measured, so that the body edit is a
    // single edit as well.
    let analyse_all = |sessions: &mut Vec<Session>| {
        sessions[d].set_file(
            SourceId(f as u32),
            &file.path,
            &file.library,
            file.text.as_str(),
        );
        let _: usize = sessions.iter().map(&analyse).sum();
        for s in sessions.iter() {
            s.take_executions();
        }
    };
    analyse_all(&mut sessions);
    step("body", &mut sessions, Some(body));
    Ok(out)
}

/// The samples of one stage over one input set.
struct Row {
    set: String,
    stage: String,
    files: usize,
    lines: usize,
    diagnostics: usize,
    seconds: Vec<f64>,
    peak_rss: Vec<Option<u64>>,
    /// The instructions each sample retired, where the system reports them.
    instructions: Vec<Option<u64>>,
}

/// One step of the incremental measurement over all runs.
struct Step {
    name: String,
    seconds: Vec<f64>,
    /// The edited design alone.
    design: Vec<f64>,
    executions: usize,
    diagnostics: usize,
    queries: String,
}

struct Results {
    revision: String,
    machine: Vec<(&'static str, String)>,
    runs: usize,
    rows: Vec<Row>,
    edited: Option<String>,
    steps: Vec<Step>,
}

fn sorted(samples: &[f64]) -> Vec<f64> {
    let mut v = samples.to_vec();
    v.sort_by(f64::total_cmp);
    v
}

/// Minimum, median (the lower of the middle two for an even count) and
/// maximum.
fn spread(samples: &[f64]) -> (f64, f64, f64) {
    let v = sorted(samples);
    if v.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    (v[0], v[(v.len() - 1) / 2], v[v.len() - 1])
}

/// The time utility whose `-l` report gives the peak memory on macOS.
const TIME: &str = "/usr/bin/time";

/// Whether samples run under [`TIME`]: on macOS, where it must exist, since
/// peak memory is read from it there; never elsewhere.
fn time_utility(macos: bool, exists: bool) -> Result<bool, String> {
    match (macos, exists) {
        (true, true) => Ok(true),
        (true, false) => Err(format!(
            "{TIME} is missing: on macOS, bench reads each sample's peak memory from `{TIME} -l`"
        )),
        (false, _) => Ok(false),
    }
}

/// Run `child` with `args` and parse its `key=value` lines, adding the peak
/// resident set that `/usr/bin/time -l` reports on macOS.
fn sample(child: &Path, args: &[&str]) -> Result<Vec<(String, String)>, String> {
    let timed = time_utility(cfg!(target_os = "macos"), Path::new(TIME).exists())?;
    let mut command = if timed {
        let mut c = Command::new(TIME);
        c.arg("-l").arg(child);
        c
    } else {
        Command::new(child)
    };
    let output = command
        .arg("bench-child")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{}: {e}", child.display()))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        return Err(format!(
            "bench-child {} failed: {}\n{stderr}",
            args.join(" "),
            output.status
        ));
    }
    let mut pairs: Vec<(String, String)> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .flat_map(|l| l.split('\t'))
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if timed
        && let Some(bytes) = stderr
            .lines()
            .find(|l| l.trim_end().ends_with("maximum resident set size"))
            .and_then(|l| l.split_whitespace().next())
    {
        pairs.push(("peak_rss".into(), bytes.to_string()));
    }
    if timed
        && let Some(n) = stderr
            .lines()
            .find(|l| l.trim_end().ends_with("instructions retired"))
            .and_then(|l| l.split_whitespace().next())
    {
        pairs.push(("instructions".into(), n.to_string()));
    }
    Ok(pairs)
}

fn value<T: std::str::FromStr>(pairs: &[(String, String)], key: &str) -> Result<T, String> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| v.parse().ok())
        .ok_or_else(|| format!("bench-child gave no {key}"))
}

fn measure(child: &Path, set: &str, stage: &str, runs: usize) -> Result<Row, String> {
    let mut row = Row {
        set: set.into(),
        stage: stage.into(),
        files: 0,
        lines: 0,
        diagnostics: 0,
        seconds: Vec::new(),
        peak_rss: Vec::new(),
        instructions: Vec::new(),
    };
    for _ in 0..runs {
        let pairs = sample(child, &[set, stage])?;
        row.files = value(&pairs, "files")?;
        row.lines = value(&pairs, "lines")?;
        row.diagnostics = row.diagnostics.max(value(&pairs, "diagnostics")?);
        row.seconds.push(value(&pairs, "seconds")?);
        row.peak_rss.push(value(&pairs, "peak_rss").ok());
        row.instructions.push(value(&pairs, "instructions").ok());
    }
    Ok(row)
}

fn measure_incremental(child: &Path, runs: usize) -> Result<(String, Vec<Step>), String> {
    let mut edited = String::new();
    let mut steps: Vec<Step> = Vec::new();
    for _ in 0..runs {
        let pairs = sample(child, &["corpus", "incremental"])?;
        edited = value(&pairs, "file")?;
        let mut index = 0;
        for (i, (key, name)) in pairs.iter().enumerate() {
            if key != "step" {
                continue;
            }
            // Each step's fields follow its name on the same line.
            let fields = &pairs[i + 1..(i + 6).min(pairs.len())];
            let seconds: f64 = value(fields, "seconds")?;
            let design: f64 = value(fields, "design")?;
            let executions: usize = value(fields, "executions")?;
            let diagnostics: usize = value(fields, "diagnostics")?;
            let queries: String = value(fields, "queries").unwrap_or_default();
            if steps.len() == index {
                steps.push(Step {
                    name: name.clone(),
                    seconds: Vec::new(),
                    design: Vec::new(),
                    executions,
                    diagnostics,
                    queries,
                });
            }
            let step = &mut steps[index];
            step.seconds.push(seconds);
            step.design.push(design);
            step.diagnostics = step.diagnostics.max(diagnostics);
            index += 1;
        }
    }
    Ok((edited, steps))
}

fn command_line(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// The processor model, without host or user names.
fn cpu_model() -> String {
    if cfg!(target_os = "macos") {
        return command_line("sysctl", &["-n", "machdep.cpu.brand_string"]).unwrap_or_default();
    }
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|info| {
            info.lines()
                .find(|l| l.starts_with("model name"))
                .and_then(|l| l.split_once(':'))
                .map(|(_, v)| v.trim().to_string())
        })
        .unwrap_or_default()
}

fn machine() -> Vec<(&'static str, String)> {
    let threads = std::thread::available_parallelism().map_or(0, |n| n.get());
    vec![
        ("os", std::env::consts::OS.to_string()),
        ("arch", std::env::consts::ARCH.to_string()),
        ("cpu", cpu_model()),
        ("hardware_threads", threads.to_string()),
        (
            "rustc",
            command_line("rustc", &["--version"]).unwrap_or_default(),
        ),
    ]
}

fn revision() -> String {
    let head = command_line("git", &["rev-parse", "--short=12", "HEAD"]).unwrap_or_default();
    let dirty = command_line("git", &["status", "--porcelain"]).is_some_and(|s| !s.is_empty());
    if dirty { format!("{head}-dirty") } else { head }
}

fn mib(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / f64::from(1 << 20))
}

fn table(results: &Results) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "revision {}", results.revision);
    for (key, value) in &results.machine {
        let _ = writeln!(out, "{key} {value}");
    }
    let _ = writeln!(
        out,
        "runs {}; one thread; each sample in a fresh process\n",
        results.runs
    );
    let _ = writeln!(
        out,
        "{:<7} {:<6} {:>5} {:>7} {:>9} {:>9} {:>9} {:>10} {:>9} {:>5}",
        "set",
        "stage",
        "files",
        "lines",
        "min ms",
        "median ms",
        "max ms",
        "lines/s",
        "peak MiB",
        "diags"
    );
    for row in &results.rows {
        let (min, median, max) = spread(&row.seconds);
        let rate = if median > 0.0 {
            format!("{:.0}", row.lines as f64 / median)
        } else {
            "-".into()
        };
        let peak = row
            .peak_rss
            .iter()
            .copied()
            .max()
            .flatten()
            .map_or("-".into(), mib);
        let _ = writeln!(
            out,
            "{:<7} {:<6} {:>5} {:>7} {:>9.1} {:>9.1} {:>9.1} {:>10} {:>9} {:>5}",
            row.set,
            row.stage,
            row.files,
            row.lines,
            min * 1e3,
            median * 1e3,
            max * 1e3,
            rate,
            peak,
            row.diagnostics
        );
    }
    // The instructions each sample retired do not depend on the load of
    // the machine, unlike its time.
    let counted: Vec<(&Row, f64)> = results
        .rows
        .iter()
        .filter_map(|row| {
            let counts: Vec<f64> = row
                .instructions
                .iter()
                .flatten()
                .map(|&n| n as f64)
                .collect();
            (!counts.is_empty()).then(|| (row, spread(&counts).1))
        })
        .collect();
    if !counted.is_empty() {
        let _ = writeln!(out, "\ninstructions retired, median, millions");
        for (row, median) in counted {
            let _ = writeln!(
                out,
                "{:<7} {:<6} {:>12.1}",
                row.set,
                row.stage,
                median / 1e6
            );
        }
    }
    if let Some(file) = &results.edited {
        let _ = writeln!(
            out,
            "\nincremental over the corpus, editing {file}; design ms: the median for the edited design alone"
        );
        let _ = writeln!(
            out,
            "{:<10} {:>9} {:>9} {:>9} {:>9} {:>10} {:>5}",
            "step", "min ms", "median ms", "max ms", "design ms", "executions", "diags"
        );
        for step in &results.steps {
            let (min, median, max) = spread(&step.seconds);
            let (_, design, _) = spread(&step.design);
            let _ = writeln!(
                out,
                "{:<10} {:>9.2} {:>9.2} {:>9.2} {:>9.2} {:>10} {:>5}",
                step.name,
                min * 1e3,
                median * 1e3,
                max * 1e3,
                design * 1e3,
                step.executions,
                step.diagnostics
            );
        }
    }
    out
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_seconds(samples: &[f64]) -> String {
    let (min, median, max) = spread(samples);
    let list: Vec<String> = samples.iter().map(|s| format!("{s}")).collect();
    format!(
        "\"seconds\": [{}], \"min\": {min}, \"median\": {median}, \"max\": {max}",
        list.join(", ")
    )
}

fn json(results: &Results) -> String {
    let mut out = String::from("{\n");
    let _ = writeln!(out, "  \"revision\": {},", json_string(&results.revision));
    let machine: Vec<String> = results
        .machine
        .iter()
        .map(|(k, v)| format!("{}: {}", json_string(k), json_string(v)))
        .collect();
    let _ = writeln!(out, "  \"machine\": {{{}}},", machine.join(", "));
    let _ = writeln!(out, "  \"runs\": {},", results.runs);
    let rows: Vec<String> = results
        .rows
        .iter()
        .map(|row| {
            let (_, median, _) = spread(&row.seconds);
            let rate = if median > 0.0 {
                format!("{}", row.lines as f64 / median)
            } else {
                "null".into()
            };
            let peak: Vec<String> = row
                .peak_rss
                .iter()
                .map(|p| p.map_or("null".into(), |b| b.to_string()))
                .collect();
            let instructions: Vec<String> = row
                .instructions
                .iter()
                .map(|p| p.map_or("null".into(), |n| n.to_string()))
                .collect();
            format!(
                "    {{\"set\": {}, \"stage\": {}, \"files\": {}, \"lines\": {}, \"diagnostics\": {}, {}, \"lines_per_second\": {rate}, \"peak_rss_bytes\": [{}], \"instructions\": [{}]}}",
                json_string(&row.set),
                json_string(&row.stage),
                row.files,
                row.lines,
                row.diagnostics,
                json_seconds(&row.seconds),
                peak.join(", "),
                instructions.join(", ")
            )
        })
        .collect();
    let _ = writeln!(out, "  \"stages\": [\n{}\n  ],", rows.join(",\n"));
    match &results.edited {
        None => out.push_str("  \"incremental\": null\n"),
        Some(file) => {
            let steps: Vec<String> = results
                .steps
                .iter()
                .map(|step| {
                    let queries: Vec<String> = step
                        .queries
                        .split(',')
                        .filter_map(|q| q.split_once(':'))
                        .map(|(q, n)| format!("{}: {n}", json_string(q)))
                        .collect();
                    format!(
                        "      {{\"step\": {}, {}, \"design\": {{{}}}, \"executions\": {}, \"diagnostics\": {}, \"queries\": {{{}}}}}",
                        json_string(&step.name),
                        json_seconds(&step.seconds),
                        json_seconds(&step.design),
                        step.executions,
                        step.diagnostics,
                        queries.join(", ")
                    )
                })
                .collect();
            let _ = writeln!(
                out,
                "  \"incremental\": {{\n    \"file\": {},\n    \"steps\": [\n{}\n    ]\n  }}",
                json_string(file),
                steps.join(",\n")
            );
        }
    }
    out.push_str("}\n");
    out
}

/// Build xtask in release mode and return the path of that binary.
fn release_build() -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    // Cargo names the binary it built, wherever the target directory is.
    let output = Command::new(cargo)
        .args([
            "build",
            "--release",
            "--locked",
            "-p",
            "xtask",
            "--message-format=json",
        ])
        .current_dir(root())
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo build: {e}"))?;
    if !output.status.success() {
        return Err(format!("cargo build --release failed: {}", output.status));
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| {
            l.contains("\"reason\":\"compiler-artifact\"") && l.contains("\"name\":\"xtask\"")
        })
        .find_map(executable)
        .map(PathBuf::from)
        .ok_or_else(|| "cargo build named no xtask executable".into())
}

/// The `executable` path of one `compiler-artifact` message, unescaped.
fn executable(line: &str) -> Option<String> {
    let key = "\"executable\":\"";
    let rest = &line[line.find(key)? + key.len()..];
    let mut path = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(path),
            '\\' => match chars.next()? {
                'n' => path.push('\n'),
                't' => path.push('\t'),
                'r' => path.push('\r'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    path.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                other => path.push(other),
            },
            c => path.push(c),
        }
    }
    None
}

struct Options {
    runs: usize,
    json: Option<PathBuf>,
    self_test: bool,
    names: Vec<String>,
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        runs: 5,
        json: None,
        self_test: false,
        names: Vec::new(),
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--runs" => {
                options.runs = args
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|&n| n > 0)
                    .ok_or("--runs needs a positive number")?;
            }
            "--json" => options.json = Some(args.next().ok_or("--json needs a path")?.into()),
            "--self-test" => options.self_test = true,
            a if a.starts_with('-') => return Err(format!("unknown option {a}")),
            name => {
                if name != "incremental" && !STAGES.iter().any(|s| s.name == name) {
                    return Err(format!("unknown stage {name}"));
                }
                options.names.push(name.to_string());
            }
        }
    }
    if options.self_test && !options.names.is_empty() {
        return Err("--self-test measures the fake stage only".into());
    }
    Ok(options)
}

pub fn main(args: &[String]) -> i32 {
    let options = match options(args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return 2;
        }
    };
    let result = if options.self_test {
        self_test(&options)
    } else {
        bench(&options)
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("bench: {e}");
            1
        }
    }
}

fn write_json(options: &Options, results: &Results) -> Result<(), String> {
    if let Some(path) = &options.json {
        std::fs::write(path, json(results)).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn bench(options: &Options) -> Result<(), String> {
    let child = release_build()?;
    let wanted = |name: &str| options.names.is_empty() || options.names.iter().any(|n| n == name);
    let mut results = Results {
        revision: revision(),
        machine: machine(),
        runs: options.runs,
        rows: Vec::new(),
        edited: None,
        steps: Vec::new(),
    };
    for set in SETS {
        for stage in STAGES.iter().filter(|s| wanted(s.name)) {
            eprintln!("bench: {set} {}", stage.name);
            results
                .rows
                .push(measure(&child, set, stage.name, options.runs)?);
        }
    }
    if wanted("incremental") {
        eprintln!("bench: incremental");
        let (file, steps) = measure_incremental(&child, options.runs)?;
        results.edited = Some(file);
        results.steps = steps;
    }
    print!("{}", table(&results));
    write_json(options, &results)
}

/// Measure the fake stage in this binary's own child processes and check
/// the shape of the table and of the JSON. No timing is checked.
fn self_test(options: &Options) -> Result<(), String> {
    let child = std::env::current_exe().map_err(|e| e.to_string())?;
    let runs = 2;
    let row = measure(&child, "fake", FAKE.name, runs)?;
    let results = Results {
        revision: revision(),
        machine: machine(),
        runs,
        rows: vec![row],
        edited: None,
        steps: Vec::new(),
    };
    let text = table(&results);
    print!("{text}");
    let row = &results.rows[0];
    let mut problems = Vec::new();
    if row.seconds.len() != runs || row.seconds.iter().any(|&s| s.is_nan() || s < 0.0) {
        problems.push(format!("{runs} samples expected, got {:?}", row.seconds));
    }
    if (row.files, row.lines, row.diagnostics) != (1, 2, 0) {
        problems.push(format!(
            "files, lines, diagnostics: {} {} {}",
            row.files, row.lines, row.diagnostics
        ));
    }
    let measurable = cfg!(any(target_os = "macos", target_os = "linux"));
    for peak in &row.peak_rss {
        match peak {
            Some(bytes) if *bytes >= FAKE_BYTES as u64 => {}
            None if !measurable => {}
            other => problems.push(format!("peak below {FAKE_BYTES} bytes: {other:?}")),
        }
    }
    let header = text.lines().find(|l| l.starts_with("set ")).unwrap_or("");
    let columns: Vec<&str> = header.split_whitespace().collect();
    let line = text.lines().find(|l| l.starts_with("fake ")).unwrap_or("");
    if !columns.contains(&"lines/s") || line.split_whitespace().count() != 10 {
        problems.push(format!("table shape: {header:?} / {line:?}"));
    }
    let json = json(&results);
    if !json.contains("\"stage\": \"fake\"") || !json.contains("\"peak_rss_bytes\": [") {
        problems.push("JSON shape".into());
    }
    write_json(options, &results)?;
    if problems.is_empty() {
        println!("self-test: fake stage measured as expected");
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spread_takes_lower_median() {
        assert_eq!(spread(&[3.0, 1.0, 2.0]), (1.0, 2.0, 3.0));
        assert_eq!(spread(&[4.0, 1.0, 3.0, 2.0]), (1.0, 2.0, 4.0));
        assert_eq!(spread(&[]), (0.0, 0.0, 0.0));
    }

    #[test]
    fn time_utility_is_required_only_on_macos() {
        assert_eq!(time_utility(true, true), Ok(true));
        assert!(time_utility(true, false).unwrap_err().contains(TIME));
        assert_eq!(time_utility(false, true), Ok(false));
        assert_eq!(time_utility(false, false), Ok(false));
    }

    #[test]
    fn executable_is_read_from_the_artifact_message() {
        let line = r#"{"reason":"compiler-artifact","target":{"name":"xtask"},"executable":"/t\\my \"dir\"/release/xtask","fresh":true}"#;
        assert_eq!(
            executable(line).as_deref(),
            Some(r#"/t\my "dir"/release/xtask"#)
        );
        assert_eq!(
            executable(r#"{"executable":"C:\\t\\x\u0041.exe"}"#).as_deref(),
            Some(r"C:\t\xA.exe")
        );
        assert_eq!(executable(r#"{"executable":null}"#), None);
        assert_eq!(executable(r#"{"executable":"/unterminated"#), None);
    }

    #[test]
    fn stages_are_unique_and_end_with_a_project_stage() {
        let names: std::collections::BTreeSet<_> = STAGES.iter().map(|s| s.name).collect();
        assert_eq!(names.len(), STAGES.len());
        assert!(!names.contains("incremental") && !names.contains(FAKE.name));
        assert!(matches!(
            STAGES.last().map(|s| s.work),
            Some(Work::Project(_))
        ));
    }

    #[test]
    fn options_reject_unknown_stages() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(options(&args(&["types", "incremental", "--runs", "2"])).is_ok());
        assert!(options(&args(&["typing"])).is_err());
        assert!(options(&args(&["--runs", "0"])).is_err());
        assert!(options(&args(&["--self-test", "lex"])).is_err());
    }

    #[test]
    fn json_strings_are_escaped() {
        assert_eq!(json_string("a\"b\\c\n"), "\"a\\\"b\\\\c\\u000a\"");
    }
}
