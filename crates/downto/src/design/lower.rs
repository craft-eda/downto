//! One design entity elaborated for one header, lowered to a [`Unit`].
//!
//! Evaluation gives each subtype its bounds, and typing says which
//! declarations it is made of: an evaluated subtype does not tell the types
//! of two instances of a package apart (LRM 4.9, 6.2). Both are walked
//! together. The blocks of the unit are walked as elaboration walked them,
//! with what it kept of each (`crate::elab::Typed`).
mod access;
mod actual;
mod attribute;
mod block;
mod expr;
mod external;
mod implicit;
mod process;
mod shaping;
mod stmt;
mod subprogram;
pub(crate) use subprogram::evaluated;

pub(crate) use implicit::{Implicit, ImplicitKind, Site};

use super::model::{self, *};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project};
use crate::elab::{
    self, ArchDefault, Cut, Header, Maps, OpenPorts, Replay, SubActual, TypeActual, TypeScope,
};
use crate::eval::subtype::{ArraySub, Scalar};
use crate::eval::value::{ArrayData, Dir};
use crate::eval::{self, DeclVal, Kind, Loc, Num, Stop, Sub, Why};
use crate::hir::{self, DeclData, DeclId, DeclKind};
use crate::index::{UnitKind, UnitSource};
use crate::resolve::{self, Arena, Container, DeclKey, Instance, RegionSeg, Table};
use crate::ty::{self, AliasTy, DeclTy, ResolutionInd, Subtype, Ty, Uninstantiated};
use std::rc::Rc;
use std::sync::Arc;

/// What this version leaves out of every unit, or gives only in part: of the
/// attributes those of declarations outside the unit and those that
/// subprogram bodies declare.
const PENDING: &[Part] = &[Part::Attributes];

/// Where an entry of a unit is in the sources, free of byte offsets.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Place {
    /// The defining name of a design unit.
    Unit(UnitSource),
    /// The defining name of a declaration.
    Decl(DeclKey),
    /// The label of a statement.
    Label(Arena, hir::StmtId),
    /// A statement without a label.
    Stmt(Arena, hir::StmtId),
    Expr(Arena, hir::ExprId),
    /// The first, or the second where the source has nothing at the first:
    /// an actual that is missing after its formal part has no text.
    Or(Box<Self>, Box<Self>),
}

/// Why something is not known, as far as lowering can tell.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Gap {
    /// An index range that no actual gives.
    Open,
    /// Evaluation stopped at the declaration, in its subtype alone or in
    /// its value too.
    Stopped {
        key: DeclKey,
        stop: Stop,
        subtype: bool,
        /// For a generic or port of a component, the entry of
        /// [`Lowered::maps`] for the instance.
        maps: Option<u32>,
    },
    /// The unit, or the component of this entry of [`Lowered::maps`], is not
    /// given what this generic of its denotes.
    Denoted(DeclKey, Option<u32>),
    /// A call of this generic subprogram, of which the unit is not given what
    /// it denotes.
    Calls(DeclKey),
    /// Evaluation stopped in one of these places.
    Read {
        at: Vec<(Arena, Loc)>,
        around: Option<Around>,
        stop: Stop,
        /// What to say where no error is the reason, in place of the stop.
        limit: Option<&'static str>,
    },
    /// A binding indication associates a port with this expression.
    Binding { arena: Arena, at: Loc },
    /// Elaboration reported this error for it.
    Reported {
        arena: Arena,
        at: Loc,
        code: &'static str,
        message: String,
    },
    /// The statement is beyond the limit on depth, or the one on instances.
    Limit { deep: bool, arena: Arena, at: Loc },
    /// A legal construct that is not lowered, in words.
    Unsupported(&'static str),
}

/// What an expression is part of, where the source can have an error that
/// leaves the expression without a text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Around {
    /// The statement of this entry of [`Lowered::maps`]; the expression is
    /// the actual of this formal there, or else a guard condition.
    Statement(u32, Option<DeclKey>),
    Declaration(DeclKey),
    /// A case generate statement, of which it is the selector or a choice.
    CaseGenerate,
    /// The text of a statement of a body after the first and before the
    /// second of the statements in it, where there are such.
    Within(Arena, hir::StmtId, Option<hir::StmtId>, Option<hir::StmtId>),
}

/// A unit with the place of each [`SpanId`] and the gap behind each
/// [`UnknownId`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lowered {
    pub unit: Arc<Unit>,
    pub places: Vec<Place>,
    pub gaps: Vec<(Gap, Within)>,
    /// The way into each block from the one around it.
    pub steps: Vec<Step>,
    pub kids: Vec<Kid>,
    /// What each statement with maps does not give, a block statement after
    /// those it lies in.
    pub maps: Vec<Given>,
    /// What associations need beside their connections, by statement.
    pub implicit: Vec<Implicit>,
}

/// The block, or the statement of this label in it, that something is
/// about: elaboration reports an error with the path of either.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Within {
    pub region: RegionId,
    pub label: Option<Name>,
}

/// The part of the path of a block after that of the block around it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Step {
    pub path: String,
    /// The messages of elaboration for the block that it reports for an
    /// earlier block of the same generate statement alone, with that block.
    pub repeated: Vec<(RegionId, &'static str, String)>,
}

/// The instance of a [`ChildId`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Kid {
    /// Its place among the kids of the [`elab::Node`].
    pub node: u32,
    /// Its entry in [`Lowered::maps`].
    pub maps: u32,
    pub tie: Option<Tie>,
}

/// What a unit depends on beside its content, so that instances in other
/// places do not share it (DS-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tie {
    /// The instance, by its position among the [`Lowered::kids`]: it does
    /// not give the unit all generics and ports.
    Instance(u32),
    /// This block of the unit that holds the instance: a generic denotes
    /// something it declares, which can read what differs between two
    /// elaborations of the block.
    Block(RegionId),
}

/// What an instance does not give its component and unit, or a block
/// statement its block.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Given {
    /// The statement part that holds the statement.
    pub arena: Arena,
    pub stmt: hir::StmtId,
    pub within: Within,
    /// Whether it is a block statement, whose formals are visible in the
    /// unit.
    pub block: bool,
    /// The generics and ports of the component, then those of the unit.
    pub lacks: Vec<Lack>,
}

/// A generic or port without a value or subtype, and where that would come
/// from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lack {
    pub key: DeclKey,
    pub stop: Stop,
    pub from: Origin,
}

/// Where a generic or port of a unit or component comes from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Origin {
    /// The associations with it or its parts: the formal part, if there is
    /// one, and the actual, expressions of the statement part.
    Map(Vec<(Option<hir::ExprId>, hir::ExprId)>),
    /// It needs an actual and has none, in the port map or generic map.
    Missing { ports: bool },
    /// The generic or port of the component.
    Local(DeclKey),
    /// An expression of the unit that holds the binding.
    Binding(UnitSource, hir::ExprId),
    /// This generic of the package instance the generic package denotes,
    /// whose origin is the other.
    Package(Box<Self>, Container, DeclKey),
    /// This generic of a package instance whose name means the same in every
    /// design entity.
    Library(Container, DeclKey),
}

/// A fact of an earlier stage that lowering relies on does not hold: a
/// fault of the tool, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broken(pub String);

type R<T> = Result<T, Broken>;

fn broken<T>(what: impl Into<String>) -> R<T> {
    Err(Broken(what.into()))
}

/// How the hierarchy was elaborated: what the block of a header depends on
/// beside the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Limits {
    pub policy: ArchDefault,
    pub instances: usize,
}

/// The unit of the design entity elaborated with `header`, whose ports in
/// `open` leave an index range open, and of whose statements the walk of the
/// hierarchy elaborated what `cut` says.
#[salsa::tracked(returns(clone))]
pub fn design_unit_query(
    db: &dyn Db,
    project: Project,
    header: Header,
    open: OpenPorts,
    cut: Cut,
    limits: Limits,
) -> Result<Arc<Lowered>, Broken> {
    db.note_execution("design_unit");
    unit(db, project, &header, &open, cut, limits).map(Arc::new)
}

fn unit(
    db: &dyn Db,
    project: Project,
    h: &Header,
    open: &OpenPorts,
    cut: Cut,
    limits: Limits,
) -> R<Lowered> {
    let (Some(id), Some(architecture)) = (
        resolve::unit_id(db, h.entity),
        resolve::unit_id(db, h.arch).and_then(|i| i.secondary),
    ) else {
        return broken("the design entity has no name");
    };
    let elaborated =
        elab::elab_block_query(db, project, h.clone(), limits.policy, limits.instances);
    let top = &elaborated.region;
    let mut b = Build::new(db, project, h.arch);
    b.cut = cut;
    b.scope = h.types.clone();
    b.replay = Some(Replay::new(db, project, h, &top.typed));
    b.places = vec![Place::Unit(h.entity), Place::Unit(h.arch)];
    let (entity_span, architecture_span) = (SpanId(0), SpanId(1));
    b.regions.push(Region {
        parent: None,
        label: None,
        kind: RegionKind::DesignEntity,
        undeclared: None,
        span: architecture_span,
    });
    b.steps.push(Step {
        path: String::new(),
        repeated: Vec::new(),
    });
    b.entity = Some(h.entity);
    b.begin(Scope::Region(RegionId(0)), None);
    let generics = b.generics(&h.generics)?;
    b.note_outside();
    let open: FastMap<&DeclKey, &Sub> = open.iter().map(|(k, s)| (k, s)).collect();
    let ports = h
        .ports
        .iter()
        .map(|(k, s)| {
            let open = open.get(k).copied();
            b.port(k, open.map_or(s.as_ref(), Ok).map_err(|e| *e))
        })
        .collect::<R<_>>()?;
    for t in &top.typed {
        b.declared(t)?;
    }
    b.statements(top, dead(&b, &generics))?;
    b.end()?;
    b.own_externals();
    b.number_callees();
    let attributes = b.attributes()?;
    let unit = Unit {
        library: id.library,
        entity: id.primary,
        architecture,
        entity_span,
        architecture_span,
        declarations: b.declarations,
        types: b.types,
        unknowns: b.unknowns,
        generics,
        ports,
        objects: b.objects,
        globals: b.globals,
        regions: b.regions,
        instances: b.instances,
        processes: b.processes,
        subprograms: b.subprograms.list,
        exprs: b.exprs,
        stmts: b.stmts,
        attributes,
        pending: PENDING.to_vec(),
    };
    b.implicit.sort_by_key(|i| (i.site, i.connection));
    Ok(Lowered {
        unit: Arc::new(unit),
        places: b.places,
        gaps: b.gaps,
        steps: b.steps,
        kids: b.kids,
        maps: b.given,
        implicit: b.implicit,
    })
}

/// The generic that has no value because of an error: the statements of the
/// design entity are then not elaborated.
fn dead(b: &Build<'_>, generics: &[Generic]) -> Option<UnknownId> {
    generics.iter().find_map(|g| {
        let GenericKind::Constant(o) = &g.kind else {
            return None;
        };
        let Some(Init::Value(Known::Unknown(u))) = &b.objects[o.index()].init else {
            return None;
        };
        let failed = matches!(
            b.gaps[u.index()].0,
            Gap::Stopped {
                stop: Stop::Failed,
                ..
            }
        );
        failed.then_some(*u)
    })
}

