//! `cargo xtask tool-facts DESIGN [N]`: extract the elaborated hierarchy of
//! one corpus top from NVC and GHDL into one normalised, sorted fact form, and
//! compare the two. Decision 0030 records what each tool can export and why
//! these routes were chosen; the fact form is described in [`facts`].
//!
//! N selects the Nth `top` or `run` line of the design, counted from 1 in
//! manifest order (default 1). Each tool analyses the design's files and
//! elaborates the top with its generic overrides, then runs it to time 0,
//! since neither tool reports the elaborated design otherwise:
//!
//! - NVC: `-e --cover=statement --jit TOP -r --exit-severity=failure
//!   --stop-time=0fs --format=vcd --wave=nvc.vcd --dump-arrays`, then
//!   `--dump --elab TOP` and `--cover-export --format=xml`;
//! - GHDL: `--elab-run TOP --disp-tree=port --dump-rti --stop-time=0fs
//!   --assert-level=none`.
//!
//! Every command must exit with status 0: an assertion of severity failure
//! at time 0 stops NVC's extraction, while GHDL ignores assertions. The
//! output directory `target/tool-facts/DESIGN-N/` is emptied first, then
//! receives the raw outputs and each tool's facts (`nvc.facts`,
//! `ghdl.facts`). The comparison prints one line
//! per fact: `=` the same in both, `?` unknown to one tool, `!` different,
//! `<` NVC only, `>` GHDL only, then totals. Differences are reported, not
//! judged: the standard decides, and the comparison does not fail on them.
//! A design whose manifest names one tool is extracted with that tool only.
//! Then downto elaborates the same top in process ([`downto`]), writes
//! `downto.facts`, and compares its facts with each tool's outside the
//! constructs it leaves pending: `downto/TOOL` lines with the same marks,
//! `=` lines left out, and totals.
//! Exits 2 on a usage error, 1 if a tool fails to produce its outputs.
//!
//! `TIMEOUT` sets the per-command wall-clock limit in seconds (default 120).
//! A tool whose version differs from the pin is an error unless
//! `ALLOW_UNPINNED=1`.
pub mod downto;
pub mod facts;
mod ghdl;
mod nvc;

