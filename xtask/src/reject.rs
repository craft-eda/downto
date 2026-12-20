//! `cargo xtask reject [--disputed] [CASE ...]`: check that both reference
//! tools reject every case of the reject corpus for the recorded reason at
//! the recorded phase, and accept every positive twin.
//!
//! Phases: analyse, elaborate, and for NVC initialise (`nvc -r
//! --stop-time=0ns`, which reports multiple sources on unresolved signals). A
//! case fails if a tool accepts it, rejects it at another phase or in another
//! file, rejects it with a message that does not match its `expect` line,
//! crashes (signal, internal error, bug report) or times out; if its `seeded`
//! text is not the defect line; or if its twin is not accepted by both tools.
//! `--disputed` checks that each tool still does what `disputed.txt` records
//! (`accept`, `reject` or `crash`) and fails on any drift. `--self-test` runs
//! the check against fake tools to show that crashes, wrong messages and
//! acceptances fail.
//!
//! `MANIFEST` selects another manifest and `REJECT_DIR` another corpus
//! directory. `LOGS=DIR` keeps each tool's log as `DIR/CASE.TOOL.log` (see
//! `cargo xtask reject-record`). `TIMEOUT` sets the per-command limit in
//! seconds (default 60). Tool versions other than the pin are an error
//! unless `ALLOW_UNPINNED=1`. Exits 2 on a malformed manifest or an unknown
//! case name, 1 on any failure.
use crate::util::{
    Sink, Status, TempDir, check_versions, env, indent, root, run_logged, tool_version,
};
use downto_testdata::TOOLS;
use downto_testdata::reject::{Case, load};
use regex::bytes::Regex;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Runs reference tools: the real programs, or fakes for `--self-test`.
pub trait Tools {
    /// First line of `tool --version`.
    fn version(&self, tool: &str) -> String;
    /// Runs `tool args` in `cwd`, appending its output to `log`.
    fn run(&self, tool: &str, args: &[String], cwd: &Path, log: &Path, limit: Duration) -> Status;
}

/// The programs on `PATH`.
struct Installed;

impl Tools for Installed {
    fn version(&self, tool: &str) -> String {
        tool_version(tool)
    }

    fn run(&self, tool: &str, args: &[String], cwd: &Path, log: &Path, limit: Duration) -> Status {
        run_logged(tool, args, cwd, log, true, Some(limit))
    }
}

pub struct Options {
    pub dir: PathBuf,
    pub manifest: PathBuf,
    pub disputed: bool,
    pub limit: Duration,
    pub logs: Option<PathBuf>,
    pub selected: Vec<String>,
}

pub fn main(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some("--self-test") {
        return self_test();
    }
    let mut args = args.to_vec();
    let disputed = args.first().map(String::as_str) == Some("--disputed");
    if disputed {
        args.remove(0);
    }
    let dir =
        env("REJECT_DIR").map_or_else(|| root().join("crates/downto/tests/reject"), PathBuf::from);
    let default = dir.join(if disputed {
        "disputed.txt"
    } else {
        "manifest.txt"
    });
    let limit = match env("TIMEOUT").map(|t| t.parse::<u64>()) {
        None => 60,
        Some(Ok(seconds)) => seconds,
        Some(Err(_)) => {
            eprintln!("reject: TIMEOUT must be a number of seconds");
            return 2;
        }
    };
    let options = Options {
        manifest: env("MANIFEST").map_or(default, PathBuf::from),
        dir,
        disputed,
        limit: Duration::from_secs(limit),
        logs: env("LOGS").map(PathBuf::from),
        selected: args,
    };
    run(&options, &Installed, &mut Sink::terminal())
}

/// What one tool did with one case or twin.
struct Run {
    /// accept, analyse, elaborate, initialise, timeout, crash or run-error.
    phase: &'static str,
    /// The file whose analysis failed.
    culprit: Option<String>,
    log: PathBuf,
}

