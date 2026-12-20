//! `cargo xtask bind-crosscheck [FIXTURE ...]`: cross-check `downto bind`
//! fixtures against NVC and GHDL. Not run in CI.
//!
//! For every fixture in `crates/downto/tests/lit/bind`, analyse its
//! `-- FILE:` sections with the reference tools in order and compare
//! acceptance with the fixture: a fixture whose RUN line starts with `not`
//! expects an error. Prints one line per fixture where a tool disagrees, then
//! totals. The tools are expected on `PATH` at the pinned versions; a
//! mismatch is an error unless `ALLOW_UNPINNED=1`.
use crate::util::{Sink, TempDir, check_versions, root, run_logged, tool_version};
use downto_testdata::TOOLS;
use std::path::{Path, PathBuf};

pub fn main(args: &[String]) -> i32 {
    let mut quiet = Sink::buffer();
    if check_versions(&TOOLS, &tool_version, &mut quiet).is_err() {
        eprint!("{}", quiet.into_text());
        return 2;
    }
    let paths: Vec<PathBuf> = if args.is_empty() {
        let dir = root().join("crates/downto/tests/lit/bind");
        let mut paths: Vec<PathBuf> = match std::fs::read_dir(&dir) {
            Ok(entries) => entries
                .filter_map(|e| Some(e.ok()?.path()))
                .filter(|p| p.extension().is_some_and(|e| e == "vhd"))
                .collect(),
            Err(e) => {
                eprintln!("bind-crosscheck: {}: {e}", dir.display());
                return 1;
            }
        };
        paths.sort();
        paths
    } else {
        args.iter().map(PathBuf::from).collect()
    };
    let mut disagreements = [0usize; TOOLS.len()];
    for path in &paths {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("bind-crosscheck: {}: {e}", path.display());
                return 1;
            }
        };
        let Some((run, files)) = sections(&text) else {
            eprintln!("bind-crosscheck: {}: no RUN line", path.display());
            return 1;
        };
        let expect_ok = !run
            .split_once(':')
            .map_or("", |(_, r)| r)
            .trim()
            .starts_with("not");
        for (count, tool) in disagreements.iter_mut().zip(TOOLS) {
            let Ok(dir) = TempDir::new() else {
                eprintln!("bind-crosscheck: cannot create a temporary directory");
                return 1;
            };
            let ok = analyse(tool, run, &files, dir.path());
            if ok != expect_ok {
                *count += 1;
                let verdict = |ok| if ok { "accepts" } else { "rejects" };
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                println!(
                    "{name}: {tool} {}, downto {}",
                    verdict(ok),
                    verdict(expect_ok)
                );
            }
        }
    }
    let totals: Vec<String> = TOOLS
        .iter()
        .zip(disagreements)
        .map(|(tool, n)| format!("'{tool}': {n}"))
        .collect();
    println!(
        "{} fixtures; disagreements: {{{}}}",
        paths.len(),
        totals.join(", ")
    );
    0
}

/// The fixture's RUN line and its `-- FILE: NAME` sections, in order.
fn sections(text: &str) -> Option<(&str, Vec<(&str, String)>)> {
    let run = text.lines().find(|l| l.starts_with("-- RUN:"))?;
    let mut files: Vec<(&str, String)> = Vec::new();
    for line in text.split_inclusive('\n') {
        let header = line
            .strip_prefix("-- FILE: ")
            .and_then(|r| r.strip_suffix('\n'))
            .filter(|n| !n.is_empty() && !n.contains(char::is_whitespace));
        match (header, files.last_mut()) {
            (Some(name), _) => files.push((name, String::new())),
            (None, Some((_, body))) => body.push_str(line),
            (None, None) => {}
        }
    }
    Some((run, files))
}

/// The `(library, file)` analysis order of a RUN line's `downto bind` arguments.
fn order(run: &str) -> Vec<(&str, &str)> {
    let args = run.split_once("bind").map_or("", |(_, a)| a);
    let args = args.split('|').next().unwrap_or("");
    let mut order = Vec::new();
    let mut skip = false;
    for arg in args.split_whitespace() {
        if skip {
            skip = false;
            continue;
        }
        if arg == "--unit" || arg == "--std" {
            skip = true;
            continue;
        }
        if arg.starts_with('-') || arg.starts_with("2>") {
            continue;
        }
        let library = arg.split_once('=').filter(|(lib, file)| {
            !lib.is_empty()
                && lib.chars().all(|c| c.is_alphanumeric() || c == '_')
                && !file.is_empty()
        });
        order.push(library.unwrap_or(("work", arg)));
    }
    order
}

/// Analyses the files in the order and libraries of the RUN line; true if
/// every analysis succeeds.
fn analyse(tool: &str, run: &str, files: &[(&str, String)], dir: &Path) -> bool {
    for (name, text) in files {
        if std::fs::write(dir.join(name), text).is_err() {
            return false;
        }
    }
    let log = dir.join(".log");
    let mut ok = true;
    for (library, name) in order(run) {
        let args: Vec<String> = match tool {
            "nvc" => vec![
                "--std=2008".into(),
                format!("--work={library}"),
                "-a".into(),
                name.into(),
            ],
            _ => vec![
                "-a".into(),
                "--std=08".into(),
                format!("--work={library}"),
                name.into(),
            ],
        };
        ok &= run_logged(tool, &args, dir, &log, false, None).success();
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_sections_and_run_order() {
        let text = "-- RUN: not downto bind --unit work.e util=p.vhd e.vhd 2>&1 | FileCheck %s\n\
                    -- CHECK: x\n-- FILE: p.vhd\npackage p is end;\n-- FILE: e.vhd\nentity e is end;\n";
        let (run, files) = sections(text).unwrap();
        assert_eq!(files[0], ("p.vhd", "package p is end;\n".to_string()));
        assert_eq!(files[1].0, "e.vhd");
        assert_eq!(order(run), [("util", "p.vhd"), ("work", "e.vhd")]);
    }
}
