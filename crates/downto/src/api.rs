//! The host-facing project API. No Salsa type crosses this boundary: hosts
//! add, replace and remove files with their logical libraries and receive
//! owned, immutable results that stay valid after later edits.
//!
//! The older single-request binding API ([`crate::Session`]) is separate and
//! unchanged; it will become a shim over these queries.
use crate::base::{FileId, Name};
use crate::db::{Db, Options, Origin, Project, SourceFile, parse};
use crate::index::{self, Listing};
use salsa::{Durability, Setter};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

pub use crate::base::{Diagnostic, Severity};
pub use crate::db::StdLibraries;
pub use crate::index::{Dependency, IndexReport, UnitId, UnitInfo, UnitKind};

/// The first file id reserved for bundled files. Host ids must be below it.
pub const FIRST_BUNDLED_FILE: FileId = crate::SourceId(0xFFFF_FF00);

/// One bundled standard library file: library, virtual path, text and
/// content hash.
struct BundledFile {
    library: &'static str,
    path: Arc<str>,
    text: Arc<str>,
    hash: u64,
}

/// The bundled STD and IEEE files in analysis order, shared by every
/// session of the process. Paths are virtual: `<std>/standard.vhd`,
/// `<ieee>/numeric_std-body.vhdl`.
fn bundled_files() -> &'static [BundledFile] {
    static FILES: OnceLock<Vec<BundledFile>> = OnceLock::new();
    FILES.get_or_init(|| {
        downto_stdlib::std_2008()
            .iter()
            .chain(downto_stdlib::ieee_2008())
            .map(|source| {
                let name = source.path.rsplit('/').next().unwrap_or(source.path);
                BundledFile {
                    library: source.library,
                    path: format!("<{}>/{name}", source.library).into(),
                    text: source.text.into(),
                    hash: downto_stdlib::content_hash(source.text),
                }
            })
            .collect()
    })
}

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
///
/// By default the project also holds the bundled STD and IEEE sources as
/// trusted files with ids from [`FIRST_BUNDLED_FILE`]; see
/// [`Session::set_std`].
pub struct Session {
    db: Database,
    files: BTreeMap<FileId, SourceFile>,
    bundled: Vec<SourceFile>,
    project: Project,
}

impl Default for Session {
    fn default() -> Self {
        let db = Database::default();
        let bundled: Vec<SourceFile> = bundled_files()
            .iter()
            .enumerate()
            .map(|(i, file)| {
                SourceFile::builder(
                    crate::SourceId(FIRST_BUNDLED_FILE.0 + i as u32),
                    file.path.clone(),
                    file.text.clone(),
                    Name::new(file.library),
                    Origin::Bundled(file.hash),
                )
                .durability(Durability::HIGH)
                .new(&db)
            })
            .collect();
        let project = Project::new(&db, bundled.iter().copied().collect(), Options::default());
        Self {
            db,
            files: BTreeMap::new(),
            bundled,
            project,
        }
    }
}

impl Session {
    /// Add or replace a file. `path` names it in diagnostics and dumps;
    /// `library` is its logical library, compared ignoring case. Setting an
    /// unchanged field is a no-op.
    ///
    /// # Panics
    ///
    /// If `id` is not below [`FIRST_BUNDLED_FILE`].
    pub fn set_file(&mut self, id: FileId, path: &str, library: &str, text: impl Into<Arc<str>>) {
        assert!(
            id < FIRST_BUNDLED_FILE,
            "file id {} is reserved for bundled files",
            id.0
        );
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

    /// Declare libraries the host will provide later. Units missing from
    /// them become external dependencies instead of diagnostics. STD and
    /// IEEE are never external while the bundled standard libraries are in
    /// the project.
    pub fn set_external_libraries(&mut self, libraries: &[&str]) {
        let mut names: Vec<Name> = libraries.iter().map(|l| Name::new(l)).collect();
        names.sort();
        names.dedup();
        let options = Options {
            external_libraries: names,
            ..self.project.options(&self.db)
        };
        if self.project.options(&self.db) != options {
            self.project.set_options(&mut self.db).to(options);
        }
    }

    /// Choose the standard libraries: the bundled STD and IEEE (the default)
    /// or none, leaving STD and IEEE to the host.
    pub fn set_std(&mut self, std: StdLibraries) {
        let options = Options {
            std,
            ..self.project.options(&self.db)
        };
        if self.project.options(&self.db) != options {
            self.project.set_options(&mut self.db).to(options);
            self.sync_files();
        }
    }

    fn sync_files(&mut self) {
        let bundled: &[SourceFile] = match self.project.options(&self.db).std {
            StdLibraries::Bundled => &self.bundled,
            StdLibraries::None => &[],
        };
        let files: Arc<[SourceFile]> = self.files.values().chain(bundled).copied().collect();
        self.project.set_files(&mut self.db).to(files);
    }

    /// The path of a host file, or of a bundled file while the bundled
    /// standard libraries are in the project.
    pub fn path(&self, id: FileId) -> Option<Arc<str>> {
        let file = match self.files.get(&id) {
            Some(file) => *file,
            None if self.project.options(&self.db).std == StdLibraries::Bundled => *self
                .bundled
                .get(id.0.checked_sub(FIRST_BUNDLED_FILE.0)? as usize)?,
            None => return None,
        };
        Some(file.path(&self.db))
    }

    /// Index the host's units: dependencies, analysis order and diagnostics.
    /// Bundled units they reach are named in [`IndexReport::bundled`]. The
    /// result is shared and immutable.
    pub fn units(&self) -> Arc<IndexReport> {
        index::report(&self.db, self.project, Listing::Host)
    }

    /// Like [`Session::units`], but listing every bundled unit in full too.
    pub fn all_units(&self) -> Arc<IndexReport> {
        index::report(&self.db, self.project, Listing::All)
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
