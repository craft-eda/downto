//! Elaboration of a design hierarchy (LRM 1076-2008 clause 14): the root
//! design entity, the generics and ports of each instance with their
//! values and subtypes, the declarations of each instance, its block
//! statements and the blocks its generate statements represent, and its
//! direct entity instances and bound component instances, recursively.
//!
//! The root is the block equivalent to its design entity (LRM 14.2). Each
//! instance is elaborated in the order of 14.3 to 14.5: its generics, in
//! the order of the generic clause, each from its actual, a host override
//! at the root, or its default (14.3.3); its ports, with the index ranges
//! of an unconstrained port from its actual (5.3.2.2 e, 14.3.5); the
//! declarative part of the entity, then of the architecture (11.7.3,
//! 14.4); then the statement part (14.5): a direct entity instance is the
//! block of its design entity (11.7.3, 14.5.4); a component instance is
//! bound by a configuration specification or by default (7.3.1, 7.3.3)
//! to one, or unbound; a block statement elaborates its header, its
//! declarations and its statements (14.5.2); and a generate statement
//! is replaced by the blocks it represents (14.5.3); a process, or a
//! statement equivalent to one, elaborates its declarative part and has
//! a driver for each scalar of the longest static prefix of each target
//! it assigns (14.5.5, 14.7.2). A signal that is not resolved has at most
//! one source, a driver or a port of an instance or block (6.4.2.3).
//! Each external name is bound to the object of the hierarchy its pathname
//! denotes (8.7): the walk indexes the objects of every instance, binds the
//! names and gives each instance the bindings of its names with its header,
//! walking again while a binding changes a header. PSL directives belong to
//! a later slice; each is shown as a pending item, without a diagnostic.
//!
//! Values come from the evaluator in the environment of the instance
//! ([`crate::eval::Env`]): a declaration whose static value waits for a
//! generic is evaluated again with the instance's generics, and checked
//! against its subtype there (14.3.3.2, 14.4.2.5). What static evaluation
//! already decided is not evaluated or reported again.
//!
//! One query elaborates one design entity for one header: the entity, the
//! architecture, the generic values and the port subtypes
//! ([`block::elab_block_query`]). Two instances with equal headers share
//! its result, and the walk that builds the hierarchy gives each its own
//! path, so every instance has its own identity in the dump and in its
//! diagnostics. The same query elaborates the block statements and the
//! generated blocks of the design entity, each block's environment inside
//! that of the block around it. No value an instance computes in this
//! slice depends on its path: `'PATH_NAME`, `'INSTANCE_NAME` and external
//! names are not evaluated. An edit to one architecture runs the query
//! again only for the headers of that architecture, and for the instances
//! whose headers it changes.
mod block;
mod component;
mod config;
mod drivers;
mod external;
mod generate;
mod header;
mod left_out;
mod local;
mod parts;
pub(crate) mod process;
mod reads;
mod show;

pub use block::elab_block_query;
pub(crate) use block::{Child, ChildKind, Generic, Header, Maps, Region};
pub use config::configuration_rejected_query;
pub use external::{
    deferred_constants_query, external_packages_query, external_sites_query, package_bodies_query,
    unit_packages_query,
};
pub(crate) use header::converted_object;
pub(crate) use header::{Slot, interface};
pub use left_out::{eval_report, file_report_query, left_out_query, unit_query};
pub(crate) use parts::{At, ByFormal, Piece};
pub use process::{process_shape_query, shapes_query};
pub use reads::{reached_query, reads_query};
pub(crate) use typed::{
    BoundPort, Component, Cut, Node, Outer, Replay, SubActual, TypeActual, TypeScope, Typed,
    denoted,
};

use crate::base::{Diagnostic, Name, Span};
use crate::db::{Db, Project};
use crate::eval::{self, Severity};
use crate::index::{self, Expect, UnitKind, UnitLookup, UnitSource};
use crate::resolve::Arena;
use crate::validate::EvalReport;
use std::sync::Arc;

