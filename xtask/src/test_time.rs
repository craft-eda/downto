//! `cargo xtask test-time`: the time of the workspace tests against their
//! budget.
//!
//! Runs `cargo test --workspace --locked`, as CI does, and reads its output:
//! the time until the first test binary starts (the build), and the seconds
//! each test binary reports. With `--log PATH` it reads the output of an
//! earlier run instead, such as a CI log (`-` reads standard input); lines
//! that carry a CI timestamp give the build and total times too. It prints
//! one line per binary, slowest first, and fails when the binaries together
//! take longer than the budget.
use crate::util::root;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::time::Instant;

/// The seconds all test binaries of one run may take together. CI runs
/// the build and the tests in one step of a job limited to 12 minutes; the
/// step stays under 6 minutes on the slowest CI runner when the binaries
/// take at most this long there.
pub const BUDGET: f64 = 240.0;

const USAGE: &str = "usage: cargo xtask test-time [--budget SECONDS] [--log PATH|-]";

pub fn main(args: &[String]) -> i32 {
    let mut budget = BUDGET;
    let mut log = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match (arg.as_str(), args.next()) {
            ("--budget", Some(v)) => match v.parse::<f64>() {
                Ok(b) if b > 0.0 => budget = b,
                _ => {
                    eprintln!("{USAGE}");
                    return 2;
                }
            },
            ("--log", Some(v)) => log = Some(v.clone()),
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        }
    }
    let run = match log {
        Some(path) => read_log(&path),
        None => run_tests(),
    };
    let run = match run {
        Ok(run) => run,
        Err(e) => {
            eprintln!("test-time: {e}");
            return 1;
        }
    };
    print!("{}", run.table());
    match run.verdict(budget) {
        Ok(line) => {
            println!("{line}");
            0
        }
        Err(line) => {
            eprintln!("{line}");
            1
        }
    }
}

/// What one run of the workspace tests took.
#[derive(Debug, Default, PartialEq)]
pub struct Run {
    /// Each test binary, in run order, with the seconds it reported.
    pub binaries: Vec<(String, f64)>,
    /// Seconds from the start of the run to the first binary, if known.
    pub build: Option<f64>,
    /// Seconds of the whole run, if known.
    pub total: Option<f64>,
    /// Whether every binary passed.
    pub passed: bool,
}

impl Run {
    /// The sum of the seconds of every binary.
    pub fn binaries_total(&self) -> f64 {
        self.binaries.iter().map(|(_, s)| s).sum()
    }

    pub fn table(&self) -> String {
        let mut rows: Vec<&(String, f64)> = self.binaries.iter().collect();
        rows.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut out = String::from("| Test binary | Seconds |\n|---|---:|\n");
        for (name, secs) in rows {
            out.push_str(&format!("| {name} | {secs:.2} |\n"));
        }
        out.push_str(&format!(
            "| all {} binaries | {:.2} |\n",
            self.binaries.len(),
            self.binaries_total()
        ));
        if let Some(build) = self.build {
            out.push_str(&format!(
                "| build, before the first binary | {build:.2} |\n"
            ));
        }
        if let Some(total) = self.total {
            out.push_str(&format!("| whole run | {total:.2} |\n"));
        }
        out
    }

    /// A line for the result: `Err` when a binary failed, none ran, or the
    /// binaries took longer than `budget` seconds together.
    pub fn verdict(&self, budget: f64) -> Result<String, String> {
        let total = self.binaries_total();
        if self.binaries.is_empty() {
            return Err("no test binary ran".into());
        }
        if !self.passed {
            return Err("a test binary failed".into());
        }
        if total > budget {
            return Err(format!(
                "the test binaries took {total:.2} s, over the budget of {budget:.0} s"
            ));
        }
        Ok(format!(
            "the test binaries took {total:.2} s, within the budget of {budget:.0} s"
        ))
    }
}

/// Reads the output of a test run line by line. `at` gives the seconds of a
/// line since some origin, when known.
#[derive(Default)]
struct Reader {
    run: Run,
    names: Vec<String>,
    results: Vec<f64>,
    first: Option<f64>,
    first_binary: Option<f64>,
    last: Option<f64>,
    failed: bool,
}

impl Reader {
    fn line(&mut self, line: &str, at: Option<f64>) {
        if let Some(at) = at {
            self.first.get_or_insert(at);
            self.last = Some(at);
        }
        if let Some(name) = binary(line) {
            if self.first_binary.is_none() {
                self.first_binary = at;
            }
            self.names.push(name);
        } else if let Some((ok, secs)) = result(line) {
            self.results.push(secs);
            self.failed |= !ok;
        } else if line.contains("error: test failed") || line.contains("error: could not compile") {
            self.failed = true;
        }
    }