pub fn run(options: &Options, tools: &dyn Tools, sink: &mut Sink) -> i32 {
    if let Some(logs) = &options.logs {
        let _ = std::fs::create_dir_all(logs);
    }
    if check_versions(&TOOLS, &|t| tools.version(t), sink).is_err() {
        return 2;
    }
    let cases = match load(&options.manifest, &options.dir, !options.disputed) {
        Ok(cases) => cases,
        Err(e) => {
            sink.errln(e.to_string());
            return 2;
        }
    };
    for wanted in &options.selected {
        if !cases.iter().any(|c| &c.name == wanted) {
            sink.errln(format!("unknown case {wanted}"));
            return 2;
        }
    }
    let Ok(work) = TempDir::new() else {
        sink.errln("reject: cannot create a temporary directory");
        return 2;
    };
    let mut lines = Vec::new();
    for case in &cases {
        if options.selected.is_empty() || options.selected.contains(&case.name) {
            let output = check_case(case, options, tools, work.path());
            sink.out(&output);
            lines.extend(String::from_utf8_lossy(&output).lines().map(str::to_string));
        }
    }
    let starts = |prefix: &str| lines.iter().filter(|l| l.starts_with(prefix)).count();
    let pass = starts("PASS");
    let fail = starts("FAIL");
    let cited = lines
        .iter()
        .filter(|l| l.starts_with("PASS") && l.contains("@line"))
        .count();
    let twins = lines.iter().filter(|l| l.contains("twin:ok")).count();
    sink.outln(format!(
        "# cases: {} passed: {pass} failed: {fail} twins accepted: {twins} \
         tool rejections citing the defect line: {cited}",
        pass + fail
    ));
    for stage in ["bind", "types", "eval", "elab"] {
        let at = Regex::new(&format!("^(PASS|FAIL) [^ ]+ {stage} ")).unwrap();
        let count = lines.iter().filter(|l| at.is_match(l.as_bytes())).count();
        sink.outln(format!("# stage {stage}: {count}"));
    }
    for tool in TOOLS {
        sink.outln(format!("# {tool}: {}", phase_counts(&lines, tool)));
    }
    if fail == 0 && pass > 0 { 0 } else { 1 }
}

/// `sort | uniq -c | tr '\n' ' '` over the phase of `tool` in PASS lines.
fn phase_counts(lines: &[String], tool: &str) -> String {
    let at = Regex::new(&format!("^PASS .* {tool}:([a-z-]+)")).unwrap();
    let mut phases: Vec<String> = lines
        .iter()
        .filter_map(|l| at.captures(l.as_bytes()))
        .map(|c| String::from_utf8_lossy(&c[1]).into_owned())
        .collect();
    phases.sort();
    let mut out = String::new();
    let mut i = 0;
    while i < phases.len() {
        let n = phases[i..].iter().take_while(|p| **p == phases[i]).count();
        out.push_str(&format!("{n:>4} {} ", phases[i]));
        i += n;
    }
    out
}

/// Checks that an `expect` pattern stays inside the subset of POSIX extended
/// regular expressions that the regex crate reads the same way: literal
/// text, metacharacters escaped with `\`, `.*`, and bracket expressions of
/// ASCII letters, digits, `_`, space and digit ranges (see [`bracket_body`]),
/// optionally followed by `+`.
#[cfg(test)]
fn portable_pattern(pattern: &str) -> Result<(), String> {
    const META: &str = ".[](){}*+?|^$\\";
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(m) if META.contains(m) => {}
                other => {
                    return Err(format!(
                        "escape \\{}",
                        other.map_or(String::new(), String::from)
                    ));
                }
            },
            '.' if chars.peek() == Some(&'*') => {
                chars.next();
            }
            '[' => {
                let mut body = Vec::new();
                loop {
                    match chars.next() {
                        Some(']') => break,
                        Some(b) => body.push(b),
                        None => return Err("unterminated bracket expression".into()),
                    }
                }
                bracket_body(&body)?;
                if chars.peek() == Some(&'+') {
                    chars.next();
                }
            }
            c if META.contains(c) => return Err(format!("unescaped {c}")),
            _ => {}
        }
    }
    Ok(())
}

/// The body of a portable bracket expression: ASCII letters, digits, `_`
/// and space, and digit ranges such as `0-9`. Everything else is excluded:
/// the regex crate reads `&&`, `--`, `~~`, `[` and `\` inside brackets as
/// set operations, nested classes or escapes, POSIX reads `^`, `[:` and
/// leading or trailing `-` differently, and letter ranges depend on the
/// POSIX locale's collation.
#[cfg(test)]
fn bracket_body(body: &[char]) -> Result<(), String> {
    if body.is_empty() {
        return Err("empty bracket expression".into());
    }
    let mut i = 0;
    while i < body.len() {
        match body[i..] {
            [low, '-', high, ..] => {
                if !(low.is_ascii_digit() && high.is_ascii_digit() && low <= high) {
                    return Err(format!("bracket range {low}-{high}"));
                }
                i += 3;
            }
            [c, ..] if c.is_ascii_alphanumeric() || c == '_' || c == ' ' => i += 1,
            [c, ..] => return Err(format!("bracket expression with {c}")),
            [] => unreachable!(),
        }
    }
    Ok(())
}

