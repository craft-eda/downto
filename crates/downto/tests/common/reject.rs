//! Loader for the reject corpus in `tests/reject`.
//!
//! Every case is a small design with one seeded defect that both pinned
//! reference tools reject. `manifest.txt` records the stage that must
//! diagnose it, its class from `classes.txt`, the defect's file and line and
//! an optional positive twin. A stage gate is one function over
//! [`cases_at`]: run the stage on [`Case::files`], expect a diagnostic on
//! [`Case::defect_range`] and none on the files of [`Case::twin`].
#![allow(dead_code)]
use super::corpus::{File, Top};
use std::path::{Path, PathBuf};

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

pub struct Case {
    pub name: String,
    pub stage: Stage,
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
    /// Replacement for the defect line that yields the positive twin.
    pub fix: Option<String>,
    /// Verdict of each reference tool, in manifest order.
    pub verdicts: Vec<(String, Verdict)>,
    /// Extended regular expression that each rejecting tool's output matches.
    pub expects: Vec<(String, String)>,
    pub notes: Vec<String>,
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

/// Byte range of the 1-based `line` of `text`, without its line terminator.
pub fn line_range(text: &str, line: usize) -> Option<std::ops::Range<usize>> {
    let mut start = 0;
    for (number, content) in text.split_inclusive('\n').enumerate() {
        if number + 1 == line {
            let body = content.trim_end_matches(['\n', '\r']);
            return Some(start..start + body.len());
        }
        start += content.len();
    }
    None
}

/// 1-based line of byte `offset` in `text`.
pub fn line_of(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())].matches('\n').count() + 1
}

pub fn reject_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reject")
}

pub fn classes() -> Vec<Class> {
    let text = std::fs::read_to_string(reject_dir().join("classes.txt")).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let mut words = l.split_whitespace();
            let name = words.next().unwrap().to_string();
            let stage = words.next().and_then(Stage::parse);
            let stage = stage.unwrap_or_else(|| panic!("classes.txt: bad stage in {l}"));
            Class {
                name,
                stage,
                description: words.collect::<Vec<_>>().join(" "),
            }
        })
        .collect()
}

/// The gated cases: both reference tools reject each of them.
pub fn cases() -> Vec<Case> {
    load("manifest.txt")
}

/// Cases on which the reference tools disagree. They are not gated.
pub fn disputed() -> Vec<Case> {
    load("disputed.txt")
}

pub fn cases_at(stage: Stage) -> impl Iterator<Item = Case> {
    cases().into_iter().filter(move |c| c.stage == stage)
}

fn load(manifest: &str) -> Vec<Case> {
    let dir = reject_dir();
    let text = std::fs::read_to_string(dir.join(manifest)).unwrap();
    let mut cases: Vec<Case> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let context = || format!("{manifest}:{}: {line}", number + 1);
        let fields: Vec<&str> = line.split_whitespace().collect();
        if let ["case", name] = fields.as_slice() {
            cases.push(Case {
                name: name.to_string(),
                stage: Stage::Bind,
                class: String::new(),
                files: Vec::new(),
                top: None,
                defect_path: String::new(),
                defect_line: 0,
                sites: Vec::new(),
                seeded: None,
                fix: None,
                verdicts: Vec::new(),
                expects: Vec::new(),
                notes: Vec::new(),
            });
            continue;
        }
        if fields.is_empty() || fields[0].starts_with('#') {
            continue;
        }
        let case = cases
            .last_mut()
            .unwrap_or_else(|| panic!("line outside a case: {}", context()));
        match fields.as_slice() {
            ["stage", stage] => {
                case.stage = Stage::parse(stage).unwrap_or_else(|| panic!("{}", context()))
            }
            ["class", class] => case.class = class.to_string(),
            ["file", library, path] => case.files.push(File {
                library: library.to_string(),
                path: path.to_string(),
                text: std::fs::read_to_string(dir.join(path))
                    .unwrap_or_else(|e| panic!("{}: {e}", context())),
            }),
            ["top", library, unit, generics @ ..] => {
                let generics = generics
                    .iter()
                    .map(|g| {
                        let (n, v) = g.split_once('=').unwrap_or_else(|| panic!("{}", context()));
                        (n.to_string(), v.to_string())
                    })
                    .collect();
                case.top = Some(Top {
                    library: library.to_string(),
                    unit: unit.to_string(),
                    generics,
                });
            }
            ["defect", path, number] => {
                case.defect_path = path.to_string();
                case.defect_line = number.parse().unwrap_or_else(|_| panic!("{}", context()));
            }
            ["site", path, number] => case.sites.push((
                path.to_string(),
                number.parse().unwrap_or_else(|_| panic!("{}", context())),
            )),
            ["fix", number, ..] => {
                let at: usize = number.parse().unwrap_or_else(|_| panic!("{}", context()));
                assert_eq!(
                    at,
                    case.defect_line,
                    "fix must replace the defect line: {}",
                    context()
                );
                let rest = line.strip_prefix("fix ").unwrap();
                case.fix = Some(
                    rest[number.len()..]
                        .strip_prefix(' ')
                        .unwrap_or("")
                        .to_string(),
                );
            }
            ["seeded", ..] => {
                let text = line.strip_prefix("seeded").unwrap();
                case.seeded = Some(text.strip_prefix(' ').unwrap_or(text).to_string());
            }
            ["reject", tool, phase] => {
                let verdict = match *phase {
                    "analyse" => Verdict::RejectAnalyse,
                    "elaborate" => Verdict::RejectElaborate,
                    "initialise" => Verdict::RejectInitialise,
                    _ => panic!("{}", context()),
                };
                case.verdicts.push((tool.to_string(), verdict));
            }
            ["accept", tool] => case.verdicts.push((tool.to_string(), Verdict::Accept)),
            ["crash", tool] => case.verdicts.push((tool.to_string(), Verdict::Crash)),
            ["expect", tool, _, ..] => {
                let rest = line.strip_prefix("expect ").unwrap()[tool.len()..].trim_start();
                case.expects.push((tool.to_string(), rest.to_string()));
            }
            ["note", ..] => case.notes.push(line["note".len()..].trim().to_string()),
            _ => panic!("malformed {}", context()),
        }
    }
    cases
}
