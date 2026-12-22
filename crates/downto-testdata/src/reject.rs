//! Loader for the reject corpus.
//!
//! Every case is a small design with one seeded defect that both pinned
//! reference tools reject. `manifest.txt` records the stage that must
//! diagnose it, its class from `classes.txt`, the defect's file and line and
//! an optional positive twin. `disputed.txt` uses the same format for cases
//! the tools disagree on; only there may a tool `crash`.
pub use crate::{File, Top, line_of, line_range};
use crate::{Lines, ManifestError, generics, positive, read_manifest};
use std::path::Path;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Bind,
    Types,
    Eval,
    Elab,
}

impl Stage {
    pub const ALL: [Stage; 4] = [Stage::Bind, Stage::Types, Stage::Eval, Stage::Elab];

    pub fn parse(name: &str) -> Option<Stage> {
        Stage::ALL.into_iter().find(|s| s.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Stage::Bind => "bind",
            Stage::Types => "types",
            Stage::Eval => "eval",
            Stage::Elab => "elab",
        }
    }
}

/// What a reference tool does with a case.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Verdict {
    RejectAnalyse,
    RejectElaborate,
    /// NVC only: rejected when the elaborated design is initialised.
    RejectInitialise,
    Accept,
    /// Only in disputed cases: the tool crashes or hangs.
    Crash,
}

impl Verdict {
    pub fn rejects(self) -> bool {
        matches!(
            self,
            Verdict::RejectAnalyse | Verdict::RejectElaborate | Verdict::RejectInitialise
        )
    }

    /// The phase name a tool run reports for this verdict.
    pub fn phase(self) -> &'static str {
        match self {
            Verdict::RejectAnalyse => "analyse",
            Verdict::RejectElaborate => "elaborate",
            Verdict::RejectInitialise => "initialise",
            Verdict::Accept => "accept",
            Verdict::Crash => "crash",
        }
    }
}

/// A positive twin: the case's files with the defect line fixed.
pub struct Twin {
    pub files: Vec<File>,
    /// Manifest path of the fixed file.
    pub fixed_path: String,
}

pub struct Class {
    pub name: String,
    pub stage: Stage,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub name: String,
    /// Absent only in a malformed case.
    pub stage: Option<Stage>,
    pub class: String,
    pub files: Vec<File>,
    pub top: Option<Top>,
    /// Manifest path of the file that holds the defect.
    pub defect_path: String,
    /// 1-based line of the defect.
    pub defect_line: usize,
    /// Lines, by manifest path, where a stage reports a defect whose cause
    /// is on the defect line but shows at a use or a completion.
    pub sites: Vec<(String, usize)>,
    /// Recorded text of the defect line, which pins it against edits.
    pub seeded: Option<String>,
    /// Line the fix replaces; 0 without a fix. It must be the defect line.
    pub fix_line: usize,
    /// Replacement for the defect line that yields the positive twin.
    pub fix: Option<String>,
    /// Verdict of each reference tool, in manifest order.
    pub verdicts: Vec<(String, Verdict)>,
    /// Extended regular expression that each rejecting tool's output matches.
    pub expects: Vec<(String, String)>,
    pub notes: Vec<String>,
    /// The defect is a deviation of the strict-mode table (decision 0033):
    /// downto diagnoses it only in strict mode.
    pub strict: bool,
}

impl Case {
    pub fn defect_file(&self) -> &File {
        self.files
            .iter()
            .find(|f| f.path == self.defect_path)
            .unwrap_or_else(|| panic!("{}: defect file is not listed", self.name))
    }

    /// Byte range of the defect line in the defect file, without its newline.
    pub fn defect_range(&self) -> std::ops::Range<usize> {
        line_range(&self.defect_file().text, self.defect_line)
            .unwrap_or_else(|| panic!("{}: no line {}", self.name, self.defect_line))
    }

    /// Whether a byte range of a file of the case meets the defect line or
    /// one of the case's sites.
    pub fn at_defect(&self, path: &str, range: std::ops::Range<usize>) -> bool {
        let meets = |r: std::ops::Range<usize>| range.start <= r.end && range.end >= r.start;
        (path == self.defect_path && meets(self.defect_range()))
            || self.sites.iter().any(|(p, line)| {
                p == path
                    && self
                        .files
                        .iter()
                        .find(|f| f.path == *p)
                        .and_then(|f| line_range(&f.text, *line))
                        .is_some_and(meets)
            })
    }

    /// Current text of the defect line.
    pub fn defect_text(&self) -> &str {
        &self.defect_file().text[self.defect_range()]
    }

    /// The case's files with the defect line replaced by the fix.
    pub fn twin(&self) -> Option<Twin> {
        let fix = self.fix.as_ref()?;
        let files = self
            .files
            .iter()
            .map(|f| {
                let mut text = f.text.clone();
                if f.path == self.defect_path {
                    text.replace_range(self.defect_range(), fix);
                }
                File {
                    library: f.library.clone(),
                    path: f.path.clone(),
                    text,
                }
            })
            .collect();
        Some(Twin {
            files,
            fixed_path: self.defect_path.clone(),
        })
    }
}