/// The expanded names of the named declarations of a design unit, in order:
/// an attribute specification has the name of the attribute and declares none.
#[cfg(test)]
pub(crate) fn declaration_names(db: &dyn Db, project: Project, unit: UnitSource) -> Vec<String> {
    let table = table(db, Arena::Unit(unit));
    let mut b = Build::new(db, project, unit);
    let ids: Vec<DeclarationId> = table
        .keys
        .iter()
        .flatten()
        .filter(|k| {
            let kind = ty::decl_kind(db, k);
            !matches!(kind, Some(DeclKind::AttributeSpec { .. }))
        })
        .map(|k| b.declaration(k).unwrap())
        .collect();
    ids.into_iter()
        .map(|d| expanded_name(&b.declarations, d))
        .collect()
}

fn table(db: &dyn Db, arena: Arena) -> Arc<Table> {
    let (file, ast, key) = crate::infer::split(arena);
    resolve::table_query(db, file, ast, key)
}

/// The processes, blocks and generate statements of a unit, each by its
/// position among those without a label in the region around it.
struct Unlabelled {
    regions: FastMap<hir::RegionId, u32>,
    /// Those of the processes, with the region around each: one without a
    /// label has no region of its own.
    processes: FastMap<crate::index::FileAstId, (hir::RegionId, u32)>,
}

impl Unlabelled {
    fn new(body: &hir::Body) -> Self {
        let mut out = Self {
            regions: FastMap::default(),
            processes: FastMap::default(),
        };
        let mut lists = vec![(hir::ItemTree::ROOT, body.top.as_slice())];
        while let Some((around, list)) = lists.pop() {
            let mut next = 0;
            for &s in list {
                let st = body.stmt(s);
                let at = next;
                match &st.kind {
                    hir::StmtKind::Process { ast } => {
                        out.processes.insert(*ast, (around, at));
                    }
                    hir::StmtKind::Block { region, body, .. }
                    | hir::StmtKind::ForGenerate { region, body, .. } => {
                        out.regions.insert(*region, at);
                        lists.push((*region, body));
                    }
                    hir::StmtKind::IfGenerate { alternatives } => {
                        for (_, region, body) in alternatives {
                            out.regions.insert(*region, at);
                            lists.push((*region, body));
                        }
                    }
                    hir::StmtKind::CaseGenerate { alternatives, .. } => {
                        for (_, region, body) in alternatives {
                            out.regions.insert(*region, at);
                            lists.push((*region, body));
                        }
                    }
                    _ => continue,
                }
                next += u32::from(st.label.is_none());
            }
        }
        out
    }

    /// The step into the region `r` of a block or generate statement without
    /// a label, an error.
    fn step(&self, r: hir::RegionId) -> Segment {
        Segment::Unlabelled(self.regions.get(&r).copied().unwrap_or(0))
    }
}

/// What a subtype is lowered for: an index range left open is reported at
/// it, once.
struct Holder {
    what: String,
    span: SpanId,
    open: Option<UnknownId>,
    /// Whether an index range left open is part of the subtype, as in the
    /// type of the values of a file (LRM 5.5.1).
    free: bool,
    /// Why an index range is left open.
    gap: Gap,
}

/// The reason a call of a generic subprogram without an actual is unknown.
pub const NOT_CALLED: &str = "calls a subprogram that is not elaborated";

/// The reason an index range of a constant is open though its value is
/// known.
const NO_ELEMENT: &str = "is open, and the value has no element that gives it (LRM 5.3.2.2)";

impl Holder {
    fn new(what: &str, span: SpanId) -> Self {
        Self {
            what: what.to_owned(),
            span,
            open: None,
            free: false,
            gap: Gap::Open,
        }
    }
}