/// Diagnostic codes of elaboration.
pub mod code {
    /// An entity named by a direct instantiation or as the root has no
    /// architecture of the given name, or none at all (LRM 11.7.1, 7.3.3).
    pub const NO_ARCHITECTURE: &str = "DT0430";
    /// An entity without an architecture named has several architectures,
    /// and the host gave no policy to choose one (LRM 7.3.3; DT-02).
    pub const ARCHITECTURE_CHOICE: &str = "DT0431";
    /// A generic of the root without a default and without a value from
    /// the host (LRM 6.5.6.2, 14.2).
    pub const ROOT_GENERIC: &str = "DT0432";
    /// A port whose signal actual has no matching element for some element
    /// of the port (LRM 14.3.5).
    pub const PORT_SHAPE: &str = "DT0433";
    /// A signal actual with more elements than its port: legal, each
    /// element of the port being associated with its match and the rest of
    /// the actual left unconnected (LRM 14.3.5, 6.5.7.1); a warning.
    pub const UNCONNECTED_ELEMENTS: &str = "DT0437";
    /// A scalar signal actual whose subtype is incompatible with the
    /// port's subtype, or the reverse, by the mode of the port (LRM 14.3.5,
    /// 5.2.1).
    pub const PORT_SUBTYPE: &str = "DT0436";
    /// The hierarchy is deeper than the limit.
    pub const DEPTH: &str = "DT0434";
    /// The hierarchy has more instances than the limit.
    pub const INSTANCES: &str = "DT0435";
    pub use crate::eval::choices::code::CHOICE_MISSING;
    /// A local of a component without a formal of the same simple name in
    /// the entity of the binding, which has formals of that kind (LRM
    /// 7.3.3).
    pub const NO_FORMAL: &str = "DT0442";
    /// A local of a component and the formal of the same simple name of
    /// another kind or type, or a local port of a mode that cannot be the
    /// formal port's actual (LRM 7.3.3, 6.5.6.3).
    pub const LOCAL_MISMATCH: &str = "DT0443";
    /// A formal of a design entity bound to a component instance left
    /// without an actual: a generic constant without a default, a port of
    /// mode in without a default, another port of an unconstrained subtype,
    /// a generic type or package, or a generic subprogram without a default
    /// (LRM 6.5.6.2, 6.5.6.3).
    pub const UNASSOCIATED: &str = "DT0444";
    /// A configuration specification that binds an instance a
    /// configuration specification before it binds already (LRM 7.3.1).
    pub const BOUND_TWICE: &str = "DT0445";
    /// A local generic or port of a component left unconnected because the
    /// bound entity has no formal of that kind, so the binding has no
    /// default map aspect of that kind (LRM 7.3.3): a warning.
    pub const LOCAL_UNCONNECTED: &str = "DT0446";
    /// The closing report of the limit reports withheld beyond the most
    /// one elaboration makes.
    pub const WITHHELD: &str = "DT0447";
    /// A second configuration item for the same block or the same
    /// component instance within one block configuration (LRM 3.4.2,
    /// 3.4.3).
    pub const CONFIGURED_TWICE: &str = "DT0448";
    /// A generate specification whose value or range does not belong to
    /// the range of the generate parameter (LRM 3.4.2).
    pub const GENERATE_VALUE: &str = "DT0449";
    /// A generate specification of the wrong form for the generate
    /// statement, or one missing where it is required (LRM 3.4.2).
    pub const GENERATE_SPECIFICATION: &str = "DT0454";
    /// A binding indication of a component configuration that conflicts
    /// with the primary binding of the instance, or lacks the entity aspect
    /// no configuration specification supplies (LRM 7.3.2.1).
    pub const BINDING_CONFLICT: &str = "DT0455";
    /// An incremental port map aspect that associates a formal port the
    /// primary binding indication associates already (LRM 7.3.2.1).
    pub const PORT_REBOUND: &str = "DT0456";
    /// A block configuration in a component configuration whose instances
    /// are not fully bound, not all bound to one design entity, or bound to
    /// another architecture than the one it names (LRM 3.4.2, 3.4.3).
    pub const NOT_FULLY_BOUND: &str = "DT0457";
    /// A scalar of a signal or port that is not resolved there with more
    /// than one source: drivers of processes, or ports of mode out, inout,
    /// buffer or linkage of the instances and blocks it is associated with
    /// (LRM 6.4.2.3, 14.7.2).
    pub const MULTIPLE_SOURCES: &str = "DT0458";
    /// A pathname of an external name that names no region: an element
    /// that is no label of the region before it, a component instance
    /// bound to no design entity, an if or case generate statement that
    /// represents no block, a step up past the root, an absolute pathname
    /// that does not start with the root design entity, or an
    /// uninstantiated package (LRM 8.7).
    pub const PATH_REGION: &str = "DT0459";
    /// A pathname element of a for generate statement without an index, or
    /// with an index of another type than the parameter or outside its
    /// range; or an index on an element of another kind (LRM 8.7).
    pub const GENERATE_ELEMENT: &str = "DT0460";
    /// A pathname whose last region declares no object of the simple name
    /// (LRM 8.7).
    pub const NO_OBJECT: &str = "DT0461";
    /// An external name whose class differs from that of its object; a
    /// variable that is not shared (LRM 8.7).
    pub const EXTERNAL_CLASS: &str = "DT0462";
    /// An external name whose subtype indication is of another base type
    /// than its object (LRM 8.7).
    pub const EXTERNAL_TYPE: &str = "DT0463";
    /// A scalar external name whose subtype has other bounds or another
    /// direction than its object's, or a composite one without a matching
    /// element for some element of its object (LRM 8.7, 9.2.3).
    pub const EXTERNAL_VIEW: &str = "DT0464";
    /// An external name read during elaboration, or a port actual, whose
    /// object is elaborated after it (LRM 14.2).
    pub const NOT_YET_ELABORATED: &str = "DT0465";
    /// A composite external name whose view has elements beyond those of
    /// its object, which match no element of it (LRM 8.7, 9.2.3): a
    /// warning.
    pub const VIEW_LONGER: &str = "DT0466";
    /// An external name evaluated only during simulation that cannot be
    /// bound, for any of the reasons above: a warning, as the fault occurs
    /// only if the name is evaluated (LRM 8.7).
    pub const EXTERNAL_AT_RUNTIME: &str = "DT0467";
    /// An internal error: the elaboration of library packages made no
    /// progress, at the declaration being elaborated; it stops there.
    pub const LIBRARY_STALLED: &str = "DT0469";
    /// The elaboration takes more work than the limit.
    pub const WORK: &str = "DT0471";
    /// The associations of a formal by its parts leave an element out,
    /// associate one twice, or give the index ranges it leaves open
    /// differently (LRM 6.5.7.1, 5.3.2.2 e).
    pub const PARTS: &str = "DT0472";
}

