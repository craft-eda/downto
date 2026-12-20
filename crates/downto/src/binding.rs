//! Design-unit navigation for an unordered set of host-supplied source files.
use crate::{
    Analysis, DeclKind, Declaration, Diagnostic, Name, Session, SourceId, Span, Unit, UnitKind,
};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
mod types;
pub use types::{Base, Candidate, Decision, Expression, Rejection, Resolution, Type};

#[derive(Debug, PartialEq, Eq)]
pub enum InputError {
    UnknownSource(SourceId),
    DuplicateSource(SourceId),
    EmptyLibrary(SourceId),
}

/// Immutable binding result. The retained analyses keep target spans meaningful after edits.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Bindings {
    files: BTreeMap<u32, (String, Arc<Analysis>)>,
    definitions: BTreeMap<(u32, usize), (usize, Span)>,
    /// Typed initializers in source order. Failed overloads retain their candidates.
    pub expressions: Vec<Expression>,
    /// Syntax and binding diagnostics, ordered by source ID and byte position.
    pub diagnostics: Vec<Diagnostic>,
}

impl Bindings {
    pub fn text(&self, source: SourceId) -> Option<&str> {
        self.files.get(&source.0).map(|(_, file)| file.text())
    }
    /// Resolve a byte inside a secondary target, package or member import, or initializer.
    pub fn definition_at(&self, source: SourceId, byte: usize) -> Option<&Span> {
        let (_, (end, target)) = self
            .definitions
            .range((source.0, 0)..=(source.0, byte))
            .next_back()?;
        (byte < *end).then_some(target)
    }
}

#[derive(Hash, PartialEq, Eq)]
enum Key {
    Primary(String, String),
    Architecture(String, String, String),
    Body(String, String),
}
fn key(lib: &str, unit: &Unit) -> Key {
    let name = unit.name.to_ascii_lowercase();
    match unit.kind {
        UnitKind::Entity
        | UnitKind::Package
        | UnitKind::PackageInstance
        | UnitKind::Configuration
        | UnitKind::Context => Key::Primary(lib.to_owned(), name),
        UnitKind::PackageBody => Key::Body(lib.to_owned(), name),
        UnitKind::Architecture => Key::Architecture(
            lib.to_owned(),
            unit.entity
                .as_ref()
                .expect("parsed architecture target")
                .text
                .to_ascii_lowercase(),
            name,
        ),
    }
}

type Index<'a> = HashMap<Key, Vec<&'a Unit>>;
#[derive(Default)]
struct Links {
    definitions: BTreeMap<(u32, usize), (usize, Span)>,
    diagnostics: Vec<Diagnostic>,
}

#[derive(Default)]
struct Scope<'a>(HashMap<String, Vec<&'a Declaration>>);
impl<'a> Scope<'a> {
    fn add(&mut self, decl: &'a Declaration) {
        let group = self
            .0
            .entry(decl.name.text.to_ascii_lowercase())
            .or_default();
        if !group.iter().any(|d| d.name.span == decl.name.span) {
            group.push(decl)
        }
    }
    fn get(&self, name: &Name) -> &[&'a Declaration] {
        self.0
            .get(&name.text.to_ascii_lowercase())
            .map_or(&[], Vec::as_slice)
    }
}