/// What elaboration gives a generic.
enum Actual<'a> {
    Value(&'a Result<eval::Const, Stop>),
    Package(&'a eval::PackageActual),
    Type(&'a Sub, Box<TypeActual>),
    Subprogram(&'a SubActual),
    NotElaborated,
}

/// The declarations of a design unit, or those of a process or subprogram
/// body, with their expressions.
struct Source {
    arena: Arena,
    table: Arc<Table>,
    items: Items,
}

enum Items {
    Unit(Arc<hir::ItemTree>, Arc<hir::DeclExprs>),
    Body(Arc<hir::Body>),
}

impl Source {
    fn tree(&self) -> &hir::ItemTree {
        match &self.items {
            Items::Unit(tree, _) => tree,
            Items::Body(b) => &b.locals,
        }
    }

    /// The expressions of each declaration of the tree.
    fn data(&self) -> &[DeclData] {
        match &self.items {
            Items::Unit(_, data) => &data.decls,
            Items::Body(b) => &b.decl_data,
        }
    }
}

/// The key of a composite subtype lowered before: the evaluated subtype and
/// the generic types visible by address, which `Build::subtypes` keeps
/// alive, the subtype as typing has it, and what its base type and its mark
/// are held by ([`Build::held_by`]): two instances have the same names there.
/// The evaluated subtype does not have what an access type in it designates,
/// which can depend on the block, process or callee that declares the type
/// or its mark ([`Build::elaborated_in`]).
type SubKey = (usize, usize, Subtype, [usize; 2], [Option<Scope>; 2]);

/// The lengths of the tables of a unit at some time.
#[derive(Clone, Copy)]
struct Mark {
    places: usize,
    unknowns: usize,
    declarations: usize,
    types: usize,
    subtypes: usize,
    globals: usize,
    exprs: usize,
    log: usize,
}

/// An entry made while expressions are lowered, to take out with them.
enum Logged {
    Mark(Box<MarkKey>),
    Callee(DeclKey),
    /// An entry of `Build::local`.
    Local(Box<(usize, DeclKey)>),
    /// A callee that waits at this entry of `Build::contexts`.
    Subprogram(usize),
    /// The object that came last, a bound of a subtype.
    Bound,
}

/// The generic types visible, by address, and a type or type mark.
type MarkKey = (usize, Subtype);

type Marks = FastMap<MarkKey, (Option<Arc<TypeScope>>, TypeId)>;

/// Substitutions by the instance and, where a callee of an instance has it,
/// that one's: [`Build::held_by`].
type Substs<'a> = FastMap<(Container, usize), Option<Rc<ty::Subst<'a>>>>;

/// The tables of a unit while it is lowered.
struct Build<'a> {
    db: &'a dyn Db,
    project: Project,
    arch: UnitSource,
    entity: Option<UnitSource>,
    /// The body whose statements are being lowered: a statement part, or a
    /// process in it.
    body: hir::BodyId,
    sources: FastMap<Arena, Rc<Source>>,
    declared: FastMap<Container, DeclarationId>,
    /// The same for what the callees of package instances declare.
    local: FastMap<(usize, DeclKey), DeclarationId>,
    /// The statements without a label of the units looked at.
    unlabelled: FastMap<UnitSource, Rc<Unlabelled>>,
    /// The entries of the bodies of package instances with objects.
    /// Where a callee of an instance declares one: [`Build::held_by`].
    bodies: FastMap<(usize, DeclKey), DeclarationId>,
    declarations: Vec<Declaration>,
    interned: FastMap<Type, TypeId>,
    types: Vec<Type>,
    subtypes: FastMap<SubKey, (Sub, Option<Arc<TypeScope>>, TypeId)>,
    /// The keys of `subtypes`, in the order they came.
    kept: Vec<SubKey>,
    unknowns: Vec<Unknown>,
    objects: Vec<Object>,
    /// The object of each declaration, in the block being lowered and those
    /// around it.
    named: FastMap<DeclKey, ObjectId>,
    /// The entry of each type and type mark an expression has, with the
    /// generic types that keep the address in its key alive.
    marks: Marks,
    /// The same for those a block declares, which can depend on the block:
    /// those of the block being lowered.
    own_marks: Marks,
    /// Whether two subtypes differ in an index range, as asked before.
    differ: FastMap<(TypeId, TypeId), bool>,
    /// Why each subprogram is no callee.
    callees: FastMap<DeclKey, UnknownId>,
    subprograms: subprogram::Callees,
    attributes: attribute::Attributes,
    /// The blocks around what is being lowered, then the process, then the
    /// callees.
    contexts: Vec<subprogram::Context<'a>>,
    shaping: shaping::Shaping,
    /// What the declarations of generic packages are in their instances.
    substs: std::cell::RefCell<Substs<'a>>,
    /// The subtypes declared in callees whose bounds are known only when they
    /// are called.
    dynamics: FastMap<DeclKey, TypeId>,
    accesses: access::Accesses,
    /// What the generic subprograms of the unit and its blocks denote.
    denotes: FastMap<DeclKey, SubActual>,
    outside: subprogram::Outside,
    /// The parameters of class constant of the callees.
    steady: FastSet<ObjectId>,
    /// What the aliases read in callees name.
    alias_ends: FastMap<DeclKey, expr::AliasEnd>,
    /// The subtypes with an element whose index range or range can have
    /// expressions as its bounds. One that was taken out may remain.
    moving: FastSet<TypeId>,
    /// Whether expressions of the callee being lowered have a value in it.
    known_here: FastMap<(Arena, hir::ExprId), bool>,
    /// How many of the reasons hold for which the statement being lowered is
    /// never executed.
    dead: u32,
    /// The keys of `marks` and `callees`, in the order they came.
    log: Vec<Logged>,
    /// The static classes and the conditions that take the condition
    /// operator, of each arena with expressions.
    classes: FastMap<Arena, crate::infer::Classes<'a>>,
    conditions: FastMap<Arena, Rc<FastMap<hir::ExprId, ty::Overload>>>,
    globals: Vec<Global>,
    global: FastMap<DeclKey, GlobalId>,
    externals: external::Externals,
    regions: Vec<Region>,
    instances: Vec<model::Instance>,
    processes: Vec<Process>,
    /// The sensitivity of the statements of each statement part.
    shapes: FastMap<UnitSource, Arc<crate::elab::process::Shapes>>,
    /// The disconnection specifications of each declarative part asked for.
    disconnections: FastMap<(UnitSource, hir::RegionId), Rc<process::Disconnections>>,
    exprs: Vec<Expr>,
    stmts: Vec<Stmt>,
    places: Vec<Place>,
    gaps: Vec<(Gap, Within)>,
    steps: Vec<Step>,
    /// The first block with each message of elaboration, by the generate
    /// statement of the block.
    messages: FastMap<(Loc, elab::ElabIssue), RegionId>,
    kids: Vec<Kid>,
    given: Vec<Given>,
    implicit: Vec<Implicit>,
    /// The same of the statement being lowered, by connection.
    associated: Vec<(u32, ImplicitKind)>,
    /// Whether a function that is not that of the logic package resolves each
    /// of the ports asked for.
    resolved_ports: FastMap<DeclKey, bool>,
    /// The name of the statement being lowered, of those with a label.
    named_statement: Option<Name>,
    /// The entry in `given` of the statement whose associations are being
    /// lowered.
    statement: Option<u32>,
    /// The label of the statement being lowered.
    label: SpanId,
    /// The part of a sequential statement whose expressions are being
    /// lowered.
    around: Option<Around>,
    /// While the conversion of a formal part is lowered.
    port_value: Option<actual::PortValue>,
    /// What the generic types visible in the block being lowered denote.
    scope: Option<Arc<TypeScope>>,
    /// While a component of a package instance is lowered: that instance,
    /// whose actuals the types of its generics and ports are made of, and
    /// the arena that declares the component.
    seen: Option<(Arena, Arc<Instance>)>,
    /// The entry in `given` of the instance whose component is being
    /// lowered.
    component: Option<u32>,
    /// The package instance each generic package denotes.
    packages: FastMap<DeclKey, Container>,
    /// The package instances whose declarations were met so far.
    instantiated: u32,
    /// The block being lowered.
    region: RegionId,
    /// Whether the statements of a process are lowered: what they evaluate
    /// is evaluated when the design runs.
    running: bool,
    /// The evaluators of the block being lowered.
    replay: Option<Replay<'a>>,
    maps: Option<Rc<Maps>>,
    cut: Cut,
    /// The instances and blocks admitted so far, counted as the walk of the
    /// hierarchy counts them.
    admitted: u32,
    /// The instances met so far.
    met: u32,
}

/// Take the entry `t`, which goes with all those from `from` on, out of
/// `interned`, unless an equal one stays.
fn unlist(interned: &mut FastMap<Type, TypeId>, t: Type, from: usize) {
    if let Some(id) = interned.remove(&t)
        && id.index() < from
    {
        interned.insert(t, id);
    }
}

impl<'a> Build<'a> {
    /// Empty tables for a unit of a design entity with this architecture.
    fn new(db: &'a dyn Db, project: Project, arch: UnitSource) -> Self {
        Self {
            db,
            project,
            arch,
            entity: None,
            body: hir::BodyId::Concurrent(arch),
            sources: FastMap::default(),
            declared: FastMap::default(),
            local: FastMap::default(),
            unlabelled: FastMap::default(),
            bodies: FastMap::default(),
            declarations: Vec::new(),
            interned: FastMap::default(),
            types: Vec::new(),
            subtypes: FastMap::default(),
            kept: Vec::new(),
            unknowns: Vec::new(),
            objects: Vec::new(),
            named: FastMap::default(),
            marks: FastMap::default(),
            own_marks: FastMap::default(),
            differ: FastMap::default(),
            callees: FastMap::default(),
            subprograms: subprogram::Callees::default(),
            attributes: attribute::Attributes::default(),
            contexts: Vec::new(),
            shaping: shaping::Shaping::default(),
            substs: std::cell::RefCell::default(),
            dynamics: FastMap::default(),
            accesses: access::Accesses::default(),
            denotes: FastMap::default(),
            outside: Default::default(),
            steady: FastSet::default(),
            alias_ends: FastMap::default(),
            moving: FastSet::default(),
            known_here: FastMap::default(),
            dead: 0,
            log: Vec::new(),
            classes: FastMap::default(),
            conditions: FastMap::default(),
            globals: Vec::new(),
            global: FastMap::default(),
            externals: Default::default(),
            regions: Vec::new(),
            instances: Vec::new(),
            processes: Vec::new(),
            shapes: FastMap::default(),
            disconnections: FastMap::default(),
            exprs: Vec::new(),
            stmts: Vec::new(),
            places: Vec::new(),
            gaps: Vec::new(),
            steps: Vec::new(),
            messages: FastMap::default(),
            kids: Vec::new(),
            given: Vec::new(),
            implicit: Vec::new(),
            associated: Vec::new(),
            resolved_ports: FastMap::default(),
            named_statement: None,
            statement: None,
            label: SpanId(0),
            around: None,
            port_value: None,
            scope: None,
            seen: None,
            component: None,
            packages: FastMap::default(),
            instantiated: 0,
            region: RegionId(0),
            running: false,
            replay: None,
            maps: None,
            cut: Cut::default(),
            admitted: 0,
            met: 0,
        }
    }

    fn source(&mut self, arena: Arena) -> Rc<Source> {
        let db = self.db;
        let new = || {
            let items = match arena {
                Arena::Unit(u) => Items::Unit(hir::item_tree(db, u), hir::decl_exprs(db, u)),
                Arena::Body(b) => Items::Body(hir::body(db, b)),
            };
            Rc::new(Source {
                arena,
                table: table(db, arena),
                items,
            })
        };
        self.sources.entry(arena).or_insert_with(new).clone()
    }

    /// The evaluators of the block being lowered.
    fn replay(&mut self) -> R<&mut Replay<'a>> {
        match &mut self.replay {
            Some(r) => Ok(r),
            None => broken("a value is needed outside of any block"),
        }
    }

    fn at(&mut self, place: Place) -> SpanId {
        self.places.push(place);
        SpanId((self.places.len() - 1) as u32)
    }

    /// The place of the expression `x`, or that of `near` where the source
    /// has none for it.
    fn at_expr(&mut self, arena: Arena, x: hir::ExprId, near: SpanId) -> SpanId {
        let near = self.places[near.index()].clone();
        self.at(Place::Or(Box::new(Place::Expr(arena, x)), Box::new(near)))
    }

    fn span(&mut self, key: &DeclKey) -> SpanId {
        self.at(Place::Decl(key.clone()))
    }

    fn unknown(&mut self, gap: Gap, what: String, span: SpanId) -> UnknownId {
        self.unknowns.push(Unknown { what, span });
        let within = self.within_statement();
        self.gaps.push((gap, within));
        UnknownId((self.unknowns.len() - 1) as u32)
    }

    /// The statement or block being lowered.
    fn within_statement(&self) -> Within {
        Within {
            region: self.region,
            label: self.named_statement.clone(),
        }
    }

    /// The state of the tables, to go back to with [`Build::undo`].
    fn mark(&self) -> Mark {
        Mark {
            places: self.places.len(),
            unknowns: self.unknowns.len(),
            declarations: self.declarations.len(),
            types: self.types.len(),
            subtypes: self.kept.len(),
            globals: self.globals.len(),
            exprs: self.exprs.len(),
            log: self.log.len(),
        }
    }

    /// Take out what the tables got since `m`, which nothing refers to.
    fn undo(&mut self, m: &Mark) {
        while self.log.len() > m.log
            && let Some(l) = self.log.pop()
        {
            match l {
                Logged::Subprogram(level) => self.forget_callee(level),
                Logged::Bound => {
                    self.objects.pop();
                }
                Logged::Local(k) => {
                    self.local.remove(&k);
                }
                Logged::Mark(k) => {
                    self.marks.remove(&k);
                    self.own_marks.remove(&k);
                }
                Logged::Callee(k) => {
                    self.callees.remove(&k);
                }
            }
        }
        for k in self.kept.drain(m.subtypes..) {
            self.subtypes.remove(&k);
        }
        if self.types.len() > m.types {
            self.differ.clear();
        }
        self.accesses
            .forget(m.types, self.types.get(m.types..).unwrap_or_default());
        for t in self.types.drain(m.types..) {
            unlist(&mut self.interned, t, m.types);
        }
        for d in self.declarations.drain(m.declarations..) {
            match &self.places[d.span.index()] {
                Place::Unit(u) => self.declared.remove(&Container::Unit(*u)),
                Place::Decl(k) => self.declared.remove(&Container::Decl(k.clone())),
                _ => None,
            };
        }
        for g in self.globals.drain(m.globals..) {
            if let GlobalOrigin::External(Known::Known(path)) = &g.origin {
                self.externals.forget(path);
            } else if let Place::Decl(k) = &self.places[g.span.index()] {
                self.global.remove(k);
            }
        }
        self.exprs.truncate(m.exprs);
        self.unknowns.truncate(m.unknowns);
        self.gaps.truncate(m.unknowns);
        self.places.truncate(m.places);
    }

    /// Take out what the tables got since `m` but for the reason `u`.
    fn undo_but(&mut self, m: &Mark, u: UnknownId) -> UnknownId {
        if u.index() < m.unknowns {
            self.undo(m);
            return u;
        }
        let unknown = self.unknowns[u.index()].clone();
        let gap = self.gaps[u.index()].0.clone();
        let place = self.places[unknown.span.index()].clone();
        self.undo(m);
        let span = match unknown.span.index() < m.places {
            true => unknown.span,
            false => self.at(place),
        };
        self.unknown(gap, unknown.what, span)
    }

    /// The gap where evaluation stopped at the declaration `key`.
    fn stopped(&self, key: &DeclKey, stop: Stop, subtype: bool) -> Gap {
        Gap::Stopped {
            key: key.clone(),
            stop,
            subtype,
            maps: self.component,
        }
    }

    /// The arena whose evaluator knows the declaration `k`: that of the
    /// process that declares it, or of the architecture.
    fn declaring_arena(&self, k: &DeclKey) -> Arena {
        match k.arena {
            Arena::Body(_) => k.arena,
            Arena::Unit(_) => Arena::Unit(self.arch),
        }
    }

    /// Add an object of the block being lowered, which `key` names there.
    fn object(&mut self, key: &DeclKey, object: Object) -> ObjectId {
        let id = ObjectId(self.objects.len() as u32);
        self.objects.push(object);
        self.named.insert(key.clone(), id);
        id
    }

    /// The declaration `key` of a design unit or body and its place there.
    fn declaration_of(&mut self, key: &DeclKey) -> R<(Rc<Source>, DeclId)> {
        let source = self.source(key.arena);
        match source.table.find(key) {
            Some(d) => Ok((source, d)),
            None => broken(format!("{} is not declared", key.name)),
        }
    }

    /// The subtype indication of an object, as typing sees it.
    fn indication(&self, key: &DeclKey) -> Option<Subtype> {
        let seen = match &self.seen {
            Some((arena, i)) if key.instance.is_none() && *arena == key.arena => Some(DeclKey {
                instance: Some(i.clone()),
                ..key.clone()
            }),
            _ => None,
        };
        match self.decl_type(seen.as_ref().unwrap_or(key)) {
            DeclTy::Object(s) => Some(s),
            _ => None,
        }
    }

    /// The generics of a design entity or block with their actuals.
    fn generics(&mut self, list: &[(DeclKey, elab::Generic)]) -> R<Vec<Generic>> {
        // The types of the generic packages can be those of the constants
        // before them.
        for (k, g) in list {
            if let elab::Generic::Package(p) = g {
                self.name_package(k, p);
            }
        }
        list.iter().map(|(k, g)| self.generic(k, g)).collect()
    }

    /// Take note of the package instance the generic package `k` denotes.
    fn name_package(&mut self, k: &DeclKey, p: &eval::PackageActual) {
        let site = match p {
            eval::PackageActual::Named(c) | eval::PackageActual::Block(c, _) => Some(c),
            eval::PackageActual::Elaborated(p) => p.site(),
        };
        if let Some(c) = site {
            self.packages.insert(k.clone(), c.clone());
        }
    }

    fn generic(&mut self, key: &DeclKey, g: &elab::Generic) -> R<Generic> {
        let (source, d) = self.declaration_of(key)?;
        let kind = source.tree().decl(d).kind.clone();
        if let elab::Generic::Subprogram(s) = g {
            self.denotes.insert(key.clone(), s.clone());
        }
        let actual = self.actual_of(key, g)?;
        self.generic_as(key, &kind, actual)
    }

    fn actual_of<'g>(&self, key: &DeclKey, g: &'g elab::Generic) -> R<Actual<'g>> {
        Ok(match g {
            elab::Generic::Value(v) => Actual::Value(v),
            elab::Generic::Package(p) => Actual::Package(p),
            elab::Generic::Type { sub, .. } => {
                let Some(a) = self.scope.as_ref().and_then(|s| s.get(key)) else {
                    return broken(format!(
                        "the actual of generic type {} is no type",
                        key.name
                    ));
                };
                Actual::Type(sub, Box::new(a.clone()))
            }
            elab::Generic::Subprogram(s) => Actual::Subprogram(s),
            elab::Generic::Other => Actual::NotElaborated,
        })
    }

    /// The generic `key`, declared as `kind`, with its actual.
    fn generic_as(&mut self, key: &DeclKey, kind: &DeclKind, actual: Actual<'_>) -> R<Generic> {
        let span = self.span(key);
        let name = &key.name;
        let kind = match (kind, actual) {
            (_, Actual::Value(v)) => GenericKind::Constant(self.constant(key, v, span)?),
            (_, Actual::Package(p)) => GenericKind::Package(self.package(key, p, span)?),
            (_, Actual::Type(s, a)) => GenericKind::Type(self.actual_type(key, s, *a, span)?),
            (_, Actual::Subprogram(s)) => {
                GenericKind::Subprogram(Known::Known(self.subprogram_actual(s)?))
            }
            (kind, Actual::NotElaborated) => match class_word(kind) {
                Some(class) => {
                    let u = self.not_elaborated(class, key, span);
                    match kind {
                        DeclKind::InterfaceType => GenericKind::Type(Known::Unknown(u)),
                        DeclKind::InterfacePackage { .. } => {
                            GenericKind::Package(Known::Unknown(u))
                        }
                        _ => GenericKind::Subprogram(Known::Unknown(u)),
                    }
                }
                // Declared as a signal, variable or file, which is an error.
                None => GenericKind::Constant(self.constant(key, &Err(Stop::Failed), span)?),
            },
        };
        Ok(Generic {
            name: name.clone(),
            kind,
            span,
        })
    }

    fn not_elaborated(&mut self, class: &str, key: &DeclKey, span: SpanId) -> UnknownId {
        let what = format!("what generic {class} {} denotes", key.name);
        self.unknown(Gap::Denoted(key.clone(), self.component), what, span)
    }

    /// The subtype a generic type denotes (LRM 6.5.3).
    fn actual_type(
        &mut self,
        key: &DeclKey,
        s: &Sub,
        a: TypeActual,
        span: SpanId,
    ) -> R<Known<TypeId>> {
        let mut holder = Holder::new(&format!("generic type {}", key.name), span);
        holder.free = true;
        self.within(a.scope, |b| b.subtype(s, &a.subtype, &mut holder))
    }

    /// Lower something where the generic types denote what `scope` says.
    fn within<T>(&mut self, scope: Option<Arc<TypeScope>>, f: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::replace(&mut self.scope, scope);
        let out = f(self);
        self.scope = outer;
        out
    }

    fn subprogram_actual(&mut self, s: &SubActual) -> R<SubprogramActual> {
        Ok(match s {
            SubActual::Declared(k) => SubprogramActual::Declared(self.declaration(k)?),
            SubActual::Predefined { of, name, params } => SubprogramActual::Predefined {
                of: self.base(of)?,
                operation: operation(name, *params),
            },
        })
    }

    /// The package instance the generic package `key` denotes.
    fn package(
        &mut self,
        key: &DeclKey,
        actual: &eval::PackageActual,
        span: SpanId,
    ) -> R<Known<PackageActual>> {
        let p = match actual {
            eval::PackageActual::Named(c) | eval::PackageActual::Block(c, _) => {
                return Ok(Known::Known(PackageActual::Library(self.container(c)?)));
            }
            eval::PackageActual::Elaborated(p) => p,
        };
        let site = Container::Decl(key.clone());
        let types = ty::instance_types(self.db, self.project, site.clone());
        let found = match &types.of {
            Some(of @ Uninstantiated::Package(package)) => {
                ty::shape(self.db, self.project, &site, of).map(|s| (package, s))
            }
            _ => None,
        };
        // The declaration of the generic names no package, whatever its
        // actual is: an error (LRM 6.5.5).
        let Some((package, shape)) = found else {
            let gap = self.stopped(key, Stop::Failed, false);
            let what = format!("what generic package {} denotes", key.name);
            return Ok(Known::Unknown(self.unknown(gap, what, span)));
        };
        let package = self.container(package)?;
        let instance = Arc::new(Instance::new(site, shape.inst.depth));
        let seen = |f: &DeclKey| DeclKey {
            instance: Some(instance.clone()),
            ..f.clone()
        };
        for f in &types.formals {
            if let Some(p) = p.generic_package(&f.key) {
                self.name_package(&seen(&f.key), &p);
            }
        }
        let mut generics = Vec::with_capacity(types.formals.len());
        for f in &types.formals {
            let nested = p.generic_package(&f.key);
            let scope = self.scope.clone();
            let typed = scope.as_ref().and_then(|s| s.get(&seen(&f.key)));
            let chosen = scope.as_ref().and_then(|s| s.subprogram(&seen(&f.key)));
            let actual = match (p.generic(self.db, &f.key), &nested, typed) {
                (Some(DeclVal::Constant(v)), ..) => Actual::Value(v),
                (_, Some(p), _) => Actual::Package(p),
                (Some(DeclVal::Subtype(Ok(s))), _, Some(t)) => Actual::Type(s, Box::new(t.clone())),
                _ => match chosen {
                    Some(s) => Actual::Subprogram(s),
                    None => Actual::NotElaborated,
                },
            };
            generics.push(self.generic_as(&seen(&f.key), &f.kind, actual)?);
        }
        Ok(Known::Known(PackageActual::Local { package, generics }))
    }

    fn constant(
        &mut self,
        key: &DeclKey,
        v: &Result<eval::Const, Stop>,
        span: SpanId,
    ) -> R<ObjectId> {
        let (ty, value) = self.value_of(key, &format!("generic {}", key.name), v, span)?;
        let object = Object {
            name: key.name.clone(),
            kind: ObjectKind::Constant,
            ty,
            init: Some(Init::Value(value)),
            region: self.region,
            package: None,
            span,
        };
        Ok(self.object(key, object))
    }

    /// The subtype and the value of the constant `key`.
    fn value_of(
        &mut self,
        key: &DeclKey,
        what: &str,
        v: &Result<eval::Const, Stop>,
        span: SpanId,
    ) -> R<(Known<TypeId>, Known<Value>)> {
        let mut holder = Holder::new(what, span);
        // A generate parameter whose range typing knows no type of has that
        // of its value.
        let indication = self.indication(key).or_else(|| match v {
            Ok(c) if matches!(c.sub, Sub::Scalar(_)) => Some(Subtype::of(c.sub.ty().clone())),
            _ => None,
        });
        // No generic constant is of an access type (LRM 6.5.2): its value is
        // that of a declaration with an error.
        let known = match v {
            Ok(c) => value_of_constant(&c.value)
                .map(|v| (c, v))
                .ok_or(Stop::Failed),
            Err(stop) => Err(*stop),
        };
        match known {
            Ok((c, v)) => {
                let Some(d) = &indication else {
                    return broken(format!("{what} has a value and no type"));
                };
                holder.gap = Gap::Unsupported(NO_ELEMENT);
                let sub = constrained(&c.sub, &c.value);
                Ok((self.subtype(&sub, d, &mut holder)?, Known::Known(v)))
            }
            Err(stop) => {
                let value = self.unknown(
                    self.stopped(key, stop, false),
                    format!("the value of {what}"),
                    span,
                );
                // An open index range is as unknown as the value that would
                // give it.
                holder.open = Some(value);
                // The subtype can be known without the value.
                let (source, d) = self.declaration_of(&key.uninstantiated())?;
                let fixed = match source.data().get(d.0 as usize) {
                    Some(DeclData::Object { subtype, .. }) => {
                        self.evaluate(key, |ev| ev.indication(*subtype))?
                    }
                    _ => None,
                };
                let ty = match (&indication, fixed) {
                    (Some(d), Some(Ok(s))) => self.subtype(&s, d, &mut holder)?,
                    _ => Known::Unknown(value),
                };
                Ok((ty, Known::Unknown(value)))
            }
        }
    }

    fn port(&mut self, key: &DeclKey, sub: Result<&Sub, Stop>) -> R<Port> {
        let span = self.span(key);
        let name = &key.name;
        let (source, d) = self.declaration_of(key)?;
        let DeclKind::InterfaceObject { mode, .. } = source.tree().decl(d).kind else {
            return broken(format!("{name} is no port"));
        };
        let what = format!("port {name}");
        let ty = self.signal_type(key, &what, sub, span)?;
        let resolution = self.signal_resolution(key, &what, &ty, span)?;
        // A default of a port of mode linkage is an error (LRM 6.5.2).
        let init = match source.data().get(d.0 as usize) {
            Some(DeclData::Object { init: Some(x), .. }) if mode != hir::Mode::Linkage => {
                let value = self.default(key, &what, *x, sub, &ty, span)?;
                Some(Init::Value(value))
            }
            _ => None,
        };
        let object = Object {
            name: name.clone(),
            kind: ObjectKind::Port { resolution },
            ty,
            init,
            region: self.region,
            package: None,
            span,
        };
        Ok(Port {
            object: self.object(key, object),
            mode: mode.into(),
        })
    }

    /// The holder of the subtype of the object `key`. An index range of a
    /// signal or variable is open for an error alone (LRM 5.3.2.2).
    fn holder(&self, key: &DeclKey, what: &str, span: SpanId) -> Holder {
        let mut holder = Holder::new(what, span);
        let kind = ty::decl_kind(self.db, key);
        if let Some(DeclKind::Signal(_) | DeclKind::Variable { .. }) = kind {
            holder.gap = self.stopped(key, Stop::Failed, true);
        }
        holder
    }

    /// The subtype of the signal `key`.
    fn signal_type(
        &mut self,
        key: &DeclKey,
        what: &str,
        sub: Result<&Sub, Stop>,
        span: SpanId,
    ) -> R<Known<TypeId>> {
        let mut holder = self.holder(key, what, span);
        let indication = self.indication(key);
        // No signal is of an access, file or protected type (LRM 6.4.2.3,
        // 6.5.2): typing reports it.
        let sub = match sub {
            Ok(Sub::Other(_)) => Err(Stop::Failed),
            sub => sub,
        };
        Ok(match (sub, &indication) {
            (Ok(s), Some(d)) => self.subtype(s, d, &mut holder)?,
            (Ok(_), None) => return broken(format!("{what} has a subtype and no type")),
            (Err(stop), _) => Known::Unknown({
                let gap = self.stopped(key, stop, true);
                self.unknown(gap, format!("the subtype of {what}"), span)
            }),
        })
    }

    /// How the signal `key` of the subtype `ty` is resolved.
    fn signal_resolution(
        &mut self,
        key: &DeclKey,
        what: &str,
        ty: &Known<TypeId>,
        span: SpanId,
    ) -> R<Resolution> {
        let mark = self.mark();
        let resolution = match self.indication(key) {
            Some(s) => self.resolution(&s, 0)?,
            None => None,
        };
        if resolution.is_none() {
            self.undo(&mark);
        }
        Ok(match (resolution, ty) {
            (Some(r), _) => r,
            // One entry is enough where the subtype is not known either.
            (None, Known::Unknown(u)) => Resolution::Unknown(*u),
            // An indication with an error, or parts nested past the limit.
            (None, Known::Known(_)) => {
                let gap = self.stopped(key, Stop::NotStatic(Why::Typing), true);
                let what = format!("how {what} is resolved");
                Resolution::Unknown(self.unknown(gap, what, span))
            }
        })
    }

    fn intern(&mut self, t: Type) -> TypeId {
        if let Some(&id) = self.interned.get(&t) {
            return id;
        }
        let id = TypeId(self.types.len() as u32);
        self.types.push(t.clone());
        self.interned.insert(t, id);
        id
    }

    /// The entry of the evaluated subtype `s` that `d` indicates, after
    /// those it is made of.
    fn subtype(&mut self, s: &Sub, d: &Subtype, holder: &mut Holder) -> R<Known<TypeId>> {
        if self.accesses.depth > 0 {
            return self.any_subtype(s, d, holder);
        }
        let before = self.mark();
        let t = self.any_subtype(s, d, holder)?;
        if !std::mem::take(&mut self.accesses.late) {
            return Ok(t);
        }
        self.settle_accesses()?;
        self.accesses.late = false;
        Ok(self.unite(&before, t))
    }

    fn any_subtype(&mut self, s: &Sub, d: &Subtype, holder: &mut Holder) -> R<Known<TypeId>> {
        let base = match &d.base {
            Ty::Decl(k) => Some(k),
            _ => None,
        };
        if (base.into_iter().chain(&d.mark)).any(|k| self.is_uninstantiated(k)) {
            let what = format!("the subtype of {}", holder.what);
            let gap = Gap::Unsupported(subprogram::UNINSTANTIATED);
            return Ok(Known::Unknown(self.unknown(gap, what, holder.span)));
        }
        if let Some(k) = self.generic_type(&d.base) {
            let Some((d, scope)) = self.denoted(&k, d) else {
                let what = format!("the subtype of {}", holder.what);
                let gap = Gap::Unsupported("is of a generic type, which is not elaborated");
                return Ok(Known::Unknown(self.unknown(gap, what, holder.span)));
            };
            return self.within(scope, |b| b.subtype(s, &d, holder));
        }
        // An evaluated composite subtype has one entry however often it is
        // used, and is walked once.
        let address = match s {
            Sub::Array(a) => Arc::as_ptr(a) as usize,
            Sub::Record(r) => Arc::as_ptr(r) as usize,
            Sub::Scalar(_) | Sub::Other(_) => return self.new_subtype(s, d, holder),
        };
        let scope = self.scope.as_ref().map_or(0, |s| Arc::as_ptr(s) as usize);
        let held = [base, d.mark.as_ref()].map(|k| k.map_or(0, |k| self.held_by(k)));
        let places = [base, d.mark.as_ref()].map(|k| self.elaborated_in(k?));
        let key = (address, scope, d.clone(), held, places);
        if let Some((_, _, t)) = self.subtypes.get(&key) {
            return Ok(Known::Known(*t));
        }
        let known = self.unknowns.len();
        let (mark, open) = (self.mark(), holder.open);
        self.accesses.depth += 1;
        let t = self.new_subtype(s, d, holder)?;
        self.accesses.depth -= 1;
        let t = match t {
            // Its other parts are of no use.
            Known::Unknown(u) => {
                holder.open = open;
                Known::Unknown(self.undo_but(&mark, u))
            }
            t => t,
        };
        if let Known::Known(t) = t
            && self.unknowns.len() == known
            && closed(s)
        {
            let kept = (s.clone(), self.scope.clone(), t);
            self.subtypes.insert(key.clone(), kept);
            self.kept.push(key);
        }
        Ok(t)
    }

    fn new_subtype(&mut self, s: &Sub, d: &Subtype, holder: &mut Holder) -> R<Known<TypeId>> {
        let kind = match s {
            Sub::Scalar(s) => {
                let mark = d.mark.as_ref().filter(|_| d.constraint.is_none());
                if let Some(t) = self.scalar(s, &d.base, mark, holder)? {
                    return Ok(Known::Known(t));
                }
                // Only an error gives a subtype of another type than its mark.
                let gap = match self.places[holder.span.index()].clone() {
                    Place::Decl(key) => self.stopped(&key, Stop::Failed, true),
                    _ => Gap::Unsupported("is of another type than its mark"),
                };
                let what = format!("the subtype of {}", holder.what);
                return Ok(Known::Unknown(self.unknown(gap, what, holder.span)));
            }
            Sub::Array(a) => match self.array(a, d, holder)? {
                Ok(kind) => kind,
                Err(u) => return Ok(Known::Unknown(u)),
            },
            Sub::Record(r) => {
                let Some(ty::TypeKind::Record { fields: declared }) = self.definition(&d.base)
                else {
                    return broken(format!("{} has a record subtype of no record", holder.what));
                };
                if declared.len() != r.fields.len() {
                    return broken(format!("{} has a record of another type", holder.what));
                }
                let mut fields = Vec::with_capacity(r.fields.len());
                for ((name, sub), (_, d)) in r.fields.iter().zip(declared.iter()) {
                    match self.subtype(sub, d, holder)? {
                        Known::Known(ty) => fields.push(Field {
                            name: name.clone(),
                            ty,
                        }),
                        unknown => return Ok(unknown),
                    }
                }
                TypeKind::Record { fields }
            }
            Sub::Other(o) => match self.definition(&d.base) {
                Some(ty::TypeKind::Access { .. }) => return self.access(o, d, holder),
                Some(ty::TypeKind::File { of, .. }) => TypeKind::File {
                    of: self.file_values(&of, holder)?,
                },
                Some(ty::TypeKind::Protected) => TypeKind::Protected,
                _ => return broken(format!("{} has a subtype of another type", holder.what)),
            },
        };
        // The mark names the subtype unless a constraint follows it, or a
        // value or actual gave it an index range.
        let mut of_key = |k: &DeclKey| ty::decl_type(self.db, self.project, k);
        let filled = closed(s) && ty::fully_constrained(d, &mut of_key) == Some(false);
        let mark = d
            .mark
            .as_ref()
            .filter(|_| d.constraint.is_none() && !filled);
        Ok(Known::Known(self.entry(&d.base, mark, kind)?))
    }

    /// The subtype of the values of a file type (LRM 5.5.1).
    fn file_values(&mut self, of: &Subtype, holder: &Holder) -> R<Known<TypeId>> {
        let mut values = Holder::new(&format!("the values of {}", holder.what), holder.span);
        values.free = true;
        let sub = match &of.mark {
            Some(k) => {
                let arena = self.declaring_arena(k);
                match self.replay()?.ev(arena).decl_value(k) {
                    DeclVal::Subtype(s) => s,
                    _ => Err(Stop::NotStatic(Why::Typing)),
                }
            }
            None => Err(Stop::NotStatic(Why::Typing)),
        };
        match (sub, &of.mark) {
            (Ok(s), _) => self.subtype(&s, of, &mut values),
            (Err(stop), Some(key)) => {
                let gap = self.stopped(key, stop, false);
                let what = format!("the subtype of {}", values.what);
                Ok(Known::Unknown(self.unknown(gap, what, holder.span)))
            }
            (Err(_), None) => broken(format!("{} is of no type", values.what)),
        }
    }

    /// The generic type `t` is, if it is one.
    fn generic_type(&self, t: &Ty) -> Option<DeclKey> {
        match t {
            Ty::Decl(k) if matches!(ty::decl_kind(self.db, k), Some(DeclKind::InterfaceType)) => {
                Some(k.clone())
            }
            _ => None,
        }
    }

    /// The subtype `d` of the generic type `k` as a subtype of the actual of
    /// `k` (LRM 6.5.3), and what the generic types it is made of denote.
    fn denoted(&self, k: &DeclKey, d: &Subtype) -> Option<(Subtype, Option<Arc<TypeScope>>)> {
        // The scope names the generics of a component without the package
        // instance that declares it.
        let own = match (&self.seen, &k.instance) {
            (Some((arena, i)), Some(j)) if *arena == k.arena && i == j => Some(k.uninstantiated()),
            _ => None,
        };
        let scope = self.scope.as_ref()?;
        let a = (scope.get(k))
            .or_else(|| scope.get(own.as_ref()?))
            .cloned()?;
        let itself = d.mark.as_ref().is_none_or(|m| m == k)
            && d.constraint.is_none()
            && d.resolution.is_none();
        let subtype = match itself {
            true => a.subtype,
            false => Subtype {
                base: a.subtype.base,
                ..d.clone()
            },
        };
        Some((subtype, a.scope))
    }

    fn definition(&self, t: &Ty) -> Option<ty::TypeKind> {
        let Ty::Decl(k) = t else {
            return None;
        };
        match self.decl_type(k) {
            DeclTy::Type(t) => Some(t.kind),
            _ => None,
        }
    }

    fn base(&mut self, t: &Ty) -> R<BaseType> {
        Ok(match t {
            Ty::Decl(k) => BaseType::Declared(self.declaration(k)?),
            Ty::UniversalInteger => BaseType::UniversalInteger,
            Ty::UniversalReal => BaseType::UniversalReal,
            Ty::Error => return broken("a subtype of an erroneous type was evaluated"),
        })
    }

    fn entry(&mut self, base: &Ty, mark: Option<&DeclKey>, kind: TypeKind) -> R<TypeId> {
        let base = self.base(base)?;
        let mark = mark.map(|k| self.declaration(k)).transpose()?;
        Ok(self.intern(Type { base, mark, kind }))
    }

    /// The entry of the scalar subtype `s` of the type `base`; none where it is
    /// of another type.
    fn scalar(
        &mut self,
        s: &Scalar,
        base: &Ty,
        mark: Option<&DeclKey>,
        holder: &Holder,
    ) -> R<Option<TypeId>> {
        let kind = match (s.kind, s.range.left, s.range.right) {
            (Kind::Real, Num::R(left), Num::R(right)) => TypeKind::Floating {
                range: Bounds::Static(Range {
                    left: Real::new(left.get()),
                    direction: s.range.dir.into(),
                    right: Real::new(right.get()),
                }),
            },
            (kind, Num::I(left), Num::I(right)) => {
                let range = Bounds::Static(Range {
                    left,
                    direction: s.range.dir.into(),
                    right,
                });
                match (kind, self.definition(base)) {
                    (Kind::Enum(_), Some(ty::TypeKind::Enumeration { literals })) => {
                        TypeKind::Enumeration {
                            literals: literals.to_vec(),
                            range,
                        }
                    }
                    (Kind::Phys, Some(ty::TypeKind::Physical { units })) => TypeKind::Physical {
                        units: self.units(base, &units, holder)?,
                        range,
                    },
                    (Kind::Int, _) => TypeKind::Integer { range },
                    _ => return Ok(None),
                }
            }
            _ => return broken(format!("{} has a range of another type", holder.what)),
        };
        self.entry(base, mark, kind).map(Some)
    }

    /// The units of a physical type with their positions, which are
    /// locally static (LRM 5.2.4.1).
    fn units(&mut self, t: &Ty, units: &[Name], holder: &Holder) -> R<Vec<PhysicalUnit>> {
        let Ty::Decl(key) = t else {
            return broken("a physical type is not declared");
        };
        let table = table(self.db, key.arena);
        let values = eval::arena_values(self.db, self.project, key.arena);
        let mut out = Vec::with_capacity(units.len());
        for name in units {
            let found = table.keys.iter().zip(&values.decls).find_map(|(k, v)| {
                let k = k.as_ref()?;
                match v {
                    DeclVal::Unit(p) if k.name == *name && k.region == key.region => {
                        Some((k.clone(), *p))
                    }
                    _ => None,
                }
            });
            let position = match found {
                Some((_, Ok(p))) => Known::Known(p),
                Some((key, Err(stop))) => Known::Unknown(self.unknown(
                    self.stopped(&key, stop, false),
                    format!("the position of physical unit {name}"),
                    holder.span,
                )),
                None => return broken(format!("physical unit {name} is not declared")),
            };
            out.push(PhysicalUnit {
                name: name.clone(),
                position,
            });
        }
        Ok(out)
    }

    fn array(
        &mut self,
        a: &ArraySub,
        d: &Subtype,
        holder: &mut Holder,
    ) -> R<Result<TypeKind, UnknownId>> {
        let Some(ty::TypeKind::Array {
            indices, element, ..
        }) = self.definition(&d.base)
        else {
            return broken(format!("{} has an array subtype of no array", holder.what));
        };
        if indices.len() != a.index.len() {
            return broken(format!("{} has an array of another type", holder.what));
        }
        let mut indexes = Vec::with_capacity(a.index.len());
        for (i, (s, d_index)) in a.index.iter().zip(&indices).enumerate() {
            let ty = match &d_index.subtype {
                Some(t) => {
                    let mark = t.mark.as_ref().filter(|_| t.constraint.is_none());
                    self.scalar(s, &t.base, mark, holder)?
                }
                None => self.scalar(s, &beside(&s.ty, &d.base), None, holder)?,
            };
            let Some(ty) = ty else {
                return broken(format!("{} has an index of another type", holder.what));
            };
            let range = match a.bounds.as_ref().and_then(|b| b.get(i)) {
                Some(b) => IndexRange::Static(range(b)),
                None if holder.free => IndexRange::Open,
                None => IndexRange::Unknown(self.open(holder)),
            };
            indexes.push(Index { ty, range });
        }
        Ok(match self.subtype(&a.element, &element, holder)? {
            Known::Known(element) => Ok(TypeKind::Array { indexes, element }),
            Known::Unknown(u) => Err(u),
        })
    }

    fn open(&mut self, holder: &mut Holder) -> UnknownId {
        if let Some(u) = holder.open {
            return u;
        }
        let u = self.unknown(
            holder.gap.clone(),
            format!("an index range of {}", holder.what),
            holder.span,
        );
        holder.open = Some(u);
        u
    }

    /// The entry of a declaration outside the unit's own tables.
    fn declaration(&mut self, k: &DeclKey) -> R<DeclarationId> {
        match self.held_by(k) {
            0 => self.container(&Container::Decl(k.clone())),
            by => self.local_declaration(k, by),
        }
    }

    /// The entry of the declaration `k` of the body of a subprogram, or of a
    /// package instance declared there, as the package instance has it that
    /// the subprogram is of.
    fn local_declaration(&mut self, k: &DeclKey, by: usize) -> R<DeclarationId> {
        let of = (by, k.clone());
        if let Some(&id) = self.local.get(&of) {
            return Ok(id);
        }
        let uninstantiated = Some(match k.instance {
            Some(_) => self.declaration(&k.uninstantiated())?,
            None => self.container(&Container::Decl(k.clone()))?,
        });
        let (library, path) = self.local_path(k)?;
        let span = self.span(k);
        let id = DeclarationId(self.declarations.len() as u32);
        self.declarations.push(Declaration {
            library,
            path,
            uninstantiated,
            span,
        });
        self.local.insert(of.clone(), id);
        self.log.push(Logged::Local(Box::new(of)));
        Ok(id)
    }

    /// The way to the declaration `k`, through the instances that the callees
    /// around it are of.
    fn local_path(&mut self, k: &DeclKey) -> R<(Name, Vec<Segment>)> {
        if self.held_by(k) == 0 {
            return self.path(k);
        }
        if let Some(i) = &k.instance {
            let Container::Decl(c) = &i.container else {
                return self.path(k);
            };
            let (library, mut path) = self.local_path(c)?;
            let from = i.depth as usize;
            if self.in_body(k, from) {
                path.push(Segment::Body);
            }
            self.path_from(k, from, &mut path)?;
            return Ok((library, path));
        }
        let (Arena::Body(b), Some(i)) = (k.arena, self.instance_of(k.arena).cloned()) else {
            return broken(format!("{} is local to no body", k.name));
        };
        let own = self.specification(b)?;
        let (library, mut path) = match own.arena {
            // Declared in a callee of the instance, and not by it.
            Arena::Body(_) if self.held_by(&own) == self.held_by(k) => self.local_path(&own)?,
            _ => {
                let own = self.declared_first(&own);
                self.local_path(&DeclKey {
                    instance: Some(i),
                    ..own
                })?
            }
        };
        self.path_from(k, 0, &mut path)?;
        Ok((library, path))
    }

    /// The entry of a design unit or of a declaration.
    fn container(&mut self, c: &Container) -> R<DeclarationId> {
        if let Some(&id) = self.declared.get(c) {
            return Ok(id);
        }
        let ((library, path), uninstantiated, place) = match c {
            Container::Unit(u) => (self.unit_path(*u)?, None, Place::Unit(*u)),
            Container::Decl(k) => {
                let uninstantiated = match k.instance {
                    Some(_) => Some(self.declaration(&k.uninstantiated())?),
                    None => None,
                };
                let way = self.path(k)?;
                // Seen through its uninstantiated package in the place of an
                // instance, an error (LRM 6.5.7.2), it is that declaration.
                if let Some(id) = uninstantiated {
                    let own = &self.declarations[id.index()];
                    if (&own.library, &own.path) == (&way.0, &way.1) {
                        self.declared.insert(c.clone(), id);
                        return Ok(id);
                    }
                }
                (way, uninstantiated, Place::Decl(k.clone()))
            }
        };
        self.places.push(place);
        let span = SpanId((self.places.len() - 1) as u32);
        let id = DeclarationId(self.declarations.len() as u32);
        self.declarations.push(Declaration {
            library,
            path,
            uninstantiated,
            span,
        });
        self.declared.insert(c.clone(), id);
        Ok(id)
    }

    /// The entry of the body of the package instance `k`, that of its
    /// uninstantiated package being `body`. It is where the instance is.
    fn instance_body(&mut self, k: &DeclKey, body: &Container) -> R<DeclarationId> {
        let of = (self.held_by(k), k.clone());
        if let Some(&id) = self.bodies.get(&of) {
            return Ok(id);
        }
        let (library, mut path) = self.local_path(k)?;
        path.push(Segment::Body);
        let uninstantiated = Some(self.container(body)?);
        let span = self.span(k);
        let id = DeclarationId(self.declarations.len() as u32);
        self.declarations.push(Declaration {
            library,
            path,
            uninstantiated,
            span,
        });
        self.bodies.insert(of, id);
        Ok(id)
    }

    /// The way to a declaration from its library: through the package
    /// instance it is seen through, if any, and then the regions around it.
    fn path(&mut self, k: &DeclKey) -> R<(Name, Vec<Segment>)> {
        // The instances around the declaration, innermost first. They nest as
        // deep as the source does, so they are walked and not recursed into.
        let mut within = vec![k];
        let (library, mut path) = loop {
            let k = within[within.len() - 1];
            match (&k.instance, k.arena) {
                (Some(i), _) => match &i.container {
                    Container::Unit(u) => break self.unit_path(*u)?,
                    Container::Decl(c) => within.push(c),
                },
                (None, Arena::Unit(u)) => break self.unit_path(u)?,
                (None, Arena::Body(b)) => break self.body_path(b)?,
            }
        };
        while let Some(k) = within.pop() {
            let from = k.instance.as_ref().map_or(0, |i| i.depth as usize);
            if k.instance.is_some() && self.in_body(k, from) {
                path.push(Segment::Body);
            }
            self.path_from(k, from, &mut path)?;
        }
        Ok((library, path))
    }

    /// The steps of the regions around the declaration `k` after the first
    /// `from`, then of the declaration, each as the uninstantiated package
    /// declares it.
    fn path_from(&mut self, k: &DeclKey, from: usize, path: &mut Vec<Segment>) -> R<()> {
        for (i, seg) in k.region.iter().enumerate().skip(from) {
            match seg {
                RegionSeg::Decl(name, which) => self.step(
                    &DeclKey {
                        arena: k.arena,
                        region: k.region[..i].into(),
                        name: name.clone(),
                        which: which.clone(),
                        instance: None,
                    },
                    path,
                )?,
                RegionSeg::Ast(ast) => self.block_step(k.arena, *ast, path)?,
                _ => return broken(format!("{} is local to a statement", k.name)),
            }
        }
        self.step(&k.uninstantiated(), path)
    }

    /// The way to the process or subprogram with the body `b`, whose
    /// declarative region the declarations of `b` are in (LRM 12.1).
    fn body_path(&mut self, b: hir::BodyId) -> R<(Name, Vec<Segment>)> {
        let (unit, ast) = match b {
            hir::BodyId::Concurrent(u) => return self.unit_path(u),
            hir::BodyId::Process(u, ast) => (u, ast),
            hir::BodyId::Subprogram(u, _) => {
                let scope = hir::body_scope(self.db, b);
                let arena = scope.parent.map_or(Arena::Unit(u), Arena::Body);
                let key = scope
                    .decl
                    .and_then(|d| table(self.db, arena).key(d).cloned());
                let Some(key) = key else {
                    return broken("a subprogram body has no name");
                };
                return self.path(&self.declared_first(&key));
            }
        };
        let arena = Arena::Unit(unit);
        let source = self.source(arena);
        let tree = source.tree();
        let Some(&(region, position)) = self.unlabelled(unit).processes.get(&ast) else {
            return broken("a process is no statement of its unit");
        };
        let mut steps = Vec::new();
        let mut around = Some(region);
        while let Some(r) = around {
            match tree.region(r).owner {
                hir::Owner::Block { ast }
                | hir::Owner::ForGenerate { ast }
                | hir::Owner::Alternative { ast, .. } => steps.push(ast),
                _ => {}
            }
            around = tree.region(r).parent;
        }
        let (library, mut path) = self.unit_path(unit)?;
        while let Some(ast) = steps.pop() {
            self.block_step(arena, ast, &mut path)?;
        }
        path.push(match self.labelled(arena, ast)? {
            Some(label) => label,
            None => Segment::Unlabelled(position),
        });
        Ok((library, path))
    }

    /// The declaration of the subprogram `k` that its body completes where
    /// both are in one region, or `k` itself (LRM 4.3).
    fn declared_first(&self, k: &DeclKey) -> DeclKey {
        let resolved = resolve::resolved(self.db, self.project, k.arena);
        let spec = resolved.specs.iter().find(|(body, _)| body == k);
        match spec {
            Some((_, s)) if s.arena == k.arena && s.region == k.region => s.clone(),
            _ => k.clone(),
        }
    }

    /// Whether `k`, seen through an instance, is declared in the body of the
    /// package, which `depth` regions lead to.
    fn in_body(&self, k: &DeclKey, depth: usize) -> bool {
        match k.region[..depth.min(k.region.len())].split_last() {
            None => resolve::unit_id(self.db, k.arena.unit())
                .is_some_and(|u| u.kind == crate::index::UnitKind::PackageBody),
            Some((RegionSeg::Decl(name, which), around)) => {
                let package = DeclKey {
                    arena: k.arena,
                    region: around.into(),
                    name: name.clone(),
                    which: which.clone(),
                    instance: None,
                };
                is_body(ty::decl_kind(self.db, &package))
            }
            Some(_) => false,
        }
    }

    /// The step into the block statement or generate alternative at `ast`,
    /// from the region around it.
    fn block_step(
        &mut self,
        arena: Arena,
        ast: crate::index::FileAstId,
        path: &mut Vec<Segment>,
    ) -> R<()> {
        let source = self.source(Arena::Unit(arena.unit()));
        let alternative = source
            .tree()
            .region_of_ast(ast)
            .and_then(|r| Some((r, source.tree().alternative(r)?)));
        if let Some((r, a)) = alternative {
            let own = match &source.tree().region(r).owner {
                hir::Owner::Alternative { label, .. } => label.clone(),
                _ => None,
            };
            path.push(match self.labelled(arena, a.statement)? {
                Some(label) => label,
                None => self.unlabelled(arena.unit()).step(r),
            });
            path.push(Segment::Alternative {
                label: own,
                position: a.position,
            });
            return Ok(());
        }
        match self.labelled(arena, ast)? {
            Some(label) => path.push(label),
            None => match source.tree().region_of_ast(ast) {
                Some(r) => path.push(self.unlabelled(arena.unit()).step(r)),
                None => return broken("a declaration is local to no statement"),
            },
        }
        Ok(())
    }

    /// The statements without a label of the architecture or entity `unit`.
    fn unlabelled(&mut self, unit: UnitSource) -> Rc<Unlabelled> {
        let db = self.db;
        let new = || {
            Rc::new(Unlabelled::new(&hir::body(
                db,
                hir::BodyId::Concurrent(unit),
            )))
        };
        self.unlabelled.entry(unit).or_insert_with(new).clone()
    }

    /// The step to the statement at `ast` by its label, if it has one: each
    /// of several with one label, an error (LRM 12.3), has its own.
    fn labelled(&mut self, arena: Arena, ast: crate::index::FileAstId) -> R<Option<Segment>> {
        let source = self.source(Arena::Unit(arena.unit()));
        let found = source
            .tree()
            .decls_of_ast(ast)
            .find(|d| matches!(source.tree().decl(*d).kind, DeclKind::Label(_)));
        let key = found.and_then(|d| table(self.db, arena).key(d).cloned());
        key.map(|k| self.segment(&k)).transpose()
    }

    /// The step to the declaration `k`, of no instance, from the region that
    /// declares it: to the body of a package, that to the package and then
    /// to its body.
    fn step(&mut self, k: &DeclKey, path: &mut Vec<Segment>) -> R<()> {
        if is_body(ty::decl_kind(self.db, k)) {
            let segment = self.body_segment(k)?;
            path.push(segment);
            path.push(Segment::Body);
        } else {
            let segment = self.segment(k)?;
            path.push(segment);
        }
        Ok(())
    }

    /// The step to what the body `k` completes. One that completes nothing,
    /// or what another body completes, is an error (LRM 4.8, 5.6.3), and has
    /// a number after those of the declarations of its name.
    fn body_segment(&mut self, k: &DeclKey) -> R<Segment> {
        let table = table(self.db, k.arena);
        let named = (0..).map_while(|nth| {
            let which = resolve::Homograph {
                nth,
                ..k.which.clone()
            };
            let d = table.find_at(&k.region, &k.name, &which)?;
            table.key(d)
        });
        let (mut declared, mut bodies, mut completed) = (0, 0, None);
        for o in named {
            match ty::decl_kind(self.db, o) {
                kind if is_body(kind.clone()) => bodies += u32::from(o.which.nth < k.which.nth),
                Some(DeclKind::Package { .. } | DeclKind::Type(hir::TypeKind::Protected)) => {
                    declared += 1;
                    completed.get_or_insert(o);
                }
                _ => declared += 1,
            }
        }
        match completed {
            Some(of) if bodies == 0 => self.segment(of),
            _ => Ok(Segment::Name {
                name: k.name.clone(),
                signature: None,
                homograph: declared + bodies,
            }),
        }
    }

    /// The step to the declaration `k`, of no instance, from the region
    /// that declares it.
    fn segment(&mut self, k: &DeclKey) -> R<Segment> {
        let table = table(self.db, k.arena);
        if table.find(k).is_none() {
            return broken(format!("{} is not declared", k.name));
        }
        let profile = self.profile(k);
        // The declarations of one name are few, those of a region many.
        let homograph = if table.homograph_count(&k.region, &k.name) < 2 {
            0
        } else {
            // A body that completes a declaration is not another one.
            let resolved = resolve::resolved(self.db, self.project, k.arena);
            let completes = |o: &DeclKey| resolved.specs.iter().any(|(body, _)| body == o);
            let of = table.keys.iter().flatten();
            of.filter(|o| o.name == k.name && o.region == k.region)
                .take_while(|o| *o != k)
                .filter(|o| !is_body(ty::decl_kind(self.db, o)))
                .filter(|o| self.profile(o) == profile && !completes(o))
                .count() as u32
        };
        let signature = match profile {
            None => None,
            Some(None) => Some(Signature::Unknown),
            Some(Some((parameters, result))) => Some(Signature::Types {
                parameters: parameters
                    .into_iter()
                    .map(|t| self.signature_type(t))
                    .collect::<R<_>>()?,
                result: result.map(|t| self.signature_type(t)).transpose()?,
            }),
        };
        Ok(Segment::Name {
            name: k.name.clone(),
            signature,
            homograph,
        })
    }

    /// The types that tell an overloadable declaration from others of its
    /// name (LRM 4.5.3): none for any other declaration, and none within
    /// where typing gives it no profile.
    fn profile(&self, k: &DeclKey) -> Option<Option<Profile>> {
        if !resolve::overloadable(&ty::decl_kind(self.db, k)?) {
            return None;
        }
        let signature = match ty::decl_type(self.db, self.project, k) {
            DeclTy::Subprogram(p) | DeclTy::Alias(AliasTy::Subprogram { profile: p, .. }) => {
                p.signature()
            }
            DeclTy::Literal(t) => ty::Signature {
                params: Vec::new(),
                result: Some(t),
            },
            _ => return Some(None),
        };
        let of = |t: Ty| match t {
            Ty::Error => None,
            t => Some(match own_type(&t, k) {
                Some(path) => ProfileType::Own(path),
                None => ProfileType::Other(t),
            }),
        };
        let parameters: Option<Vec<ProfileType>> = signature.params.into_iter().map(of).collect();
        let result = match signature.result.map(of) {
            Some(None) => return Some(None),
            r => r.flatten(),
        };
        Some(parameters.map(|p| (p, result)))
    }

    fn signature_type(&mut self, t: ProfileType) -> R<SignatureType> {
        match t {
            ProfileType::Own(path) => Ok(SignatureType::Generic(path)),
            ProfileType::Other(Ty::Decl(t)) => Ok(SignatureType::Declared(self.declaration(&t)?)),
            ProfileType::Other(_) => broken("a signature has a type without a declaration"),
        }
    }

    fn unit_path(&self, u: UnitSource) -> R<(Name, Vec<Segment>)> {
        let Some(id) = resolve::unit_id(self.db, u) else {
            return broken("a design unit has no name");
        };
        let mut path = vec![Segment::Name {
            name: id.primary,
            signature: None,
            homograph: 0,
        }];
        match (id.kind, id.secondary) {
            (_, Some(a)) => path.push(Segment::Architecture(a)),
            (UnitKind::PackageBody, None) => path.push(Segment::Body),
            _ => {}
        }
        Ok((id.library, path))
    }

    /// How a subtype resolves the sources of a signal (LRM 6.3, 6.4.2.3):
    /// by the resolution indication nearest to it among those of its mark,
    /// or as the parts of its type do. None where that is not known.
    fn resolution(&mut self, s: &Subtype, depth: u32) -> R<Option<Resolution>> {
        if depth > NESTING {
            return Ok(None);
        }
        let mut s = s.clone();
        for _ in 0..MARKS {
            if let Some(r) = &s.resolution {
                return self.indicated(r, &s.base, depth);
            }
            match s
                .mark
                .as_ref()
                .map(|m| ty::decl_type(self.db, self.project, m))
            {
                Some(DeclTy::Subtype(next)) => s = next,
                _ => return self.of_type(&s.base, depth),
            }
        }
        Ok(None)
    }

    fn of_type(&mut self, t: &Ty, depth: u32) -> R<Option<Resolution>> {
        match self.definition(t) {
            Some(
                ty::TypeKind::Enumeration { .. }
                | ty::TypeKind::Integer
                | ty::TypeKind::Floating
                | ty::TypeKind::Physical { .. },
            ) => Ok(Some(Resolution::Unresolved)),
            Some(ty::TypeKind::Array { element, .. }) => {
                Ok(self.resolution(&element, depth + 1)?.map(elements))
            }
            Some(ty::TypeKind::Record { fields: list }) => {
                let mut out = Vec::with_capacity(list.len());
                for (_, f) in list.iter() {
                    match self.resolution(f, depth + 1)? {
                        Some(r) => out.push(r),
                        None => return Ok(None),
                    }
                }
                Ok(Some(fields(out)))
            }
            Some(ty::TypeKind::Interface) => {
                let Some(k) = self.generic_type(t) else {
                    return Ok(None);
                };
                match self.denoted(&k, &Subtype::of(t.clone())) {
                    Some((d, scope)) => self.within(scope, |b| b.resolution(&d, depth + 1)),
                    None => Ok(None),
                }
            }
            _ => Ok(None),
        }
    }

    fn indicated(&mut self, r: &ResolutionInd, base: &Ty, depth: u32) -> R<Option<Resolution>> {
        if depth > NESTING {
            return Ok(None);
        }
        match (r, r_kind(r, || self.definition(base))) {
            (ResolutionInd::Function(k), _) => Ok(Some(Resolution::Function(self.declaration(k)?))),
            (ResolutionInd::Element(inner), Some(ty::TypeKind::Array { element, .. })) => Ok(self
                .indicated(inner, &element.base, depth + 1)?
                .map(elements)),
            (ResolutionInd::Record(given), Some(ty::TypeKind::Record { fields: list })) => {
                let given: FastMap<&Name, &ResolutionInd> =
                    given.iter().map(|(n, r)| (n, r)).collect();
                let mut out = Vec::with_capacity(list.len());
                for (n, f) in list.iter() {
                    let part = match given.get(n) {
                        Some(r) => self.indicated(r, &f.base, depth + 1)?,
                        None => self.resolution(f, depth + 1)?,
                    };
                    match part {
                        Some(r) => out.push(r),
                        None => return Ok(None),
                    }
                }
                Ok(Some(fields(out)))
            }
            _ => Ok(None),
        }
    }
}