    fn finish(mut self, start: Option<f64>, end: Option<f64>) -> Run {
        // Cargo runs the binaries one after another, so the nth result is
        // that of the nth binary started, even where a CI log interleaves
        // the lines of standard output and standard error out of order.
        let mut names = self.names.into_iter();
        for secs in self.results {
            let name = names.next().unwrap_or_else(|| "unnamed binary".to_owned());
            self.run.binaries.push((name, secs));
        }
        let start = start.or(self.first);
        let end = end.or(self.last);
        self.run.build = start.zip(self.first_binary).map(|(s, b)| b - s);
        self.run.total = start.zip(end).map(|(s, e)| e - s);
        self.run.passed = !self.failed;
        self.run
    }
}

/// The name of the binary a `Running` or `Doc-tests` line of cargo starts,
/// such as `suite (tests/suite.rs)` or `downto (unittests src/lib.rs)`.
fn binary(line: &str) -> Option<String> {
    let at = line.find("Running ").map(|i| i + "Running ".len());
    if let Some(at) = at {
        let rest = line[at..].trim();
        if rest.starts_with('`') {
            // `cargo run` names the command it runs, not a test binary.
            return None;
        }
        let (source, exe) = rest.split_once(" (")?;
        let exe = exe.trim_end_matches(')');
        let file = exe.rsplit(['/', '\\']).next()?;
        let stem = file.split('.').next().unwrap_or(file);
        let stem = match stem.rsplit_once('-') {
            Some((name, hash)) if hash.bytes().all(|b| b.is_ascii_hexdigit()) => name,
            _ => stem,
        };
        return Some(format!("{stem} ({source})"));
    }
    let at = line.find("Doc-tests ")? + "Doc-tests ".len();
    Some(format!("{} (doc tests)", line[at..].trim()))
}

/// Whether a `test result:` line reports success, and its seconds.
fn result(line: &str) -> Option<(bool, f64)> {
    let at = line.find("test result: ")? + "test result: ".len();
    let rest = &line[at..];
    let ok = rest.starts_with("ok.");
    let secs = rest
        .split("finished in ")
        .nth(1)?
        .trim()
        .trim_end_matches('s');
    Some((ok, secs.parse().ok()?))
}

/// Seconds since 1970 of the first CI timestamp in a line, such as
/// `2026-12-22T01:52:38.9519671Z`.
fn timestamp(line: &str) -> Option<f64> {
    line.split_whitespace().find_map(|word| {
        let word = word.trim_start_matches('\u{feff}');
        let (date, time) = word.strip_suffix('Z')?.split_once('T')?;
        let d: Vec<i64> = date
            .split('-')
            .map(|p| p.parse().ok())
            .collect::<Option<_>>()?;
        let (hms, frac) = time.split_once('.').unwrap_or((time, "0"));
        let t: Vec<i64> = hms
            .split(':')
            .map(|p| p.parse().ok())
            .collect::<Option<_>>()?;
        let ([y, m, day], [h, min, s]) = (d.as_slice(), t.as_slice()) else {
            return None;
        };
        let frac: f64 = format!("0.{frac}").parse().ok()?;
        let days = days_from_civil(*y, *m, *day);
        Some((days * 86_400 + h * 3_600 + min * 60 + s) as f64 + frac)
    })
}

/// Days since 1970-01-01 of a date of the proleptic Gregorian calendar.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn read_log(path: &str) -> Result<Run, String> {
    let mut text = String::new();
    if path == "-" {
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("standard input: {e}"))?;
    } else {
        text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(parse_log(&text))
}

/// A run read from a log. In a GitHub Actions log, whose lines start with
/// the job and the step separated by tabs, only the lines of the steps that
/// run `cargo test` are read.
pub fn parse_log(text: &str) -> Run {
    let steps = text.lines().any(test_step);
    let mut reader = Reader::default();
    for line in text.lines().filter(|l| !steps || test_step(l)) {
        reader.line(line, timestamp(line));
    }
    reader.finish(None, None)
}

/// Whether a line of a GitHub Actions log, `job<TAB>step<TAB>text`, belongs
/// to a step that runs `cargo test`.
fn test_step(line: &str) -> bool {
    let mut fields = line.splitn(3, '\t');
    let (_, step, text) = (fields.next(), fields.next(), fields.next());
    text.is_some() && step.is_some_and(|s| s.contains("cargo test"))
}