/// How an architecture is chosen for an entity named without one, where
/// the language takes the most recently analysed (LRM 7.3.3) and the
/// project has no analysis history (DT-02).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ArchDefault {
    /// The sole architecture; with several, a diagnostic lists them.
    #[default]
    Sole,
    /// The architecture that comes last in the host's file order, and
    /// within a file in source order: the host declares its file order to
    /// be the order of analysis.
    LastInFileOrder,
}

/// What to elaborate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElabRequest {
    pub library: String,
    pub unit: String,
    pub architecture: Option<String>,
    /// Host values of root generics, `NAME=VALUE`: a scalar as `'VALUE`
    /// reads it, a string verbatim.
    pub generics: Vec<(String, String)>,
    pub arch_default: ArchDefault,
    /// The deepest instance allowed, the root at depth 0.
    pub max_depth: usize,
    /// The most instances allowed, the root included.
    pub max_instances: usize,
}

impl ElabRequest {
    pub fn new(library: &str, unit: &str) -> Self {
        Self {
            library: library.to_owned(),
            unit: unit.to_owned(),
            architecture: None,
            generics: Vec::new(),
            arch_default: ArchDefault::Sole,
            max_depth: 128,
            max_instances: 1_000_000,
        }
    }
}

/// Counts of one elaboration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ElabMetrics {
    pub instances: usize,
    pub generics: usize,
    /// Generics whose value is not known: a real, a generic type,
    /// subprogram or package, or a value that is not evaluated.
    pub unknown_generics: usize,
    pub ports: usize,
    pub signals: usize,
    /// Block statements and blocks generate statements represent.
    pub blocks: usize,
    /// Component instances bound to no design entity.
    pub unbound: usize,
    /// Process statements and statements equivalent to them.
    pub processes: usize,
    /// The drivers of the processes: per process, each signal or part of
    /// one it drives.
    pub drivers: usize,
    /// External names, one per name and region, and those bound to an
    /// object (LRM 8.7).
    pub externals: usize,
    pub bound_externals: usize,
    /// Items left to later slices, by kind.
    pub pending: std::collections::BTreeMap<&'static str, usize>,
    /// The units of work of the elaboration, as [`Session::set_max_work`]
    /// counts them: the least limit that gives the hierarchy. Zero where the
    /// limit left it out.
    ///
    /// [`Session::set_max_work`]: crate::api::Session::set_max_work
    pub work: u64,
    pub diagnostics: usize,
}