use crate::corpus::{generic_args, library_args, libs};
use crate::util::{Sink, Status, TempDir, check_versions, env, root, run_logged, tool_version};
use downto_testdata::corpus::{Design, Top, load};
use facts::Facts;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn main(args: &[String]) -> i32 {
    let (design, n) = match args {
        [d] => (d.as_str(), 1),
        [d, n] => match n.parse::<usize>() {
            Ok(n) if n >= 1 => (d.as_str(), n),
            _ => {
                eprintln!("tool-facts: N must be a positive number");
                return 2;
            }
        },
        _ => {
            eprintln!("usage: cargo xtask tool-facts DESIGN [N]");
            return 2;
        }
    };
    let limit = match env("TIMEOUT").map(|t| t.parse::<u64>()) {
        None => Duration::from_secs(120),
        Some(Ok(s)) => Duration::from_secs(s),
        Some(Err(_)) => {
            eprintln!("tool-facts: TIMEOUT must be a number of seconds");
            return 2;
        }
    };
    let dir = root().join("crates/downto/tests/corpus");
    let designs = match load(&dir.join("manifest.txt"), &dir) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let Some(design) = designs.iter().find(|d| d.name == design) else {
        eprintln!("tool-facts: unknown design {design}");
        return 2;
    };
    let Some(top) = design.tops.get(n - 1) else {
        eprintln!(
            "tool-facts: {} has {} top and run lines",
            design.name,
            design.tops.len()
        );
        return 2;
    };
    let mut sink = Sink::terminal();
    let tools: Vec<&str> = design.tools.iter().map(String::as_str).collect();
    if check_versions(&tools, &tool_version, &mut sink).is_err() {
        return 2;
    }
    let out_dir = root()
        .join("target/tool-facts")
        .join(format!("{}-{n}", design.name));
    // No output of an earlier run may be read as this run's.
    if out_dir.exists() && std::fs::remove_dir_all(&out_dir).is_err() {
        eprintln!("tool-facts: cannot clear {}", out_dir.display());
        return 1;
    }
    if std::fs::create_dir_all(&out_dir).is_err() {
        eprintln!("tool-facts: cannot create {}", out_dir.display());
        return 1;
    }
    let mut name = format!("{}.{}", top.library, top.unit);
    for (g, v) in &top.generics {
        name.push_str(&format!(" {g}={v}"));
    }
    sink.outln(format!("# design {} top {n}: {name}", design.name));
    // downto first: the wrapper pass reads its units and values.
    let ours = downto::facts(design, top);
    let mut results: Vec<(&str, Facts)> = Vec::new();
    let mut status = 0;
    for tool in &tools {
        let extracted = crate::conform::tool_facts(
            tool,
            design,
            top,
            &dir,
            &out_dir,
            limit,
            ours.as_ref().ok(),
        );
        match extracted {
            Ok((f, w)) => {
                sink.outln(format!("# {tool} wrapper: {}", w.describe()));
                for m in &w.mismatches {
                    sink.outln(format!("# {tool} wrapper value differs from the dump: {m}"));
                }
                let text: String = f.lines().iter().map(|l| format!("{l}\n")).collect();
                let _ = std::fs::write(out_dir.join(format!("{tool}.facts")), text);
                results.push((tool, f));
            }
            Err(e) => {
                sink.outln(format!("# {tool}: {e}"));
                status = 1;
            }
        }
    }
    sink.outln(format!("# outputs in {}", out_dir.display()));
    match results.as_slice() {
        [(a, fa), (b, fb)] => {
            let c = facts::compare(fa, fb);
            for line in &c.lines {
                sink.outln(line);
            }
            sink.outln(format!(
                "# facts: {a} {} ({} unknown), {b} {} ({} unknown)",
                fa.len(),
                fa.unknown(),
                fb.len(),
                fb.unknown()
            ));
            sink.outln(format!(
                "# same {} unknown {} differ {} {a}-only {} {b}-only {}",
                c.same, c.unknown, c.differ, c.first_only, c.second_only
            ));
        }
        [(a, fa)] => {
            for line in fa.lines() {
                sink.outln(format!("{a} {line}"));
            }
            sink.outln(format!(
                "# facts: {a} {} ({} unknown)",
                fa.len(),
                fa.unknown()
            ));
        }
        _ => {}
    }
    // downto's facts against each tool's, outside the constructs downto
    // leaves to later slices.
    match ours {
        Ok(downto::Ours {
            facts: ours,
            pending,
            errors,
            ..
        }) => {
            let _ = std::fs::write(
                out_dir.join("downto.facts"),
                ours.lines()
                    .into_iter()
                    .chain(pending.iter().map(|p| format!("pending {p}")))
                    .map(|l| format!("{l}\n"))
                    .collect::<String>(),
            );
            for (tool, theirs) in &results {
                let mut theirs = theirs.clone();
                let skipped = theirs.remove_paths(|p| downto::under(&pending, p));
                let c = facts::compare(&ours, &theirs);
                for line in c.lines.iter().filter(|l| !l.starts_with('=')) {
                    sink.outln(format!("downto/{tool} {line}"));
                }
                sink.outln(format!(
                    "# downto/{tool}: same {} unknown {} differ {} downto-only {} {tool}-only {} pending {skipped} ({} pending constructs, {errors} errors)",
                    c.same,
                    c.unknown,
                    c.differ,
                    c.first_only,
                    c.second_only,
                    pending.len()
                ));
            }
        }
        Err(e) => {
            sink.outln(format!("# downto: {e}"));
            status = 1;
        }
    }
    status
}

/// The facts of a first elaboration, and the libraries the design was
/// analysed into, for the wrapper pass.
pub struct Extraction {
    pub facts: Facts,
    /// The scratch directory; removed on drop.
    pub work: TempDir,
    /// The directory holding the tool's libraries.
    pub libraries: String,
}