impl Links {
    fn error(&mut self, span: &Span, code: &'static str, message: &'static str) {
        self.diagnostics.push(Diagnostic {
            code,
            message,
            span: span.clone(),
        });
    }
    fn resolve<'a>(
        &mut self,
        index: &Index<'a>,
        library: &str,
        name: &str,
        span: &Span,
        expected: UnitKind,
    ) -> Option<&'a Unit> {
        let candidates = index.get(&Key::Primary(library.to_owned(), name.to_ascii_lowercase()));
        match candidates.map(Vec::as_slice) {
            None | Some([]) => {
                self.error(span, "DT0202", "no matching primary unit in this library")
            }
            Some([unit]) if unit.kind == expected => {
                self.definitions.insert(
                    (span.source.0, span.range.start),
                    (span.range.end, unit.name_span.clone()),
                );
                return Some(unit);
            }
            Some([_]) => self.error(span, "DT0204", "primary unit has the wrong kind"),
            Some(_) => self.error(span, "DT0203", "reference to ambiguous primary unit"),
        }
        None
    }

    fn library(&mut self, work: &str, unit: &Unit, prefix: &Name) -> Option<String> {
        let lib = prefix.text.to_ascii_lowercase();
        if lib == "work" {
            return Some(work.to_owned());
        }
        if lib == "std"
            || unit.libraries.iter().any(|item| {
                item.span.range.start < prefix.span.range.start
                    && item.text.eq_ignore_ascii_case(&lib)
            })
        {
            return Some(lib);
        }
        self.error(&prefix.span, "DT0200", "library is not visible here");
        None
    }
    fn link(&mut self, name: &Name, target: &Declaration) {
        self.definitions.insert(
            (name.span.source.0, name.span.range.start),
            (name.span.range.end, target.name.span.clone()),
        );
    }
    fn bind_unit<'a>(
        &mut self,
        index: &Index<'a>,
        work: &str,
        unit: &'a Unit,
        checker: &mut types::Checker<'a>,
    ) {
        let mut imported = Scope::default();
        for import in &unit.uses {
            let Some(lib) = self.library(work, unit, &import.library) else {
                continue;
            };
            let Some(package) = self.resolve(
                index,
                &lib,
                &import.package.text,
                &import.package.span,
                UnitKind::Package,
            ) else {
                continue;
            };
            if package.name_span == unit.name_span {
                self.error(
                    &import.package.span,
                    "DT0209",
                    "package cannot import itself",
                );
                continue;
            }
            if let Some(member) = &import.member {
                // Resolve the selected name in its package only. Another
                // import may make the unqualified name ambiguous later.
                let mut selected = Scope::default();
                for d in &package.declarations {
                    if d.name.text.eq_ignore_ascii_case(&member.text) {
                        selected.add(d);
                        imported.add(d);
                    }
                }
                match selected.get(member) {
                    [] => self.error(&member.span, "DT0206", "member is not visible here"),
                    [only] => self.link(member, only),
                    many if many
                        .iter()
                        .all(|d| matches!(d.kind, DeclKind::Function { .. })) => {}
                    _ => self.error(&member.span, "DT0207", "ambiguous member"),
                }
            } else {
                for d in &package.declarations {
                    imported.add(d);
                }
            }
        }
        let mut local = Scope::default();
        for d in &unit.declarations {
            checker.collect(self, d, &local, &imported);
            local.add(d);
        }
        if unit.kind == UnitKind::PackageBody {
            self.resolve(index, work, &unit.name, &unit.name_span, UnitKind::Package);
        }
    }
    // Validate the library before grouping architectures. A malformed target
    // must not make a valid local unit appear to have a duplicate.
    fn collect<'a>(&mut self, index: &mut Index<'a>, work: &str, unit: &'a Unit) {
        if let Some(prefix) = &unit.entity_library {
            let Some(lib) = self.library(work, unit, prefix) else {
                return;
            };
            if lib != work {
                self.error(
                    &prefix.span,
                    "DT0205",
                    "architecture and entity must belong to the same library",
                );
                return;
            }
        }
        index.entry(key(work, unit)).or_default().push(unit);
    }
    fn resolve_group(&mut self, index: &Index<'_>, key: &Key, group: &[&Unit]) {
        for unit in group {
            if group.len() > 1 {
                self.error(&unit.name_span, "DT0201", "duplicate design unit");
            }
            if let (Key::Architecture(work, _, _), Some(entity)) = (key, &unit.entity) {
                self.resolve(index, work, &entity.text, &entity.span, UnitKind::Entity);
            }
        }
    }
}

impl Session {
    /// Bind exactly these files. Each ID names one source and one logical library.
    /// Reuse per-file Salsa results and rebuild the cross-file index for this request.
    pub fn bind(&self, sources: &[(SourceId, &str)]) -> Result<Bindings, InputError> {
        let mut files = BTreeMap::new();
        for &(id, library) in sources {
            if library.trim().is_empty() {
                return Err(InputError::EmptyLibrary(id));
            }
            let file = self.analyze(id).ok_or(InputError::UnknownSource(id))?;
            if files
                .insert(id.0, (library.to_ascii_lowercase(), file))
                .is_some()
            {
                return Err(InputError::DuplicateSource(id));
            }
        }
        let mut index = Index::new();
        let mut links = Links::default();
        let mut checker = types::Checker::default();
        for (lib, file) in files.values() {
            links.diagnostics.extend_from_slice(file.diagnostics());
            links.diagnostics.extend_from_slice(file.unsupported());
            // Other unit kinds are indexed but not yet bound.
            for unit in file.units().iter().filter(|u| u.kind.is_bound()) {
                links.collect(&mut index, lib, unit);
            }
        }
        for (lib, file) in files.values() {
            for unit in file.units().iter().filter(|u| u.kind.is_bound()) {
                links.bind_unit(&index, lib, unit, &mut checker);
            }
        }
        for (key, group) in &index {
            links.resolve_group(&index, key, group);
        }
        let expressions = checker.finish(&mut links);
        links
            .diagnostics
            .sort_by_key(|d| (d.span.source.0, d.span.range.start, d.code));
        Ok(Bindings {
            expressions,
            files,
            definitions: links.definitions,
            diagnostics: links.diagnostics,
        })
    }
}

impl Bindings {
    /// Type declaration sites for a rejected result. Built-in integer has no source span.
    pub fn related_types(&self, diagnostic: &Diagnostic) -> Vec<(&'static str, &Span)> {
        if diagnostic.code != "DT0302" {
            return vec![];
        }
        let span = &diagnostic.span;
        let Ok(at) = self
            .expressions
            .binary_search_by_key(&(span.source.0, span.range.start), |e| {
                (e.span.source.0, e.span.range.start)
            })
        else {
            return vec![];
        };
        let expr = &self.expressions[at];
        let mut sites = Vec::new();
        if let Base::Declared(s) = &expr.expected.base {
            sites.push(("expected type declared here", s))
        }
        for c in &expr.candidates {
            if c.rejection == Some(Rejection::Result)
                && let Some(Base::Declared(s)) = &c.result
                && !sites.iter().any(|(_, site)| *site == s)
            {
                sites.push(("candidate result type declared here", s))
            }
        }
        sites
    }
}
