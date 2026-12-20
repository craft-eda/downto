//! Loader for the reference-validated VHDL-2008 corpus.
//!
//! `manifest.txt` lists each design's sources in analysis order with their
//! logical libraries, the units to elaborate and, optionally, the reference
//! tools that validate it:
//!
//! ```text
//! design NAME                     starts a design; names are unique
//! file LIBRARY PATH               source analysed into LIBRARY, in order
//! top LIBRARY UNIT [G=VALUE ...]  entity or configuration to elaborate
//! tools TOOL ...                  reference tools that validate the design
//! ```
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Design {
    pub name: String,
    pub files: Vec<File>,
    pub tops: Vec<Top>,
    /// Reference tools that accept the design; all of [`TOOLS`] by default.
    pub tools: Vec<String>,
    /// The `file` and `top` lines in manifest order.
    pub steps: Vec<Step>,
}

impl Design {
    pub fn files_in<'a>(&'a self, library: &'a str) -> impl Iterator<Item = &'a File> + 'a {
        self.files
            .iter()
            .filter(move |f| f.library.eq_ignore_ascii_case(library))
    }
}

/// Loads `manifest`, whose file paths are relative to `dir`.
pub fn load(manifest: &Path, dir: &Path) -> Result<Vec<Design>, ManifestError> {
    let text = read_manifest(manifest)?;
    let lines = Lines { manifest };
    let mut designs: Vec<Design> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let bad = |message: &str| lines.error(number, message, line);
        let fields: Vec<&str> = line.split_whitespace().collect();
        let Some(kind) = fields.first() else { continue };
        if kind.starts_with('#') {
            continue;
        }
        if !matches!(*kind, "design" | "file" | "top" | "tools") {
            return Err(bad("unknown keyword"));
        }
        if *kind == "design" {
            let ["design", name] = fields.as_slice() else {
                return Err(bad("expected design NAME"));
            };
            if designs.iter().any(|d| d.name == *name) {
                return Err(bad("duplicate design"));
            }
            designs.push(Design {
                name: name.to_string(),
                files: Vec::new(),
                tops: Vec::new(),
                tools: TOOLS.map(str::to_string).to_vec(),
                steps: Vec::new(),
            });
            continue;
        }
        let Some(design) = designs.last_mut() else {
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
            ["top", library, unit, rest @ ..] => {
                let generics = generics(rest).ok_or_else(|| bad("malformed generic"))?;
                design.steps.push(Step::Top(design.tops.len()));
                design.tops.push(Top {
                    library: library.to_string(),
                    unit: unit.to_string(),
                    generics,
                });
            }
            ["top", ..] => return Err(bad("missing unit")),
            ["tools", tools @ ..] => {
                if let Some(t) = tools.iter().find(|t| !TOOLS.contains(t)) {
                    return Err(bad(&format!("unknown tool {t}")));
                }
                design.tools = tools.iter().map(|t| t.to_string()).collect();
            }
            _ => unreachable!("keyword checked above"),
        }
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
            "# c\ndesign d\nfile work a.vhd\ntop work a G=1\nfile lib a.vhd\ntools nvc\n",
        )
        .unwrap();
        let d = &designs[0];
        assert_eq!(d.steps, [Step::File(0), Step::Top(0), Step::File(1)]);
        assert_eq!(d.tops[0].generics, [("G".into(), "1".into())]);
        assert_eq!(d.tools, ["nvc"]);
    }

    #[test]
    fn reports_malformed_lines() {
        for (text, error) in [
            ("file work a.vhd\n", "1: line outside a design"),
            ("design d\ndesign d\n", "2: duplicate design"),
            ("design\n", "1: expected design NAME"),
            ("design d\nfile work b.vhd\n", "2: missing file"),
            ("design d\ntop work\n", "2: missing unit"),
            ("design d\ntools vcs\n", "2: unknown tool vcs"),
            ("design d\ntools\n", "2: missing field"),
            ("design d\nfrob\n", "2: unknown keyword"),
        ] {
            assert_eq!(load_text(text).unwrap_err(), error, "{text:?}");
        }
    }
}
