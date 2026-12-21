//! `cargo xtask corpus [--self-test | DESIGN ...]`: analyse and elaborate
//! every design in the VHDL corpus with the reference tools, and simulate
//! every self-checking testbench.
//!
//! A `run` top is elaborated like a `top`, then simulated in its own scratch
//! directory under `target/`, since some testbenches write files. Both tools
//! run with `--stop-time=STOP_TIME`. A run passes only if the tool exits with
//! status 0, its output shows that the testbench called `std.env.finish` or
//! `std.env.stop` (NVC's `FINISH called` or `STOP called` note, GHDL's
//! `simulation finished @` or `simulation stopped @` line), and a line ends
//! with the design's `pass` text. So a run fails if the tool exits with a
//! non-zero status (NVC stops at the first assertion of severity error, and
//! GHDL is told to), crashes, outlives the wall-clock limit, reaches the stop
//! time (GHDL reports it; NVC 1.23.1 ends silently, and then no finish line
//! appears), ends by running out of events, or prints no pass line. A
//! testbench that never ends therefore fails within the stop time if its
//! events are sparse, and at the wall-clock limit if they are dense.
//!
//! `TOOLS` selects the reference tools (default "nvc ghdl"), `MANIFEST` an
//! alternative manifest and `TIMEOUT` the per-command wall-clock limit in
//! seconds (default 120). A tool whose version differs from the pin is an
//! error unless `ALLOW_UNPINNED=1`. A design with a `tools` line is checked
//! only with the tools it names, and a `norun` tool does not simulate it.
//! Output lines are `PASS|FAIL|SKIP <tool> <design> <step>`, a failure
//! followed by ` -- <reason>` and the tool's log. Exits 2 on a malformed
//! manifest or an unknown design name, 1 on any failed step.
//!
//! `--self-test` runs the check against fake tools to show that an
//! assertion failure, reaching the stop time, ending without
//! `std.env.finish`, a missing pass line, a crash and a timeout each fail a
//! run, and that exempted runs, of a whole design or a single run, are
//! skipped.
use crate::util::{
    Installed, Sink, Status, TempDir, Tools, check_versions, crash_pattern, env, indent, root,
};
use downto_testdata::TOOLS;
use downto_testdata::corpus::{Design, File, Step, Top, load};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The simulated-time limit of a run, twice the longest testbench
/// (traffic_fsm, about 30 s).
pub const STOP_TIME: &str = "60sec";

/// GHDL's message when a run reaches its stop time.
const STOPPED: &str = "simulation stopped by --stop-time";

pub struct Options {
    pub dir: PathBuf,
    pub manifest: PathBuf,
    pub tools: Vec<String>,
    pub limit: Duration,
    /// Parent of the scratch directory.
    pub scratch: PathBuf,
    pub selected: Vec<String>,
}

pub fn main(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some("--self-test") {
        return self_test();
    }
    let dir = root().join("crates/downto/tests/corpus");
    let limit = match env("TIMEOUT").map(|t| t.parse::<u64>()) {
        None => 120,
        Some(Ok(seconds)) => seconds,
        Some(Err(_)) => {
            eprintln!("corpus: TIMEOUT must be a number of seconds");
            return 2;
        }
    };
    let options = Options {
        manifest: env("MANIFEST").map_or_else(|| dir.join("manifest.txt"), PathBuf::from),
        dir,
        tools: env("TOOLS")
            .unwrap_or_else(|| TOOLS.join(" "))
            .split_whitespace()
            .map(str::to_string)
            .collect(),
        limit: Duration::from_secs(limit),
        scratch: root().join("target"),
        selected: args.to_vec(),
    };
    run(&options, &Installed, &mut Sink::terminal())
}

