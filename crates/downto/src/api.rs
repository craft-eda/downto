//! The host-facing project API. No Salsa type crosses this boundary: hosts
//! add, replace and remove files with their logical libraries and receive
//! owned, immutable results that stay valid after later edits.
//!
//! The older single-request binding API ([`crate::Session`]) is separate and
//! unchanged; it will become a shim over these queries.
use crate::base::{FileId, Name};
use crate::db::{Db, Options, Origin, Project, SourceFile, parse};
use crate::index;
use salsa::Setter;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub use crate::base::{Diagnostic, Severity};
pub use crate::index::{Dependency, IndexReport, UnitId, UnitInfo, UnitKind};

/// Executions of query bodies by query name.
pub type Executions = BTreeMap<&'static str, usize>;

#[salsa::db]
#[derive(Clone)]
struct Database {
    storage: salsa::Storage<Self>,
    executions: Arc<Mutex<Executions>>,
}

#[salsa::db]
impl salsa::Database for Database {}

#[salsa::db]
impl Db for Database {
    fn note_execution(&self, query: &'static str) {
        if let Ok(mut counts) = self.executions.lock() {
            *counts.entry(query).or_default() += 1;
        }
    }
}

impl Default for Database {
    fn default() -> Self {
        Self {
            storage: salsa::Storage::builder()
                .ingredient::<SourceFile>()
                .ingredient::<Project>()
                .ingredient::<parse>()
                .ingredient::<index::ast_id_map>()
                .ingredient::<index::file_units>()
                .ingredient::<index::library_units>()
                .ingredient::<index::lookup_unit>()
                .ingredient::<index::secondaries>()
                .ingredient::<index::context_of>()
                .ingredient::<index::report>()
                .build(),
            executions: Arc::default(),
        }
    }
}

/// A set of source files with their logical libraries, analysed on demand
/// and incrementally.
pub struct Session {
    db: Database,
    files: BTreeMap<FileId, SourceFile>,
    project: Project,
}

impl Default for Session {
    fn default() -> Self {
        let db = Database::default();
        let project = Project::new(&db, Arc::from([]), Options::default());
        Self {
            db,
            files: BTreeMap::new(),
            project,
        }
    }
}

impl Session {
    /// Add or replace a file. `path` names it in diagnostics and dumps;
    /// `library` is its logical library, compared ignoring case. Setting an
    /// unchanged field is a no-op.
    pub fn set_file(&mut self, id: FileId, path: &str, library: &str, text: impl Into<Arc<str>>) {
        let text = text.into();
        let library = Name::new(library);
        if let Some(&file) = self.files.get(&id) {
            if *file.text(&self.db) != *text {
                file.set_text(&mut self.db).to(text);
            }
            if *file.path(&self.db) != *path {
                file.set_path(&mut self.db).to(path.into());
            }
            if file.library(&self.db) != library {
                file.set_library(&mut self.db).to(library);
            }
            return;
        }
        let file = SourceFile::new(&self.db, id, path.into(), text, library, Origin::User);
        self.files.insert(id, file);
        self.sync_files();
    }

    /// Remove a file. Unknown ids are ignored.
    pub fn remove_file(&mut self, id: FileId) {
        if self.files.remove(&id).is_some() {
            self.sync_files();
        }
    }

    /// Declare libraries the host will provide later, such as STD and IEEE
    /// before a standard library is bundled. Units missing from them become
    /// external dependencies instead of diagnostics.
    pub fn set_external_libraries(&mut self, libraries: &[&str]) {
        let mut names: Vec<Name> = libraries.iter().map(|l| Name::new(l)).collect();
        names.sort();
        names.dedup();
        let options = Options {
            external_libraries: names,
        };
        if self.project.options(&self.db) != options {
            self.project.set_options(&mut self.db).to(options);
        }
    }

    fn sync_files(&mut self) {
        let files: Arc<[SourceFile]> = self.files.values().copied().collect();
        self.project.set_files(&mut self.db).to(files);
    }

    /// Index every unit: dependencies, analysis order and diagnostics. The
    /// result is shared and immutable.
    pub fn units(&self) -> Arc<IndexReport> {
        index::report(&self.db, self.project)
    }

    /// Query bodies executed since the previous call, by query name. Lets
    /// tests observe incremental reuse.
    pub fn take_executions(&self) -> Executions {
        self.db
            .executions
            .lock()
            .map(|mut counts| std::mem::take(&mut *counts))
            .unwrap_or_default()
    }
}

/// The answer to a unit lookup, without Salsa handles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    Found(UnitId),
    Missing,
    /// The number of units sharing the name.
    Ambiguous(usize),
    WrongKind(UnitKind),
}

impl Session {
    /// Look up a primary unit other than a context declaration by library
    /// and name. A context declaration of that name gives `WrongKind`.
    pub fn lookup(&self, library: &str, name: &str) -> Lookup {
        let answer = index::lookup_unit(
            &self.db,
            self.project,
            Name::new(library),
            index::Expect::Primary,
            Name::new(name),
            None,
        );
        match answer {
            index::UnitLookup::Found(id, _) => Lookup::Found(id),
            index::UnitLookup::Missing => Lookup::Missing,
            index::UnitLookup::Ambiguous(sources) => Lookup::Ambiguous(sources.len()),
            index::UnitLookup::WrongKind(kind) => Lookup::WrongKind(kind),
        }
    }

    /// The architectures and package body of a primary unit, sorted.
    pub fn secondaries(&self, primary: &UnitId) -> Vec<UnitId> {
        index::secondaries(&self.db, self.project, primary.clone()).to_vec()
    }
}
