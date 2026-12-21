//! Loader for the reference-validated VHDL-2008 corpus.
//!
//! `manifest.txt` lists each design's sources in analysis order with their
//! logical libraries, the units to elaborate, the self-checking testbenches
//! to simulate and, optionally, the reference tools that validate it:
//!
//! ```text
//! design NAME                     starts a design; names are unique
//! file LIBRARY PATH               source analysed into LIBRARY, in order
//! top LIBRARY UNIT [G=VALUE ...]  entity or configuration to elaborate
//! run LIBRARY UNIT [G=VALUE ...]  as top, then simulate it until it calls
//!                                 std.env.finish or std.env.stop
//! pass TEXT                       text that ends a line of the output of
//!                                 every run of the design; `pass -` if the
//!                                 testbench prints none
//! norun TOOL REASON               TOOL elaborates but does not simulate the
//!                                 design's runs, for REASON
//! norun TOOL run:N REASON         TOOL does not simulate the design's Nth
//!                                 run line (from 1), for REASON
//! tools TOOL ...                  reference tools that validate the design
//! ```
//!
//! A design with a `run` line has exactly one `pass` line, and `pass` and
//! `norun` lines need a `run` line. A `norun` tool is one of the design's
//! tools. It exempts either the whole design, once, or individual runs, each
//! at most once and not every run; N is written in decimal without a sign or
//! a leading zero. A generic override is NAME=VALUE with one `=`, and a line
//! names each generic at most once.
pub use crate::{File, TOOLS, Top};
use crate::{Lines, ManifestError, generics, read_manifest};
use std::path::Path;

/// A `norun` line: `tool` does not simulate the design's runs, or only its
/// `run`th run line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Norun {
    pub tool: String,
    /// The 1-based position among the design's run lines, or `None` for
    /// every run.
    pub run: Option<usize>,
    pub reason: String,
}

/// One manifest line of a design, in manifest order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Analyse `files[i]`.
    File(usize),
    /// Elaborate `tops[i]`.
    Top(usize),
    /// Elaborate `tops[i]`, then simulate it.
    Run(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Design {
    pub name: String,
    pub files: Vec<File>,
    /// The units of the `top` and `run` lines.
    pub tops: Vec<Top>,
    /// Reference tools that accept the design; all of [`TOOLS`] by default.
    pub tools: Vec<String>,
    /// The `file`, `top` and `run` lines in manifest order.
    pub steps: Vec<Step>,
    /// The text that ends a line of every run's output, or `None` if the testbench prints
    /// none (`pass -`, or no runs).
    pub pass: Option<String>,
    /// The design's `norun` lines.
    pub norun: Vec<Norun>,
}

impl Design {
    pub fn files_in<'a>(&'a self, library: &'a str) -> impl Iterator<Item = &'a File> + 'a {
        self.files
            .iter()
            .filter(move |f| f.library.eq_ignore_ascii_case(library))
    }

    /// Indices into `tops` of the units that are simulated.
    pub fn runs(&self) -> impl Iterator<Item = usize> + '_ {
        self.steps.iter().filter_map(|s| match s {
            Step::Run(i) => Some(*i),
            _ => None,
        })
    }

    /// The `norun` line that exempts `tool` from simulating `tops[top]`, if
    /// any.
    pub fn exemption(&self, tool: &str, top: usize) -> Option<&Norun> {
        let ordinal = self.runs().position(|i| i == top).map(|p| p + 1);
        self.norun
            .iter()
            .find(|n| n.tool == tool && (n.run.is_none() || n.run == ordinal))
    }

    /// Whether `tool` simulates `tops[top]`, a run of the design.
    pub fn runs_with(&self, tool: &str, top: usize) -> bool {
        self.tools.iter().any(|t| t == tool) && self.exemption(tool, top).is_none()
    }
}

/// The lines of the design being read: its `design` line, whether a `pass`
/// line was seen, and the number and text of each `norun` line.
struct Open<'a> {
    line: usize,
    passed: bool,
    norun: Vec<(usize, &'a str)>,
}