/// Whether a declaration is the body of a package or protected type, which
/// has the name of what it completes.
fn is_body(kind: Option<DeclKind>) -> bool {
    matches!(
        kind,
        Some(DeclKind::PackageBody | DeclKind::Type(hir::TypeKind::ProtectedBody))
    )
}

/// The word for the class of a generic that is no constant.
fn class_word(kind: &DeclKind) -> Option<&'static str> {
    match kind {
        DeclKind::InterfaceType => Some("type"),
        DeclKind::InterfacePackage { .. } => Some("package"),
        DeclKind::InterfaceSubprogram { .. } => Some("subprogram"),
        _ => None,
    }
}

/// The predefined operation of this designator and number of parameters
/// (LRM 9.2, 5.2.6, 5.3.2.4). Four designators of BIT_VECTOR are aliases, and
/// give the operation they name (LRM 5.3.2.4, 6.6.3).
fn operation(name: &Name, params: u32) -> Operation {
    let symbol = name.as_str().trim_matches('"');
    let quoted = symbol.len() < name.as_str().len();
    let unary = || {
        use UnaryOp as U;
        Some(match symbol {
            "??" => U::Condition,
            "+" => U::Plus,
            "-" => U::Minus,
            "abs" => U::Abs,
            "not" => U::Not,
            "and" => U::And,
            "or" => U::Or,
            "nand" => U::Nand,
            "nor" => U::Nor,
            "xor" => U::Xor,
            "xnor" => U::Xnor,
            _ => return None,
        })
    };
    let binary = || {
        use BinaryOp as B;
        Some(match symbol {
            "and" => B::And,
            "or" => B::Or,
            "nand" => B::Nand,
            "nor" => B::Nor,
            "xor" => B::Xor,
            "xnor" => B::Xnor,
            "=" => B::Eq,
            "/=" => B::Ne,
            "<" => B::Lt,
            "<=" => B::Le,
            ">" => B::Gt,
            ">=" => B::Ge,
            "?=" => B::MatchEq,
            "?/=" => B::MatchNe,
            "?<" => B::MatchLt,
            "?<=" => B::MatchLe,
            "?>" => B::MatchGt,
            "?>=" => B::MatchGe,
            "sll" => B::Sll,
            "srl" => B::Srl,
            "sla" => B::Sla,
            "sra" => B::Sra,
            "rol" => B::Rol,
            "ror" => B::Ror,
            "+" => B::Add,
            "-" => B::Sub,
            "&" => B::Concat,
            "*" => B::Mul,
            "/" => B::Div,
            "mod" => B::Mod,
            "rem" => B::Rem,
            "**" => B::Pow,
            _ => return None,
        })
    };
    let operator = match (quoted, params) {
        (true, 1) => unary().map(Operation::Unary),
        (true, 2) => binary().map(Operation::Binary),
        _ => None,
    };
    operator.unwrap_or_else(|| {
        Operation::Predefined(match name.as_str() {
            "to_bstring" | "to_binary_string" => Name::new("to_string"),
            "to_octal_string" => Name::new("to_ostring"),
            "to_hex_string" => Name::new("to_hstring"),
            _ => name.clone(),
        })
    })
}