/// One line of the hierarchy dump, at a nesting depth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub depth: usize,
    pub text: String,
}

/// The elaborated hierarchy and the diagnostics of every stage.
#[derive(Debug, Clone, Default)]
pub struct ElabReport {
    /// The report of the stages before elaboration.
    pub eval: EvalReport,
    /// Diagnostics of every stage, elaboration included, sorted.
    pub diagnostics: Vec<(Arc<str>, Diagnostic)>,
    /// The hierarchy in source order.
    pub lines: Vec<Line>,
    /// The hierarchy as sorted facts (decision 0030).
    pub facts: Vec<String>,
    pub metrics: ElabMetrics,
    /// The root as elaborated, for the design stage; none when it is not.
    pub(crate) root: Option<RootUnit>,
}

/// The subtypes of the ports of a root that leave an index range open (LRM
/// 5.3.2.2): no actual gives it, and the header has no subtype for them.
pub(crate) type OpenPorts = Arc<[(crate::resolve::DeclKey, crate::eval::Sub)]>;

/// The root design entity of an elaborated hierarchy.
#[derive(Debug, Clone)]
pub(crate) struct RootUnit {
    pub header: Header,
    pub open: OpenPorts,
    /// The configuration declaration that is the root, if one is.
    pub configuration: Option<Name>,
    /// The instances of the hierarchy, each before those within it and the
    /// root first; empty unless the design stage asked for them.
    pub nodes: Vec<Node>,
}

/// The library unit an elaboration starts from.
enum Root {
    Entity(UnitSource),
    /// A configuration declaration (LRM 3.4.1).
    Configuration(UnitSource),
}

fn root_unit(db: &dyn Db, project: Project, req: &ElabRequest) -> Result<Root, String> {
    let lib = Name::new(&req.library);
    let unit = Name::new(&req.unit);
    match index::lookup_unit(db, project, lib, Expect::Primary, unit.clone(), None) {
        UnitLookup::Found(id, src) if id.kind == UnitKind::Entity => Ok(Root::Entity(src)),
        UnitLookup::Found(id, src) if id.kind == UnitKind::Configuration => {
            Ok(Root::Configuration(src))
        }
        UnitLookup::Found(..) | UnitLookup::WrongKind(_) => Err(format!(
            "{}.{} is neither an entity nor a configuration",
            req.library, req.unit
        )),
        UnitLookup::Missing => Err(format!("no unit {}.{}", req.library, req.unit)),
        UnitLookup::Ambiguous(_) => Err(format!(
            "{}.{} names more than one unit",
            req.library, req.unit
        )),
    }
}

/// Elaborate the hierarchy `req` names. An error is a usage error: the
/// root is missing or is not an entity or configuration, or a host
/// generic names no generic or gives no value of its subtype.
pub fn report(db: &dyn Db, project: Project, req: &ElabRequest) -> Result<ElabReport, String> {
    report_with(db, project, req, false)
}