/// Loads `manifest`, whose file paths are relative to `dir`.
pub fn load(manifest: &Path, dir: &Path) -> Result<Vec<Design>, ManifestError> {
    let text = read_manifest(manifest)?;
    let lines = Lines { manifest };
    let mut designs: Vec<Design> = Vec::new();
    let mut opened: Vec<Open> = Vec::new();
    let check = |design: &Design, open: &Open| {
        let line = format!("design {}", design.name);
        let bad = |message: &str| Err(lines.error(open.line, message, &line));
        let runs = design.runs().count();
        if runs > 0 && !open.passed {
            return bad("run without a pass line");
        }
        if runs == 0 && open.passed {
            return bad("pass line without a run");
        }
        if runs == 0 && !design.norun.is_empty() {
            return bad("norun line without a run");
        }
        for (norun, &(number, text)) in design.norun.iter().zip(&open.norun) {
            let bad = |message: &str| Err(lines.error(number, message, text));
            if !design.tools.contains(&norun.tool) {
                return bad(&format!(
                    "norun tool {} is not a tool of the design",
                    norun.tool
                ));
            }
            if norun.run.is_some_and(|n| n > runs) {
                let lines = if runs == 1 { "line" } else { "lines" };
                return bad(&format!("the design has {runs} run {lines}"));
            }
        }
        for tool in TOOLS {
            let each = design
                .norun
                .iter()
                .filter(|n| n.tool == tool && n.run.is_some());
            if runs > 0 && each.count() == runs {
                return bad(&format!("norun {tool} names every run; exempt the design"));
            }
        }
        Ok(())
    };
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let bad = |message: &str| lines.error(number, message, line);
        let fields: Vec<&str> = line.split_whitespace().collect();
        let Some(kind) = fields.first() else { continue };
        if kind.starts_with('#') {
            continue;
        }
        if !matches!(
            *kind,
            "design" | "file" | "top" | "run" | "pass" | "norun" | "tools"
        ) {
            return Err(bad("unknown keyword"));
        }
        if *kind == "design" {
            let ["design", name] = fields.as_slice() else {
                return Err(bad("expected design NAME"));
            };
            if designs.iter().any(|d| d.name == *name) {
                return Err(bad("duplicate design"));
            }
            if let (Some(design), Some(open)) = (designs.last(), opened.last()) {
                check(design, open)?;
            }
            designs.push(Design {
                name: name.to_string(),
                files: Vec::new(),
                tops: Vec::new(),
                tools: TOOLS.map(str::to_string).to_vec(),
                steps: Vec::new(),
                pass: None,
                norun: Vec::new(),
            });
            opened.push(Open {
                line: number,
                passed: false,
                norun: Vec::new(),
            });
            continue;
        }
        let (Some(design), Some(open)) = (designs.last_mut(), opened.last_mut()) else {
            return Err(bad("line outside a design"));
        };
        if fields.len() < 2 {
            return Err(bad("missing field"));
        }
        match fields.as_slice() {
            ["file", library, path] => {
                let text =
                    std::fs::read_to_string(dir.join(path)).map_err(|_| bad("missing file"))?;
                design.steps.push(Step::File(design.files.len()));
                design.files.push(File {
                    library: library.to_string(),
                    path: path.to_string(),
                    text,
                });
            }
            ["file", ..] => return Err(bad("missing file")),
            [top @ ("top" | "run"), library, unit, rest @ ..] => {
                let generics = generics(rest).map_err(|e| bad(&e))?;
                let index = design.tops.len();
                design.steps.push(if *top == "run" {
                    Step::Run(index)
                } else {
                    Step::Top(index)
                });
                design.tops.push(Top {
                    library: library.to_string(),
                    unit: unit.to_string(),
                    generics,
                });
            }
            ["top" | "run", ..] => return Err(bad("missing unit")),
            ["pass", ..] => {
                if open.passed {
                    return Err(bad("duplicate pass line"));
                }
                open.passed = true;
                let text = line.trim()["pass".len()..].trim();
                design.pass = (text != "-").then(|| text.to_string());
            }
            ["norun", tool, rest @ ..] => {
                if !TOOLS.contains(tool) {
                    return Err(bad(&format!("unknown tool {tool}")));
                }
                let (run, reason) = match rest {
                    [first, reason @ ..]
                        if first
                            .get(.."run:".len())
                            .is_some_and(|p| p.eq_ignore_ascii_case("run:")) =>
                    {
                        // `run:N` with N written in decimal without a sign or a leading zero.
                        if first.len() == "run:".len() {
                            return Err(bad("missing run number"));
                        }
                        let n = first
                            .strip_prefix("run:")
                            .filter(|n| {
                                n.bytes().all(|b| b.is_ascii_digit()) && !n.starts_with('0')
                            })
                            .and_then(crate::positive)
                            .ok_or_else(|| bad(&format!("malformed run {first}")))?;
                        (Some(n), reason)
                    }
                    _ => (None, rest),
                };
                let same = |n: &Norun| n.tool == *tool && (n.run.is_none() || run.is_none());
                if design
                    .norun
                    .iter()
                    .any(|n| same(n) || (n.tool == *tool && n.run == run))
                {
                    return Err(bad("duplicate norun tool"));
                }
                if reason.is_empty() {
                    return Err(bad("norun without a reason"));
                }
                design.norun.push(Norun {
                    tool: tool.to_string(),
                    run,
                    reason: reason.join(" "),
                });
                open.norun.push((number, line));
            }
            ["tools", tools @ ..] => {
                if let Some(t) = tools.iter().find(|t| !TOOLS.contains(t)) {
                    return Err(bad(&format!("unknown tool {t}")));
                }
                design.tools = tools.iter().map(|t| t.to_string()).collect();
            }
            _ => unreachable!("keyword checked above"),
        }
    }
    if let (Some(design), Some(open)) = (designs.last(), opened.last()) {
        check(design, open)?;
    }
    Ok(designs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_text(text: &str) -> Result<Vec<Design>, String> {
        let dir = crate::tests::scratch();
        std::fs::write(dir.join("a.vhd"), "entity a is end;\n").unwrap();
        let manifest = dir.join("manifest.txt");
        std::fs::write(&manifest, text).unwrap();
        let result = load(&manifest, &dir).map_err(|e| format!("{}: {}", e.line, e.message));
        std::fs::remove_dir_all(dir).unwrap();
        result
    }

    #[test]
    fn keeps_steps_in_manifest_order() {
        let designs = load_text(
            "# c\ndesign d\nfile work a.vhd\ntop work a G=1\nfile lib a.vhd\ntools nvc\n\
             run work a\npass  d: PASS \n",
        )
        .unwrap();
        let d = &designs[0];
        assert_eq!(
            d.steps,
            [Step::File(0), Step::Top(0), Step::File(1), Step::Run(1)]
        );
        assert_eq!(d.tops[0].generics, [("G".into(), "1".into())]);
        assert_eq!(d.tools, ["nvc"]);
        assert_eq!(d.runs().collect::<Vec<_>>(), [1]);
        assert_eq!(d.pass.as_deref(), Some("d: PASS"));
        assert!(d.runs_with("nvc", 1) && !d.runs_with("ghdl", 1));
    }

    #[test]
    fn reads_exit_status_runs_and_exemptions() {
        let designs = load_text(
            "design d\nfile work a.vhd\nrun work a\npass -\nnorun ghdl crashes in  a\n\
             design e\nfile work a.vhd\ntop work a\n",
        )
        .unwrap();
        assert_eq!(designs[0].pass, None);
        assert_eq!(
            designs[0].norun,
            [Norun {
                tool: "ghdl".into(),
                run: None,
                reason: "crashes in a".into()
            }]
        );
        assert!(designs[0].runs_with("nvc", 0) && !designs[0].runs_with("ghdl", 0));
        assert_eq!(designs[1].runs().count(), 0);
    }

    #[test]
    fn exempts_single_runs() {
        let designs = load_text(
            "design d\nfile work a.vhd\nrun work a\ntop work a\nrun work a G=2\nrun work a G=3\n\
             pass -\nnorun nvc run:2 crashes\nnorun nvc run:3 crashes too\nnorun ghdl run:1 x\n",
        )
        .unwrap();
        let d = &designs[0];
        assert_eq!(d.runs().collect::<Vec<_>>(), [0, 2, 3]);
        assert!(d.runs_with("nvc", 0) && !d.runs_with("nvc", 2) && !d.runs_with("nvc", 3));
        assert!(!d.runs_with("ghdl", 0) && d.runs_with("ghdl", 2) && d.runs_with("ghdl", 3));
        assert_eq!(d.exemption("nvc", 3).unwrap().reason, "crashes too");
        assert_eq!(d.norun[0].run, Some(2));
    }

    #[test]
    fn reports_malformed_generics() {
        for (text, error) in [
            (
                "design d\ntop work a G=\n",
                "2: malformed generic G=: no value",
            ),
            (
                "design d\nrun work a =1\n",
                "2: malformed generic =1: no name",
            ),
            (
                "design d\ntop work a G\n",
                "2: malformed generic G: expected NAME=VALUE",
            ),
            (
                "design d\nrun work a G=1 H=2 g=3\n",
                "2: duplicate generic g",
            ),
            (
                "design d\nrun work a G==1\n",
                "2: malformed generic G==1: expected NAME=VALUE",
            ),
            (
                "design d\ntop work a G=1=2\n",
                "2: malformed generic G=1=2: expected NAME=VALUE",
            ),
        ] {
            assert_eq!(load_text(text).unwrap_err(), error, "{text:?}");
        }
        let dir = crate::tests::scratch();
        std::fs::write(dir.join("a.vhd"), "entity a is end;\n").unwrap();
        let manifest = dir.join("manifest.txt");
        std::fs::write(&manifest, "design d\nfile work a.vhd\ntop work a G=1 =2\n").unwrap();
        let error = load(&manifest, &dir).unwrap_err().to_string();
        std::fs::remove_dir_all(dir).unwrap();
        assert!(
            error.ends_with("manifest.txt:3: malformed generic =2: no name: top work a G=1 =2"),
            "{error}"
        );
    }

    #[test]
    fn reports_malformed_lines() {
        for (text, error) in [
            ("file work a.vhd\n", "1: line outside a design"),
            ("design d\ndesign d\n", "2: duplicate design"),
            ("design\n", "1: expected design NAME"),
            ("design d\nfile work b.vhd\n", "2: missing file"),
            ("design d\ntop work\n", "2: missing unit"),
            ("design d\nrun work\n", "2: missing unit"),
            ("design d\ntools vcs\n", "2: unknown tool vcs"),
            ("design d\ntools\n", "2: missing field"),
            ("design d\nfrob\n", "2: unknown keyword"),
            ("design d\npass\n", "2: missing field"),
            (
                "design d\nrun work a\ndesign e\n",
                "1: run without a pass line",
            ),
            ("design d\nrun work a\n", "1: run without a pass line"),
            (
                "design d\ntop work a\npass -\n",
                "1: pass line without a run",
            ),
            (
                "design d\nrun work a\npass -\npass x\n",
                "4: duplicate pass line",
            ),
            ("design d\nnorun vcs x\n", "2: unknown tool vcs"),
            ("design d\nnorun nvc\n", "2: norun without a reason"),
            (
                "design d\nnorun nvc x\nnorun nvc y\n",
                "3: duplicate norun tool",
            ),
            (
                "design d\ntop work a\nnorun nvc x\n",
                "1: norun line without a run",
            ),
            (
                "design d\nrun work a\npass -\nnorun nvc x\ntools ghdl\n",
                "4: norun tool nvc is not a tool of the design",
            ),
            (
                "design d\nnorun nvc run:1 x\nnorun nvc y\n",
                "3: duplicate norun tool",
            ),
            (
                "design d\nnorun nvc x\nnorun nvc run:1 y\n",
                "3: duplicate norun tool",
            ),
            (
                "design d\nnorun nvc run:2 x\nnorun nvc run:2 y\n",
                "3: duplicate norun tool",
            ),
            ("design d\nnorun nvc run:0 x\n", "2: malformed run run:0"),
            ("design d\nnorun nvc run:x y\n", "2: malformed run run:x"),
            ("design d\nnorun nvc run:1\n", "2: norun without a reason"),
            ("design d\nnorun nvc run:01 x\n", "2: malformed run run:01"),
            ("design d\nnorun nvc run:+1 x\n", "2: malformed run run:+1"),
            ("design d\nnorun nvc RUN:1 x\n", "2: malformed run RUN:1"),
            ("design d\nnorun nvc Run:1 x\n", "2: malformed run Run:1"),
            ("design d\nnorun nvc run: x\n", "2: missing run number"),
            (
                "design d\nrun work a\nrun work a G=1\npass -\nnorun nvc run:3 x\n",
                "5: the design has 2 run lines",
            ),
            (
                "design d\nrun work a\npass -\nnorun nvc run:2 x\n",
                "4: the design has 1 run line",
            ),
            (
                "design d\nrun work a\nrun work a G=1\npass -\nnorun ghdl run:2 x\n\
                 norun ghdl run:1 y\n",
                "1: norun ghdl names every run; exempt the design",
            ),
        ] {
            assert_eq!(load_text(text).unwrap_err(), error, "{text:?}");
        }
    }
}
