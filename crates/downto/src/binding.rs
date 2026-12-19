//! Design-unit navigation for an unordered set of host-supplied source files.
use crate::{Analysis, Diagnostic, Name, Session, SourceId, Span, Unit, UnitKind};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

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
    /// Syntax and binding diagnostics, ordered by source ID and byte position.
    pub diagnostics: Vec<Diagnostic>,
}

impl Bindings {
    pub fn text(&self, source: SourceId) -> Option<&str> {
        self.files.get(&source.0).map(|(_, file)| file.text())
    }
    /// Resolve a byte inside a secondary unit's target or an imported package name.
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
        UnitKind::Entity | UnitKind::Package => Key::Primary(lib.to_owned(), name),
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

impl Links {
    fn error(&mut self, span: &Span, code: &'static str, message: &'static str) {
        self.diagnostics.push(Diagnostic {
            code,
            message,
            span: span.clone(),
        });
    }
    fn resolve(
        &mut self,
        index: &Index<'_>,
        library: &str,
        name: &str,
        span: &Span,
        expected: UnitKind,
    ) {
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
            }
            Some([_]) => self.error(span, "DT0204", "primary unit has the wrong kind"),
            Some(_) => self.error(span, "DT0203", "reference to ambiguous primary unit"),
        }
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
    fn bind_unit(&mut self, index: &Index<'_>, work: &str, unit: &Unit) {
        for import in &unit.uses {
            if let Some(lib) = self.library(work, unit, &import.library) {
                self.resolve(
                    index,
                    &lib,
                    &import.package.text,
                    &import.package.span,
                    UnitKind::Package,
                );
            }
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
        for (lib, file) in files.values() {
            links.diagnostics.extend_from_slice(file.diagnostics());
            for unit in file.units() {
                links.collect(&mut index, lib, unit);
            }
        }
        for (lib, file) in files.values() {
            for unit in file.units() {
                links.bind_unit(&index, lib, unit);
            }
        }
        for (key, group) in &index {
            links.resolve_group(&index, key, group);
        }
        links
            .diagnostics
            .sort_by_key(|d| (d.span.source.0, d.span.range.start, d.code));
        Ok(Bindings {
            files,
            definitions: links.definitions,
            diagnostics: links.diagnostics,
        })
    }
}