/// [`report`], with the instances of the hierarchy in its root when `nodes`
/// asks for them.
pub(crate) fn report_with(
    db: &dyn Db,
    project: Project,
    req: &ElabRequest,
    nodes: bool,
) -> Result<ElabReport, String> {
    let root = root_unit(db, project, req)?;
    let eval = eval_report(db, project, false);
    let meter = eval::Meter::new(project.max_work(db).unwrap_or(u64::MAX));
    // The hierarchy is walked once, and again while binding its external
    // names changes what an instance's header holds: the value of an
    // external constant can change the hierarchy beneath it, and a driver
    // through an external name adds a source to a signal elsewhere.
    //
    // The walks reach a fixed point. A read of an object not yet
    // elaborated gets no value (LRM 14.2), so each value read flows from an
    // object to a place after it in the order of elaboration, and what is
    // before a place depends on nothing after it. A query reads the objects
    // of its own instance and of those below it as it elaborates them, and
    // the walk, which visits the instances in the order of elaboration,
    // gives each instance the values the instances before it have in this
    // walk: a chain of names settles within one walk, and a walk is
    // repeated only for a name met or bound for the first time, or a value
    // that changes the hierarchy. Each repetition settles at least one more
    // link of any chain, and a chain is no longer than the names of the
    // hierarchy: the walks stop after at most that many and two more. The
    // bound is checked all the same, and so is a repeated state, which the
    // argument excludes.
    let mut inputs = Default::default();
    let mut round = 0usize;
    let mut states: crate::base::FastSet<u64> = crate::base::FastSet::default();
    // The library packages with external names that the hierarchy of the
    // last walk uses, each elaborated with the first block that uses it.
    let mut libs: Vec<crate::index::UnitSource> = Vec::new();
    // The values of the last walk, kept while they do not change, so that
    // the headers of this walk share them with those of the last.
    let mut last_lib = crate::eval::LibValues::default();
    let mut out = loop {
        round += 1;
        let mut walk = walk::Walk::new(db, project, req, meter.clone());
        walk.inputs = std::mem::take(&mut inputs);
        walk.nodes = nodes.then(Vec::new);
        // The library packages are elaborated, each part after those it
        // depends on, and read the values they were elaborated with (LRM
        // 14.2).
        let lib = external::library_blocks(db, project, &libs, &walk.inputs, &meter);
        if meter.over() {
            break not_elaborated(db, project, &root);
        }
        walk.lib_aliases = Arc::from(lib.aliases);
        let lib_issues = lib.issues;
        let lib_blocks = lib.blocks;
        last_lib = crate::eval::LibValues::new(db, project, lib.values, &last_lib);
        walk.lib_values = last_lib.clone();
        match &root {
            Root::Entity(entity) => walk.root(*entity)?,
            Root::Configuration(unit) => walk.configuration_root(*unit)?,
        }
        for (path, p, b) in lib_blocks {
            walk.index.library(path, p, b);
        }
        // What is elaborated by then is no part of the whole result: a walk
        // to come may bind its names, give it values or find it at fault.
        if meter.over() {
            break not_elaborated(db, project, &root);
        }
        let next = external::library_packages(db, project, &walk.index);
        let settled = !walk.index.any() && next == libs;
        if settled {
            walk.external_issues(lib_issues);
            break walk.finish();
        }
        let bound = walk.index.bind(db, project);
        let names: usize = walk.index.insts.iter().map(|i| i.block.uses.len()).sum();
        let state = {
            use std::hash::{Hash, Hasher};
            let mut h = std::hash::DefaultHasher::new();
            let mut keys: Vec<_> = bound.inputs.iter().collect();
            keys.sort_by(|a, b| a.0.cmp(b.0));
            keys.hash(&mut h);
            h.finish()
        };
        let stable = bound.inputs == walk.inputs && next == libs;
        libs = next;
        debug_assert!(
            stable || (round <= names + 2 && !states.contains(&state)),
            "the binding of external names reaches no fixed point"
        );
        if stable || round > names + 2 || !states.insert(state) {
            walk.external_issues(bound.issues);
            walk.external_issues(lib_issues);
            break walk.finish();
        }
        inputs = bound.inputs;
    };
    meter.note(db);
    let mut all = eval.exprs.types.diagnostics.clone();
    all.append(&mut out.diagnostics);
    if !meter.over() {
        out.metrics.work = meter.spent();
        all.extend(
            last_lib
                .instance_issues(db, project)
                .into_iter()
                .map(|(arena, i)| {
                    let path = external::library_path(db, arena.unit());
                    ElabIssue::of(arena, i).diagnostic(db, &path)
                }),
        );
    }
    all.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    all.dedup();
    out.diagnostics = all;
    out.eval = eval;
    if let (Some(r), Root::Configuration(unit)) = (&mut out.root, &root) {
        r.configuration = crate::resolve::unit_id(db, *unit).map(|i| i.primary);
    }
    Ok(out)
}