/// Crash reports of NVC and GHDL.
fn crash_pattern() -> Regex {
    Regex::new(
        "Bug occurred|INTERNAL_ERROR|Please report this bug|please report|Caught signal|\
         STORAGE_ERROR|raised [A-Z_.]+ :",
    )
    .unwrap()
}

/// Classifies one tool command: ok, timeout, crash or reject.
fn outcome(status: Status, log: &Path) -> &'static str {
    match status {
        Status::Exited(0) => "ok",
        Status::TimedOut => "timeout",
        Status::Signalled => "crash",
        Status::Exited(code) if code >= 128 => "crash",
        Status::Exited(_) => {
            let text = std::fs::read(log).unwrap_or_default();
            if crash_pattern().is_match(&text) {
                "crash"
            } else {
                "reject"
            }
        }
    }
}

/// Runs `tool` over the case's files in `src`, then elaborates and, for NVC,
/// initialises its top, in the directory `cdir`.
fn run_tool(
    tools: &dyn Tools,
    tool: &str,
    case: &Case,
    cdir: &Path,
    src: &Path,
    limit: Duration,
) -> Run {
    let libs = cdir.join(tool);
    std::fs::create_dir_all(&libs).expect("library directory");
    let libs = libs.display().to_string();
    let log = cdir.join(format!("{tool}.log"));
    std::fs::write(&log, "").expect("log file");
    let done = |phase, culprit| Run {
        phase,
        culprit,
        log: log.clone(),
    };
    for file in &case.files {
        let lib = &file.library;
        let source = src.join(&file.path).display().to_string();
        let args: Vec<String> = match tool {
            "nvc" => vec![
                "--std=2008".into(),
                format!("--work={lib}:{libs}/{lib}"),
                "-L".into(),
                libs.clone(),
                "-a".into(),
                source,
            ],
            _ => vec![
                "-a".into(),
                "--std=08".into(),
                format!("--work={lib}"),
                format!("--workdir={libs}"),
                format!("-P{libs}"),
                source,
            ],
        };
        match outcome(tools.run(tool, &args, cdir, &log, limit), &log) {
            "ok" => {}
            "reject" => return done("analyse", Some(file.path.clone())),
            other => return done(other, None),
        }
    }
    let Some(top) = &case.top else {
        return done("accept", None);
    };
    let lib = &top.library;
    let work = format!("--work={lib}:{libs}/{lib}");
    let generics = top.generics.iter().map(|(n, v)| format!("-g{n}={v}"));
    let args: Vec<String> = match tool {
        "nvc" => [
            "--std=2008".into(),
            work.clone(),
            "-L".into(),
            libs.clone(),
            "-e".into(),
        ]
        .into_iter()
        .chain(generics)
        .chain([top.unit.clone()])
        .collect(),
        // `ghdl -e` with the LLVM JIT backend does not run elaboration; --elab-run does.
        _ => [
            "--elab-run".into(),
            "--std=08".into(),
            format!("--work={lib}"),
            format!("--workdir={libs}"),
            format!("-P{libs}"),
            top.unit.clone(),
        ]
        .into_iter()
        .chain(generics)
        .chain(["--no-run".into()])
        .collect(),
    };
    match outcome(tools.run(tool, &args, cdir, &log, limit), &log) {
        "ok" => {}
        "reject" => return done("elaborate", None),
        other => return done(other, None),
    }
    // NVC checks driver resolution when it initialises the design.
    if tool == "nvc" {
        let before = std::fs::read(&log).map_or(0, |t| t.len());
        let args: Vec<String> = vec![
            "--std=2008".into(),
            work,
            "-L".into(),
            libs,
            "-r".into(),
            top.unit.clone(),
            "--stop-time=0ns".into(),
        ];
        match outcome(tools.run(tool, &args, cdir, &log, limit), &log) {
            "ok" => {}
            "reject" => {
                let text = std::fs::read(&log).unwrap_or_default();
                let new = &text[before.min(text.len())..];
                let init = new.windows(6).any(|w| w == b"(init)");
                return done(if init { "initialise" } else { "run-error" }, None);
            }
            other => return done(other, None),
        }
    }
    done("accept", None)
}