/// The parameter types and the result type of a [`Signature`].
type Profile = (Vec<ProfileType>, Option<ProfileType>);

/// A type of a [`Profile`]: one of the generic list of the subprogram, by
/// its path from there, or another.
#[derive(PartialEq)]
enum ProfileType {
    Own(Vec<Name>),
    Other(Ty),
}

/// The names that lead from the subprogram `k` to the type `t`, where its
/// own generic list declares `t` or the generic package `t` is seen through.
fn own_type(t: &Ty, k: &DeclKey) -> Option<Vec<Name>> {
    let Ty::Decl(t) = t else {
        return None;
    };
    // The names after the region of `k`, of what a declaration is seen
    // through first.
    fn names(t: &DeclKey, k: &DeclKey) -> Option<Vec<Name>> {
        let (mut names, from) = match &t.instance {
            Some(i) => match &i.container {
                Container::Decl(c) => (names(c, k)?, i.depth as usize),
                Container::Unit(_) => return None,
            },
            None => {
                let inside = t.arena == k.arena
                    && t.region.starts_with(&k.region)
                    && matches!(t.region.get(k.region.len()),
                        Some(RegionSeg::Decl(n, w)) if *n == k.name && *w == k.which);
                if !inside {
                    return None;
                }
                (Vec::new(), k.region.len() + 1)
            }
        };
        let around = t.region.iter().skip(from).map(|s| match s {
            RegionSeg::Decl(n, _) => Some(n.clone()),
            _ => None,
        });
        names.extend(around.collect::<Option<Vec<_>>>()?);
        names.push(t.name.clone());
        Some(names)
    }
    names(t, k)
}