pub fn run(options: &Options, tools: &dyn Tools, sink: &mut Sink) -> i32 {
    for tool in &options.tools {
        if !TOOLS.contains(&tool.as_str()) {
            sink.errln(format!("unknown tool {tool}"));
            return 2;
        }
        if check_versions(&[tool], &|t| tools.version(t), sink).is_err() {
            return 2;
        }
    }
    let designs = match load(&options.manifest, &options.dir) {
        Ok(designs) => designs,
        Err(e) => {
            sink.errln(e.to_string());
            return 2;
        }
    };
    if designs.is_empty() {
        sink.errln(format!("{}: no designs", options.manifest.display()));
        return 2;
    }
    for wanted in &options.selected {
        if !designs.iter().any(|d| &d.name == wanted) {
            sink.errln(format!("unknown design {wanted}"));
            return 2;
        }
    }
    let _ = std::fs::create_dir_all(&options.scratch);
    let Ok(work) = TempDir::new_in(&options.scratch, "corpus.") else {
        sink.errln("corpus: cannot create a scratch directory");
        return 2;
    };
    let mut results = Results::default();
    for design in &designs {
        if options.selected.is_empty() || options.selected.contains(&design.name) {
            check_design(design, options, tools, work.path(), &mut results, sink);
        }
    }
    sink.outln(format!(
        "# designs: {} passed steps: {} failed steps: {} single-tool skips: {} \
         run exemptions: {}",
        results.designs.len(),
        results.pass,
        results.fail,
        results.skip,
        results.exempt
    ));
    for (tool, kinds) in &results.steps {
        let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
        sink.outln(format!("# {tool} steps: {}", kinds.join(" ")));
    }
    if results.fail == 0 && results.pass > 0 {
        0
    } else {
        1
    }
}

#[derive(Default)]
struct Results {
    pass: usize,
    fail: usize,
    skip: usize,
    exempt: usize,
    designs: BTreeSet<String>,
    /// Steps run per tool and kind.
    steps: BTreeMap<String, BTreeMap<&'static str, usize>>,
}

impl Results {
    #[allow(clippy::too_many_arguments)]
    fn report(
        &mut self,
        sink: &mut Sink,
        problem: Option<String>,
        tool: &str,
        design: &str,
        kind: &'static str,
        step: &str,
        log: &Path,
    ) {
        self.designs.insert(design.to_string());
        *self
            .steps
            .entry(tool.to_string())
            .or_default()
            .entry(kind)
            .or_default() += 1;
        match problem {
            None => {
                self.pass += 1;
                sink.outln(format!("PASS {tool} {design} {step}"));
            }
            Some(problem) => {
                self.fail += 1;
                sink.outln(format!("FAIL {tool} {design} {step} -- {problem}"));
                sink.out(indent(&std::fs::read(log).unwrap_or_default(), usize::MAX));
            }
        }
    }
}

/// `lib.unit G=V ...`.
fn top_name(top: &Top) -> String {
    let mut name = format!("{}.{}", top.library, top.unit);
    for (n, v) in &top.generics {
        name.push_str(&format!(" {n}={v}"));
    }
    name
}

fn check_design(
    design: &Design,
    options: &Options,
    tools: &dyn Tools,
    work: &Path,
    results: &mut Results,
    sink: &mut Sink,
) {
    let dir = work.join(&design.name);
    let mut used = Vec::new();
    for tool in &options.tools {
        if design.tools.contains(tool) {
            used.push(tool.as_str());
        } else {
            results.skip += 1;
            sink.outln(format!("SKIP {tool} {} not-applicable", design.name));
        }
    }
    std::fs::create_dir_all(&dir).expect("work directory");
    for step in &design.steps {
        for tool in &used {
            let log = dir.join(format!("{tool}.log"));
            std::fs::write(&log, "").expect("log file");
            let mut report = |problem, kind, step: &str| {
                results.report(sink, problem, tool, &design.name, kind, step, &log)
            };
            match *step {
                Step::File(i) => {
                    let file = &design.files[i];
                    let status = analyse(tools, tool, &dir, &log, options, file);
                    report(failed(status), "analyse", &format!("analyse:{}", file.path));
                }
                Step::Top(i) | Step::Run(i) => {
                    let top = &design.tops[i];
                    let status = elaborate(tools, tool, &dir, &log, options.limit, top);
                    report(
                        failed(status),
                        "elaborate",
                        &format!("elaborate:{}", top_name(top)),
                    );
                    if !matches!(step, Step::Run(_)) {
                        continue;
                    }
                    let name = format!("run:{}", top_name(top));
                    if !design.runs_with(tool, i) {
                        results.exempt += 1;
                        sink.outln(format!("SKIP {tool} {} {name} norun", design.name));
                        continue;
                    }
                    let scratch = dir.join(format!("{tool}-run{i}"));
                    std::fs::create_dir_all(&scratch).expect("scratch directory");
                    std::fs::write(&log, "").expect("log file");
                    let status = simulate(tools, tool, &dir, &scratch, &log, options.limit, top);
                    let problem = run_problem(tool, status, &log, design.pass.as_deref());
                    results.report(sink, problem, tool, &design.name, "run", &name, &log);
                }
            }
        }
    }
}