/// Line `n` (1-based) of `text`, without its newline, as `sed -n Np` prints it.
fn nth_line(text: &[u8], n: usize) -> Option<&[u8]> {
    crate::util::byte_lines(text).nth(n.checked_sub(1)?)
}

/// `text` with line `n` replaced, every line newline-terminated, as awk prints it.
fn replace_line(text: &[u8], n: usize, with: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, line) in crate::util::byte_lines(text).enumerate() {
        out.extend_from_slice(if i + 1 == n { with.as_bytes() } else { line });
        out.push(b'\n');
    }
    out
}

/// Checks one case and returns its report: a PASS or FAIL line, and for a
/// FAIL the head of each failing log.
fn check_case(case: &Case, options: &Options, tools: &dyn Tools, work: &Path) -> Vec<u8> {
    let name = &case.name;
    let cdir = work.join(name);
    let stage = case.stage.map_or("", |s| s.name());
    if stage.is_empty()
        || case.class.is_empty()
        || case.files.is_empty()
        || case.defect_path.is_empty()
    {
        return format!("FAIL {name} incomplete case\n").into_bytes();
    }
    if case.verdicts.len() != 2 {
        return format!("FAIL {name} needs one verdict line per tool\n").into_bytes();
    }
    let mut problems = String::new();
    let mut detail = String::new();
    let mut kept: Vec<(String, PathBuf)> = Vec::new();
    let defect = std::fs::read(options.dir.join(&case.defect_path)).unwrap_or_default();
    let actual = nth_line(&defect, case.defect_line).unwrap_or_default();
    match &case.seeded {
        None => problems.push_str(" no seeded line;"),
        Some(seeded) if seeded.as_bytes() != actual => problems.push_str(&format!(
            " line {} is not the seeded text;",
            case.defect_line
        )),
        Some(_) => {}
    }
    if case.fix.is_some() && case.fix_line != case.defect_line {
        problems.push_str(&format!(
            " fix replaces line {}, not defect line {};",
            case.fix_line, case.defect_line
        ));
    } else if case.fix.is_some() && case.fix == case.seeded {
        problems.push_str(" fix equals the seeded text;");
    }

    std::fs::create_dir_all(&cdir).expect("case directory");
    let basename = case.defect_path.rsplit('/').next().unwrap_or_default();
    let cites = Regex::new(&format!(
        "{}:{}([^0-9]|$)",
        regex::escape(basename),
        case.defect_line
    ))
    .unwrap();
    for tool in TOOLS {
        let run = run_tool(
            tools,
            tool,
            case,
            &cdir.join("case"),
            &options.dir,
            options.limit,
        );
        if let Some(logs) = &options.logs {
            let _ = std::fs::copy(&run.log, logs.join(format!("{name}.{tool}.log")));
        }
        let want = case
            .verdicts
            .iter()
            .rev()
            .find(|(t, _)| t == tool)
            .map_or("", |(_, v)| v.phase());
        let expect = case
            .expects
            .iter()
            .rev()
            .find(|(t, _)| t == tool)
            .map(|(_, e)| e);
        let log = std::fs::read(&run.log).unwrap_or_default();
        detail.push_str(&format!(" {tool}:{}", run.phase));
        let mut problem = String::new();
        if run.phase != want {
            problem = format!(" {tool} {}, expected {want};", run.phase);
        } else if run.phase == "analyse" && run.culprit.as_deref() != Some(&case.defect_path) {
            problem = format!(
                " {tool} rejected {}, expected {};",
                run.culprit.as_deref().unwrap_or(""),
                case.defect_path
            );
        } else if run.phase != "accept" && run.phase != "crash" {
            match expect {
                None => problem = format!(" no expect line for {tool};"),
                Some(expect) => {
                    let matches = match Regex::new(expect) {
                        Ok(re) => crate::util::byte_lines(&log).any(|l| re.is_match(l)),
                        Err(_) => false,
                    };
                    if !matches {
                        problem = format!(" {tool} message does not match expect;");
                    }
                }
            }
        }
        if run.phase != "accept" && crate::util::byte_lines(&log).any(|l| cites.is_match(l)) {
            detail.push_str("@line");
        }
        if !problem.is_empty() {
            problems.push_str(&problem);
            kept.push((format!("{name}.{tool}.log"), run.log.clone()));
        }
    }

    if let Some(fix) = case.fix.as_ref().filter(|_| !options.disputed) {
        let twin = cdir.join("twin-src");
        for file in &case.files {
            let to = twin.join(&file.path);
            std::fs::create_dir_all(to.parent().unwrap()).expect("twin directory");
            std::fs::copy(options.dir.join(&file.path), &to).expect("twin copy");
        }
        std::fs::write(
            twin.join(&case.defect_path),
            replace_line(&defect, case.fix_line, fix),
        )
        .expect("twin file");
        let mut state = "ok";
        for tool in TOOLS {
            let run = run_tool(tools, tool, case, &cdir.join("twin"), &twin, options.limit);
            if run.phase != "accept" {
                problems.push_str(&format!(" twin: {tool} {};", run.phase));
                state = "bad";
                kept.push((format!("{name}.twin.{tool}.log"), run.log.clone()));
            }
        }
        detail.push_str(&format!(" twin:{state}"));
    }

    let class = &case.class;
    if problems.is_empty() {
        return format!("PASS {name} {stage} {class}{detail}\n").into_bytes();
    }
    let mut out = format!("FAIL {name} {stage} {class}{detail} --{problems}\n").into_bytes();
    // In the order of the shell glob CASE.*log.
    kept.sort();
    for (_, log) in kept {
        out.extend(indent(&std::fs::read(log).unwrap_or_default(), 20));
    }
    out
}