/// The definition of the type a resolution indication applies to, where
/// the indication reaches into it.
fn r_kind(r: &ResolutionInd, of: impl FnOnce() -> Option<ty::TypeKind>) -> Option<ty::TypeKind> {
    match r {
        ResolutionInd::Element(_) | ResolutionInd::Record(_) => of(),
        ResolutionInd::Function(_) | ResolutionInd::Unknown => None,
    }
}

/// How deeply nested composite types are followed for their resolution.
const NESTING: u32 = 64;

/// How many subtype declarations in a row are followed to the type.
const MARKS: u32 = 1024;

/// The type `t` that evaluation found in the definition of `of`: seen
/// through the package instance `of` is seen through when the same
/// uninstantiated package declares both.
fn beside(t: &Ty, of: &Ty) -> Ty {
    if let (Ty::Decl(k), Ty::Decl(of)) = (t, of)
        && k.instance.is_none()
        && let Some(i) = &of.instance
        && k.arena == of.arena
        && let depth = i.depth as usize
        && k.region
            .get(..depth)
            .is_some_and(|r| Some(r) == of.region.get(..depth))
    {
        return Ty::Decl(DeclKey {
            instance: of.instance.clone(),
            ..k.clone()
        });
    }
    t.clone()
}

/// The subtype `s` of an object with the value `v`, which gives it the index
/// ranges its declaration leaves open (LRM 5.3.2.2).
fn constrained(s: &Sub, v: &eval::Value) -> Sub {
    if closed(s) {
        return s.clone();
    }
    match (s, v) {
        (Sub::Array(a), eval::Value::Array(v)) => {
            let element = match &v.data {
                // Elements with different index ranges give none.
                ArrayData::Boxed(list) if !closed(&a.element) => {
                    let mut subs = list.iter().map(|x| constrained(&a.element, x));
                    subs.next().filter(|first| subs.all(|s| s == *first))
                }
                _ => None,
            };
            Sub::Array(Arc::new(ArraySub {
                bounds: a.bounds.clone().or_else(|| Some(v.dims.to_vec())),
                element: element.unwrap_or_else(|| a.element.clone()),
                ..(**a).clone()
            }))
        }
        (Sub::Record(r), eval::Value::Record(v)) => {
            let fields = r.fields.iter().zip(v.iter());
            Sub::Record(Arc::new(eval::subtype::RecordSub {
                fields: fields
                    .map(|((n, s), v)| (n.clone(), constrained(s, v)))
                    .collect(),
                ..(**r).clone()
            }))
        }
        _ => s.clone(),
    }
}

