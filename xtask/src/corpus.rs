//! `cargo xtask corpus [DESIGN ...]`: analyse and elaborate every design in
//! the VHDL corpus with the reference tools.
//!
//! `TOOLS` selects the reference tools (default "nvc ghdl") and `MANIFEST` an
//! alternative manifest. A tool whose version differs from the pin is an
//! error unless `ALLOW_UNPINNED=1`. A design with a `tools` line is checked
//! only with the tools it names. Output lines are
//! `PASS|FAIL|SKIP <tool> <design> <step>`. Exits 2 on a malformed manifest
//! or an unknown design name, 1 on any failed analysis or elaboration.
use crate::util::{
    Sink, Status, TempDir, check_versions, env, indent, root, run_logged, tool_version,
};
use downto_testdata::corpus::{Design, File, Step, Top, load};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub fn main(args: &[String]) -> i32 {
    let corpus = root().join("crates/downto/tests/corpus");
    let manifest = env("MANIFEST").map_or_else(|| corpus.join("manifest.txt"), PathBuf::from);
    let tools = env("TOOLS").unwrap_or_else(|| "nvc ghdl".into());
    let tools: Vec<&str> = tools.split_whitespace().collect();
    let mut sink = Sink::terminal();
    for tool in &tools {
        if !matches!(*tool, "nvc" | "ghdl") {
            eprintln!("unknown tool {tool}");
            return 2;
        }
        if check_versions(&[tool], &tool_version, &mut sink).is_err() {
            return 2;
        }
    }
    let designs = match load(&manifest, &corpus) {
        Ok(designs) => designs,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    if designs.is_empty() {
        eprintln!("{}: no designs", manifest.display());
        return 2;
    }
    for wanted in args {
        if !designs.iter().any(|d| &d.name == wanted) {
            eprintln!("unknown design {wanted}");
            return 2;
        }
    }
    let Ok(work) = TempDir::new() else {
        eprintln!("corpus: cannot create a temporary directory");
        return 2;
    };
    let mut results = Results::default();
    for design in &designs {
        if args.is_empty() || args.contains(&design.name) {
            run_design(design, &tools, &corpus, work.path(), &mut results);
        }
    }
    println!(
        "# designs: {} passed steps: {} failed steps: {} single-tool skips: {}",
        results.designs.len(),
        results.pass,
        results.fail,
        results.skip
    );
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
    designs: BTreeSet<String>,
}

impl Results {
    fn report(&mut self, status: Status, tool: &str, design: &str, step: &str, log: &Path) {
        let mut sink = Sink::terminal();
        self.designs.insert(design.to_string());
        if status.success() {
            self.pass += 1;
            sink.outln(format!("PASS {tool} {design} {step}"));
        } else {
            self.fail += 1;
            sink.outln(format!("FAIL {tool} {design} {step}"));
            sink.out(indent(&std::fs::read(log).unwrap_or_default(), usize::MAX));
        }
    }
}

fn run_design(design: &Design, tools: &[&str], corpus: &Path, work: &Path, results: &mut Results) {
    let dir = work.join(&design.name);
    let mut used = Vec::new();
    for tool in tools {
        if design.tools.iter().any(|t| t == tool) {
            used.push(*tool);
        } else {
            results.skip += 1;
            println!("SKIP {tool} {} not-applicable", design.name);
        }
    }
    std::fs::create_dir_all(&dir).expect("work directory");
    for step in &design.steps {
        for tool in &used {
            let log = dir.join(format!("{tool}.log"));
            match *step {
                Step::File(i) => {
                    let file = &design.files[i];
                    let status = analyse(tool, &dir, &log, corpus, file);
                    let step = format!("analyse:{}", file.path);
                    results.report(status, tool, &design.name, &step, &log);
                }
                Step::Top(i) => {
                    let top = &design.tops[i];
                    let status = elaborate(tool, &dir, &log, top);
                    let generics: Vec<String> = top
                        .generics
                        .iter()
                        .map(|(n, v)| format!("{n}={v}"))
                        .collect();
                    let mut step = format!("elaborate:{}.{}", top.library, top.unit);
                    if !generics.is_empty() {
                        step = format!("{step} {}", generics.join(" "));
                    }
                    results.report(status, tool, &design.name, &step, &log);
                }
            }
        }
    }
}

fn analyse(tool: &str, dir: &Path, log: &Path, corpus: &Path, file: &File) -> Status {
    let libs = dir.join(tool);
    std::fs::create_dir_all(&libs).expect("library directory");
    let libs = libs.display();
    let lib = &file.library;
    let source = corpus.join(&file.path).display().to_string();
    let args: Vec<String> = match tool {
        "nvc" => vec![
            "--std=2008".into(),
            format!("--work={lib}:{libs}/{lib}"),
            "-L".into(),
            libs.to_string(),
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
    run_logged(tool, &args, dir, log, false, None)
}

fn elaborate(tool: &str, dir: &Path, log: &Path, top: &Top) -> Status {
    let libs = dir.join(tool).display().to_string();
    let lib = &top.library;
    let generics = top.generics.iter().map(|(n, v)| format!("-g{n}={v}"));
    let args: Vec<String> = match tool {
        "nvc" => [
            "--std=2008".into(),
            format!("--work={lib}:{libs}/{lib}"),
            "-L".into(),
            libs,
            "-e".into(),
        ]
        .into_iter()
        .chain(generics)
        .chain([top.unit.clone(), "--no-save".into()])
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
    run_logged(tool, &args, dir, log, false, None)
}