/// Why an analysis or elaboration failed, if it did.
fn failed(status: Status) -> Option<String> {
    match status {
        Status::Exited(0) => None,
        Status::Exited(code) => Some(format!("exit {code}")),
        Status::Signalled => Some("crash".into()),
        Status::TimedOut => Some("timeout".into()),
    }
}

/// Whether a line of `tool`'s output shows that the testbench called
/// `std.env.finish` or `std.env.stop`.
fn finished(tool: &str, line: &str) -> bool {
    let line = line.trim_end();
    if tool == "nvc" {
        // `** Note: 100ns+0: FINISH called`
        line.starts_with("** Note: ")
            && (line.ends_with(": FINISH called") || line.ends_with(": STOP called"))
    } else {
        // `simulation finished @100ns`, unlike `simulation stopped by --stop-time @60sec`
        line.starts_with("simulation finished @") || line.starts_with("simulation stopped @")
    }
}

/// Why a run of `tool` failed, if it did.
fn run_problem(tool: &str, status: Status, log: &Path, pass: Option<&str>) -> Option<String> {
    let text = std::fs::read(log).unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    let crashed = matches!(status, Status::Signalled)
        || matches!(status, Status::Exited(code) if code >= 128)
        || crash_pattern().is_match(text.as_bytes());
    Some(match status {
        Status::TimedOut => "timeout".into(),
        _ if crashed => "crash".into(),
        Status::Exited(0) if text.contains(STOPPED) => "stop time reached".into(),
        Status::Exited(0) if !text.lines().any(|l| finished(tool, l)) => {
            "ended without std.env.finish or std.env.stop".into()
        }
        Status::Exited(0) => match pass {
            Some(pass) if !text.lines().any(|l| l.trim_end().ends_with(pass)) => {
                format!("no line ends with \"{pass}\"")
            }
            _ => return None,
        },
        Status::Exited(code) => format!("exit {code}"),
        Status::Signalled => unreachable!("classified as a crash"),
    })
}

fn libs(dir: &Path, tool: &str) -> String {
    dir.join(tool).display().to_string()
}

/// The library options of `tool` for work library `lib`.
fn library_args(tool: &str, libs: &str, lib: &str) -> Vec<String> {
    match tool {
        "nvc" => vec![
            "--std=2008".into(),
            format!("--work={lib}:{libs}/{lib}"),
            "-L".into(),
            libs.into(),
        ],
        _ => vec![
            "--std=08".into(),
            format!("--work={lib}"),
            format!("--workdir={libs}"),
            format!("-P{libs}"),
        ],
    }
}

fn analyse(
    tools: &dyn Tools,
    tool: &str,
    dir: &Path,
    log: &Path,
    options: &Options,
    file: &File,
) -> Status {
    std::fs::create_dir_all(dir.join(tool)).expect("library directory");
    let source = options.dir.join(&file.path).display().to_string();
    let mut args = library_args(tool, &libs(dir, tool), &file.library);
    if tool == "nvc" {
        args.extend(["-a".into(), source]);
    } else {
        args.insert(0, "-a".into());
        args.push(source);
    }
    tools.run(tool, &args, dir, log, options.limit)
}