/// Fake NVC and GHDL that behave as the `-- FAKE <tool> <mode>` comment in
/// the analysed file says: reject (with the expected message), wrong (another
/// message), bug (a bug report), signal (killed by a signal), or accept.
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

    fn run(&self, tool: &str, args: &[String], cwd: &Path, log: &Path, _: Duration) -> Status {
        use std::io::Write;
        let Some(file) = args.iter().rev().find(|a| cwd.join(a).is_file()) else {
            return Status::Exited(0);
        };
        let text = std::fs::read_to_string(cwd.join(file)).unwrap_or_default();
        let marker = Regex::new(&format!("-- FAKE {tool} ([a-z-]*)")).unwrap();
        let mode = text
            .lines()
            .find_map(|l| marker.captures(l.as_bytes()))
            .map(|c| String::from_utf8_lossy(&c[1]).into_owned())
            .unwrap_or_default();
        let message = match mode.as_str() {
            "reject" => format!(
                "** Error: no visible declaration for FOO\n{file}:2:1:error: no declaration for \"foo\"\n"
            ),
            "wrong" => {
                format!("** Error: something unrelated\n{file}:2:1:error: something unrelated\n")
            }
            "bug" => "******************** GHDL Bug occurred ***\nPlease report this bug\n".into(),
            "signal" => return Status::Signalled,
            _ => return Status::Exited(0),
        };
        let mut out = std::fs::OpenOptions::new().append(true).open(log).unwrap();
        out.write_all(message.as_bytes()).unwrap();
        Status::Exited(1)
    }
}

