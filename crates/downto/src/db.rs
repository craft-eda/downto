//! Salsa inputs and the database. Nothing here leaves the crate through the
//! public API; hosts use [`crate::api`].
use crate::base::{FileId, Name};
use crate::parser::parse_tree;
use crate::syntax::{SyntaxKind, SyntaxNode};
use crate::{Diagnostic, Source};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Where a source file came from. Only trusted origins may later receive
/// intrinsic acceleration; the index treats them alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    User,
    /// Bundled with the library, identified by a pinned content hash.
    Bundled(u64),
    HostTrusted,
}

/// Which standard libraries the project contains besides the host's files.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum StdLibraries {
    /// The bundled STD and IEEE sources, as trusted files in libraries `std`
    /// and `ieee`.
    #[default]
    Bundled,
    /// None: the host supplies STD and IEEE itself, if at all.
    None,
}

/// Project-wide options.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Options {
    /// Libraries that the host promises to provide later. Units missing from
    /// them are reported as external dependencies instead of diagnostics.
    pub external_libraries: Vec<Name>,
    pub std: StdLibraries,
    pub intrinsics: Intrinsics,
}

/// Whether static evaluation answers calls of functions of the bundled IEEE
/// packages with intrinsics or runs their bodies.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Intrinsics {
    #[default]
    On,
    /// Every body runs: the reference the intrinsics are tested against.
    Off,
}

/// One design unit of a bundled file, as its manifest lists it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ManifestUnit {
    /// The node kind of the unit: an entity, architecture, package, package
    /// body, package instantiation, configuration or context declaration.
    pub kind: SyntaxKind,
    /// The unit's name; for a package body, its package.
    pub name: Name,
    /// The entity of an architecture, without a library.
    pub entity: Option<Name>,
}

/// One source file and the logical library it is analysed into.
#[salsa::input(debug)]
pub struct SourceFile {
    #[returns(copy)]
    pub id: FileId,
    #[returns(clone)]
    pub path: Arc<str>,
    #[returns(clone)]
    pub text: Arc<str>,
    #[returns(clone)]
    pub library: Name,
    #[returns(copy)]
    pub origin: Origin,
    /// The design units of a bundled file, listed with it so that the index
    /// need not parse the file to learn them; `None` for other files.
    #[returns(clone)]
    pub manifest: Option<Arc<[ManifestUnit]>>,
}

/// The complete set of sources. Files are sorted by [`FileId`].
#[salsa::input(debug)]
pub struct Project {
    #[returns(clone)]
    pub files: Arc<[SourceFile]>,
    #[returns(clone)]
    pub options: Options,
    /// The files a host supplies to static evaluation, by logical name;
    /// read only by evaluation, so changing them re-runs nothing else.
    #[returns(clone)]
    pub virtual_files: VirtualFiles,
    /// Strict mode: report every deviation of the table in
    /// [`crate::base::strict`] as an error. Only the reports read it, so
    /// changing it recomputes no other query.
    #[returns(copy)]
    pub strict: bool,
    /// How many composite types deep a type, and how many deep package
    /// instances declared in each other, may nest for evaluation, elaboration
    /// and the design to follow them: [`MAX_NESTING`] unless the host says
    /// otherwise.
    #[returns(copy)]
    pub max_nesting: u32,
    /// The most units of work one elaboration may take, if the host bounds it
    /// ([`crate::api::Session::set_max_work`]).
    #[returns(copy)]
    pub max_work: Option<u64>,
}

/// The default of [`Project::max_nesting`]. Walking a subtype or a value
/// recurses once per level: this many levels fit a stack of 2 MiB.
pub const MAX_NESTING: u32 = 512;

/// The files a host supplies to static evaluation, by file logical name
/// (LRM 6.4.2.5): the contents of each, one byte per character. Evaluation
/// reads these and never the file system of the machine it runs on.
pub type VirtualFiles = Arc<std::collections::BTreeMap<Arc<str>, Arc<[u8]>>>;

/// Syntax of one file revision. Compared by identity, so every edit counts
/// as a change; offset-free queries above it restore early cutoff.
#[derive(Debug)]
pub struct Parse {
    pub tree: SyntaxNode,
    /// Lexical and syntax diagnostics in source order.
    pub diagnostics: Vec<Diagnostic>,
}

#[salsa::tracked(returns(clone), no_eq)]
pub fn parse(db: &dyn Db, file: SourceFile) -> Arc<Parse> {
    db.note_execution("parse");
    static SHARED: Shared<Arc<Parse>> = OnceLock::new();
    shared(&SHARED, "bundled parse", db, file, || {
        let text = file.text(db);
        let (tree, _, diagnostics) = parse_tree(Source {
            id: file.id(db),
            text: &text,
        });
        Arc::new(Parse { tree, diagnostics })
    })
}

/// Results for bundled files shared by every database of the process.
pub type Shared<T> = SharedBy<(), T>;

/// Results for parts of bundled files, such as one design unit or one body
/// of a file, shared by every database of the process; `K` names the part.
pub type SharedBy<K, T> = OnceLock<Mutex<HashMap<(FileId, u64, K), T>>>;

/// `compute()` for a user file. A bundled file never changes, so its result
/// is computed once per process, keyed by its id and content hash, and
/// shared by every database. Only per-file results that do not depend on
/// other files may be shared. The database that computes it counts it as
/// `what` ([`Db::note_bundled`]).
pub fn shared<T: Clone>(
    store: &'static Shared<T>,
    what: &'static str,
    db: &dyn Db,
    file: SourceFile,
    compute: impl FnOnce() -> T,
) -> T {
    shared_by(store, what, db, file, (), compute)
}

/// [`shared`] for the part `part` of a file: the result is computed once
/// per process for each part of a bundled file. The result may read only
/// the file itself, never another file or a project setting, and must hold
/// no Salsa id, since the ids of one database mean nothing in another.
pub fn shared_by<K: Eq + std::hash::Hash, T: Clone>(
    store: &'static SharedBy<K, T>,
    what: &'static str,
    db: &dyn Db,
    file: SourceFile,
    part: K,
    compute: impl FnOnce() -> T,
) -> T {
    let Origin::Bundled(hash) = file.origin(db) else {
        return compute();
    };
    let key = (file.id(db), hash, part);
    let cache = store.get_or_init(Mutex::default);
    if let Some(value) = cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return value;
    }
    db.note_bundled(what);
    let value = compute();
    // When another database stored a result meanwhile, share that one.
    match cache.lock() {
        Ok(mut cache) => cache.entry(key).or_insert(value).clone(),
        Err(_) => value,
    }
}

#[salsa::db]
pub trait Db: salsa::Database {
    /// Count one execution of a query body, for incremental tests.
    fn note_execution(&self, query: &'static str);
    /// Count `steps` units of work of one kind, such as the candidates a
    /// lookup examines, for tests that pin how work grows with the input.
    fn note_steps(&self, what: &'static str, steps: usize);
    /// Count one result for a bundled file that this database computed
    /// itself rather than took from another database of the process.
    fn note_bundled(&self, what: &'static str);
    /// A number that tells this database, and its clones, from every other
    /// database of the process, for memos kept outside the database.
    fn identity(&self) -> u64 {
        0
    }
}