fn generic_args(top: &Top) -> impl Iterator<Item = String> + '_ {
    top.generics.iter().map(|(n, v)| format!("-g{n}={v}"))
}

fn elaborate(
    tools: &dyn Tools,
    tool: &str,
    dir: &Path,
    log: &Path,
    limit: Duration,
    top: &Top,
) -> Status {
    let mut args = library_args(tool, &libs(dir, tool), &top.library);
    if tool == "nvc" {
        args.push("-e".into());
        args.extend(generic_args(top));
        args.extend([top.unit.clone(), "--no-save".into()]);
    } else {
        // `ghdl -e` with the LLVM JIT backend does not run elaboration; --elab-run does.
        args.insert(0, "--elab-run".into());
        args.push(top.unit.clone());
        args.extend(generic_args(top));
        args.push("--no-run".into());
    }
    tools.run(tool, &args, dir, log, limit)
}

/// Elaborates and simulates `top` with `scratch` as working directory.
fn simulate(
    tools: &dyn Tools,
    tool: &str,
    dir: &Path,
    scratch: &Path,
    log: &Path,
    limit: Duration,
    top: &Top,
) -> Status {
    let mut args = library_args(tool, &libs(dir, tool), &top.library);
    if tool == "nvc" {
        args.extend(["-e".into(), "--jit".into(), "--no-save".into()]);
        args.extend(generic_args(top));
        args.extend([
            top.unit.clone(),
            "-r".into(),
            "--exit-severity=error".into(),
            format!("--stop-time={STOP_TIME}"),
        ]);
    } else {
        args.insert(0, "--elab-run".into());
        args.push(top.unit.clone());
        args.extend(generic_args(top));
        args.extend([
            "--assert-level=error".into(),
            format!("--stop-time={STOP_TIME}"),
        ]);
    }
    tools.run(tool, &args, scratch, log, limit)
}

/// Fake NVC and GHDL. Analysis and elaboration succeed; a run behaves as the
/// name of its top says, printing what the real tools print: `good_tb`
/// prints the pass line and calls `std.env.finish`, `stop_tb` likewise with
/// `std.env.stop`, `quiet_tb` finishes without a pass line, `assert_tb`
/// fails an assertion, `starve_tb` prints the pass line and runs out of
/// events, `sparse_tb` prints it and never ends with sparse events (GHDL
/// reports reaching its stop time, NVC stops there silently), `dense_tb`
/// prints it and never ends with dense events (both reach the wall-clock
/// limit) and `crash_tb` crashes.
struct Fakes;

impl Tools for Fakes {
    fn version(&self, tool: &str) -> String {
        if tool == "nvc" {
            "nvc 1.23.1"
        } else {
            "GHDL 6.1.0"
        }
        .to_string()
    }

    fn run(&self, tool: &str, args: &[String], _: &Path, log: &Path, _: Duration) -> Status {
        use std::io::Write;
        let runs = args.iter().any(|a| a == "-r")
            || (args.iter().any(|a| a == "--elab-run") && !args.iter().any(|a| a == "--no-run"));
        let Some(unit) = args.iter().find(|a| a.ends_with("_tb")).filter(|_| runs) else {
            return Status::Exited(0);
        };
        let nvc = tool == "nvc";
        let pass = if nvc {
            "** Note: 5ns+0: demo: PASS\n   Process :good_tb:_p0 at good.vhd:3\n"
        } else {
            "good.vhd:3:5:@5ns:(report note): demo: PASS\n"
        };
        let (finish, stop, stop_time) = if nvc {
            (
                "** Note: 5ns+0: FINISH called\n   Procedure FINISH [] at env-body.vhd:42\n",
                "** Note: 5ns+0: STOP called\n   Procedure STOP [] at env-body.vhd:32\n",
                "",
            )
        } else {
            (
                "simulation finished @5ns\n",
                "simulation stopped @5ns\n",
                "ghdl:info: simulation stopped by --stop-time @60sec\n",
            )
        };
        let (output, status) = match unit.as_str() {
            "good_tb" => (format!("{pass}{finish}"), Status::Exited(0)),
            "stop_tb" => (format!("{pass}{stop}"), Status::Exited(0)),
            "quiet_tb" => (finish.to_string(), Status::Exited(0)),
            "assert_tb" => (
                "** Failure: 5ns+0: wrong sum\n".to_string(),
                Status::Exited(1),
            ),
            "starve_tb" => (pass.to_string(), Status::Exited(0)),
            "sparse_tb" => (format!("{pass}{stop_time}"), Status::Exited(0)),
            "dense_tb" => (pass.to_string(), Status::TimedOut),
            "crash_tb" => (
                "*** Caught signal 10 (SIGBUS) ***\nPlease report this bug\n".to_string(),
                Status::Exited(2),
            ),
            _ => (String::new(), Status::Exited(0)),
        };
        let mut out = std::fs::OpenOptions::new().append(true).open(log).unwrap();
        out.write_all(output.as_bytes()).unwrap();
        status
    }
}

