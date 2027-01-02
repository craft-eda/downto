//! The host-facing project API. No Salsa type crosses this boundary: hosts
//! add, replace and remove files with their logical libraries and receive
//! owned, immutable results that stay valid after later edits.
//!
//! The older single-request binding API ([`crate::Session`]) is separate and
//! unchanged; it will become a shim over these queries.
use crate::base::{FileId, Name, Span};
use crate::db::{Db, ManifestUnit, Options, Origin, Project, SourceFile, VirtualFiles, parse};
use crate::hir;
pub use crate::hir::{BodyKind, HirBody, HirReport, HirUnit};
use crate::index::{self, Listing};
use crate::resolve;
use crate::ty;
use salsa::{Durability, Setter};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub use crate::base::{Diagnostic, Severity};
pub use crate::db::{Intrinsics, StdLibraries};
pub use crate::index::{Dependency, IndexReport, UnitId, UnitInfo, UnitKind};

/// The first file id reserved for bundled files. Host ids must be below it.
pub const FIRST_BUNDLED_FILE: FileId = crate::SourceId(0xFFFF_FF00);

/// One bundled standard library file: library, virtual path, text, content
/// hash and the design units it declares.
struct BundledFile {
    library: &'static str,
    path: Arc<str>,
    text: Arc<str>,
    hash: u64,
    units: Arc<[ManifestUnit]>,
}

