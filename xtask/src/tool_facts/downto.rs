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
use super::facts::{Facts, Kind};
use downto::SourceId;
use downto::api::{ArchDefault, ElabRequest, Session};
use downto_testdata::corpus::{Design, Top};

/// The facts of `top`, the paths of the pending constructs, and the number
/// of error diagnostics.
pub fn facts(design: &Design, top: &Top) -> Result<(Facts, Vec<String>, usize), String> {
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
        let mut fields = line.splitn(4, ' ');
        let (Some(word), Some(path)) = (fields.next(), fields.next()) else {
            continue;
        };
        let rest: Vec<&str> = fields.collect();
        let (name, value) = match rest.as_slice() {
            [] => ("", ""),
            [a] => ("", *a),
            [a, b] => (*a, *b),
            _ => continue,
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
    Ok((facts, pending, errors))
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