/// Loads `classes.txt` from the corpus directory `dir`.
pub fn classes(dir: &Path) -> Result<Vec<Class>, ManifestError> {
    let manifest = dir.join("classes.txt");
    let text = read_manifest(&manifest)?;
    let lines = Lines {
        manifest: &manifest,
    };
    let mut classes = Vec::new();
    for (index, l) in text.lines().enumerate() {
        if l.trim().is_empty() || l.starts_with('#') {
            continue;
        }
        let mut words = l.split_whitespace();
        let name = words.next().unwrap_or_default().to_string();
        let stage = words.next().and_then(Stage::parse);
        let stage = stage.ok_or_else(|| lines.error(index + 1, "bad stage", l))?;
        classes.push(Class {
            name,
            stage,
            description: words.collect::<Vec<_>>().join(" "),
        });
    }
    Ok(classes)
}

const KEYWORDS: [&str; 15] = [
    "case", "stage", "class", "file", "top", "defect", "site", "seeded", "fix", "reject", "accept",
    "crash", "expect", "note", "strict",
];

/// Loads a reject manifest whose file paths are relative to `dir`. Only a
/// manifest that is not `gated` may record a tool `crash`.
pub fn load(manifest: &Path, dir: &Path, gated: bool) -> Result<Vec<Case>, ManifestError> {
    let text = read_manifest(manifest)?;
    let lines = Lines { manifest };
    let mut cases: Vec<Case> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let bad = |message: &str| lines.error(number, message, line);
        let fields: Vec<&str> = line.split_whitespace().collect();
        let Some(kind) = fields.first() else { continue };
        if kind.starts_with('#') {
            continue;
        }
        if !KEYWORDS.contains(kind) {
            return Err(bad("unknown keyword"));
        }
        if *kind == "case" {
            let ["case", name] = fields.as_slice() else {
                return Err(bad("expected case NAME"));
            };
            if cases.iter().any(|c| c.name == *name) {
                return Err(bad("duplicate case"));
            }
            cases.push(Case {
                name: name.to_string(),
                stage: None,
                class: String::new(),
                files: Vec::new(),
                top: None,
                defect_path: String::new(),
                defect_line: 0,
                sites: Vec::new(),
                seeded: None,
                fix_line: 0,
                fix: None,
                verdicts: Vec::new(),
                expects: Vec::new(),
                notes: Vec::new(),
                strict: false,
            });
            continue;
        }
        let Some(case) = cases.last_mut() else {
            return Err(bad("line outside a case"));
        };
        let file_line = |path: &str, number: &str| {
            dir.join(path).is_file().then_some(())?;
            positive(number)
        };
        match fields.as_slice() {
            ["stage", stage] if Stage::parse(stage).is_some() => case.stage = Stage::parse(stage),
            ["stage", ..] => return Err(bad("unknown stage")),
            ["class", class] => case.class = class.to_string(),
            ["file", library, path] => case.files.push(File {
                library: library.to_string(),
                path: path.to_string(),
                text: std::fs::read_to_string(dir.join(path)).map_err(|_| bad("missing file"))?,
            }),
            ["file", ..] => return Err(bad("missing file")),
            ["top", library, unit, rest @ ..] => {
                let generics = generics(rest).map_err(|e| bad(&e))?;
                case.top = Some(Top {
                    library: library.to_string(),
                    unit: unit.to_string(),
                    generics,
                });
            }
            ["defect", path, number] => {
                case.defect_line = file_line(path, number).ok_or_else(|| bad("bad defect"))?;
                case.defect_path = path.to_string();
            }
            ["defect", ..] => return Err(bad("bad defect")),
            ["site", path, number] => {
                let at = file_line(path, number).ok_or_else(|| bad("bad site"))?;
                case.sites.push((path.to_string(), at));
            }
            ["site", ..] => return Err(bad("bad site")),
            ["fix", number, ..] => {
                case.fix_line = positive(number).ok_or_else(|| bad("bad fix line"))?;
                let rest = line.trim_start().strip_prefix("fix").unwrap().trim_start();
                let text = &rest[number.len()..];
                case.fix = Some(text.strip_prefix(' ').unwrap_or(text).to_string());
            }
            ["seeded", ..] => {
                let text = line.trim_start().strip_prefix("seeded").unwrap();
                case.seeded = Some(text.strip_prefix(' ').unwrap_or(text).to_string());
            }
            ["reject", tool @ ("nvc" | "ghdl"), phase] => {
                let verdict = match (*tool, *phase) {
                    (_, "analyse") => Verdict::RejectAnalyse,
                    (_, "elaborate") => Verdict::RejectElaborate,
                    ("nvc", "initialise") => Verdict::RejectInitialise,
                    _ => return Err(bad("bad reject")),
                };
                case.verdicts.push((tool.to_string(), verdict));
            }
            ["reject", ..] => return Err(bad("bad reject")),
            [kind @ ("accept" | "crash"), tool @ ("nvc" | "ghdl"), ..] => {
                if !gated || *kind == "accept" {
                    let verdict = if *kind == "accept" {
                        Verdict::Accept
                    } else {
                        Verdict::Crash
                    };
                    case.verdicts.push((tool.to_string(), verdict));
                } else {
                    return Err(bad("a gated case cannot crash a tool"));
                }
            }
            [kind @ ("accept" | "crash"), ..] => return Err(bad(&format!("bad {kind}"))),
            ["expect", tool @ ("nvc" | "ghdl"), _, ..] => {
                let rest = line
                    .trim_start()
                    .strip_prefix("expect")
                    .unwrap()
                    .trim_start();
                let rest = rest[tool.len()..].trim_start();
                case.expects.push((tool.to_string(), rest.to_string()));
            }
            ["expect", "nvc" | "ghdl"] => return Err(bad("empty expect")),
            ["expect", ..] => return Err(bad("bad expect")),
            ["strict"] => case.strict = true,
            ["strict", ..] => return Err(bad("bad strict")),
            ["note", ..] => case
                .notes
                .push(line.trim_start()["note".len()..].trim().to_string()),
            _ => return Err(bad("malformed line")),
        }
    }
    Ok(cases)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_text(text: &str, gated: bool) -> Result<Vec<Case>, String> {
        let dir = crate::tests::scratch();
        std::fs::write(dir.join("a.vhd"), "entity a is\nend;\n").unwrap();
        let manifest = dir.join("manifest.txt");
        std::fs::write(&manifest, text).unwrap();
        let result = load(&manifest, &dir, gated).map_err(|e| format!("{}: {}", e.line, e.message));
        std::fs::remove_dir_all(dir).unwrap();
        result
    }

    #[test]
    fn reads_every_field() {
        let cases = load_text(
            "case c\nstage bind\nclass k\nfile work a.vhd\ntop work a G=1\n\
             defect a.vhd 2\nsite a.vhd 1\nseeded end;\nfix 2 end a;\n\
             reject nvc initialise\nreject ghdl analyse\nexpect nvc  x  y\n\
             expect ghdl z\nnote why\nstrict\n",
            true,
        )
        .unwrap();
        let c = &cases[0];
        assert_eq!(c.stage, Some(Stage::Bind));
        assert_eq!((c.defect_path.as_str(), c.defect_line), ("a.vhd", 2));
        assert_eq!(c.sites, [("a.vhd".to_string(), 1)]);
        assert_eq!(c.seeded.as_deref(), Some("end;"));
        assert_eq!((c.fix_line, c.fix.as_deref()), (2, Some("end a;")));
        assert_eq!(c.verdicts[0], ("nvc".into(), Verdict::RejectInitialise));
        assert_eq!(c.expects[0], ("nvc".into(), "x  y".into()));
        assert_eq!(c.notes, ["why"]);
        assert!(c.strict);
        assert_eq!(c.defect_text(), "end;");
        let twin = c.twin().unwrap();
        assert_eq!(twin.files[0].text, "entity a is\nend a;\n");
    }

    #[test]
    fn reports_malformed_lines() {
        for (text, gated, error) in [
            ("stage bind\n", true, "1: line outside a case"),
            ("case a b\n", true, "1: expected case NAME"),
            ("case a\ncase a\n", true, "2: duplicate case"),
            ("case a\nstage parse\n", true, "2: unknown stage"),
            ("case a\nfile work b.vhd\n", true, "2: missing file"),
            ("case a\ndefect a.vhd 0\n", true, "2: bad defect"),
            ("case a\ndefect b.vhd 1\n", true, "2: bad defect"),
            ("case a\nsite a.vhd x\n", true, "2: bad site"),
            ("case a\nfix x y\n", true, "2: bad fix line"),
            ("case a\nreject ghdl initialise\n", true, "2: bad reject"),
            ("case a\naccept vcs\n", true, "2: bad accept"),
            (
                "case a\ncrash nvc\n",
                true,
                "2: a gated case cannot crash a tool",
            ),
            ("case a\nexpect nvc\n", true, "2: empty expect"),
            ("case a\nexpect vcs x\n", true, "2: bad expect"),
            ("case a\nfrob\n", true, "2: unknown keyword"),
            ("case a\nstrict yes\n", true, "2: bad strict"),
            (
                "case a\ntop work a G=\n",
                true,
                "2: malformed generic G=: no value",
            ),
            (
                "case a\ntop work a G=1 G=2\n",
                true,
                "2: duplicate generic G",
            ),
        ] {
            assert_eq!(load_text(text, gated).unwrap_err(), error, "{text:?}");
        }
        assert!(load_text("case a\ncrash nvc\n", false).is_ok());
    }
}