fn run_tests() -> Result<Run, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let (out, input) = std::io::pipe().map_err(|e| format!("pipe: {e}"))?;
    let errors = input.try_clone().map_err(|e| format!("pipe: {e}"))?;
    let start = Instant::now();
    let mut child = Command::new(cargo)
        .args(["test", "--workspace", "--locked"])
        .current_dir(root())
        .stdin(Stdio::null())
        .stdout(input)
        .stderr(errors)
        .spawn()
        .map_err(|e| format!("cargo test: {e}"))?;
    let mut reader = Reader::default();
    let mut echo = std::io::stderr().lock();
    for line in BufReader::new(out).lines() {
        let line = line.map_err(|e| format!("reading cargo test: {e}"))?;
        let _ = writeln!(echo, "{line}");
        reader.line(&line, Some(start.elapsed().as_secs_f64()));
    }
    let status = child.wait().map_err(|e| format!("cargo test: {e}"))?;
    let mut run = reader.finish(Some(0.0), Some(start.elapsed().as_secs_f64()));
    run.passed &= status.success();
    Ok(run)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCAL: &str = "\
   Compiling downto v0.0.0 (/w/crates/downto)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1m 34s
     Running unittests src/lib.rs (target/debug/deps/downto-e6c3d74b4681452a)

running 2 tests
test a ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.27s

     Running tests/suite.rs (target/debug/build/downto/b05268664390b067/out/suite-b05268664390b067)
test result: ok. 270 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 80.50s

   Doc-tests downto
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

    #[test]
    fn binaries_are_named_and_timed_in_run_order() {
        let run = parse_log(LOCAL);
        assert_eq!(
            run.binaries,
            [
                ("downto (unittests src/lib.rs)".to_owned(), 28.27),
                ("suite (tests/suite.rs)".to_owned(), 80.5),
                ("downto (doc tests)".to_owned(), 0.0),
            ]
        );
        assert!(run.passed);
        assert_eq!((run.build, run.total), (None, None));
        assert!((run.binaries_total() - 108.77).abs() < 1e-9);
        assert!(run.verdict(BUDGET).is_ok());
        assert!(
            run.verdict(100.0)
                .unwrap_err()
                .contains("over the budget of 100 s")
        );
        let table = run.table();
        let suite = table.find("| suite (tests/suite.rs) | 80.50 |").unwrap();
        let lib = table
            .find("| downto (unittests src/lib.rs) | 28.27 |")
            .unwrap();
        assert!(suite < lib, "slowest first:\n{table}");
        assert!(table.contains("| all 3 binaries | 108.77 |"), "{table}");
    }

    #[test]
    fn a_failed_binary_fails_the_run() {
        let log = LOCAL.replacen("test result: ok. 270", "test result: FAILED. 269", 1);
        let run = parse_log(&log);
        assert!(!run.passed);
        assert_eq!(run.verdict(BUDGET).unwrap_err(), "a test binary failed");
        assert_eq!(
            parse_log("error: could not compile `downto`\n").verdict(BUDGET),
            Err("no test binary ran".to_owned())
        );
    }

    #[test]
    fn ci_timestamps_of_the_test_step_give_the_build_and_the_total() {
        let log = "\
rust\tRun cargo test\t2026-12-21T23:59:50.5Z    Compiling downto v0.0.0
rust\tRun cargo test\t2026-12-22T00:01:20.0Z      Running tests/suite.rs (target/debug/deps/suite-0123abcd)
rust\tRun cargo clippy\t2026-12-21T23:58:00.0Z    Checking downto v0.0.0
rust\tRun cargo test\t2026-12-22T00:02:30.25Z test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.00s
rust\tReport\t2026-12-22T00:02:31.0Z      Running `target/debug/xtask report`
rust\tReport\t2026-12-22T00:02:32.0Z      Running tests/suite.rs (target/debug/deps/suite-0123abcd)
rust\tReport\t2026-12-22T00:02:33.0Z test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s
";
        let run = parse_log(log);
        assert_eq!(run.binaries, [("suite (tests/suite.rs)".to_owned(), 70.0)]);
        assert_eq!(run.build, Some(89.5));
        assert_eq!(run.total, Some(159.75));
    }

    #[test]
    fn results_go_to_the_binaries_in_the_order_they_started() {
        let log = "\
     Running tests/a.rs (target/debug/deps/a-01)
     Running tests/b.rs (target/debug/deps/b-02)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
";
        assert_eq!(
            parse_log(log).binaries,
            [
                ("a (tests/a.rs)".to_owned(), 1.0),
                ("b (tests/b.rs)".to_owned(), 2.0)
            ]
        );
    }

    #[test]
    fn a_cargo_run_line_names_no_binary() {
        assert_eq!(binary("     Running `target/debug/xtask report`"), None);
    }

    #[test]
    fn civil_days() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(
            days_from_civil(2026, 12, 22) - days_from_civil(2026, 12, 21),
            1
        );
        assert_eq!(
            days_from_civil(2025, 1, 1) - days_from_civil(2024, 1, 1),
            366
        );
    }
}