/// `--self-test`: crashes, wrong messages and acceptances must each fail a
/// case, and a case both fakes reject as recorded must pass.
fn self_test() -> i32 {
    let tmp = TempDir::new().expect("temporary directory");
    let dir = tmp.path().join("reject");
    std::fs::create_dir_all(dir.join("demo")).unwrap();
    let cases = [
        ("good", "reject", "reject", "PASS"),
        ("nvc-accepts", "accept", "reject", "FAIL"),
        ("nvc-bug", "bug", "reject", "FAIL"),
        ("ghdl-signal", "reject", "signal", "FAIL"),
        ("wrong-reason", "reject", "wrong", "FAIL"),
    ];
    let mut manifest = String::new();
    for (name, nvc, ghdl, _) in cases {
        std::fs::write(
            dir.join(format!("demo/{name}.vhd")),
            format!("entity e is end;\n-- FAKE nvc {nvc} -- FAKE ghdl {ghdl}\n"),
        )
        .unwrap();
        manifest.push_str(&format!(
            "case {name}\nstage bind\nclass undeclared-name\nfile work demo/{name}.vhd\n\
             defect demo/{name}.vhd 2\nseeded -- FAKE nvc {nvc} -- FAKE ghdl {ghdl}\n\
             fix 2 -- FAKE nvc accept -- FAKE ghdl accept\nreject nvc analyse\n\
             reject ghdl analyse\nexpect nvc no visible declaration for FOO\n\
             expect ghdl no declaration for \"foo\"\n\n"
        ));
    }
    std::fs::write(dir.join("manifest.txt"), manifest).unwrap();
    let options = Options {
        manifest: dir.join("manifest.txt"),
        dir,
        disputed: false,
        limit: Duration::from_secs(10),
        logs: None,
        selected: Vec::new(),
    };
    let mut sink = Sink::buffer();
    run(&options, &Fakes, &mut sink);
    let out = sink.into_text();
    let mut status = 0;
    for (name, _, _, want) in cases {
        if out
            .lines()
            .any(|l| l.starts_with(&format!("{want} {name} ")))
        {
            println!("self-test: {name} {want} as expected");
        } else {
            println!("self-test: {name} expected {want}");
            status = 1;
        }
    }
    let has = |pattern: &str| {
        let re = Regex::new(pattern).unwrap();
        out.lines().any(|l| re.is_match(l.as_bytes()))
    };
    for (pattern, problem) in [
        (
            "^FAIL nvc-bug .*nvc crash",
            "bug report not classified as crash",
        ),
        (
            "^FAIL ghdl-signal .*ghdl crash",
            "signal not classified as crash",
        ),
        ("^FAIL wrong-reason .*message", "wrong message not reported"),
    ] {
        if !has(pattern) {
            println!("self-test: {problem}");
            status = 1;
        }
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
    fn lines_are_read_and_replaced_like_sed_and_awk() {
        assert_eq!(nth_line(b"a\nb\n", 2), Some(&b"b"[..]));
        assert_eq!(nth_line(b"a\nb", 3), None);
        assert_eq!(replace_line(b"a\nb", 2, "c"), b"a\nc\n");
    }

    #[test]
    fn phase_counts_like_uniq() {
        let lines = [
            "PASS a bind k nvc:analyse@line ghdl:elaborate twin:ok".to_string(),
            "PASS b bind k nvc:analyse ghdl:analyse".to_string(),
            "FAIL c bind k nvc:crash ghdl:analyse -- x;".to_string(),
        ];
        assert_eq!(phase_counts(&lines, "nvc"), "   2 analyse ");
        assert_eq!(phase_counts(&lines, "ghdl"), "   1 analyse    1 elaborate ");
    }

    /// The manifests record POSIX extended regular expressions; each must
    /// stay in the subset that means the same to the regex crate.
    #[test]
    fn recorded_expect_patterns_are_portable() {
        let dir = root().join("crates/downto/tests/reject");
        for (manifest, gated) in [("manifest.txt", true), ("disputed.txt", false)] {
            let cases = load(&dir.join(manifest), &dir, gated).unwrap();
            for case in &cases {
                for (tool, expect) in &case.expects {
                    let name = &case.name;
                    assert_eq!(portable_pattern(expect), Ok(()), "{name} {tool}: {expect}");
                    assert!(Regex::new(expect).is_ok(), "{name} {tool}: {expect}");
                }
            }
        }
    }

    #[test]
    fn portable_subset_is_enforced() {
        for ok in [
            r"a \(b\) .* c\.d",
            r"x\.vhd:11:[0-9]+:error",
            r"\[INTEGER \| BIT\]",
            "[ab_ 0-9]+",
        ] {
            assert_eq!(portable_pattern(ok), Ok(()), "{ok}");
        }
        for bad in [
            r"a|b",
            r"a?",
            r"\d",
            r"[\]]",
            r"[^a]",
            r"(x)",
            r"a.b",
            "[ab",
            "\\\"",
            "x$",
            // Set operations and other characters that the regex crate reads
            // specially inside brackets, and ranges that POSIX may collate.
            "COUNT[_&&X]NXT",
            "[a--b]",
            "[a~~b]",
            "[a&b]",
            "[a-]",
            "[-a]",
            "[a-b-c]",
            "[9-0]",
            "[a-Z]",
            "[a.b]",
            "[[:alpha:]]",
            "[é]",
            "[a-é]",
            "[]",
            "[0-9]++",
            ".**",
            "*a",
            "+a",
            "[0-9]*",
        ] {
            assert!(portable_pattern(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn crash_reports_are_recognised() {
        let re = crash_pattern();
        assert!(re.is_match(b"raised CONSTRAINT_ERROR : x.adb:12"));
        assert!(!re.is_match(b"** Error: no visible declaration"));
    }
}