/// Whether a subtype leaves no index range open.
fn closed(s: &Sub) -> bool {
    match s {
        Sub::Scalar(_) | Sub::Other(_) => true,
        Sub::Array(a) => a.bounds.is_some() && closed(&a.element),
        Sub::Record(r) => r.fields.iter().all(|(_, f)| closed(f)),
    }
}

/// The resolution of an array whose elements resolve as `r`: an array no
/// part of which is resolved is unresolved.
fn elements(r: Resolution) -> Resolution {
    match r {
        Resolution::Unresolved => Resolution::Unresolved,
        r => Resolution::Elements(Box::new(r)),
    }
}

/// The resolution of a record whose elements resolve as `list`.
fn fields(list: Vec<Resolution>) -> Resolution {
    if list.iter().all(|r| *r == Resolution::Unresolved) {
        Resolution::Unresolved
    } else {
        Resolution::Fields(list)
    }
}

impl From<Dir> for Direction {
    fn from(d: Dir) -> Self {
        match d {
            Dir::To => Self::To,
            Dir::Downto => Self::Downto,
        }
    }
}

impl From<crate::hir::Mode> for Mode {
    fn from(m: crate::hir::Mode) -> Self {
        use crate::hir::Mode as M;
        match m {
            M::In => Self::In,
            M::Out => Self::Out,
            M::Inout => Self::Inout,
            M::Buffer => Self::Buffer,
            M::Linkage => Self::Linkage,
        }
    }
}