/// Analyses the design with `tool`, elaborates `top` and reads its facts.
pub fn extract(
    tool: &str,
    design: &Design,
    top: &Top,
    corpus: &Path,
    out: &Path,
    limit: Duration,
) -> Result<Extraction, String> {
    let work = TempDir::new_in(out, &format!("{tool}.")).map_err(|e| e.to_string())?;
    let libraries = libs(work.path(), tool);
    std::fs::create_dir_all(&libraries).map_err(|e| e.to_string())?;
    let facts = first_pass(tool, design, top, corpus, out, limit, &work, &libraries)?;
    Ok(Extraction {
        facts,
        work,
        libraries,
    })
}

#[allow(clippy::too_many_arguments)]
fn first_pass(
    tool: &str,
    design: &Design,
    top: &Top,
    corpus: &Path,
    out: &Path,
    limit: Duration,
    work: &TempDir,
    libraries: &str,
) -> Result<Facts, String> {
    let libraries = libraries.to_string();
    let log = out.join(format!("{tool}-analyse.log"));
    let _ = std::fs::write(&log, "");
    for file in &design.files {
        let source = corpus.join(&file.path).display().to_string();
        let mut args = library_args(tool, &libraries, &file.library);
        if tool == "nvc" {
            args.extend(["-a".into(), source]);
        } else {
            args.insert(0, "-a".into());
            args.push(source);
        }
        let status = run_logged(tool, &args, work.path(), &log, true, Some(limit));
        if status != Status::Exited(0) {
            return Err(format!("analysis of {} failed ({status:?})", file.path));
        }
    }
    let run = |args: Vec<String>, log: &Path| {
        run_logged(tool, &args, work.path(), log, false, Some(limit))
    };
    let base = library_args(tool, &libraries, &top.library);
    if tool == "nvc" {
        let vcd = out.join("nvc.vcd");
        let mut args = base.clone();
        args.extend(["-e".into(), "--cover=statement".into(), "--jit".into()]);
        args.extend(generic_args(top));
        args.extend([
            top.unit.clone(),
            "-r".into(),
            "--exit-severity=failure".into(),
            "--stop-time=0fs".into(),
            "--format=vcd".into(),
            format!("--wave={}", vcd.display()),
            "--dump-arrays".into(),
        ]);
        let status = run(args, &out.join("nvc-run.log"));
        if status != Status::Exited(0) {
            return Err(format!("nvc elaboration or run failed ({status:?})"));
        }
        let ncdb = find_ncdb(work.path()).ok_or("no coverage database after elaboration")?;
        let mut args = base;
        args.extend(["--dump".into(), "--elab".into(), top.unit.clone()]);
        let dump = out.join("nvc-dump.txt");
        let status = run(args, &dump);
        if status != Status::Exited(0) {
            return Err(format!("nvc --dump --elab failed ({status:?})"));
        }
        let cover = out.join("nvc-cover.xml");
        let args = vec![
            "--cover-export".into(),
            "--format=xml".into(),
            "-o".into(),
            cover.display().to_string(),
            ncdb.display().to_string(),
        ];
        let status = run(args, &out.join("nvc-cover.log"));
        if status != Status::Exited(0) {
            return Err(format!("nvc --cover-export failed ({status:?})"));
        }
        // NVC 1.23.1 can write the value of an array of integers into the
        // VCD as raw memory, which is no text; only the header is read.
        let read = |p: &Path| {
            std::fs::read(p)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .map_err(|e| format!("{}: {e}", p.display()))
        };
        let overridden: Vec<String> = top.generics.iter().map(|(g, _)| g.clone()).collect();
        nvc::facts(&read(&cover)?, &read(&dump)?, &read(&vcd)?, &overridden)
    } else {
        let mut args = base;
        args.insert(0, "--elab-run".into());
        args.push(top.unit.clone());
        args.extend(generic_args(top));
        args.extend([
            "--disp-tree=port".into(),
            "--dump-rti".into(),
            "--stop-time=0fs".into(),
            "--assert-level=none".into(),
        ]);
        let output = out.join("ghdl.txt");
        let status = run(args, &output);
        if status != Status::Exited(0) {
            return Err(format!("ghdl --elab-run failed ({status:?})"));
        }
        let text = std::fs::read(&output).map_err(|e| e.to_string())?;
        ghdl::facts(&String::from_utf8_lossy(&text))
    }
}

fn find_ncdb(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| Some(e.ok()?.path()))
        .find(|p| p.extension().is_some_and(|e| e == "ncdb"))
}
