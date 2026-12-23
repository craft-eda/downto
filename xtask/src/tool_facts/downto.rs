//! downto's own facts of a corpus top, elaborated in process, in the fact
//! form of [`super::facts`].
//!
//! The design's files are given in manifest order, which is the order in
//! which the tools analyse them, so an entity instantiated without an
//! architecture takes the one that comes last in that order (LRM 7.3.3).
//! downto prints `pending PATH KIND` for a construct it does not elaborate:
//! a configuration instance or root, or a generate statement whose range,
//! condition or expression has no known value. Those paths are returned
//! apart, and every fact of a tool at or under one of them is left out of
//! the comparison and counted as pending.
use super::facts::{Facts, Kind, find_outside};
use crate::conform::wrapper::strip_comments;
use downto::SourceId;
use downto::api::{ArchDefault, ElabRequest, Session, UnitKind};
use downto_testdata::corpus::{Design, Top};

/// downto's elaboration of one top.
pub struct Ours {
    pub facts: Facts,
    /// The paths of the pending constructs.
    pub pending: Vec<String>,
    /// The number of error diagnostics.
    pub errors: usize,
    /// The entities, architectures and configurations of the design.
    pub units: Vec<Unit>,
}

/// The text of one design unit, for the wrapper pass.
#[derive(Debug, Clone)]
pub struct Unit {
    pub library: String,
    pub kind: UnitKind,
    /// The unit's name; the entity's for an architecture.
    pub name: String,
    /// The architecture's name.
    pub secondary: Option<String>,
    /// The entity a configuration configures: library and name.
    pub target: Option<(String, String)>,
    /// The context clause before the unit, comments removed.
    pub context: String,
    /// The unit from its first reserved word, comments removed.
    pub text: String,
}

/// The facts of `top`, its pending constructs and errors, and the units of
/// the design.
pub fn facts(design: &Design, top: &Top) -> Result<Ours, String> {
    let mut session = Session::default();
    for (i, file) in design.files.iter().enumerate() {
        session.set_file(
            SourceId(i as u32),
            &file.path,
            &file.library,
            file.text.as_str(),
        );
    }
    let mut req = ElabRequest::new(&top.library, &top.unit);
    req.generics = top.generics.clone();
    req.arch_default = ArchDefault::LastInFileOrder;
    let report = session.elab(&req)?;
    let errors = report
        .diagnostics
        .iter()
        .filter(|(_, d)| d.severity == downto::api::Severity::Error)
        .count();
    let mut facts = Facts::default();
    let mut pending = Vec::new();
    for line in &report.facts {
        let Some((word, path, name, value)) = fields(line) else {
            continue;
        };
        let kind = match word {
            "scope" => Kind::Scope,
            "instance" => Kind::Instance,
            "alternative" => Kind::Alternative,
            "generic" => Kind::Generic,
            "port" => Kind::Port,
            "signal" => Kind::Signal,
            "bounds" => Kind::Bounds,
            "pending" => {
                pending.push(path.to_owned());
                continue;
            }
            _ => continue,
        };
        // `signal PATH NAME` has a name and no value.
        let (name, value) = if kind == Kind::Signal {
            (value, "")
        } else {
            (name, value)
        };
        facts.add(kind, path, name, value);
    }
    Ok(Ours {
        facts,
        pending,
        errors,
        units: units(&session, design),
    })
}

/// `(word, path, name, value)` of a fact line, split at the first three
/// spaces outside extended identifiers, which may hold spaces; a line with
/// two fields after the path has a name and a value, with one a value only.
fn fields(line: &str) -> Option<(&str, &str, &str, &str)> {
    let mut rest = line;
    let mut parts = Vec::new();
    while parts.len() < 3 {
        match find_outside(rest, ' ') {
            Some(i) => {
                parts.push(&rest[..i]);
                rest = &rest[i + 1..];
            }
            None => break,
        }
    }
    parts.push(rest);
    match parts.as_slice() {
        [w, p] => Some((w, p, "", "")),
        [w, p, v] => Some((w, p, "", v)),
        [w, p, n, v] => Some((w, p, n, v)),
        _ => None,
    }
}

/// The entities, architectures and configurations of the design, each with
/// the context clause that precedes it: the text between the end of the
/// unit before it in its file, or the start of the file, and its first
/// reserved word.
fn units(session: &Session, design: &Design) -> Vec<Unit> {
    let index = session.units();
    let mut out = Vec::new();
    for u in index.units.iter().filter(|u| !u.bundled) {
        let Some(file) = design.files.get(u.file.0 as usize) else {
            continue;
        };
        let text = file.text.as_str();
        let start = index
            .units
            .iter()
            .filter(|v| v.file == u.file && v.range.end <= u.range.start)
            .map(|v| v.range.end)
            .max()
            .unwrap_or(0);
        let (Some(context), Some(body)) =
            (text.get(start..u.range.start), text.get(u.range.clone()))
        else {
            continue;
        };
        if !matches!(
            u.id.kind,
            UnitKind::Entity | UnitKind::Architecture | UnitKind::Configuration
        ) {
            continue;
        }
        out.push(Unit {
            library: u.id.library.as_str().to_string(),
            kind: u.id.kind,
            name: u.id.primary.as_str().to_string(),
            secondary: u.id.secondary.as_ref().map(|s| s.as_str().to_string()),
            target: u.target.as_ref().map(|t| {
                (
                    t.library.as_str().to_string(),
                    t.primary.as_str().to_string(),
                )
            }),
            context: strip_comments(context),
            text: strip_comments(body),
        });
    }
    out
}

/// Whether `path` is a pending construct or lies under one. A pending root
/// is a configuration, whose path names the configuration rather than the
/// entity it configures: every path lies under it.
pub fn under(pending: &[String], path: &str) -> bool {
    pending.iter().any(|p| {
        !p.get(1..).unwrap_or("").contains(':')
            || path == p
            || path
                .strip_prefix(p.as_str())
                .is_some_and(|r| r.starts_with(':') || r.starts_with('('))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Extended identifiers may hold spaces (corpus design lexical_zoo).
    #[test]
    fn fact_lines_split_outside_extended_identifiers() {
        assert_eq!(fields("scope :t"), Some(("scope", ":t", "", "")));
        assert_eq!(
            fields("instance :t:u leaf(rtl)"),
            Some(("instance", ":t:u", "", "leaf(rtl)"))
        );
        assert_eq!(
            fields("port :periph \\bus we\\ in"),
            Some(("port", ":periph", "\\bus we\\", "in"))
        );
        assert_eq!(
            fields("bounds :t:\\a b\\ s (0 to 1)(3 downto 0)"),
            Some(("bounds", ":t:\\a b\\", "s", "(0 to 1)(3 downto 0)"))
        );
        assert_eq!(
            fields("generic :t d 5000 fs"),
            Some(("generic", ":t", "d", "5000 fs"))
        );
        assert_eq!(fields("scope"), None);
    }
}