/// The report of a hierarchy of which nothing is elaborated, as its work is
/// beyond the limit.
fn not_elaborated(db: &dyn Db, project: Project, root: &Root) -> ElabReport {
    let (Root::Entity(unit) | Root::Configuration(unit)) = *root;
    let name =
        crate::resolve::unit_id(db, unit).map_or_else(String::new, |i| walk::segment(&i.primary));
    let span = Span {
        source: unit.file.id(db),
        range: unit_name(db, unit).unwrap_or(0..0),
    };
    let most = project.max_work(db).unwrap_or(u64::MAX);
    let message = format!(
        "nothing of the hierarchy is elaborated: the elaboration takes more than the limit of {most} units of work"
    );
    ElabReport {
        diagnostics: vec![(
            unit.file.path(db),
            Diagnostic::error(code::WORK, span, message),
        )],
        lines: vec![Line {
            depth: 0,
            text: format!("{name}: not elaborated"),
        }],
        metrics: ElabMetrics {
            diagnostics: 1,
            ..ElabMetrics::default()
        },
        ..ElabReport::default()
    }
}

/// One offset-free diagnostic of elaboration, at an expression or a
/// statement of an arena.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ElabIssue {
    pub arena: Arena,
    pub at: eval::Loc,
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    /// Where in a called body evaluation stopped.
    pub related: Option<(Arena, eval::Loc)>,
    /// Further related places, each noted as the first one is, with how
    /// many of what the note names it holds.
    pub more: Vec<Note>,
}

/// A related place of a diagnostic of elaboration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Note {
    pub arena: Arena,
    pub at: eval::Loc,
    pub count: u32,
}

impl ElabIssue {
    pub(crate) fn of(arena: Arena, i: eval::Issue) -> Self {
        Self {
            arena,
            at: eval::Loc::Expr(i.expr),
            code: i.code,
            severity: i.severity,
            message: i.message,
            related: i.related,
            more: Vec::new(),
        }
    }

    /// The diagnostic, with the path of the instance it belongs to.
    fn diagnostic(&self, db: &dyn Db, path: &str) -> (Arc<str>, Diagnostic) {
        let unit = self.arena.unit();
        let range = place(db, self.arena, self.at).unwrap_or(0..0);
        let mut d = Diagnostic::error(
            self.code,
            Span {
                source: unit.file.id(db),
                range,
            },
            if path.starts_with('@') {
                format!("{} (in package {path})", self.message)
            } else {
                format!("{} (in instance {path})", self.message)
            },
        );
        d.severity = self.severity;
        let more = self.more.iter().map(|n| (n.arena, n.at, n.count));
        for (at, loc, count) in self.related.map(|(a, l)| (a, l, 1)).into_iter().chain(more) {
            if let Some(range) = place(db, at, loc) {
                d.related.push((
                    Span {
                        source: at.unit().file.id(db),
                        range,
                    },
                    if self.code == code::MULTIPLE_SOURCES {
                        if count == 1 {
                            "a source".to_owned()
                        } else {
                            format!("{count} sources")
                        }
                    } else if self.severity == Severity::Warning
                        || crate::base::strict::row(self.code).is_some()
                    {
                        "reported here".to_owned()
                    } else {
                        "evaluation stopped here".to_owned()
                    },
                ));
            }
        }
        (unit.file.path(db), d)
    }
}

