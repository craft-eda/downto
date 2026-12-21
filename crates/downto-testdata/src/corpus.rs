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
//! run LIBRARY UNIT [G=VALUE ...]  as top, then simulate it to its end
//! pass TEXT                       text that ends a line of the output of
//!                                 every run of the design; `pass -` if the
//!                                 testbench prints none and its runs are
//!                                 checked by exit status only
//! norun TOOL REASON               TOOL elaborates but does not simulate the
//!                                 design's runs, for REASON
//! tools TOOL ...                  reference tools that validate the design
//! ```
//!
//! A design with a `run` line has exactly one `pass` line, and `pass` and
//! `norun` lines need a `run` line. A `norun` tool is one of the design's
//! tools, at most once per design.
pub use crate::{File, TOOLS, Top};
use crate::{Lines, ManifestError, generics, read_manifest};
use std::path::Path;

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
    /// The text that ends a line of every run's output, or `None` if the runs are checked by
    /// exit status only (`pass -`, or no runs).
    pub pass: Option<String>,
    /// Tools that do not simulate the design's runs, with the reason.
    pub norun: Vec<(String, String)>,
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

    /// Whether `tool` simulates the design's runs.
    pub fn runs_with(&self, tool: &str) -> bool {
        self.tools.iter().any(|t| t == tool) && !self.norun.iter().any(|(t, _)| t == tool)
    }
}

/// Loads `manifest`, whose file paths are relative to `dir`.
pub fn load(manifest: &Path, dir: &Path) -> Result<Vec<Design>, ManifestError> {
    let text = read_manifest(manifest)?;
    let lines = Lines { manifest };
    let mut designs: Vec<Design> = Vec::new();
    // Per design: the `design` line and whether a `pass` line was seen.
    let mut opened: Vec<(usize, bool)> = Vec::new();
    let check = |design: &Design, (number, passed): (usize, bool)| {
        let line = format!("design {}", design.name);
        let bad = |message: &str| Err(lines.error(number, message, &line));
        let runs = design.runs().count();
        if runs > 0 && !passed {
            return bad("run without a pass line");
        }
        if runs == 0 && passed {
            return bad("pass line without a run");
        }
        if runs == 0 && !design.norun.is_empty() {
            return bad("norun line without a run");
        }
        if let Some((t, _)) = design.norun.iter().find(|(t, _)| !design.tools.contains(t)) {
            return bad(&format!("norun tool {t} is not a tool of the design"));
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
                check(design, *open)?;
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
            opened.push((number, false));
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
                let generics = generics(rest).ok_or_else(|| bad("malformed generic"))?;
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
                if open.1 {
                    return Err(bad("duplicate pass line"));
                }
                open.1 = true;
                let text = line.trim()["pass".len()..].trim();
                design.pass = (text != "-").then(|| text.to_string());
            }
            ["norun", tool, reason @ ..] => {
                if !TOOLS.contains(tool) {
                    return Err(bad(&format!("unknown tool {tool}")));
                }
                if design.norun.iter().any(|(t, _)| t == tool) {
                    return Err(bad("duplicate norun tool"));
                }
                if reason.is_empty() {
                    return Err(bad("norun without a reason"));
                }
                design.norun.push((tool.to_string(), reason.join(" ")));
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
        check(design, *open)?;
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
        assert!(d.runs_with("nvc") && !d.runs_with("ghdl"));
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
            [("ghdl".to_string(), "crashes in a".to_string())]
        );
        assert!(designs[0].runs_with("nvc") && !designs[0].runs_with("ghdl"));
        assert_eq!(designs[1].runs().count(), 0);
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
                "1: norun tool nvc is not a tool of the design",
            ),
        ] {
            assert_eq!(load_text(text).unwrap_err(), error, "{text:?}");
        }
    }
}