fn range(b: &eval::value::Bounds) -> Range {
    Range {
        left: b.left,
        direction: b.dir.into(),
        right: b.right,
    }
}

/// The bounds of the range `r`.
fn bounds(r: &Range) -> eval::value::Bounds {
    let dir = match r.direction {
        Direction::To => Dir::To,
        Direction::Downto => Dir::Downto,
    };
    eval::value::Bounds::new(r.left, dir, r.right)
}

/// Whether the constraint of each access subtype in `s` is evaluated.
fn is_evaluated(s: &Sub) -> bool {
    !s.any(|s| matches!(s, Sub::Other(o) if matches!(o.designated, Some(Err(_)))))
}

/// The value of a constant, generic or attribute, none of which has an access
/// type (LRM 6.4.2.2, 6.5.2, 6.7).
fn value_of_constant(v: &eval::Value) -> Option<Value> {
    let v = value(v)?;
    let mut todo = vec![&v];
    while let Some(v) = todo.pop() {
        match v {
            Value::Null => return None,
            Value::Record(list) => todo.extend(list),
            Value::Array(ArrayValue {
                elements: Elements::Values(list),
                ..
            }) => todo.extend(list),
            _ => {}
        }
    }
    Some(v)
}

/// A value of evaluation; none for one that holds a file, a protected object
/// or an access value other than null, which belongs to the evaluation that
/// made it.
pub(crate) fn value(v: &eval::Value) -> Option<Value> {
    Some(match v {
        eval::Value::Int(i) => Value::Integer(*i),
        eval::Value::Real(r) => Value::Real(Real::new(r.get())),
        eval::Value::Array(a) => Value::Array(ArrayValue {
            ranges: a.dims.iter().map(range).collect(),
            elements: match &a.data {
                ArrayData::Bytes(b) => Elements::Positions(b.clone()),
                ArrayData::Ints(v) => Elements::Integers(v.clone()),
                ArrayData::Reals(v) => {
                    Elements::Reals(v.iter().map(|r| Real::new(r.get())).collect())
                }
                ArrayData::Boxed(v) => {
                    Elements::Values(v.iter().map(value).collect::<Option<_>>()?)
                }
            },
        }),
        eval::Value::Record(r) => Value::Record(r.iter().map(value).collect::<Option<_>>()?),
        eval::Value::Access(None) => Value::Null,
        eval::Value::Access(Some(_)) | eval::Value::File(_) | eval::Value::Protected(_) => {
            return None;
        }
    })
}