/// The message of a diagnostic of elaboration as its issue has it, and the
/// path of the instance or block that it belongs to; none for any other
/// diagnostic, and for one of a library package.
pub(crate) fn issue_path(d: &Diagnostic) -> Option<(&str, &str)> {
    let (message, path) = d.message.rsplit_once(" (in instance ")?;
    Some((message, path.strip_suffix(')')?))
}

/// The path of a root design entity.
pub(crate) fn root_path(entity: &Name) -> String {
    format!(":{}", walk::segment(entity))
}

/// The text at `at` of `arena`, in the file of its design unit.
pub(crate) fn place(db: &dyn Db, arena: Arena, at: eval::Loc) -> Option<std::ops::Range<usize>> {
    let node = match at {
        eval::Loc::Expr(x) => source_map(db, arena).expr_node(x),
        eval::Loc::Stmt(s) => source_map(db, arena).stmt_node(s),
        eval::Loc::Region(r) => region_node(db, arena.unit(), r),
        eval::Loc::Decl(d) => decl_node(db, arena.unit(), d),
    };
    node.map(|(start, end, _)| start..end)
}

/// The block or component specification of the configuration item whose
/// region is `r` in `unit`, where a fault of the item is reported.
fn region_node(
    db: &dyn Db,
    unit: index::UnitSource,
    r: crate::hir::RegionId,
) -> Option<(usize, usize, crate::syntax::SyntaxKind)> {
    use crate::syntax::SyntaxKind as K;
    let tree = crate::hir::item_tree(db, unit);
    let ast = match &tree.regions.get(r.0 as usize)?.owner {
        crate::hir::Owner::BlockConfiguration { ast, .. }
        | crate::hir::Owner::ComponentConfiguration { ast, .. } => *ast,
        _ => return None,
    };
    let parsed = crate::db::parse(db, unit.file);
    let node = index::ast_id_map(db, unit.file)
        .ptr(ast)?
        .to_node(&parsed.tree)?;
    let spec = node
        .children()
        .find(|n| matches!(n.kind(), K::BlockSpecification | K::ComponentSpecification))
        .unwrap_or_else(|| node.clone());
    let range = spec.text_range();
    Some((range.start, range.end, spec.kind()))
}

/// The defining name of a design unit.
pub(crate) fn unit_name(db: &dyn Db, unit: UnitSource) -> Option<std::ops::Range<usize>> {
    let name = crate::syntax::ast::LibraryUnit::cast(unit_node(db, unit)?)?.name()?;
    Some(name.text_range())
}

pub(crate) fn unit_node(db: &dyn Db, unit: UnitSource) -> Option<crate::syntax::SyntaxNode> {
    index::ast_id_map(db, unit.file)
        .ptr(unit.ast)?
        .to_node(&crate::db::parse(db, unit.file).tree)
}

/// The declaration `d` of `unit`.
fn decl_node(
    db: &dyn Db,
    unit: index::UnitSource,
    d: crate::hir::DeclId,
) -> Option<(usize, usize, crate::syntax::SyntaxKind)> {
    let tree = crate::hir::item_tree(db, unit);
    let crate::hir::Src::Ast(ast) = tree.decl(d).src else {
        return None;
    };
    let parsed = crate::db::parse(db, unit.file);
    let node = index::ast_id_map(db, unit.file)
        .ptr(ast)?
        .to_node(&parsed.tree)?;
    let range = node.text_range();
    Some((range.start, range.end, node.kind()))
}

fn source_map(db: &dyn Db, arena: Arena) -> Arc<crate::hir::SourceMap> {
    match arena {
        Arena::Unit(u) => crate::hir::decl_exprs_with_source_map(db, u).1,
        Arena::Body(b) => crate::hir::body_with_source_map(db, b).1,
    }
}

mod typed;
mod walk;