/// `--self-test`: each faulty run must fail with its reason, good runs and
/// an exit-status-only run must pass, and exempted runs, of a whole design
/// or a single run, must be skipped.
fn self_test() -> i32 {
    let tmp = TempDir::new().expect("temporary directory");
    let dir = tmp.path().join("corpus");
    std::fs::create_dir_all(&dir).unwrap();
    let designs: [(&str, &[&str], &str, &str); 11] = [
        ("good", &["good_tb"], "demo: PASS", ""),
        ("stop", &["stop_tb"], "demo: PASS", ""),
        ("quiet", &["quiet_tb"], "-", ""),
        ("no_pass", &["quiet_tb"], "demo: PASS", ""),
        ("assert", &["assert_tb"], "demo: PASS", ""),
        ("starve", &["starve_tb"], "demo: PASS", ""),
        ("sparse", &["sparse_tb"], "demo: PASS", ""),
        ("dense", &["dense_tb"], "demo: PASS", ""),
        ("crash", &["crash_tb"], "demo: PASS", ""),
        (
            "exempt",
            &["crash_tb"],
            "demo: PASS",
            "norun nvc crashes in a resolution function\n",
        ),
        (
            "partial",
            &["good_tb", "crash_tb"],
            "demo: PASS",
            "norun nvc run:2 crashes in a resolution function\n",
        ),
    ];
    let mut manifest = String::new();
    for (name, units, pass, extra) in designs {
        let mut text = String::new();
        manifest.push_str(&format!("design {name}\nfile work {name}.vhd\n"));
        for unit in units {
            text.push_str(&format!(
                "entity {unit} is end;\narchitecture a of {unit} is begin end;\n"
            ));
            manifest.push_str(&format!("run work {unit}\n"));
        }
        std::fs::write(dir.join(format!("{name}.vhd")), text).unwrap();
        manifest.push_str(&format!("pass {pass}\n{extra}\n"));
    }
    std::fs::write(dir.join("manifest.txt"), manifest).unwrap();
    let options = Options {
        manifest: dir.join("manifest.txt"),
        dir,
        tools: TOOLS.map(str::to_string).to_vec(),
        limit: Duration::from_secs(10),
        scratch: tmp.path().to_path_buf(),
        selected: Vec::new(),
    };
    let mut sink = Sink::buffer();
    let code = run(&options, &Fakes, &mut sink);
    let out = sink.into_text();
    let mut status = 0;
    let mut expect = |line: &str| {
        if out.lines().any(|l| l == line) {
            println!("self-test: {line}");
        } else {
            println!("self-test: missing {line}");
            status = 1;
        }
    };
    let unfinished = "ended without std.env.finish or std.env.stop";
    for tool in TOOLS {
        expect(&format!("PASS {tool} good run:work.good_tb"));
        expect(&format!("PASS {tool} stop run:work.stop_tb"));
        expect(&format!("PASS {tool} quiet run:work.quiet_tb"));
        expect(&format!(
            "FAIL {tool} no_pass run:work.quiet_tb -- no line ends with \"demo: PASS\""
        ));
        expect(&format!("FAIL {tool} assert run:work.assert_tb -- exit 1"));
        expect(&format!(
            "FAIL {tool} starve run:work.starve_tb -- {unfinished}"
        ));
        expect(&format!("FAIL {tool} dense run:work.dense_tb -- timeout"));
        expect(&format!("FAIL {tool} crash run:work.crash_tb -- crash"));
        expect(&format!("PASS {tool} exempt elaborate:work.crash_tb"));
        expect(&format!("PASS {tool} partial run:work.good_tb"));
    }
    expect("FAIL ghdl sparse run:work.sparse_tb -- stop time reached");
    expect(&format!(
        "FAIL nvc sparse run:work.sparse_tb -- {unfinished}"
    ));
    expect("SKIP nvc exempt run:work.crash_tb norun");
    expect("FAIL ghdl exempt run:work.crash_tb -- crash");
    expect("SKIP nvc partial run:work.crash_tb norun");
    expect("FAIL ghdl partial run:work.crash_tb -- crash");
    expect(
        "# designs: 11 passed steps: 54 failed steps: 14 single-tool skips: 0 run exemptions: 2",
    );
    expect("# ghdl steps: analyse 11 elaborate 12 run 12");
    expect("# nvc steps: analyse 11 elaborate 12 run 10");
    if code != 1 {
        println!("self-test: exit status {code}, expected 1");
        status = 1;
    }
    if status != 0 {
        print!("{out}");
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_test_passes() {
        assert_eq!(self_test(), 0);
    }

    #[test]
    fn runs_are_classified() {
        let tmp = TempDir::new().unwrap();
        let log = tmp.path().join("log");
        let classify = |tool: &str, text: &str, status, pass| {
            std::fs::write(&log, text).unwrap();
            run_problem(tool, status, &log, pass)
        };
        let ok = Status::Exited(0);
        let nvc_finish = "** Note: 9ns+0: FINISH called\n   Procedure FINISH [] at x\n";
        assert_eq!(
            classify(
                "nvc",
                &format!("x: PASS \r\n   Process :t\n{nvc_finish}"),
                ok,
                Some("x: PASS")
            ),
            None
        );
        assert_eq!(
            classify(
                "nvc",
                &format!("x: PASSED\n{nvc_finish}"),
                ok,
                Some("x: PASS")
            )
            .as_deref(),
            Some("no line ends with \"x: PASS\"")
        );
        assert_eq!(classify("nvc", nvc_finish, ok, None), None);
        assert_eq!(
            classify("nvc", "** Note: 9ns+0: STOP called\n", ok, None),
            None
        );
        assert_eq!(
            classify("ghdl", "simulation stopped @9ns\n", ok, None),
            None
        );
        assert_eq!(
            classify("ghdl", "simulation finished @9ns\n", ok, None),
            None
        );
        let unfinished = Some("ended without std.env.finish or std.env.stop");
        // A report of the marker text, or the other tool's marker, is not a finish.
        for (tool, text) in [
            ("nvc", "x: PASS\n"),
            ("nvc", "** Note: 9ns+0: report FINISH called twice\n"),
            ("nvc", "simulation finished @9ns\n"),
            ("ghdl", "x: PASS\n"),
            ("ghdl", nvc_finish),
            (
                "ghdl",
                "t.vhd:3:5:@9ns:(report note): simulation finished @9ns\n",
            ),
        ] {
            assert_eq!(
                classify(tool, text, ok, None).as_deref(),
                unfinished,
                "{text}"
            );
        }
        assert_eq!(
            classify(
                "ghdl",
                "simulation stopped by --stop-time @60sec\n",
                ok,
                None
            )
            .as_deref(),
            Some("stop time reached")
        );
        assert_eq!(
            classify("nvc", "", Status::Exited(139), None).as_deref(),
            Some("crash")
        );
        assert_eq!(
            classify(
                "ghdl",
                "raised CONSTRAINT_ERROR : x\n",
                Status::Exited(1),
                None
            )
            .as_deref(),
            Some("crash")
        );
        assert_eq!(
            classify("nvc", "", Status::Exited(1), None).as_deref(),
            Some("exit 1")
        );
    }
}