fn manifest_unit(unit: &downto_stdlib::DesignUnit) -> ManifestUnit {
    use crate::syntax::SyntaxKind as K;
    use downto_stdlib::UnitKind;
    ManifestUnit {
        kind: match unit.kind {
            UnitKind::Entity => K::EntityDeclaration,
            UnitKind::Architecture => K::ArchitectureBody,
            UnitKind::Package => K::PackageDeclaration,
            UnitKind::PackageBody => K::PackageBody,
            UnitKind::PackageInstance => K::PackageInstantiation,
            UnitKind::Configuration => K::ConfigurationDeclaration,
            UnitKind::Context => K::ContextDeclaration,
        },
        name: Name::new(unit.name),
        entity: unit.entity.map(Name::new),
    }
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
            .chain(downto_stdlib::ieee_contexts_2008())
            .map(|source| {
                let name = source.path.rsplit('/').next().unwrap_or(source.path);
                BundledFile {
                    library: source.library,
                    path: format!("<{}>/{name}", source.library).into(),
                    text: source.text.into(),
                    hash: downto_stdlib::content_hash(source.text),
                    units: source.units.iter().map(manifest_unit).collect(),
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
    steps: Arc<Mutex<Executions>>,
    /// Results for bundled files this database computed itself, by kind.
    bundled: Arc<Mutex<Executions>>,
    /// Whether steps are counted: off unless a test asks, so that counting
    /// costs one relaxed load otherwise.
    counting: Arc<AtomicBool>,
    /// Distinguishes this database, and its clones, from every other of
    /// the process.
    identity: u64,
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
    fn note_bundled(&self, what: &'static str) {
        if let Ok(mut counts) = self.bundled.lock() {
            *counts.entry(what).or_default() += 1;
        }
    }
    fn note_steps(&self, what: &'static str, steps: usize) {
        if !self.counting.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(mut counts) = self.steps.lock() {
            *counts.entry(what).or_default() += steps;
        }
    }
    fn identity(&self) -> u64 {
        self.identity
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
                .ingredient::<index::structure>()
                .ingredient::<hir::lower_unit_query>()
                .ingredient::<hir::item_tree_query>()
                .ingredient::<hir::decl_exprs_query>()
                .ingredient::<hir::processes_query>()
                .ingredient::<hir::bodies_query>()
                .ingredient::<hir::lower_body_query>()
                .ingredient::<hir::body_query>()
                .ingredient::<hir::body_scope_query>()
                .ingredient::<resolve::table_query>()
                .ingredient::<resolve::exports_query>()
                .ingredient::<resolve::exported_query>()
                .ingredient::<resolve::generic_unit_query>()
                .ingredient::<resolve::export_source_query>()
                .ingredient::<resolve::header_package_query>()
                .ingredient::<resolve::block_maps_query>()
                .ingredient::<resolve::mapped_package_query>()
                .ingredient::<resolve::holding_cycles_query>()
                .ingredient::<resolve::region_imports_query>()
                .ingredient::<resolve::resolve_name_at_query>()
                .ingredient::<resolve::text_name_query>()
                .ingredient::<resolve::alias_members_query>()
                .ingredient::<resolve::imported_query>()
                .ingredient::<resolve::alias_index_query>()
                .ingredient::<resolve::providers_index_query>()
                .ingredient::<resolve::providers_query>()
                .ingredient::<resolve::decl_kind_query>()
                .ingredient::<hir::spec_tokens_query>()
                .ingredient::<resolve::instantiated_query>()
                .ingredient::<resolve::instantiations_query>()
                .ingredient::<resolve::subtype_mark_query>()
                .ingredient::<resolve::named_packages_query>()
                .ingredient::<resolve::naming_cycles_query>()
                .ingredient::<resolve::cycle_peers_query>()
                .ingredient::<resolve::instantiated_packages_query>()
                .ingredient::<resolve::instance_cycles_query>()
                .ingredient::<resolve::resolve_unit_query>()
                .ingredient::<resolve::resolve_body_query>()
                .ingredient::<resolve::alias_attribute_specs_query>()
                .ingredient::<resolve::unit_report_query>()
                .ingredient::<ty::lang_items_query>()
                .ingredient::<ty::arena_index_query>()
                .ingredient::<ty::arena_types_query>()
                .ingredient::<ty::decl_type_query>()
                .ingredient::<ty::alias_operation_query>()
                .ingredient::<ty::operator_signature_query>()
                .ingredient::<ty::instance_types_query>()
                .ingredient::<ty::implicit_ops_query>()
                .ingredient::<ty::hide_by_profile_query>()
                .ingredient::<ty::narrowed_query>()
                .ingredient::<ty::unit_bind_report_query>()
                .ingredient::<crate::infer::infer_arena_query>()
                .ingredient::<crate::infer::names_foreign_query>()
                .ingredient::<crate::infer::static_rules_query>()
                .ingredient::<crate::infer::alias_targets_query>()
                .ingredient::<crate::infer::alias_query>()
                .ingredient::<crate::infer::alias_res_query>()
                .ingredient::<crate::infer::procedure_body_query>()
                .ingredient::<crate::infer::effects_query>()
                .ingredient::<crate::infer::calls_query>()
                .ingredient::<crate::infer::own_effects_query>()
                .ingredient::<crate::infer::recursions_query>()
                .ingredient::<crate::infer::call_rules_query>()
                .ingredient::<crate::infer::stat_decl_query>()
                .ingredient::<crate::infer::instance_static_query>()
                .ingredient::<crate::infer::stat_res_query>()
                .ingredient::<crate::infer::stat_cycles_query>()
                .ingredient::<crate::infer::stat_decl_lit_query>()
                .ingredient::<crate::infer::stat_decl_step_query>()
                .ingredient::<crate::infer::stat_decl_ext_query>()
                .ingredient::<crate::infer::stat_decl_followed_query>()
                .ingredient::<crate::infer::stat_decl_shared_query>()
                .ingredient::<crate::infer::specified_query>()
                .ingredient::<crate::infer::attribute_value_query>()
                .ingredient::<crate::infer::strict_static_query>()
                .ingredient::<crate::ir::subprogram_body_query>()
                .ingredient::<crate::ir::full_constants_query>()
                .ingredient::<crate::resolve::package_bodies_in_query>()
                .ingredient::<crate::resolve::completing_bodies_query>()
                .ingredient::<crate::resolve::declared_generics_query>()
                .ingredient::<crate::ir::ir_body_query>()
                .ingredient::<crate::eval::arena_values_query>()
                .ingredient::<crate::eval::real_literals_query>()
                .ingredient::<crate::eval::instance_info_query>()
                .ingredient::<crate::eval::within_query>()
                .ingredient::<crate::eval::held_instances_query>()
                .ingredient::<crate::eval::generic_depths_query>()
                .ingredient::<crate::eval::leads_to_query>()
                .ingredient::<crate::eval::instance_values_query>()
                .ingredient::<crate::eval::held_query>()
                .ingredient::<crate::eval::generated_processes_query>()
                .ingredient::<crate::eval::statement_issues_query>()
                .ingredient::<crate::eval::alias_issues_query>()
                .ingredient::<crate::eval::dead_query>()
                .ingredient::<crate::eval::arena_names_query>()
                .ingredient::<crate::eval::arena_externals_query>()
                .ingredient::<crate::eval::project_externals_query>()
                .ingredient::<crate::eval::deferred_full_query>()
                .ingredient::<crate::eval::library_instance_query>()
                .ingredient::<crate::eval::decl_alone_query>()
                .ingredient::<crate::eval::library_instances_query>()
                .ingredient::<crate::elab::elab_block_query>()
                .ingredient::<crate::elab::configuration_rejected_query>()
                .ingredient::<crate::elab::shapes_query>()
                .ingredient::<crate::elab::process_shape_query>()
                .ingredient::<crate::elab::reads_query>()
                .ingredient::<crate::validate::body_calls_query>()
                .ingredient::<crate::validate::package_calls_query>()
                .ingredient::<crate::validate::all_calls_query>()
                .ingredient::<crate::validate::readers_query>()
                .ingredient::<crate::elab::left_out_query>()
                .ingredient::<crate::elab::unit_query>()
                .ingredient::<crate::elab::file_report_query>()
                .ingredient::<crate::elab::reached_query>()
                .ingredient::<crate::validate::unit_diagnostics_query>()
                .ingredient::<crate::validate::unit_links_query>()
                .ingredient::<crate::validate::unit_cycle_notes_query>()
                .ingredient::<crate::validate::project_cycles>()
                .ingredient::<crate::validate::shared_paths>()
                .ingredient::<crate::validate::file_links_query>()
                .ingredient::<crate::validate::cycle_notes>()
                .ingredient::<crate::validate::file_diagnostics_query>()
                .ingredient::<crate::elab::external_sites_query>()
                .ingredient::<crate::elab::external_packages_query>()
                .ingredient::<crate::elab::deferred_constants_query>()
                .ingredient::<crate::elab::unit_packages_query>()
                .ingredient::<crate::elab::package_bodies_query>()
                .ingredient::<crate::design::design_unit_query>()
                .ingredient::<crate::nav::unit_marks_query>()
                .ingredient::<crate::nav::file_marks_query>()
                .ingredient::<crate::nav::file_symbols_query>()
                .build(),
            executions: Arc::default(),
            steps: Arc::default(),
            bundled: Arc::default(),
            counting: Arc::default(),
            identity: {
                static NEXT: AtomicU64 = AtomicU64::new(1);
                NEXT.fetch_add(1, Ordering::Relaxed)
            },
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
                    Some(file.units.clone()),
                )
                .durability(Durability::HIGH)
                .new(&db)
            })
            .collect();
        // The project changes rarely: queries that read it and only files
        // that did not change are verified without walking their inputs.
        let project = Project::builder(
            bundled.iter().copied().collect(),
            Options::default(),
            VirtualFiles::default(),
            false,
            crate::db::MAX_NESTING,
            None,
        )
        .durability(Durability::MEDIUM)
        .new(&db);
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
                // A file edited once is likely to be edited again.
                file.set_text(&mut self.db)
                    .with_durability(Durability::LOW)
                    .to(text);
            }
            if *file.path(&self.db) != *path {
                file.set_path(&mut self.db).to(path.into());
            }
            if file.library(&self.db) != library {
                file.set_library(&mut self.db).to(library);
            }
            return;
        }
        let file = SourceFile::new(&self.db, id, path.into(), text, library, Origin::User, None);
        self.files.insert(id, file);
        self.sync_files();
    }

    /// [`Session::set_file`] for a file not expected to change soon, such as
    /// one read from disk. Analysing again after an edit of other files
    /// then verifies what depends on this file alone without walking its
    /// queries. Results are the same either way; editing it later with
    /// [`Session::set_file`] makes it an ordinary file again.
    pub fn set_file_stable(
        &mut self,
        id: FileId,
        path: &str,
        library: &str,
        text: impl Into<Arc<str>>,
    ) {
        if self.files.contains_key(&id) {
            return self.set_file(id, path, library, text);
        }
        assert!(
            id < FIRST_BUNDLED_FILE,
            "file id {} is reserved for bundled files",
            id.0
        );
        let file = SourceFile::builder(
            id,
            path.into(),
            text.into(),
            Name::new(library),
            Origin::User,
            None,
        )
        .durability(Durability::MEDIUM)
        .new(&self.db);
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

    /// Turn intrinsics on (the default) or off. With intrinsics off, static
    /// evaluation runs the bodies of the functions of the bundled IEEE
    /// packages instead; values and diagnostics are the same.
    pub fn set_intrinsics(&mut self, intrinsics: Intrinsics) {
        let options = Options {
            intrinsics,
            ..self.project.options(&self.db)
        };
        if self.project.options(&self.db) != options {
            self.project.set_options(&mut self.db).to(options);
        }
    }

    /// Supply a file to static evaluation under the file logical name
    /// `name` (LRM 6.4.2.5), or with `None` withdraw it. Evaluation reads
    /// only the files supplied here, never the file system; a call that
    /// opens any other file for reading is left unevaluated. None are
    /// supplied by default.
    pub fn set_virtual_file(&mut self, name: &str, contents: Option<Arc<[u8]>>) {
        let mut files = (*self.project.virtual_files(&self.db)).clone();
        let changed = match contents {
            Some(c) => files.insert(name.into(), c.clone()).as_ref() != Some(&c),
            None => files.remove(name).is_some(),
        };
        if changed {
            self.project
                .set_virtual_files(&mut self.db)
                .to(VirtualFiles::new(files));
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

    /// Choose strict mode (decision 0033): every deviation from the literal
    /// text that the table of [`crate::base::strict::TABLE`] lists is then
    /// reported as an error with its code; outside strict mode each is
    /// accepted silently or reported as a warning, as its row says. The
    /// mode only adds diagnostics or raises warnings of the table to
    /// errors: types, values, resolutions and the other facts are the same
    /// in both modes, and changing it recomputes no query but the reports.
    pub fn set_strict(&mut self, strict: bool) {
        if self.project.strict(&self.db) != strict {
            self.project.set_strict(&mut self.db).to(strict);
        }
    }

    /// Whether strict mode is on.
    pub fn strict(&self) -> bool {
        self.project.strict(&self.db)
    }

    /// Choose how deep types and package instances may nest; the default is
    /// 512. A record or array type of scalar elements is one level, and one
    /// with elements of that type two. A type nested more deeply is typed as
    /// any other, but evaluation gives it and its objects no value and warns
    /// once, at the first type past the limit (DT0408). Package instances
    /// each declared in the package of the one before, which wait for values
    /// of the hierarchy, are elaborated this many deep; past it the outermost
    /// has the warning DT0408 and they have the values static evaluation
    /// gives. A unit of the design has an unknown (DT0600) in the place of
    /// what instances nested more deeply declare. The stack these stages need
    /// grows with this limit, not with the input: the default fits a stack of
    /// 2 MiB.
    pub fn set_max_nesting(&mut self, levels: u32) {
        if self.project.max_nesting(&self.db) != levels {
            self.project.set_max_nesting(&mut self.db).to(levels);
        }
    }

    /// Choose how much work one elaboration may take, that of
    /// [`Session::elab`] or [`Session::design`]; none, the default, leaves it
    /// open. Each step of an interpreted call, each array element evaluation
    /// creates or an operator reads, and each declaration, statement,
    /// generated block and package instance elaborated is one unit, counted for
    /// every instance of the hierarchy, also where equal instances share their
    /// elaboration.
    /// [`ElabMetrics::work`] says how many an elaboration took.
    ///
    /// An elaboration that takes more elaborates nothing of the hierarchy and
    /// has the error DT0471, once; one that takes as many or fewer gives what
    /// it gives without a limit. The units executed to find the limit passed
    /// are at most twice the limit, or one limit for each instance on the
    /// longest path of the hierarchy and one more where instances read objects
    /// of instances below through external names.
    ///
    /// The count is that of the elaboration done from nothing: neither the
    /// results the session holds nor earlier requests change it. The analysis
    /// of the sources before elaboration, static evaluation, and what the
    /// design stage adds are not counted.
    pub fn set_max_work(&mut self, units: Option<u64>) {
        if self.project.max_work(&self.db) != units {
            self.project.set_max_work(&mut self.db).to(units);
        }
    }

    /// Give the deviations of a report the severity of the session's mode.
    fn mode(&self, lists: &mut [&mut Vec<(Arc<str>, Diagnostic)>]) {
        let strict = self.strict();
        for list in lists {
            crate::base::strict::apply(list, strict);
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

    /// Start counting units of work for [`Session::take_steps`]. Counting
    /// is off by default.
    pub fn count_steps(&self) {
        self.db.counting.store(true, Ordering::Relaxed);
    }

    /// Units of work counted since the previous call, by kind, such as the
    /// candidates lookups examined, while counting is on. Lets tests observe
    /// how work grows with the input.
    pub fn take_steps(&self) -> Executions {
        self.db
            .steps
            .lock()
            .map(|mut counts| std::mem::take(&mut *counts))
            .unwrap_or_default()
    }

    /// The results for bundled files that this session computed itself since
    /// the previous call, by kind, such as `bundled parse` or `bundled unit
    /// lowering`. Every session of a process shares these results, so a
    /// session computes only those no session of the process computed before.
    pub fn take_bundled_computations(&self) -> Executions {
        self.db
            .bundled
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

impl Session {
    /// Lower every indexed design unit and all of its bodies.
    pub fn hir(&self) -> HirReport {
        let db = &self.db;
        let mut report = HirReport::default();
        let mut keyed = Vec::new();
        for &file in self.files.values() {
            let path = file.path(db);
            let library = file.library(db);
            for d in &parse(db, file).diagnostics {
                report.diagnostics.push((path.clone(), Diagnostic::from(d)));
            }
            for stub in index::file_units(db, file).units().iter() {
                let unit = index::UnitSource {
                    file,
                    ast: stub.ast,
                };
                let (primary, secondary) = match stub.kind {
                    UnitKind::Architecture => (
                        stub.target
                            .as_ref()
                            .map_or(stub.name.clone(), |t| t.name.clone()),
                        Some(stub.name.clone()),
                    ),
                    _ => (stub.name.clone(), None),
                };
                let id = UnitId {
                    library: library.clone(),
                    kind: stub.kind,
                    primary,
                    secondary,
                };
                let rank = match stub.kind {
                    UnitKind::Architecture => 1,
                    UnitKind::PackageBody => 2,
                    _ => 0,
                };
                let key = (
                    id.library.clone(),
                    id.primary.clone(),
                    rank,
                    id.secondary.clone(),
                    path.clone(),
                    stub.ordinal,
                );
                let (exprs, map) = hir::decl_exprs_with_source_map(db, unit);
                let tree = hir::item_tree(db, unit);
                let mut problems = map.problems.clone();
                let bodies = hir::bodies(db, unit)
                    .iter()
                    .map(|&b| self.hir_body(b, &tree, &mut problems))
                    .collect();
                for p in problems {
                    let span = Span {
                        source: file.id(db),
                        range: p.range,
                    };
                    report
                        .diagnostics
                        .push((path.clone(), Diagnostic::error(p.code, span, p.message)));
                }
                keyed.push((
                    key,
                    HirUnit {
                        id,
                        file: file.id(db),
                        path: path.clone(),
                        tree,
                        exprs,
                        map,
                        bodies,
                    },
                ));
            }
        }
        keyed.sort_by(|a, b| a.0.cmp(&b.0));
        report.units = keyed.into_iter().map(|(_, u)| u).collect();
        report.diagnostics.sort_by(|(pa, a), (pb, b)| {
            (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
                pb,
                b.span.range.start,
                b.span.range.end,
                b.code,
                &b.message,
            ))
        });
        report.diagnostics.dedup();
        report
    }

    fn hir_body(
        &self,
        id: hir::BodyId,
        owner: &hir::ItemTree,
        problems: &mut Vec<hir::Problem>,
    ) -> HirBody {
        let db = &self.db;
        let (body, map) = hir::body_with_source_map(db, id);
        problems.extend(map.problems.iter().cloned());
        let (kind, ast) = match id {
            hir::BodyId::Concurrent(_) => (BodyKind::Concurrent, None),
            hir::BodyId::Process(_, ast) => (BodyKind::Process, Some(ast)),
            hir::BodyId::Subprogram(_, ast) => (BodyKind::Procedure, Some(ast)),
        };
        let decl = ast.and_then(|a| {
            owner.decls_of_ast(a).map(|d| owner.decl(d)).find(|d| {
                matches!(
                    d.kind,
                    hir::DeclKind::Label(_) | hir::DeclKind::Subprogram { .. }
                )
            })
        });
        let kind = match decl.map(|d| &d.kind) {
            Some(hir::DeclKind::Subprogram { function: true, .. }) => BodyKind::Function,
            _ => kind,
        };
        let nested = hir::nested_bodies(&body, id.unit())
            .into_iter()
            .map(|n| self.hir_body(n, &body.locals, problems))
            .collect();
        HirBody {
            id,
            scope: hir::body_scope(db, id),
            kind,
            name: decl.and_then(|d| d.name.clone()),
            ast,
            body,
            map,
            nested,
        }
    }
}

pub use crate::resolve::{BindReport, BindUnit, Category, ResolvedUse};

#[cfg(test)]
mod tests;

impl Session {
    /// Resolve every name use of the host's design units. With `bundled`,
    /// the units of the bundled standard libraries are resolved too; their
    /// diagnostics go to [`BindReport::bundled`].
    pub fn resolve(&self, bundled: bool) -> BindReport {
        let mut r = ty::bind_report(&self.db, self.project, bundled);
        self.mode(&mut [&mut r.diagnostics, &mut r.resolution, &mut r.bundled]);
        r
    }

    /// The innermost name use of `file` whose designator covers `byte`.
    pub fn resolution_at(&self, file: FileId, byte: usize) -> Option<ResolvedUse> {
        let db = &self.db;
        let source = *self.files.get(&file)?;
        let mut best: Option<ResolvedUse> = None;
        for stub in index::file_units(db, source).units().iter() {
            let unit = index::UnitSource {
                file: source,
                ast: stub.ast,
            };
            let report = ty::unit_bind_report(db, self.project, unit);
            for u in &report.uses {
                if u.range.start <= byte
                    && byte < u.range.end
                    && best.as_ref().is_none_or(|b| u.range.len() < b.range.len())
                {
                    best = Some(u.clone());
                }
            }
        }
        best
    }

    /// The defining name of the declaration that the name at `byte`
    /// denotes, when it denotes exactly one.
    pub fn declaration_at(&self, file: FileId, byte: usize) -> Option<Span> {
        self.resolution_at(file, byte)?.target
    }
}

pub use crate::infer::{ExprMetrics, ExprsReport, ExprsUnit};
pub use crate::ty::{TypeMetrics, TypesReport, TypesUnit};

impl Session {
    /// Type every declaration and expression of the host's design units.
    /// With `bundled`, the units of the bundled standard libraries are typed
    /// too; their diagnostics go to [`TypesReport::bundled`]. For each name
    /// of `probe`, each host unit lists the overload set of that name at the
    /// end of its declarative region after hiding by profile.
    pub fn types(&self, bundled: bool, probe: &[&str]) -> TypesReport {
        let probe: Vec<Name> = probe.iter().map(|n| Name::new(n)).collect();
        let mut r = crate::infer::report_with(&self.db, self.project, bundled, &probe, false).types;
        self.mode_types(&mut r);
        r
    }

    /// [`Session::types`] with every typed expression, the overload chosen
    /// for it and the counts of typed and deferred expressions.
    pub fn exprs(&self, bundled: bool, probe: &[&str]) -> ExprsReport {
        let probe: Vec<Name> = probe.iter().map(|n| Name::new(n)).collect();
        let mut r = crate::infer::report(&self.db, self.project, bundled, &probe);
        self.mode_types(&mut r.types);
        r
    }

    /// The static class (LRM 9.4) of every typed expression and of every
    /// constant, generic, alias, type and subtype of the host's units, as
    /// the lines of an expressions report.
    pub fn statics(&self) -> ExprsReport {
        let mut r = crate::infer::static_report(&self.db, self.project);
        self.mode_types(&mut r.types);
        r
    }

    fn mode_types(&self, t: &mut TypesReport) {
        self.mode(&mut [&mut t.diagnostics, &mut t.typing, &mut t.bundled]);
    }
}

pub use crate::validate::{EvalMetrics, EvalReport, EvalUnit, FileLinks, Lowered};

impl Session {
    /// Evaluate the static declarations of the host's design units: the
    /// value of every constant, the ranges of types and subtypes and the
    /// position numbers of physical units, with the diagnostics of every
    /// stage up to evaluation. With `bundled`, the bundled units are
    /// evaluated too; their diagnostics go to the `bundled` list.
    pub fn eval(&self, bundled: bool) -> EvalReport {
        let mut r = crate::elab::eval_report(&self.db, self.project, bundled);
        self.mode_types(&mut r.exprs.types);
        r
    }

    /// Run the initial value of every constant evaluation evaluated once
    /// more through the lowered IR and the interpreter, and compare.
    pub fn eval_lowered(&self, bundled: bool) -> Lowered {
        crate::validate::lowered(&self.db, self.project, bundled)
    }

    /// The diagnostics that the units of the host file `id` raise: those
    /// [`Session::eval`] without the bundled units lists with the file's
    /// path, in the same order and mode; none for an unknown file. A range
    /// can lie in another file, as for a subprogram declaration of a
    /// package whose body, in this file, lacks its body; the span names it.
    /// Each unit's diagnostics and each file's are memoised, so a file whose
    /// units an edit left unchanged costs a cache hit. Other files are read
    /// only along the dependencies of the file's units, unless a unit of the
    /// file lies on a circular dependency or concerns STD.STANDARD, which
    /// are found over the whole project.
    pub fn file_diagnostics(&self, id: FileId) -> Arc<Vec<crate::base::Diagnostic>> {
        match self.files.get(&id) {
            Some(&file) => crate::elab::file_report_query(&self.db, self.project, file),
            None => Arc::default(),
        }
    }

    /// The units of the host file `id` and the groups of units they use,
    /// free of byte offsets; `None` for an unknown file. An edit of one
    /// file can change the [`Session::file_diagnostics`] of another only
    /// along these uses, read backwards and followed through, or by
    /// changing the units of a file.
    pub fn file_links(&self, id: FileId) -> Option<Arc<FileLinks>> {
        let file = *self.files.get(&id)?;
        Some(crate::validate::file_links_query(
            &self.db,
            self.project,
            file,
        ))
    }
}

pub use crate::elab::{ArchDefault, ElabMetrics, ElabReport, ElabRequest, Line as ElabLine};

impl Session {
    /// Elaborate the design hierarchy under the root `req` names (LRM
    /// 14.2): each instance with its generic values, port subtypes,
    /// declarations and direct entity instantiations, and the diagnostics
    /// of every stage up to elaboration. An error is a usage error: the
    /// root is missing, or a host generic names no generic or gives no
    /// value of its subtype.
    ///
    /// Deviations of the elaborated units take the severity of the session's
    /// mode, as in the reports of the earlier stages.
    pub fn elab(&self, req: &ElabRequest) -> Result<ElabReport, String> {
        let mut r = crate::elab::report(&self.db, self.project, req)?;
        self.mode_types(&mut r.eval.exprs.types);
        self.mode(&mut [&mut r.diagnostics]);
        Ok(r)
    }
}

pub use crate::design::DesignReport;

impl Session {
    /// Elaborate the design hierarchy under the root `req` names, as
    /// [`Session::elab`] does, and hand it over as typed data: see
    /// [`crate::design`]. The diagnostics are those of [`Session::elab`]
    /// and one warning (DT0600) for each thing the design does not know
    /// that none of them explains. An error is a usage error.
    ///
    /// Two calls give equal designs unless an edit between them changed the
    /// design or the places it names. After an edit that only moves text, a
    /// unit is the same [`Arc`] as before. After any other edit an equal
    /// unit can be another `Arc`, because lowering is repeated when anything
    /// in the elaborated header changed, such as a value the unit does not
    /// name: compare units, not pointers.
    pub fn design(&self, req: &ElabRequest) -> Result<DesignReport, String> {
        crate::design::report(&self.db, self.project, req)
    }
}

pub use crate::word::{WordLimits, WordReport};

impl Session {
    /// Elaborate the design under the root `req` names, as
    /// [`Session::design`] does, and turn its processes into items: see
    /// [`crate::word`]. The diagnostics are those of [`Session::design`] and
    /// one warning (DT0700 to DT0718) for each process that has no items. An
    /// error is a usage error.
    pub fn word(&self, req: &ElabRequest, limits: WordLimits) -> Result<WordReport, String> {
        crate::word::report(&self.db, self.project, req, limits)
    }
}

pub use crate::nav::{Marks, Occurrence, Symbol, SymbolKind, Target, TypingChoice};

impl Session {
    /// The name occurrences of the host file `id`, sorted by range: each
    /// name use with the declarations it denotes, as [`Session::resolve`]
    /// resolves it or, where resolution leaves the choice to typing, as
    /// [`Session::exprs`] chose it; each operator symbol whose operation
    /// typing chose; and each defining name. `None` for an unknown file.
    /// Memoised per design unit, free of other files' byte offsets: an
    /// edit of another file costs a cache hit unless it changes what the
    /// file's names denote.
    pub fn marks(&self, id: FileId) -> Option<Arc<Marks>> {
        let file = *self.files.get(&id)?;
        Some(crate::nav::file_marks(&self.db, self.project, file))
    }

    /// The defining name of a target in the current texts: a declaration
    /// that is not implicit, or a design unit. It can lie in a bundled
    /// file.
    pub fn target_span(&self, target: &Target) -> Option<Span> {
        crate::nav::target_span(&self.db, target)
    }

    /// A target in the words of [`Session::resolve`]: `lib.unit.name@kind`,
    /// with `name` the designator of a use of a predefined operation.
    pub fn describe_target(&self, target: &Target, name: &str) -> String {
        match target {
            Target::Def(d) => resolve::describe(&self.db, d, &Name::new(name)),
            Target::Implicit(..) => crate::nav::hover(&self.db, self.project, target).join(" "),
        }
    }

    /// The lines that describe a target: the line `downto types` prints for
    /// its declaration, or its kind and name, then the line `downto eval`
    /// prints for its value where it has one.
    pub fn hover(&self, target: &Target) -> Vec<String> {
        crate::nav::hover(&self.db, self.project, target)
    }

    /// A subprogram, enumeration literal or predefined operation in the
    /// words `downto exprs` names the overload typing chose.
    pub fn overload_text(&self, target: &Target) -> Option<String> {
        crate::nav::overload_text(&self.db, self.project, target)
    }

    /// The overload typing chose for each expression of the host file `id`
    /// that it resolved to one, with the expression's byte range, as
    /// [`Session::exprs`] names it; `None` for an unknown file.
    pub fn typing_choices(&self, id: FileId) -> Option<Vec<TypingChoice>> {
        let file = *self.files.get(&id)?;
        Some(crate::nav::typing_choices(&self.db, self.project, file))
    }

    /// What an alias with a signature denotes.
    pub fn alias_target(&self, target: &Target) -> Option<Target> {
        crate::nav::alias_target(&self.db, self.project, target)
    }

    /// The declarations of the host file `id` as a tree of symbols, in
    /// byte ranges; `None` for an unknown file. Memoised per file.
    pub fn symbols(&self, id: FileId) -> Option<Arc<Vec<Symbol>>> {
        let file = *self.files.get(&id)?;
        Some(crate::nav::file_symbols(&self.db, file))
    }
}
