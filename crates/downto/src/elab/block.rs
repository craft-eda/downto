//! One design entity elaborated for one header: the block equivalent to
//! the entity and architecture (LRM 11.7.3), with its declarative parts and
//! its statement part (14.4, 14.5), and within it every block statement
//! (11.2, 14.5.2) and every block a generate statement represents (14.5.3).
use super::header::{self, Actuals};
use super::parts;
use super::show::{Show, UNKNOWN};
use super::typed::{Component, SubActual, TypeScope, Typed, Typing};
use super::{ArchDefault, ElabIssue, code};
use crate::base::FastSet;
use crate::base::Name;
use crate::db::{Db, Project};
use crate::eval::{
    Const, Contexts, DeclVal, Env, Ev, Meter, PackageActual, Severity, Stop, Sub, needs_elaboration,
};
use crate::hir::{
    self, BodyId, DeclData, DeclId, DeclKind, EntryKind, InstantiatedUnit, ItemTree, Mode,
    RegionId, StmtId, StmtKind,
};
use crate::index::{self, Expect, UnitKind, UnitLookup, UnitSource};
use crate::ir::FastMap;
use crate::resolve::{self, Arena, DeclKey, Def, Frame, Res, Site};
use std::rc::Rc;
use std::sync::Arc;

/// The value of a generic as the instance's header fixes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Generic {
    /// A generic constant, or why its value is not known.
    Value(Result<Const, Stop>),
    /// A generic type: the subtype its actual denotes (LRM 6.5.3), with
    /// how that subtype is resolved, for the sources of signals of the type.
    Type { sub: Sub, res: super::drivers::Res },
    /// A generic package: the instance its actual names (LRM 6.5.5,
    /// 14.3.3.5).
    Package(PackageActual),
    /// A generic subprogram and the subprogram it denotes (LRM 6.5.4,
    /// 14.3.3.4). Evaluation does not call it.
    Subprogram(SubActual),
    /// A generic subprogram, type or package whose actual is not known: not
    /// elaborated.
    Other,
}

/// What the instantiating block fixes of a design entity instance: the
/// entity and architecture, the value of each generic and the subtype of
/// each port, in the order of their declarations.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Header {
    pub entity: UnitSource,
    pub arch: UnitSource,
    pub generics: Arc<[(DeclKey, Generic)]>,
    pub ports: Arc<[(DeclKey, Result<Sub, Stop>)]>,
    /// What its generic types denote, as typing names it.
    pub types: Option<Arc<TypeScope>>,
    /// The block configuration that applies to the design entity's block
    /// (LRM 3.4.2); none for an implicit one.
    pub config: Option<super::config::Conf>,
    /// Without one, the place within a configuration declaration of the
    /// implicit block configuration of the design entity (3.4.3): that of
    /// the explicit configuration item that holds it. Its default bindings
    /// are made within the scope of the use clauses there (3.4.2, 7.3.3).
    pub place: Option<super::config::Conf>,
    /// What the external names of the instance were bound to, and the
    /// drivers processes of other instances have on its signals through
    /// external names (LRM 8.7, 14.7.2).
    pub ext: Option<Arc<super::external::ExtIn>>,
    /// Whether the instance above elaborated the header, with the external
    /// names in it; at the root they are evaluated with its block.
    pub nested: bool,
    /// At the root, the external names the walk met while it elaborated
    /// the header, each with the generic or port it was met at.
    pub met: Arc<[(Arena, hir::ExprId, u32)]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Generic,
    Port,
    Signal,
    /// The implicit signal GUARD of a block (LRM 11.2), which gives no
    /// facts: 0030 extracts the signals a block declares explicitly.
    Guard,
    Constant,
    /// A variable of a process.
    Variable,
}

/// One generic, port, signal or constant of a block, printed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Item {
    pub kind: ItemKind,
    pub name: Name,
    /// The rest of the dump line after the name.
    pub text: String,
    /// The value of a generic or the mode of a port in the fact form.
    pub fact: Option<String>,
    /// The bounds of a port or signal in the fact form.
    pub bounds: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChildKind {
    /// A design entity, instantiated directly or the binding of a component
    /// instance, elaborated with this header.
    Instance {
        header: Header,
        library: Name,
        entity: Name,
        arch: Name,
        /// The component of a component instance.
        component: Option<Component>,
        /// The configuration declaration the instance is bound through.
        configuration: Option<UnitSource>,
    },
    /// A component instance bound to no design entity, whose elaboration
    /// has no effect (LRM 7.3.3, 14.5.4).
    Unbound { component: Component },
    /// A block statement.
    Block(Box<Region>),
    /// The blocks a generate statement represents, in order (LRM 14.5.3).
    Generate {
        what: &'static str,
        blocks: Vec<Generated>,
        /// The type and range of the parameter of a for generate statement.
        param: Option<super::external::Param>,
    },
    /// A construct of a later slice, or one whose elaboration needs a value
    /// that is not known: `configuration` or `generate`, with why it is not.
    Pending(&'static str, Stop),
    /// A statement that cannot be elaborated: a fault reported here or by
    /// an earlier stage.
    Failed,
    /// A statement not elaborated because of a fault reported for it, as
    /// the dump says: `LABEL: not elaborated, WHY`.
    Stopped(&'static str),
}

/// One block a generate statement represents.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Generated {
    /// The value of the generate parameter of a for generate statement, as
    /// a literal of a path (LRM 16.2.5).
    pub index: Option<String>,
    /// The alternative of an if or case generate statement: its label, or
    /// its position from 1 when it has none.
    pub alternative: Option<(Option<Name>, usize)>,
    /// The value of the parameter of a for generate statement.
    pub value: Option<i64>,
    pub region: Region,
}

/// A statement of a statement part that is a block, a generate statement
/// or an instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Child {
    pub label: Name,
    /// The statement, in the concurrent body.
    pub stmt: StmtId,
    pub kind: ChildKind,
    /// The instantiated unit's name, in the concurrent body; for another
    /// statement, the statement.
    pub at: crate::eval::Loc,
    /// The issues of the child's header, reported with its path.
    pub issues: Vec<ElabIssue>,
    /// For a design entity instance, the parts of the signals of this
    /// block that each of its ports of mode out, inout, buffer or linkage
    /// is associated with as a whole, by port name.
    pub up: Vec<(Name, Vec<super::drivers::Link>)>,
    /// Its place in the order of elaboration of the instance.
    pub tick: u32,
    /// The external names of the header of an instance, with their
    /// objects (LRM 8.7).
    pub externals: Vec<super::external::ExtLine>,
    /// The names and expressions of the binding indications that apply to
    /// an instance of a component, where the design stage looks for the
    /// reason that the instance does not give its unit something.
    pub bindings: Vec<(Arena, crate::eval::Loc)>,
}

/// The sensitivity set of a process as the dump prints it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Waited {
    /// Whether it is that of `all`.
    pub all: bool,
    /// The names of the set of the text.
    pub names: Vec<String>,
    /// What the process waits for besides ([`super::process::Also`]).
    pub also: Vec<String>,
}

/// A process statement or a concurrent statement equivalent to one,
/// elaborated (LRM 14.5.5).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Proc {
    /// Its label, or the implicit label `_pN` of an unlabelled one (LRM
    /// 19.4.2.3).
    pub label: Name,
    /// `process`, `assignment`, `call` or `assertion`.
    pub word: &'static str,
    pub postponed: bool,
    /// Its sensitivity set; none without a sensitivity list or
    /// clause.
    pub sensitivity: Option<Waited>,
    /// The constants and variables of its declarative part.
    pub items: Vec<Item>,
    /// The scalars of each signal of the block it drives, in order.
    pub drives: Vec<super::drivers::Drive>,
    /// The parts of signals of other instances it drives through external
    /// names, by path.
    pub remote: Vec<(Arc<str>, String)>,
    /// Whether it can drive signals besides: a call has an actual with the
    /// name of one whose formal is not known.
    pub unknown_driver: bool,
}

/// The declarations and statements of one block.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Region {
    pub items: Vec<Item>,
    pub children: Vec<Child>,
    /// Process statements and the concurrent statements equivalent to
    /// processes, in order.
    pub processes: Vec<Proc>,
    /// The external names of the block, with what each was bound to.
    pub externals: Vec<super::external::ExtLine>,
    /// The issues of the block's own declarations and statements, reported
    /// with its path.
    pub issues: Vec<ElabIssue>,
    /// Its declarative parts as the design stage reads them: that of the
    /// entity and that of the architecture for a design entity, else one.
    pub typed: Vec<Typed>,
}

/// How a design entity instance is reached: through a component, and
/// through a configuration declaration, whose block configuration, or a
/// block configuration of a component configuration, applies to it.
#[derive(Debug, Clone, Default)]
pub(super) struct Through {
    pub(super) component: Option<Component>,
    pub(super) configuration: Option<UnitSource>,
    pub(super) conf: Option<super::config::Conf>,
    /// The place of the implicit block configuration of the design entity
    /// when `conf` is none.
    pub(super) place: Option<super::config::Conf>,
}

/// A design entity elaborated for one header.
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct Block {
    pub region: Region,
    pub unknown_generics: usize,
    /// The units of work its elaboration took. One that took more than the
    /// limit allows a whole hierarchy holds nothing else.
    pub work: u64,
    /// The signals and ports of the block and of the blocks within it, as
    /// the drives of its processes name them.
    pub roots: Vec<super::drivers::Root>,
    /// The objects of its concurrent regions, the external names it met,
    /// and the drivers its processes have through external names on
    /// signals of other instances (LRM 8.7).
    pub objs: Vec<super::external::Obj>,
    pub uses: Vec<super::external::ExtUse>,
    pub reads: Vec<super::external::ExtRead>,
    pub packages: Vec<(std::sync::Arc<str>, Name)>,
    pub remote: Vec<super::external::Remote>,
}

#[salsa::tracked(returns(clone))]
pub fn elab_block_query(
    db: &dyn Db,
    project: Project,
    header: Header,
    policy: ArchDefault,
    limit: usize,
) -> Arc<Block> {
    db.note_execution("elab_block");
    Arc::new(block(db, project, &header, policy, limit))
}

pub(super) fn mode_word(m: Mode) -> &'static str {
    match m {
        Mode::In => "in",
        Mode::Out => "out",
        Mode::Inout => "inout",
        Mode::Buffer => "buffer",
        Mode::Linkage => "linkage",
    }
}

/// The state of the elaboration of one design entity: the evaluators of
/// its architecture's declarations and statements, in the environment of
/// the block being elaborated.
pub(super) struct Elab<'a> {
    pub(super) db: &'a dyn Db,
    pub(super) project: Project,
    pub(super) policy: ArchDefault,
    /// The most blocks the statement part may generate.
    pub(super) limit: usize,
    /// The blocks generated and the instances elaborated so far.
    pub(super) generated: usize,
    pub(super) show: Show<'a>,
    pub(super) cxs: Contexts,
    /// The work done so far, and the limit on it.
    pub(super) meter: Rc<Meter>,
    pub(super) arch: UnitSource,
    pub(super) tree: Arc<ItemTree>,
    pub(super) data: Arc<hir::DeclExprs>,
    pub(super) table: Arc<resolve::Table>,
    pub(super) body: Arc<hir::Body>,
    /// The concurrent body of the architecture.
    pub(super) carena: Arena,
    /// What each name of the concurrent body denotes, and where it was
    /// looked up from.
    pub(super) res: FastMap<hir::ExprId, Res>,
    pub(super) frames: FastMap<hir::ExprId, Frame>,
    /// What each name of the architecture's declarations denotes.
    pub(super) unit_res: FastMap<hir::ExprId, Res>,
    /// The declarations of each region of the architecture, with those of
    /// its interface lists.
    pub(super) region_decls: Vec<Vec<DeclId>>,
    /// The evaluator of the architecture's declarations.
    pub(super) uev: Ev<'a>,
    /// The evaluator of the architecture's statements.
    pub(super) cev: Ev<'a>,
    /// The environment of the block being elaborated.
    pub(super) env: Rc<Env>,
    /// Evaluators of the units that declare components, other than the
    /// architecture.
    pub(super) others: FastMap<UnitSource, Ev<'a>>,
    /// The headers of the instances elaborated so far, so that equal ones,
    /// as in the blocks of a generate statement, share their parts.
    pub(super) headers: FastSet<Header>,
    /// The block configuration of the block being elaborated; none for an
    /// implicit one (LRM 3.4.2).
    pub(super) conf: Option<super::config::Conf>,
    /// The innermost explicit block configuration that holds the block
    /// being elaborated, within the design entity: the place of the
    /// implicit component configurations of its instances (3.4.2), which
    /// lies within the scope of the use clauses of that block configuration
    /// and of those around it.
    pub(super) scope: Option<super::config::Conf>,
    /// Whether the design entity has an implicit block configuration under a
    /// component configuration (3.4.3), so that `scope` lies outside it:
    /// the declarations of the blocks the enclosing block configurations
    /// configure are not visible there (3.4.2).
    pub(super) outside: bool,
    /// The configuration specifications of each region that holds an
    /// instance of a component.
    pub(super) specs: FastMap<RegionId, Rc<super::component::Specs>>,
    pub(super) conf_units: FastMap<UnitSource, Rc<super::config::ConfUnit>>,
    pub(super) conf_items: FastMap<super::config::Conf, Rc<super::config::Items>>,
    pub(super) conf_evs: FastMap<UnitSource, Ev<'a>>,
    /// The design entity each component configuration with a block
    /// configuration binds the instances of the block being elaborated to.
    pub(super) cc_bound: FastMap<super::config::Conf, UnitSource>,
    /// The places of the bindings met for the instance being elaborated.
    pub(super) bindings: Vec<(Arena, crate::eval::Loc)>,
    /// The signals and ports of the block and the sources of each.
    pub(super) sigs: super::drivers::Signals,
    /// The subprogram bodies that the processes of a block are parents of.
    pub(super) shared: super::local::Shared<'a>,
    /// The path of the block being elaborated relative to the instance.
    pub(super) rel: String,
    /// The sequence number of the next process statement or equivalent
    /// statement of the region being elaborated (LRM 19.4.2.3).
    pub(super) next_process: usize,
    /// The shapes of the processes of the architecture.
    pub(super) shapes: Arc<super::process::Shapes>,
    /// For the component instance being bound, the local port each port
    /// of the bound entity is associated with as a whole.
    pub(super) bound_ports: Option<Vec<Option<usize>>>,
    /// For the component instance being elaborated, the number of scalars
    /// of each local port.
    pub(super) local_sizes: Option<Vec<(DeclKey, Option<u64>)>>,
    /// The external names met and the objects declared (LRM 8.7).
    pub(super) ext: super::external::Rec,
    /// The path of the instance being elaborated, relative to this one:
    /// the region of the external names of its header.
    pub(super) header_rel: Option<String>,
    /// What the generic types and subprograms visible in the block being
    /// elaborated denote.
    pub(super) typing: Typing,
}

fn uses(
    db: &dyn Db,
    project: Project,
    arena: Arena,
) -> (FastMap<hir::ExprId, Res>, FastMap<hir::ExprId, Frame>) {
    let resolved = crate::ty::narrowed(db, project, arena);
    let mut res: FastMap<hir::ExprId, Res> = FastMap::default();
    let mut frames: FastMap<hir::ExprId, Frame> = FastMap::default();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == arena
        {
            res.entry(*e).or_insert_with(|| u.res.clone());
            if let Some(f) = u.at {
                frames.entry(*e).or_insert(f);
            }
        }
    }
    (res, frames)
}

/// The statements of an architecture with what the names in them denote:
/// how their port maps associate ports, for the design stage.
pub(crate) struct Maps {
    pub(crate) body: Arc<hir::Body>,
    res: FastMap<hir::ExprId, Res>,
}

impl Maps {
    pub(crate) fn new(db: &dyn Db, project: Project, arch: UnitSource) -> Self {
        let id = BodyId::Concurrent(arch);
        Self {
            body: hir::body(db, id),
            res: uses(db, project, Arena::Body(id)).0,
        }
    }

    /// The association of each of `formals` with a port map of a statement.
    pub(crate) fn associate(
        &self,
        formals: &[(DeclId, DeclKey)],
        map: Option<&[hir::Assoc]>,
    ) -> Vec<header::Slot> {
        header::associate(
            &self.body.exprs,
            &self.res,
            formals,
            map,
            None,
            &crate::base::FastSet::default(),
        )
    }

    /// The associations of a map with each of `formals`, or a part or
    /// conversion of it, that have an actual other than `open`: the formal
    /// part, if any, and the actual.
    pub(crate) fn by_formal(
        &self,
        formals: &[(DeclId, DeclKey)],
        map: &[hir::Assoc],
    ) -> FastMap<DeclKey, Vec<(Option<hir::ExprId>, hir::ExprId)>> {
        let mut out: FastMap<DeclKey, Vec<_>> = FastMap::default();
        for (i, a) in map.iter().enumerate() {
            let (hir::Actual::Expr(x) | hir::Actual::Inertial(x)) = a.actual else {
                continue;
            };
            let formal = match a.formal {
                Some(f) => header::formal_of(&self.body.exprs, &self.res, f),
                None => formals.get(i).map(|(_, k)| k.clone()),
            };
            if let Some(k) = formal {
                out.entry(k).or_default().push((a.formal, x));
            }
        }
        out
    }

    /// The positions of the named associations of a port map by their
    /// formals.
    pub(crate) fn named(&self, map: &[hir::Assoc]) -> parts::ByFormal {
        parts::by_formal(&self.body.exprs, &self.res, map)
    }

    /// The associations at `list` of a port map with the parts or a conversion
    /// of the port `formal` at `position`, which has the subtype `sub`, and
    /// the part of it that each one is for.
    pub(crate) fn pieces(
        &self,
        ev: &mut Ev<'_>,
        map: &[hir::Assoc],
        (position, list): (usize, &[usize]),
        (formal, sub): (&DeclKey, &Sub),
    ) -> Result<Vec<(parts::Piece, parts::Placed)>, parts::Fault> {
        let pieces = parts::pieces(ev, &self.body.exprs, &self.res, map, (position, list))?;
        let show = Show::new(ev.db(), ev.project());
        let mut leaf = |_: &mut Ev<'_>, _: usize, _: &parts::Piece, part: &Sub, _: &str| {
            Ok::<_, crate::eval::Stop>(part.clone())
        };
        let what = ("port", &formal.name);
        let found = parts::cover(ev, &show, &pieces, sub, what, &mut leaf)?;
        Ok(pieces.into_iter().zip(found.placed).collect())
    }
}

fn block(db: &dyn Db, project: Project, h: &Header, policy: ArchDefault, limit: usize) -> Block {
    let show = Show::new(db, project);
    let meter = Meter::new(project.max_work(db).unwrap_or(u64::MAX));
    meter.spend(1);
    let mut cxs = Contexts::metered(meter.clone());
    let mut env = Env::default();
    let mut rec = super::external::Rec::new(db, project, h);
    env.ext = rec.map("");
    rec.local = super::external::LocalState::new(project, policy, limit, h.ext.as_ref(), &meter);
    // The values elaboration gave the declarations of library packages
    // (LRM 14.2).
    if let Some(x) = &h.ext
        && !x.lib.is_empty()
    {
        env.lib = Some(x.lib.map.clone());
    }
    env.local = rec
        .local
        .clone()
        .map(|l| l as Rc<dyn crate::eval::LocalObjects>);
    // The names of the root's header, read where its generics and ports
    // are elaborated, each at its own place (LRM 14.2, 14.3).
    if !h.met.is_empty() {
        let mut ev = Ev::elaborating(
            db,
            project,
            Arena::Unit(h.entity),
            Rc::new(env.clone()),
            &mut cxs,
        );
        for &(a, e, place) in h.met.iter() {
            rec.tick = place;
            rec.note(&mut ev, "", a, e, super::external::Role::Read, 0);
        }
    }
    let mut items = Vec::new();
    let mut issues: Vec<ElabIssue> = Vec::new();
    let mut unknown_generics = 0;
    let mut gtypes = Vec::new();
    let etree = hir::item_tree(db, h.entity);
    let (ef, ea, ek) = crate::infer::split(Arena::Unit(h.entity));
    let etable = resolve::table_query(db, ef, ea, ek);
    // The generics, then the ports, each elaborated in turn (LRM 14.3.2,
    // 14.3.3): each has a place of its own, from 1.
    let mut slot = 0;
    for (k, g) in h.generics.iter() {
        slot += 1;
        let (text, fact) = match g {
            Generic::Value(Ok(c)) => {
                debug_assert!(!c.value.holds_object(), "a kept generic holds an object");
                env.decls
                    .insert(k.clone(), DeclVal::Constant(Ok(c.clone())));
                let fact = show.fact_value(&c.value, &c.sub);
                (
                    format!(": {} = {}", show.sub(&c.sub), show.value(&c.value, &c.sub)),
                    Some(fact),
                )
            }
            Generic::Value(Err(s)) => {
                env.decls.insert(k.clone(), DeclVal::Constant(Err(*s)));
                (": ?".to_owned(), Some(UNKNOWN.to_owned()))
            }
            // A generic type denotes the subtype of its actual (LRM 6.5.3);
            // it is no generic constant, so it has no fact (0030), and the
            // dump shows no value.
            Generic::Type { sub, res } => {
                env.decls
                    .insert(k.clone(), DeclVal::Subtype(Ok(sub.clone())));
                gtypes.push((k.clone(), res.clone()));
                (": ?".to_owned(), None)
            }
            Generic::Package(p) => {
                super::typed::bind_passed(&mut env, k, p, rec.on);
                (": ?".to_owned(), None)
            }
            // A generic subprogram: no generic constant, so no fact.
            Generic::Subprogram(_) | Generic::Other => (": ?".to_owned(), None),
        };
        if fact.as_deref().is_none_or(|f| f == UNKNOWN) {
            unknown_generics += 1;
        }
        if rec.on {
            rec.object(super::external::Obj {
                rel: Arc::from(""),
                name: k.name.clone(),
                class: match g {
                    Generic::Value(_) => super::external::Class::Constant,
                    _ => super::external::Class::Other("a generic that is no constant"),
                },
                key: k.clone(),
                sub: None,
                value: match g {
                    Generic::Value(v) => Some(v.clone()),
                    _ => None,
                },
                tick: slot,
                place: 0,
            });
        }
        items.push(Item {
            kind: ItemKind::Generic,
            name: k.name.clone(),
            text,
            fact,
            bounds: None,
        });
    }
    let edata = hir::decl_exprs(db, h.entity);
    let mut sigs = super::drivers::Signals::default();
    sigs.types.extend(gtypes);
    // The object aliases that library packages declare of signals that
    // external names denote (LRM 6.6.2, 8.7).
    if let Some(x) = &h.ext {
        for (k, t, s) in x.aliases.iter() {
            env.aliases.insert(k.clone(), s.clone());
            sigs.remote_alias(k.clone(), t.clone(), 0, Some(s.clone()));
        }
    }
    // Every port is elaborated before any port association (LRM 14.3.1,
    // 14.3.4), so all have one place, after the generics.
    slot += 1;
    for (k, s) in h.ports.iter() {
        env.decls.insert(k.clone(), DeclVal::Object(s.clone()));
        let at = etable
            .find(k)
            .and_then(|d| match edata.decls.get(d.0 as usize) {
                Some(DeclData::Object { subtype, .. }) => Some((Arena::Unit(h.entity), *subtype)),
                _ => None,
            });
        let id = sigs.declare("", k.clone(), s.as_ref().ok().cloned(), true, at);
        sigs.incoming(id, rec.incoming("", &k.name));
        if rec.on {
            rec.object(super::external::Obj {
                rel: Arc::from(""),
                name: k.name.clone(),
                class: super::external::Class::Signal,
                key: k.clone(),
                sub: s.as_ref().ok().cloned(),
                value: None,
                tick: slot,
                place: 0,
            });
        }
        let mode = etable
            .find(k)
            .map(|d| match etree.decl(d).kind {
                DeclKind::InterfaceObject { mode, .. } => mode,
                _ => Mode::In,
            })
            .unwrap_or(Mode::In);
        let (sub, bounds) = match s {
            Ok(s) => (show.sub(s), show.bounds(s)),
            Err(_) => (UNKNOWN.to_owned(), UNKNOWN.to_owned()),
        };
        items.push(Item {
            kind: ItemKind::Port,
            name: k.name.clone(),
            text: format!(": {} {sub}", mode_word(mode)),
            fact: Some(mode_word(mode).to_owned()),
            bounds: Some(bounds),
        });
    }
    rec.tick = slot + 1;
    // The entity declarative part (LRM 11.7.3, 14.4.1).
    let mut typed = Vec::with_capacity(2);
    {
        let arena = Arena::Unit(h.entity);
        db.note_steps("elab environment copy", env.decls.len());
        let mut ev = Ev::elaborating(db, project, arena, Rc::new(env.clone()), &mut cxs);
        let mut added = declarations(
            db,
            project,
            &show,
            &mut ev,
            h.entity,
            ItemTree::ROOT,
            false,
            &mut items,
            &mut rec,
            "",
        );
        let mut kept = Typed::new(h.entity, ItemTree::ROOT);
        added.keep(&mut kept);
        typed.push(kept);
        for (k, v) in added.decls {
            env.decls.insert(k, v);
        }
        for (c, p) in &added.packages {
            env.bind_package(c.clone(), p);
        }
        env.aliases.extend(added.aliases);
        added.signals.register(&mut sigs, "", arena, &rec);
        issues.extend(
            ev.take_issues()
                .into_iter()
                .map(|i| ElabIssue::of(arena, i)),
        );
    }
    // The entity statement part holds only passive processes and
    // statements equivalent to them (LRM 11.3); their sequence numbers
    // come first (19.4.2.3).
    let mut processes = Vec::new();
    let mut next_process = 0;
    {
        let ebody = hir::body(db, BodyId::Concurrent(h.entity));
        if !ebody.top.is_empty() {
            let earena = Arena::Body(BodyId::Concurrent(h.entity));
            let shapes = super::process::shapes(db, project, h.entity);
            let env = Rc::new(env.clone());
            let mut bodies = super::local::Shared::default();
            db.note_steps("elab environment copy", 1);
            let mut ev = Ev::elaborating(db, project, earena, env.clone(), &mut cxs);
            for &s in &ebody.top {
                let st = ebody.stmt(s);
                let Some(shape) = shapes.get(s) else {
                    continue;
                };
                let label = implicit_label(st.label.as_ref(), &mut next_process);
                let mut cx = ProcCx {
                    db,
                    project,
                    show: &show,
                    cxs: &mut cxs,
                    env: env.clone(),
                    sigs: &mut sigs,
                    rel: "",
                    ext: &mut rec,
                    bodies: &mut bodies,
                };
                processes.push(process(
                    &mut cx,
                    &mut ev,
                    earena,
                    s,
                    label,
                    shape,
                    &mut issues,
                ));
            }
            issues.extend(
                ev.take_issues()
                    .into_iter()
                    .map(|i| ElabIssue::of(earena, i)),
            );
        }
    }
    // The architecture's declarative part, then its statement part.
    let arch = h.arch;
    let aarena = Arena::Unit(arch);
    let carena = Arena::Body(BodyId::Concurrent(arch));
    let tree = hir::item_tree(db, arch);
    let data = hir::decl_exprs(db, arch);
    let (f, a, k) = crate::infer::split(aarena);
    let table = resolve::table_query(db, f, a, k);
    let body = hir::body(db, BodyId::Concurrent(arch));
    let (res, frames) = uses(db, project, carena);
    let (unit_res, _) = uses(db, project, aarena);
    let mut region_decls = vec![Vec::new(); tree.regions.len()];
    for i in 0..tree.decls.len() {
        let d = DeclId(i as u32);
        let mut r = tree.region_of_decl(d);
        // The declarations of an interface list belong to the block whose
        // header it is, and those of a package to the block that declares
        // it, which elaborates them.
        while (match tree.region(r).owner {
            hir::Owner::Interface(_) => true,
            hir::Owner::Decl(o) => matches!(
                tree.decl(o).kind,
                DeclKind::Package { .. } | DeclKind::PackageBody
            ),
            _ => false,
        }) && let Some(p) = tree.region(r).parent
        {
            r = p;
        }
        if let Some(v) = region_decls.get_mut(r.0 as usize) {
            v.push(d);
        }
    }
    db.note_steps("elab environment copy", env.decls.len());
    let uev = Ev::elaborating(db, project, aarena, Rc::new(env.clone()), &mut cxs);
    let env = Rc::new(env);
    let cev = Ev::elaborating(db, project, carena, env.clone(), &mut cxs);
    let mut el = Elab {
        db,
        project,
        policy,
        limit,
        generated: 0,
        show,
        cxs,
        meter: meter.clone(),
        arch,
        tree,
        data,
        table,
        body: body.clone(),
        carena,
        res,
        frames,
        unit_res,
        region_decls,
        uev,
        cev,
        env,
        others: FastMap::default(),
        headers: FastSet::default(),
        conf: h.config,
        scope: h.config.or(h.place),
        outside: h.config.is_none() && h.place.is_some(),
        specs: FastMap::default(),
        conf_units: FastMap::default(),
        conf_items: FastMap::default(),
        conf_evs: FastMap::default(),
        cc_bound: FastMap::default(),
        bindings: Vec::new(),
        sigs,
        shared: super::local::Shared::default(),
        rel: String::new(),
        next_process,
        shapes: super::process::shapes(db, project, arch),
        bound_ports: None,
        header_rel: None,
        local_sizes: None,
        ext: rec,
        typing: Typing::new(db, project, h, carena),
    };
    let mut region = Region {
        items,
        children: Vec::new(),
        processes,
        issues,
        externals: Vec::new(),
        typed,
    };
    el.declarations(ItemTree::ROOT, false, &mut region);
    el.statements(&body.top, ItemTree::ROOT, false, &mut region);
    el.externals_of(h.entity, ItemTree::ROOT);
    el.externals(ItemTree::ROOT, &mut region);
    let show = Show::new(db, project);
    el.sigs.leave(db, project, &show, 0, &mut region.issues);
    meter.note(db);
    if meter.over() {
        return Block {
            work: meter.spent(),
            ..Block::default()
        };
    }
    Block {
        work: meter.spent(),
        region,
        unknown_generics,
        roots: std::mem::take(&mut el.sigs.roots),
        objs: std::mem::take(&mut el.ext.objs),
        uses: std::mem::take(&mut el.ext.uses),
        reads: std::mem::take(&mut el.ext.reads),
        packages: std::mem::take(&mut el.ext.packages),
        remote: std::mem::take(&mut el.ext.remote),
    }
}

/// The label of a process statement or equivalent statement: its own, or
/// the implicit label `_pN` with its sequence number (LRM 19.4.2.3), which
/// every such statement of the region takes, labelled or not.
fn implicit_label(label: Option<&Name>, next: &mut usize) -> Name {
    let n = *next;
    *next += 1;
    match label {
        Some(l) => l.clone(),
        None => Name::new(&format!("_p{n}")),
    }
}

/// What the elaboration of a process reads and adds to.
pub(super) struct ProcCx<'c, 'a> {
    pub(super) db: &'a dyn Db,
    pub(super) project: Project,
    pub(super) show: &'c Show<'a>,
    pub(super) cxs: &'c mut Contexts,
    pub(super) env: Rc<Env>,
    pub(super) sigs: &'c mut super::drivers::Signals,
    /// The path of the block being elaborated relative to the instance.
    pub(super) rel: &'c str,
    /// The external names met and the objects declared.
    pub(super) ext: &'c mut super::external::Rec,
    pub(super) bodies: &'c mut super::local::Shared<'a>,
}

/// The path of a statement relative to the instance, for messages:
/// `label`, or `b:label` within block `b`.
fn process_path(rel: &str, label: &Name) -> String {
    let rel = rel.strip_prefix(':').unwrap_or(rel);
    if rel.is_empty() {
        super::walk::segment(label)
    } else {
        format!("{rel}:{}", super::walk::segment(label))
    }
}

/// Elaborate a process statement or a statement equivalent to one, `s` of
/// the concurrent body `carena` evaluated by `cev` (LRM 14.5.5): its
/// declarative part, then its drivers (14.7.2), each a source of its signal
/// (6.4.2.3); with its sensitivity set for the dump.
fn process<'a>(
    cx: &mut ProcCx<'_, 'a>,
    cev: &mut Ev<'a>,
    carena: Arena,
    s: StmtId,
    label: Name,
    shape: &super::process::Shape,
    issues: &mut Vec<ElabIssue>,
) -> Proc {
    let db = cx.db;
    let project = cx.project;
    cx.db.note_steps("elab process", 1);
    let mark = cx.sigs.mark();
    let mut bodies = super::local::Bodies::new(db, project);
    let mut items = Vec::new();
    if let Some(b) = shape.body {
        let arena = Arena::Body(b);
        let body = hir::body(db, b);
        // The object aliases of the process are bound in an environment of
        // its own inside the block's, which they would otherwise copy.
        let aliases = body.locals.region(ItemTree::ROOT).entries.iter().any(|e| {
            matches!(e.kind, EntryKind::Decl(d) if matches!(body.locals.decl(d).kind, DeclKind::Alias { .. }))
        });
        let env = if aliases {
            Rc::new(crate::eval::Env::inside(cx.env.clone()))
        } else {
            cx.env.clone()
        };
        let mut ev = Ev::elaborating(db, project, arena, env, cx.cxs);
        let mut locals = Locals::new(db, project, arena, &mut ev);
        let (statics, table) = (locals.statics.clone(), locals.table.clone());
        let anew = locals.anew;
        // The initial values of variables are evaluated where they may read
        // an external name or an alias of one.
        let external = cx.ext.on || ev.watching();
        // Reads in the declarative part of a process (LRM 14.5.5).
        cx.ext.kind = super::external::ReadKind::Process;
        for e in &body.locals.region(ItemTree::ROOT).entries {
            let EntryKind::Decl(d) = e.kind else {
                continue;
            };
            let decl = body.locals.decl(d);
            let Some(key) = table.key(d) else {
                continue;
            };
            ev.spend(1);
            if ev.spent() {
                break;
            }
            locals.package(db, project, &mut ev, (d, key));
            let data = body.decl_data.get(d.0 as usize);
            let again = anew
                || statics
                    .decls
                    .get(d.0 as usize)
                    .is_none_or(needs_elaboration);
            match (&decl.kind, data) {
                (DeclKind::Constant { deferred: false }, _) => {
                    let text = match ev.decl(d) {
                        DeclVal::Constant(Ok(c)) => format!(
                            ": {} = {}",
                            cx.show.sub(&c.sub),
                            cx.show.value(&c.value, &c.sub)
                        ),
                        _ => ": ?".to_owned(),
                    };
                    items.push(Item {
                        kind: ItemKind::Constant,
                        name: key.name.clone(),
                        text,
                        fact: None,
                        bounds: None,
                    });
                }
                (DeclKind::Variable { .. }, Some(DeclData::Object { init, .. })) => {
                    let v = ev.decl(d);
                    let text = match &v {
                        DeclVal::Object(Ok(sub)) => {
                            // The initial value must belong to the subtype
                            // (LRM 14.4.2.5 b); static evaluation checked it
                            // when the declaration did not wait for a
                            // generic.
                            if let Some(init) = init
                                && (again || external)
                            {
                                ev.global = false;
                                let _ = ev
                                    .expr_in(*init, Some(sub))
                                    .and_then(|x| ev.convert_to(*init, x, sub));
                            }
                            format!(": {}", cx.show.sub(sub))
                        }
                        _ => ": ?".to_owned(),
                    };
                    items.push(Item {
                        kind: ItemKind::Variable,
                        name: key.name.clone(),
                        text,
                        fact: None,
                        bounds: None,
                    });
                }
                (
                    DeclKind::Alias { .. },
                    Some(DeclData::Alias {
                        subtype, target, ..
                    }),
                ) => {
                    // An object alias of a signal names the part of it the
                    // drives of the process name through it.
                    if let Ok(Some(view)) = ev.alias_view(*subtype, *target) {
                        ev.bind_alias(key.clone(), view);
                        let p = ev.signal_place(*target);
                        if let Some(p) = &p
                            && let Some(t) = p.ext.clone()
                        {
                            cx.sigs
                                .remote_alias(key.clone(), t, p.lo, Some(p.whole.clone()));
                        } else if let Some(p) = p
                            && let Some((root, base)) = cx.sigs.find(&p.key)
                        {
                            cx.sigs.alias(key.clone(), root, base.saturating_add(p.lo));
                        }
                    }
                }
                _ => {}
            }
            let role = if matches!(decl.kind, DeclKind::Alias { .. }) {
                super::external::Role::Bind
            } else {
                super::external::Role::Read
            };
            cx.ext.drain(&mut ev, cx.rel, role);
            if let (DeclKind::Alias { .. }, Some(DeclData::Alias { target, .. })) =
                (&decl.kind, data)
            {
                cx.ext.alias(&mut ev, key, *target);
            }
        }
        cx.ext.kind = super::external::ReadKind::Elab;
        issues.extend(
            ev.take_issues()
                .into_iter()
                .map(|i| ElabIssue::of(arena, i)),
        );
        bodies.evs.insert((arena, None), ev);
    }
    // The part a name denotes, and when it has no scalar the name with
    // its steps evaluated, if `written`.
    let mut place =
        |l: &super::process::Lsp, written: bool, cev: &mut Ev<'a>, cx: &mut ProcCx<'_, 'a>| {
            let e = l.expr;
            let shared = (l.local || l.site.is_some())
                && super::local::process_around(db, l.arena).is_none();
            let bodies = if shared {
                cx.bodies.of(db, project, &cx.env)
            } else {
                &mut bodies
            };
            let ev = if l.arena == carena {
                cev
            } else {
                match bodies.ev(l, &cx.env, cx.cxs) {
                    Some(ev) => ev,
                    None => return (None, None, String::new()),
                }
            };
            // The implicit signals of the signal the name goes on with. No
            // target of a driver has any.
            let (e, implicit) = if written {
                ev.implicit_signals(e)
            } else {
                (e, Vec::new())
            };
            let p = ev.signal_place(e);
            let name = match &p {
                Some(p) if written && p.lo >= p.hi => ev.written_place(e),
                _ => None,
            };
            let suffix = implicit_parts(ev, cx.show, p.as_ref(), &implicit);
            match p {
                Some(p) if matches!(p.key.arena, Arena::Body(hir::BodyId::Subprogram(..))) => {
                    (bodies.denoted(p, l.site.as_ref()), None, suffix)
                }
                p => (p, name, suffix),
            }
        };
    let mut drives: Vec<super::drivers::Drive> = Vec::new();
    let mut remote: Vec<(std::sync::Arc<str>, u64, u64, Option<Sub>)> = Vec::new();
    for l in &shape.drivers {
        // A null slice drives no scalar (LRM 14.7.2).
        let Some(p) = place(l, false, cev, cx).0 else {
            continue;
        };
        if p.lo >= p.hi {
            continue;
        }
        // A driver on a signal of another instance, through an external
        // name or an alias of one (LRM 8.7, 14.7.2).
        if let Some(t) = p.ext.clone() {
            remote.push((t, p.lo, p.hi, Some(p.whole.clone())));
            continue;
        }
        if let Some((t, base, sub)) = cx.sigs.find_remote(&p.key) {
            remote.push((t, base.saturating_add(p.lo), base.saturating_add(p.hi), sub));
            continue;
        }
        if let Some((root, base)) = cx.sigs.find(&p.key)
            && let (Some(lo), Some(hi)) = (base.checked_add(p.lo), base.checked_add(p.hi))
        {
            drives.push(super::drivers::Drive { root, lo, hi });
        }
    }
    db.note_steps("elab driver", drives.len());
    cev.spend(1 + (drives.len() + remote.len()) as u64);
    drives.sort_by_key(|d| (d.root, d.lo, d.hi));
    let mut merged: Vec<super::drivers::Drive> = Vec::with_capacity(drives.len());
    for d in drives {
        match merged.last_mut() {
            Some(m) if m.root == d.root && d.lo <= m.hi => m.hi = m.hi.max(d.hi),
            _ => merged.push(d),
        }
    }
    remote.sort_by(|a, b| (&a.0, a.1, a.2).cmp(&(&b.0, b.1, b.2)));
    // The parts one process drives of one signal, merged as its drivers on
    // the signals of its own block are.
    remote.dedup_by(|b, a| {
        if a.0 == b.0 && b.1 <= a.2 {
            a.2 = a.2.max(b.2);
            true
        } else {
            false
        }
    });
    let mut remote_lines = Vec::new();
    for (t, lo, hi, sub) in &remote {
        let parts = match sub {
            Some(s) => super::drivers::parts(cx.show, s, *lo, *hi),
            None => vec![String::new()],
        };
        for part in parts {
            remote_lines.push((t.clone(), part));
        }
        cx.ext.remote.push(super::external::Remote {
            target: t.clone(),
            lo: *lo,
            hi: *hi,
            who: ("process".to_owned(), process_path(cx.rel, &label)),
            at: (carena, crate::eval::Loc::Stmt(s)),
        });
    }
    if !merged.is_empty() {
        let by = cx
            .sigs
            .who(format!("process {}", process_path(cx.rel, &label)));
        for d in &merged {
            cx.sigs
                .source(d.root, d.lo, d.hi, by, (carena, crate::eval::Loc::Stmt(s)));
        }
    }
    // The names of the scalars, parts and implicit signals a static signal
    // name denotes.
    let mut render = |l: &super::process::Lsp, cev: &mut Ev<'a>, cx: &mut ProcCx<'_, 'a>| {
        let (p, name, suffix) = place(l, true, cev, cx);
        match (p, name) {
            // A name of a part with no scalar is printed as written, with
            // its index values: the sensitivity list names it (LRM 11.3).
            (Some(_), Some((key, steps))) => {
                vec![format!("{}{}{suffix}", key.name, written(cx.show, &steps))]
            }
            (Some(p), None) => super::drivers::parts(cx.show, &p.whole, p.lo, p.hi)
                .into_iter()
                .map(|part| {
                    format!(
                        "{}{part}{suffix}",
                        p.ext
                            .as_deref()
                            .map_or_else(|| p.key.name.to_string(), str::to_owned)
                    )
                })
                .collect::<Vec<_>>(),
            (None, _) => vec![format!("{UNKNOWN}{suffix}")],
        }
    };
    use super::process::Sens;
    let none = super::process::Also::default();
    let (shown, also) = match &shape.sensitivity {
        Sens::None => (None, &none),
        Sens::List(v) => (Some((false, v, None, false)), &none),
        Sens::All {
            names,
            unknown,
            also,
        } => (Some((true, names, unknown.as_ref(), false)), also),
        Sens::Implicit {
            names,
            guard,
            unknown,
            also,
        } => (Some((false, names, unknown.as_ref(), *guard)), also),
    };
    let sensitivity = shown.and_then(|(all, names, unknown, guard)| {
        let mut list = |names: &[super::process::Lsp], unknown: Option<&_>| {
            let mut v: Vec<String> = names.iter().flat_map(|l| render(l, cev, cx)).collect();
            v.extend(unknown.map(|_: &super::process::Lsp| UNKNOWN.to_owned()));
            v
        };
        let mut v = list(names, unknown);
        if guard {
            v.push("guard".to_owned());
        }
        let is_implicit = matches!(shape.sensitivity, Sens::Implicit { .. });
        if is_implicit && v.is_empty() {
            return None;
        }
        // Each name once.
        let mut seen = crate::base::FastSet::default();
        let mut once = |v: Vec<String>| -> Vec<String> {
            let v = v.into_iter();
            v.filter(|n| seen.insert(n.clone())).collect()
        };
        let names = once(v);
        let also = once(list(&also.names, also.unknown.as_ref()));
        Some(Waited { all, names, also })
    });
    cx.ext.drain(cev, cx.rel, super::external::Role::Bind);
    for (arena, mut ev) in bodies.others() {
        if arena != carena {
            cx.ext.drain(&mut ev, cx.rel, super::external::Role::Bind);
            issues.extend(
                ev.take_issues()
                    .into_iter()
                    .map(|i| ElabIssue::of(arena, i)),
            );
        }
    }
    cx.sigs.leave(db, project, cx.show, mark, issues);
    Proc {
        label,
        word: shape.word,
        postponed: shape.postponed,
        sensitivity,
        items,
        drives: merged,
        remote: remote_lines,
        unknown_driver: shape.unknown_driver.is_some(),
    }
}

/// What follows the name of a signal in the name of a part of an implicit
/// signal of it: each attribute of `signals`, then the part of its signal the
/// name goes on with, as `'delayed(3)`; `at` is the part of the signal that
/// is the prefix of the first attribute, where it is known. The expression
/// after an attribute is left out.
fn implicit_parts(
    ev: &mut Ev<'_>,
    show: &Show<'_>,
    at: Option<&crate::eval::SignalPlace>,
    signals: &[crate::eval::Implicit],
) -> String {
    let mut out = String::new();
    let mut at = at.cloned();
    for s in signals {
        out.push('\'');
        out.push_str(s.attribute.as_str());
        at = at.take().and_then(|p| s.signal(p));
        if s.parts.is_empty() {
            continue;
        }
        let part = at.as_ref().and_then(|w| ev.implicit_part(w, &s.parts));
        match &part {
            // A part with no scalar is printed as written.
            Some(p) if p.lo >= p.hi => {
                let steps = at.take().and_then(|w| ev.written_steps(w, &s.parts));
                out.push_str(&steps.map_or_else(|| "(?)".to_owned(), |x| written(show, &x)));
            }
            Some(p) => out.extend(super::drivers::parts(show, &p.whole, p.lo, p.hi)),
            None => out.push_str("(?)"),
        }
        at = part;
    }
    out
}

/// The steps of a name after its prefix: `.f`, `(3)`, `(5 downto 6)`.
fn written(show: &Show<'_>, steps: &[crate::eval::NameStep]) -> String {
    use crate::eval::NameStep;
    let mut out = String::new();
    for s in steps {
        match s {
            NameStep::Field(n) => {
                out.push_str(&format!(".{n}"));
            }
            NameStep::Index(v) => {
                let v: Vec<String> = v.iter().map(|(i, x)| show.bound(*i, x.as_ref())).collect();
                out.push_str(&format!("({})", v.join(", ")));
            }
            NameStep::Slice(a) => out.push_str(&show.group(a)),
        }
    }
    out
}

/// The component declaration a name of a component instantiation
/// denotes, itself or through aliases (LRM 6.6.1, 11.7.1).
pub(super) fn component_of(
    db: &dyn Db,
    project: Project,
    res: &FastMap<hir::ExprId, Res>,
    e: hir::ExprId,
) -> Option<DeclKey> {
    match res.get(&e) {
        Some(Res::Def(d)) => resolve::component_of(db, project, d),
        _ => None,
    }
}

/// What the declarations of a region add to the environment of its block:
/// the values of those elaborated again, and the subtypes object aliases
/// view their signals with.
#[derive(Default)]
pub(super) struct Added {
    pub(super) decls: Vec<(DeclKey, DeclVal)>,
    pub(super) aliases: Vec<(DeclKey, Sub)>,
    /// The package instances elaborated in it (LRM 14.4.2.9).
    pub(super) packages: Vec<(resolve::Container, PackageActual)>,
    pub(super) signals: Declared,
    /// The initial values of signals evaluated.
    pub(super) inits: Vec<(DeclKey, Result<crate::eval::Value, Stop>)>,
}

impl Added {
    /// Keep what the design stage reads in `out`.
    fn keep(&mut self, out: &mut Typed) {
        out.decls.extend(self.decls.iter().cloned());
        out.aliases.extend(self.aliases.iter().cloned());
        out.packages.extend(self.packages.iter().cloned());
        out.inits.append(&mut self.inits);
    }
}

/// The signals a region declares, with their subtypes and subtype
/// indications, and the parts of signals its object aliases denote.
#[derive(Default)]
pub(super) struct Declared {
    signals: Vec<(DeclKey, Option<Sub>, Option<hir::ExprId>)>,
    aliases: Vec<(DeclKey, crate::eval::SignalPlace)>,
}

impl Declared {
    /// Declare the signals and aliases in the region of `sigs` being
    /// elaborated, whose path relative to the instance is `rel`.
    pub(super) fn register(
        self,
        sigs: &mut super::drivers::Signals,
        rel: &str,
        arena: Arena,
        rec: &super::external::Rec,
    ) {
        for (k, sub, at) in self.signals {
            let from = rec.incoming(rel, &k.name);
            let id = sigs.declare(rel, k, sub, false, at.map(|e| (arena, e)));
            sigs.incoming(id, from);
        }
        for (k, p) in self.aliases {
            // An alias of an external name denotes a signal of another
            // instance (LRM 8.7, 6.6.2).
            if let Some(t) = p.ext.clone() {
                sigs.remote_alias(k, t, p.lo, Some(p.whole.clone()));
                continue;
            }
            if let Some((root, base)) = sigs.find(&p.key) {
                let lo = base.saturating_add(p.lo);
                // A driver through an external name that denotes the alias
                // drives the part of the signal it denotes (LRM 6.6.2,
                // 14.7.2).
                let from = rec.incoming(rel, &k.name);
                sigs.alias(k, root, lo);
                let shifted = from
                    .into_iter()
                    .map(|mut i| {
                        i.lo = i.lo.saturating_add(lo);
                        i.hi = i.hi.saturating_add(lo);
                        i
                    })
                    .collect();
                sigs.incoming(root, shifted);
            }
        }
    }
}

/// Elaborate the package instance `site` declared in the arena of `ev`
/// with the values its actuals have there (LRM 14.4.2.9), when static
/// evaluation left any of its values to elaboration.
fn package_instance(
    ev: &mut Ev<'_>,
    site: resolve::Container,
    packages: &mut Vec<(resolve::Container, PackageActual)>,
) {
    if let Some((p, issues)) = ev.elaborate_package(&site) {
        let p = PackageActual::Elaborated(p);
        ev.bind_package(&site, &p);
        ev.issues.extend(issues);
        packages.push((site, p));
    }
}

/// The declarative part of a process, elaborated in the block that holds the
/// process.
struct Locals {
    arena: Arena,
    body: Arc<hir::Body>,
    table: Arc<resolve::Table>,
    statics: Arc<crate::eval::ArenaValues>,
    /// Whether each declaration is elaborated for this block anew.
    anew: bool,
    /// The deferred constants of the packages declared so far.
    deferred: Vec<DeclKey>,
}

impl Locals {
    /// Of the process with the declarations `arena`, evaluated by `ev`.
    fn new(db: &dyn Db, project: Project, arena: Arena, ev: &mut Ev<'_>) -> Self {
        let Arena::Body(body) = arena else {
            unreachable!("a process has a body")
        };
        let statics = crate::eval::arena_values(db, project, arena);
        let (f, a, k) = crate::infer::split(arena);
        // The declarations of a process in a generated block are elaborated
        // for each block anew (LRM 14.5.3).
        let generated = |v: &DeclVal| {
            matches!(
                v,
                DeclVal::Constant(Err(Stop::NotStatic(crate::eval::Why::Generate)))
                    | DeclVal::Object(Err(Stop::NotStatic(crate::eval::Why::Generate)))
                    | DeclVal::Subtype(Err(Stop::NotStatic(crate::eval::Why::Generate)))
            )
        };
        let anew = statics.decls.iter().any(generated);
        if anew {
            let all: Vec<hir::DeclId> = (0..statics.decls.len() as u32).map(hir::DeclId).collect();
            ev.forget(&all);
        }
        Self {
            arena,
            body: hir::body(db, body),
            table: resolve::table_query(db, f, a, k),
            statics,
            anew,
            deferred: Vec::new(),
        }
    }

    /// Elaborate the declaration if it is a package of the process, which is
    /// elaborated with it (LRM 14.4.2.1, 14.4.2.9).
    fn package(
        &mut self,
        db: &dyn Db,
        project: Project,
        ev: &mut Ev<'_>,
        (d, key): (DeclId, &DeclKey),
    ) {
        let decl = self.body.locals.decl(d);
        if decl.kind == DeclKind::PackageInstance {
            let site = resolve::Container::Decl(key.clone());
            package_instance(ev, site, &mut Vec::new());
        }
        if let (DeclKind::Package { generic: false } | DeclKind::PackageBody, Some(r)) =
            (&decl.kind, decl.region)
        {
            let mut part = PackagePart {
                tree: &self.body.locals,
                table: &self.table,
                bodies: package_bodies(db, project, self.arena),
                statics: &self.statics,
                generated: self.anew,
                deferred: &mut self.deferred,
                added: &mut Added::default(),
            };
            part.region(ev, d, r);
        }
    }
}

/// Elaborate the packages and the object aliases of the process with the
/// declarations `arena` with `ev`, an evaluator of these in an environment
/// of its own, for one that reads the declarations later.
pub(super) fn process_part(db: &dyn Db, project: Project, arena: Arena, ev: &mut Ev<'_>) {
    let mut locals = Locals::new(db, project, arena, ev);
    let (body, table) = (locals.body.clone(), locals.table.clone());
    for e in &body.locals.region(ItemTree::ROOT).entries {
        let EntryKind::Decl(d) = e.kind else {
            continue;
        };
        let Some(key) = table.key(d) else {
            continue;
        };
        locals.package(db, project, ev, (d, key));
        if let (
            DeclKind::Alias { .. },
            Some(DeclData::Alias {
                subtype, target, ..
            }),
        ) = (&body.locals.decl(d).kind, body.decl_data.get(d.0 as usize))
            && let Ok(Some(view)) = ev.alias_view(*subtype, *target)
        {
            ev.bind_alias(key.clone(), view);
            // Each takes its value from the one before it: read last to
            // first, they would nest as deep as they are many.
            if ev.views {
                ev.decl(d);
            }
        }
    }
    // Elaboration reports what it found itself.
    ev.take_issues();
}

/// The declarations of the packages declared in a block or a process,
/// elaborated with it (LRM 14.4.2.1).
struct PackagePart<'p> {
    tree: &'p ItemTree,
    table: &'p resolve::Table,
    bodies: Arc<resolve::PackageBodies>,
    statics: &'p crate::eval::ArenaValues,
    /// Whether every declaration is elaborated for this block anew.
    generated: bool,
    /// The deferred constants of the packages declared so far.
    deferred: &'p mut Vec<DeclKey>,
    added: &'p mut Added,
}

/// The package bodies declared in `arena`.
fn package_bodies(db: &dyn Db, project: Project, arena: Arena) -> Arc<resolve::PackageBodies> {
    let (file, ast, key) = crate::infer::split(arena);
    resolve::package_bodies_in_query(db, project, file, ast, key)
}

impl PackagePart<'_> {
    /// Elaborate the declarations in `region`, that of the package or
    /// package body `d`.
    fn region(&mut self, ev: &mut Ev<'_>, d: DeclId, region: RegionId) {
        let (tree, table) = (self.tree, self.table);
        let body = tree.decl(d).kind == DeclKind::PackageBody;
        // The body of a generic package is elaborated with each instance.
        if body && self.bodies.generic.contains(&d) {
            return;
        }
        ev.spend(tree.region(region).entries.len() as u64);
        for e in &tree.region(region).entries {
            let EntryKind::Decl(d) = e.kind else {
                continue;
            };
            let decl = tree.decl(d);
            let Some(key) = table.key(d) else {
                continue;
            };
            match (&decl.kind, decl.region) {
                (DeclKind::Package { generic: false } | DeclKind::PackageBody, Some(r)) => {
                    self.region(ev, d, r);
                }
                (DeclKind::PackageInstance, _) => {
                    let site = resolve::Container::Decl(key.clone());
                    package_instance(ev, site, &mut self.added.packages);
                }
                (DeclKind::Constant { deferred: true }, _) => self.deferred.push(key.clone()),
                _ => {
                    let stat = self.statics.decls.get(d.0 as usize);
                    if self.generated || stat.is_some_and(needs_elaboration) {
                        let v = ev.decl(d);
                        if !matches!(v, DeclVal::None) {
                            self.added.decls.push((key.clone(), v));
                        }
                    }
                }
            }
        }
        if !body {
            return;
        }
        // The full declarations of the body give the deferred constants
        // their values (LRM 4.8).
        let deferred = std::mem::take(self.deferred);
        for k in deferred {
            let v = ev.decl_value(&k);
            if matches!(v, DeclVal::Deferred(_)) {
                self.deferred.push(k);
            } else {
                self.added.decls.push((k, v));
            }
        }
    }
}

/// Elaborate the declarations of `region` of `unit` with `ev`, an
/// evaluator of the unit in the environment of the block, adding the
/// signals and constants to `items`. A declaration is elaborated again when
/// its static value waits for a generic, or, with `generated`, always: the
/// declarations of a block a generate statement represents are elaborated
/// for each such block (LRM 14.5.3).
#[allow(clippy::too_many_arguments)]
fn declarations(
    db: &dyn Db,
    project: Project,
    show: &Show<'_>,
    ev: &mut Ev<'_>,
    unit: UnitSource,
    region: RegionId,
    generated: bool,
    items: &mut Vec<Item>,
    rec: &mut super::external::Rec,
    rel: &str,
) -> Added {
    let arena = Arena::Unit(unit);
    let tree = hir::item_tree(db, unit);
    let data = hir::decl_exprs(db, unit);
    let statics = crate::eval::arena_values(db, project, arena);
    let (f, a, k) = crate::infer::split(arena);
    let table = resolve::table_query(db, f, a, k);
    let mut added = Added::default();
    let mut deferred = Vec::new();
    for e in &tree.region(region).entries {
        let EntryKind::Decl(d) = e.kind else {
            continue;
        };
        let decl = tree.decl(d);
        if matches!(
            decl.kind,
            DeclKind::InterfaceObject { .. } | DeclKind::GenerateParameter
        ) {
            continue;
        }
        let Some(key) = table.key(d) else {
            continue;
        };
        ev.spend(1);
        if ev.spent() {
            break;
        }
        let stat = statics.decls.get(d.0 as usize);
        // An object alias of a signal: the subtype it views the signal
        // with, for its use as a port actual (LRM 6.6.2 c, 14.4.2.6).
        if let (
            DeclKind::Alias { .. },
            Some(DeclData::Alias {
                subtype, target, ..
            }),
        ) = (&decl.kind, data.decls.get(d.0 as usize))
            && (generated
                || matches!(stat, None | Some(DeclVal::None))
                || stat.is_some_and(needs_elaboration))
        {
            if let Ok(Some(s)) = ev.alias_view(*subtype, *target) {
                added.aliases.push((key.clone(), s.clone()));
                ev.bind_alias(key.clone(), s);
                if let Some(p) = ev.signal_place(*target) {
                    added.signals.aliases.push((key.clone(), p));
                }
            }
            if rec.on {
                rec.drain(ev, rel, super::external::Role::Bind);
                rec.alias(ev, key, *target);
            }
            // An alias of an external constant, or of an alias of one, has
            // its value (6.6.2); static evaluation left it to elaboration.
            if rec.on
                && matches!(stat, None | Some(DeclVal::None))
                && crate::eval::arena_externals(db, arena)
            {
                ev.forget(&[d]);
                if let DeclVal::Constant(Ok(c)) = ev.decl(d) {
                    added.decls.push((key.clone(), DeclVal::Constant(Ok(c))));
                }
                rec.drain(ev, rel, super::external::Role::Bind);
            }
            if rec.on {
                let class = match crate::infer::decl_denotes(db, project, key) {
                    crate::infer::Denotes::Object(o) => match o.class {
                        crate::infer::ObjClass::Signal => super::external::Class::Signal,
                        crate::infer::ObjClass::Constant => super::external::Class::Constant,
                        crate::infer::ObjClass::Variable => super::external::Class::Variable(true),
                        _ => super::external::Class::Other("an alias"),
                    },
                    _ => super::external::Class::Other("an alias"),
                };
                rec.object(super::external::Obj {
                    rel: std::sync::Arc::from(rel),
                    name: key.name.clone(),
                    class,
                    key: key.clone(),
                    sub: ev.env_alias(key),
                    value: None,
                    tick: rec.tick,
                    place: 0,
                });
            }
            rec.tick += 1;
            continue;
        }
        // A declaration static evaluation left to an object may read an
        // external name, which elaboration binds (LRM 8.7).
        // So may one static evaluation could not give, as one that reads a
        // library package on a cycle of the units, whose elaboration gives
        // it a value (LRM 14.2).
        let external = stat.is_some_and(crate::eval::left_to_elaboration) && rec.on;
        let again = generated || stat.is_some_and(needs_elaboration) || external;
        let v = if again {
            let v = ev.decl(d);
            added.decls.push((key.clone(), v.clone()));
            v
        } else {
            stat.cloned().unwrap_or_default()
        };
        // The actuals of a package instance are read when it is elaborated
        // (LRM 14.3.3, 14.4.2.9); evaluation of the instance itself does not follow
        // the hierarchy, so their external names are noted here.
        if decl.kind == DeclKind::PackageInstance
            && rec.on
            && crate::eval::arena_externals(db, arena)
            && let Some(DeclData::Package {
                generic_map: Some(map),
                ..
            }) = data.decls.get(d.0 as usize)
        {
            let roots = map.iter().filter_map(|a| match a.actual {
                hir::Actual::Expr(x) | hir::Actual::Inertial(x) => Some(x),
                _ => None,
            });
            rec.actuals(ev, rel, roots.collect());
        }
        // The objects of a package instance have the values its actuals
        // give them here, where static evaluation left an actual to
        // elaboration (LRM 14.4.2.9).
        if decl.kind == DeclKind::PackageInstance {
            let site = crate::resolve::Container::Decl(key.clone());
            package_instance(ev, site, &mut added.packages);
        }
        if let (
            DeclKind::Signal(_),
            DeclVal::Object(Ok(sub)),
            Some(DeclData::Object {
                init: Some(init), ..
            }),
        ) = (&decl.kind, &v, data.decls.get(d.0 as usize))
            && (again || rec.on)
        {
            // The initial value must belong to the subtype (LRM 14.4.2.5
            // b); static evaluation checked it when the subtype did not
            // depend on a generic and the signal was not in a generate
            // statement. It is read here, with the external names in it;
            // a failure static evaluation reported is not reported again.
            let issues = ev.issues.len();
            ev.global = false;
            let value = ev
                .expr_in(*init, Some(sub))
                .and_then(|x| ev.convert_to(*init, x, sub));
            added.inits.push((key.clone(), value.map(|(v, _)| v)));
            if !again {
                ev.issues.truncate(issues);
            }
        }
        rec.drain(ev, rel, super::external::Role::Read);
        if rec.on {
            rec.object(super::external::Obj {
                rel: std::sync::Arc::from(rel),
                name: key.name.clone(),
                class: super::external::class_of(&decl.kind),
                key: key.clone(),
                sub: match &v {
                    DeclVal::Object(Ok(s)) => Some(s.clone()),
                    _ => None,
                },
                value: match &v {
                    DeclVal::Constant(c) => Some(c.clone()),
                    _ => None,
                },
                tick: rec.tick,
                place: 0,
            });
        }
        // A package or package instance declared in a concurrent region is
        // a pathname element whose objects an external name may denote
        // (LRM 8.7); they are elaborated with it.
        if matches!(
            decl.kind,
            DeclKind::Package { generic: false } | DeclKind::PackageInstance
        ) {
            let region = match decl.kind {
                DeclKind::Package { .. } => decl.region.map(|r| (unit, r)),
                _ => None,
            };
            rec.package(ev, rel, key, region);
        }
        if let (DeclKind::Package { generic: false } | DeclKind::PackageBody, Some(r)) =
            (&decl.kind, decl.region)
        {
            let mut part = PackagePart {
                tree: &tree,
                table: &table,
                bodies: package_bodies(db, project, arena),
                statics: &statics,
                generated,
                deferred: &mut deferred,
                added: &mut added,
            };
            part.region(ev, d, r);
            rec.drain(ev, rel, super::external::Role::Read);
        }
        rec.tick += 1;
        match (&decl.kind, &v) {
            (DeclKind::Signal(_), DeclVal::Object(s)) => {
                let at = match data.decls.get(d.0 as usize) {
                    Some(DeclData::Object { subtype, .. }) => Some(*subtype),
                    _ => None,
                };
                added
                    .signals
                    .signals
                    .push((key.clone(), s.as_ref().ok().cloned(), at));
                let (text, bounds) = match s {
                    Ok(s) => (show.sub(s), show.bounds(s)),
                    Err(_) => (UNKNOWN.to_owned(), UNKNOWN.to_owned()),
                };
                items.push(Item {
                    kind: ItemKind::Signal,
                    name: key.name.clone(),
                    text: format!(": {text}"),
                    fact: None,
                    bounds: Some(bounds),
                });
            }
            (DeclKind::Constant { deferred: false }, DeclVal::Constant(c)) => {
                let text = match c {
                    Ok(c) => format!(": {} = {}", show.sub(&c.sub), show.value(&c.value, &c.sub)),
                    Err(_) => ": ?".to_owned(),
                };
                items.push(Item {
                    kind: ItemKind::Constant,
                    name: key.name.clone(),
                    text,
                    fact: None,
                    bounds: None,
                });
            }
            _ => {}
        }
    }
    added
}

impl<'a> Elab<'a> {
    /// Note the external names of the concurrent region `region` of the
    /// architecture, the region being elaborated, that elaboration did not
    /// meet; then list every external name of the region in `out`.
    pub(super) fn externals(&mut self, region: RegionId, out: &mut Region) {
        self.externals_of(self.arch, region);
        let rel = self.rel.clone();
        out.externals = self.ext.lines(self.db, &self.show, &rel);
    }

    /// Note the external names of the concurrent region `region` of `unit`
    /// that elaboration did not meet: they are evaluated during
    /// simulation.
    pub(super) fn externals_of(&mut self, unit: UnitSource, region: RegionId) {
        if self.ext.none() {
            return;
        }
        let rel = self.rel.clone();
        self.ext.rest(
            self.db,
            self.project,
            &mut self.cxs,
            &self.env,
            unit,
            region,
            &rel,
        );
    }

    /// Take the environment of the block being elaborated, to extend it.
    pub(super) fn take_env(&mut self) -> Env {
        self.uev.set_env(Rc::default());
        self.cev.set_env(Rc::default());
        match Rc::try_unwrap(std::mem::take(&mut self.env)) {
            Ok(e) => e,
            Err(rc) => {
                self.db.note_steps("elab environment copy", rc.decls.len());
                (*rc).clone()
            }
        }
    }

    /// Make `env` the environment of the block being elaborated.
    pub(super) fn put_env(&mut self, env: Rc<Env>) {
        self.env = env;
        self.uev.set_env(self.env.clone());
        self.cev.set_env(self.env.clone());
    }

    /// `header`, or an equal header elaborated before, whose parts it then
    /// shares.
    fn share(&mut self, header: Header) -> Header {
        if let Some(h) = self.headers.get(&header) {
            return h.clone();
        }
        self.headers.insert(header.clone());
        header
    }

    /// The environment of an inner block: empty, inside that of the block
    /// being elaborated, which it shares rather than copies.
    pub(super) fn copy_env(&self) -> Env {
        self.db.note_steps("elab environment copy", 1);
        Env::inside(self.env.clone())
    }

    /// The issues the evaluators found since the last call.
    pub(super) fn take_issues(&mut self, out: &mut Vec<ElabIssue>) {
        let rel = self.rel.clone();
        self.ext
            .drain(&mut self.uev, &rel, super::external::Role::Read);
        self.ext
            .drain(&mut self.cev, &rel, super::external::Role::Read);
        let aarena = Arena::Unit(self.arch);
        out.extend(
            self.uev
                .take_issues()
                .into_iter()
                .map(|i| ElabIssue::of(aarena, i)),
        );
        let carena = self.carena;
        out.extend(
            self.cev
                .take_issues()
                .into_iter()
                .map(|i| ElabIssue::of(carena, i)),
        );
    }

    /// Elaborate the declarations of `region` of the architecture into
    /// the block being elaborated.
    pub(super) fn declarations(&mut self, region: RegionId, generated: bool, out: &mut Region) {
        let mut added = declarations(
            self.db,
            self.project,
            &self.show,
            &mut self.uev,
            self.arch,
            region,
            generated,
            &mut out.items,
            &mut self.ext,
            &self.rel,
        );
        self.take_issues(&mut out.issues);
        // The header of a block or the parameter of a generate statement is
        // kept already.
        if out.typed.last().is_none_or(|t| t.unit != self.arch) {
            out.typed.push(Typed::new(self.arch, region));
        }
        if let Some(t) = out.typed.last_mut() {
            added.keep(t);
        }
        let rel = self.rel.clone();
        std::mem::take(&mut added.signals).register(
            &mut self.sigs,
            &rel,
            Arena::Unit(self.arch),
            &self.ext,
        );
        if !added.decls.is_empty() || !added.aliases.is_empty() || !added.packages.is_empty() {
            let mut env = self.take_env();
            for (c, p) in &added.packages {
                env.bind_package(c.clone(), p);
            }
            env.decls.extend(added.decls);
            env.aliases.extend(added.aliases);
            self.put_env(Rc::new(env));
        }
    }

    /// Elaborate the statements `stmts` of the block whose declarative
    /// region is `region`, in order (LRM 14.5.1).
    pub(super) fn statements(
        &mut self,
        stmts: &[StmtId],
        region: RegionId,
        generated: bool,
        out: &mut Region,
    ) {
        let body = self.body.clone();
        let cc_bound = std::mem::take(&mut self.cc_bound);
        for &s in stmts {
            // What is elaborated is given up once the limit on work is passed.
            self.meter.spend(1);
            if self.meter.over() {
                break;
            }
            self.ext.tick += 1;
            let tick = self.ext.tick;
            let st = body.stmt(s);
            let label = st.label.clone().unwrap_or_else(|| Name::new("?"));
            let mut issues = Vec::new();
            // Instances count against the limit with the generated blocks:
            // beyond it the walk reports the first one refused and visits
            // none after it.
            if matches!(st.kind, StmtKind::Instance { .. }) && self.budget(1).is_none() {
                out.children.push(Child {
                    label,
                    stmt: s,
                    kind: ChildKind::Failed,
                    at: crate::eval::Loc::Stmt(s),
                    issues,
                    up: Vec::new(),
                    tick,
                    externals: Vec::new(),
                    bindings: Vec::new(),
                });
                continue;
            }
            // A process statement or a statement equivalent to one.
            let shapes = self.shapes.clone();
            if let Some(shape) = shapes.get(s) {
                let label = implicit_label(st.label.as_ref(), &mut self.next_process);
                let mut issues = Vec::new();
                let show = Show::new(self.db, self.project);
                let mut cx = ProcCx {
                    db: self.db,
                    project: self.project,
                    show: &show,
                    cxs: &mut self.cxs,
                    env: self.env.clone(),
                    sigs: &mut self.sigs,
                    rel: &self.rel,
                    ext: &mut self.ext,
                    bodies: &mut self.shared,
                };
                let p = process(
                    &mut cx,
                    &mut self.cev,
                    self.carena,
                    s,
                    label,
                    shape,
                    &mut issues,
                );
                out.processes.push(p);
                out.issues.extend(issues);
                self.take_issues(&mut out.issues);
                continue;
            }
            if matches!(st.kind, StmtKind::Psl) {
                out.children.push(Child {
                    label,
                    stmt: s,
                    kind: ChildKind::Pending("psl", Stop::NotStatic(crate::eval::Why::Unsupported)),
                    at: crate::eval::Loc::Stmt(s),
                    issues,
                    up: Vec::new(),
                    tick,
                    externals: Vec::new(),
                    bindings: Vec::new(),
                });
                continue;
            }
            // The path of the instance, the region of the external names of its
            // header (LRM 8.7), when the project has any.
            let child_rel = if self.ext.on {
                format!("{}:{}", self.rel, super::walk::segment(&label))
            } else {
                String::new()
            };
            self.header_rel = self.ext.on.then(|| child_rel.clone());
            let (kind, at) = match &st.kind {
                StmtKind::Instance {
                    unit: InstantiatedUnit::Entity { name, architecture },
                    generic_map,
                    port_map,
                } => (
                    self.entity_instance(
                        *name,
                        architecture.as_ref(),
                        generic_map.as_deref(),
                        port_map.as_deref(),
                        &mut issues,
                    ),
                    crate::eval::Loc::Expr(*name),
                ),
                StmtKind::Instance {
                    unit: InstantiatedUnit::Component { name, .. },
                    generic_map,
                    port_map,
                } => (
                    self.component_instance(
                        &label,
                        *name,
                        region,
                        generic_map.as_deref(),
                        port_map.as_deref(),
                        &mut issues,
                    ),
                    crate::eval::Loc::Expr(*name),
                ),
                StmtKind::Instance {
                    unit: InstantiatedUnit::Configuration(name),
                    generic_map,
                    port_map,
                } => (
                    self.configuration_instance(
                        *name,
                        generic_map.as_deref(),
                        port_map.as_deref(),
                        &mut issues,
                    ),
                    crate::eval::Loc::Expr(*name),
                ),
                StmtKind::InstanceOrCall(e) => {
                    if component_of(self.db, self.project, &self.res, *e).is_some() {
                        (
                            self.component_instance(&label, *e, region, None, None, &mut issues),
                            crate::eval::Loc::Expr(*e),
                        )
                    } else {
                        continue;
                    }
                }
                StmtKind::Block {
                    region: r,
                    generic_map,
                    port_map,
                    body: b,
                    ..
                } => (
                    self.block_statement(
                        &label,
                        *r,
                        generic_map.as_deref(),
                        port_map.as_deref(),
                        b,
                        generated,
                        &mut issues,
                    ),
                    crate::eval::Loc::Stmt(s),
                ),
                StmtKind::ForGenerate {
                    region: r,
                    parameter,
                    body: b,
                } => (
                    self.for_generate(&label, *r, *parameter, b, &mut out.issues),
                    crate::eval::Loc::Stmt(s),
                ),
                StmtKind::IfGenerate { alternatives } => (
                    self.if_generate(&label, alternatives, &mut out.issues),
                    crate::eval::Loc::Stmt(s),
                ),
                StmtKind::CaseGenerate {
                    selector,
                    alternatives,
                } => (
                    self.case_generate(&label, *selector, alternatives, &mut out.issues),
                    crate::eval::Loc::Stmt(s),
                ),
                _ => continue,
            };
            // The ports of an instance of mode out, inout, buffer or
            // linkage are sources of the signals they are associated with
            // (LRM 6.4.2.3).
            let up = match &st.kind {
                StmtKind::Instance { port_map, .. } => {
                    self.instance_sources(&label, &st.kind, &kind, port_map.as_deref())
                }
                _ => Vec::new(),
            };
            if self.ext.on {
                let rel = self.rel.clone();
                self.ext
                    .drain(&mut self.uev, &rel, super::external::Role::Read);
                self.ext
                    .drain(&mut self.cev, &rel, super::external::Role::Read);
            }
            self.bound_ports = None;
            self.local_sizes = None;
            self.header_rel = None;
            let bindings = std::mem::take(&mut self.bindings);
            let externals = if self.ext.on {
                if let ChildKind::Instance { header, .. } = &kind {
                    self.ext.child(&child_rel, header);
                }
                self.ext.lines(self.db, &self.show, &child_rel)
            } else {
                Vec::new()
            };
            out.children.push(Child {
                label,
                stmt: s,
                kind,
                at,
                issues,
                up,
                tick,
                externals,
                bindings,
            });
        }
        self.cc_bound = cc_bound;
    }

    /// The ports of mode out, inout, buffer or linkage of the formal port
    /// list of `region` of `unit`, with their modes, in order.
    fn port_formals(&self, unit: UnitSource, region: RegionId) -> Vec<(DeclKey, Mode)> {
        let tree = hir::item_tree(self.db, unit);
        let (f, a, k) = crate::infer::split(Arena::Unit(unit));
        let table = resolve::table_query(self.db, f, a, k);
        header::interface(&tree, &table, region, hir::ListKind::Port)
            .into_iter()
            .map(|(d, k)| {
                let mode = match tree.decl(d).kind {
                    DeclKind::InterfaceObject { mode, .. } => mode,
                    _ => Mode::In,
                };
                (k, mode)
            })
            .collect()
    }

    /// The formal of association `i` of a map, and how the formal part
    /// names it.
    /// `index` gives the position of each formal in the list.
    fn formal_of(
        &self,
        index: &FastMap<DeclKey, usize>,
        i: usize,
        a: &hir::Assoc,
    ) -> Option<(usize, FormalPart)> {
        let Some(f) = a.formal else {
            return (i < index.len()).then_some((i, FormalPart::Whole));
        };
        let is_formal = |k: &DeclKey| index.contains_key(k);
        let mut e = f;
        let mut whole = FormalPart::Whole;
        for _ in 0..1024 {
            match self.body.expr(e) {
                hir::Expr::Apply { prefix, args } => {
                    // A conversion names its formal in its argument.
                    e = match formal_key(self.res.get(prefix)) {
                        Some(k) if !is_formal(&k) => {
                            if whole == FormalPart::Whole {
                                whole = FormalPart::Converted;
                            }
                            match args.first().map(|a| &a.actual) {
                                Some(hir::Actual::Expr(x)) => *x,
                                _ => return None,
                            }
                        }
                        _ => {
                            whole = FormalPart::Part;
                            *prefix
                        }
                    };
                }
                hir::Expr::Selected { prefix, .. } if formal_key(self.res.get(&e)).is_none() => {
                    whole = FormalPart::Part;
                    e = *prefix;
                }
                hir::Expr::Paren(x) => e = *x,
                _ => break,
            }
        }
        let k = formal_key(self.res.get(&e))?;
        index.get(&k).map(|&j| (j, whole))
    }

    /// The sources the ports of an instance of mode out, inout, buffer or
    /// linkage are of the signals of this block their actuals name (LRM
    /// 6.4.2.3), and for a design entity instance, the signals each of its
    /// ports is associated with as a whole, by the name of the port of the
    /// design entity.
    fn instance_sources(
        &mut self,
        label: &Name,
        stmt: &StmtKind,
        kind: &ChildKind,
        port_map: Option<&[hir::Assoc]>,
    ) -> Vec<(Name, Vec<super::drivers::Link>)> {
        let Some(port_map) = port_map else {
            return Vec::new();
        };
        // The ports of a component instance are sources whether it is bound
        // or not (6.4.2.3); an instance not elaborated for a fault reported
        // for it associates nothing.
        if !matches!(kind, ChildKind::Instance { .. } | ChildKind::Unbound { .. }) {
            return Vec::new();
        }
        let formals = match (stmt, kind) {
            (
                StmtKind::Instance {
                    unit: InstantiatedUnit::Component { name, .. },
                    ..
                },
                _,
            ) => {
                let Some(c) = component_of(self.db, self.project, &self.res, *name) else {
                    return Vec::new();
                };
                let Arena::Unit(u) = c.arena else {
                    return Vec::new();
                };
                let (f, a, k) = crate::infer::split(c.arena);
                let table = resolve::table_query(self.db, f, a, k);
                let tree = hir::item_tree(self.db, u);
                let Some(region) = table.find(&c).and_then(|d| tree.decl(d).region) else {
                    return Vec::new();
                };
                self.port_formals(u, region)
            }
            (_, ChildKind::Instance { header, .. }) => {
                self.port_formals(header.entity, ItemTree::ROOT)
            }
            _ => return Vec::new(),
        };
        // The number of scalars of each formal port.
        // The number of scalars of each formal, by formal, read once.
        let known: FastMap<&DeclKey, Option<u64>> = match (&self.local_sizes, kind) {
            (Some(l), _) => l.iter().map(|(k, n)| (k, *n)).collect(),
            (None, ChildKind::Instance { header, .. }) => header
                .ports
                .iter()
                .map(|(k, s)| (k, s.as_ref().ok().and_then(crate::eval::scalars)))
                .collect(),
            _ => FastMap::default(),
        };
        let sizes: Vec<Option<u64>> = formals
            .iter()
            .map(|(k, _)| known.get(k).copied().flatten())
            .collect();
        let links = self.association_sources(&formals, &sizes, port_map, "instance", label);
        // The ports of the design entity a component instance is bound to
        // are associated with the locals of the component (LRM 11.7.2).
        match (stmt, kind) {
            (
                StmtKind::Instance {
                    unit: InstantiatedUnit::Component { .. },
                    ..
                },
                ChildKind::Instance { header, .. },
            ) => {
                let Some(bound) = self.bound_ports.take() else {
                    return Vec::new();
                };
                header
                    .ports
                    .iter()
                    .zip(bound)
                    .filter_map(|((k, _), local)| {
                        let l = links.get(&local?)?;
                        Some((k.name.clone(), l.clone()))
                    })
                    .collect()
            }
            _ => {
                let mut v: Vec<_> = links
                    .into_iter()
                    .map(|(j, l)| (formals[j].0.name.clone(), l))
                    .collect();
                v.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
                v
            }
        }
    }

    /// A direct entity instantiation (LRM 11.7.3).
    fn entity_instance(
        &mut self,
        name: hir::ExprId,
        architecture: Option<&Name>,
        generic_map: Option<&[hir::Assoc]>,
        port_map: Option<&[hir::Assoc]>,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let Some(Res::Def(Def::Unit(entity))) = self.res.get(&name) else {
            return ChildKind::Failed;
        };
        let entity = *entity;
        let carena = self.carena;
        self.bind_entity(
            entity,
            architecture,
            (carena, name),
            Through::default(),
            issues,
            |el, ev, issues| {
                let body = el.body.clone();
                header::elaborate(
                    el.db,
                    el.project,
                    ev,
                    entity,
                    ItemTree::ROOT,
                    Actuals::Map {
                        ev: &mut el.cev,
                        arena: carena,
                        exprs: &body.exprs,
                        res: &el.res,
                        types: &el.sigs.types,
                        scope: el.typing.scope(Some(name)),
                        generic_map,
                        port_map,
                    },
                    issues,
                )
            },
        )
    }

    /// A configuration instantiation (LRM 11.7.1): the design entity at the
    /// root of the hierarchy the configuration defines, under its block
    /// configuration, with the instance's maps (7.3.2.2, 14.5.4).
    fn configuration_instance(
        &mut self,
        name: hir::ExprId,
        generic_map: Option<&[hir::Assoc]>,
        port_map: Option<&[hir::Assoc]>,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let Some(Res::Def(Def::Unit(cfg))) = self.res.get(&name) else {
            return ChildKind::Failed;
        };
        let cfg = *cfg;
        let Some(c) = super::config::configured(self.db, self.project, cfg) else {
            return ChildKind::Failed;
        };
        let entity = c.entity;
        let carena = self.carena;
        self.bind_entity(
            entity,
            c.arch.as_ref(),
            (carena, name),
            Through {
                component: None,
                configuration: Some(cfg),
                conf: c.conf,
                place: None,
            },
            issues,
            |el, ev, issues| {
                let body = el.body.clone();
                header::elaborate(
                    el.db,
                    el.project,
                    ev,
                    entity,
                    ItemTree::ROOT,
                    Actuals::Map {
                        ev: &mut el.cev,
                        arena: carena,
                        exprs: &body.exprs,
                        res: &el.res,
                        types: &el.sigs.types,
                        scope: el.typing.scope(Some(name)),
                        generic_map,
                        port_map,
                    },
                    issues,
                )
            },
        )
    }

    /// The design entity of `entity` and the architecture named or chosen
    /// by the policy, elaborated with the header `elaborate` gives; a
    /// missing architecture is reported at `at`.
    pub(super) fn bind_entity(
        &mut self,
        entity: UnitSource,
        architecture: Option<&Name>,
        at: (Arena, hir::ExprId),
        through: Through,
        issues: &mut Vec<ElabIssue>,
        elaborate: impl FnOnce(
            &mut Self,
            &mut Ev<'a>,
            &mut Vec<ElabIssue>,
        ) -> Result<header::Elaborated, String>,
    ) -> ChildKind {
        let Some(id) = resolve::unit_id(self.db, entity).filter(|i| i.kind == UnitKind::Entity)
        else {
            return ChildKind::Failed;
        };
        // A block configuration that applies to the design entity names its
        // architecture (LRM 3.4.2). Where the binding names none, the most
        // recently analysed one is taken when the binding is analysed
        // (7.3.3): without an order of analysis, the one the block
        // configuration names.
        let conf_arch = through
            .conf
            .and_then(|c| super::config::block_name(self.db, c));
        let (named, from_conf) = match (architecture, &conf_arch) {
            (Some(a), _) => (Some(a.clone()), false),
            (None, Some(b)) if self.policy == ArchDefault::Sole => (Some(b.clone()), true),
            _ => (None, false),
        };
        let arch = match architecture_of(self.db, self.project, &id, named.as_ref(), self.policy) {
            Ok(a) => a,
            // Name resolution reports a block configuration that names no
            // architecture of the entity.
            Err(_) if from_conf => return ChildKind::Failed,
            Err(ArchError {
                reported: Some(unit),
                ..
            }) => {
                let whole = crate::eval::Loc::Region(ItemTree::ROOT);
                self.bindings.push((Arena::Unit(unit), whole));
                return ChildKind::Failed;
            }
            Err(ArchError { code, message, .. }) => {
                issues.push(ElabIssue {
                    arena: at.0,
                    at: crate::eval::Loc::Expr(at.1),
                    code,
                    severity: Severity::Error,
                    message,
                    related: None,
                    more: Vec::new(),
                });
                return ChildKind::Failed;
            }
        };
        let arch_name = resolve::unit_id(self.db, arch)
            .and_then(|i| i.secondary)
            .unwrap_or_else(|| Name::new("?"));
        if let (Some(c), Some(b)) = (through.conf, &conf_arch)
            && *b != arch_name
        {
            // Name resolution reports a block configuration that names no
            // architecture of the entity.
            if !matches!(
                crate::index::lookup_unit(
                    self.db,
                    self.project,
                    id.library.clone(),
                    crate::index::Expect::Architecture,
                    id.primary.clone(),
                    Some(b.clone()),
                ),
                crate::index::UnitLookup::Found(..)
            ) {
                return ChildKind::Failed;
            }
            issues.push(ElabIssue {
                arena: Arena::Unit(c.unit),
                at: crate::eval::Loc::Region(c.region),
                code: code::NOT_FULLY_BOUND,
                severity: Severity::Error,
                message: format!(
                    "this block configuration names architecture {b}, but the instances are bound to architecture {arch_name} of entity {}.{} (LRM 3.4.2)",
                    id.library, id.primary
                ),
                related: None,
                more: Vec::new(),
            });
            return ChildKind::Failed;
        }
        // The external names of the header are in the region of the
        // instance (LRM 8.7).
        let header_rel = self.header_rel.clone();
        // A default of the header may read a library package (LRM 14.2).
        let mut henv = Env {
            lib: self.env.lib_values(),
            ..Env::default()
        };
        if let Some(r) = &header_rel {
            henv.ext = self.ext.map(r);
        }
        henv.local = self
            .ext
            .local
            .clone()
            .map(|l| l as Rc<dyn crate::eval::LocalObjects>);
        let mut ev = Ev::elaborating(
            self.db,
            self.project,
            Arena::Unit(entity),
            Rc::new(henv),
            &mut self.cxs,
        );
        let elaborated = elaborate(self, &mut ev, issues);
        if let Some(r) = &header_rel {
            self.ext.drain(&mut ev, r, super::external::Role::Read);
        }
        match elaborated {
            Ok(h) => ChildKind::Instance {
                header: self.share(Header {
                    types: TypeScope::new(h.types, None),
                    entity,
                    arch,
                    generics: Arc::from(h.generics),
                    ports: Arc::from(h.ports),
                    config: through.conf,
                    place: through.conf.map_or(through.place, |_| None),
                    ext: None,
                    nested: true,
                    met: Arc::from(Vec::new()),
                }),
                library: id.library.clone(),
                entity: id.primary.clone(),
                arch: arch_name,
                component: through.component,
                configuration: through.configuration,
            },
            Err(_) => ChildKind::Failed,
        }
    }

    /// A block statement: its header, its declarative part, then its
    /// statement part (LRM 11.2, 14.5.2).
    #[allow(clippy::too_many_arguments)]
    fn block_statement(
        &mut self,
        label: &Name,
        region: RegionId,
        generic_map: Option<&[hir::Assoc]>,
        port_map: Option<&[hir::Assoc]>,
        stmts: &[StmtId],
        generated: bool,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        if generated {
            let decls = std::mem::take(&mut self.region_decls[region.0 as usize]);
            self.uev.forget(&decls);
            self.region_decls[region.0 as usize] = decls;
        }
        // The block configuration of the block statement, if any (LRM
        // 3.4.2); the block is elaborated under it.
        let conf = self.conf_of_block(label, issues);
        let outer = std::mem::replace(&mut self.conf, conf);
        let outer_scope = self.scope;
        self.scope = conf.or(self.scope);
        let mark = self.sigs.mark();
        let outer_rel = self.rel.clone();
        let outer_next = std::mem::replace(&mut self.next_process, 0);
        let mut block_links: FastMap<DeclKey, Vec<super::drivers::Link>>;
        let parent = self.env.clone();
        let mut out = Region::default();
        let outer_types = self.typing.types.clone();
        let has_header = self
            .tree
            .region(region)
            .entries
            .iter()
            .any(|e| matches!(e.kind, EntryKind::Interface(_)));
        if has_header {
            // The actuals are evaluated in the enclosing block (11.2), the
            // formals in the block's own region.
            let copy = self.copy_env();
            self.uev.set_env(Rc::new(copy));
            let body = self.body.clone();
            let carena = self.carena;
            let elaborated = header::elaborate(
                self.db,
                self.project,
                &mut self.uev,
                self.arch,
                region,
                Actuals::Map {
                    ev: &mut self.cev,
                    arena: carena,
                    exprs: &body.exprs,
                    res: &self.res,
                    types: &self.sigs.types,
                    scope: self.typing.scope(None),
                    generic_map,
                    port_map,
                },
                issues,
            );
            let rel = self.rel.clone();
            self.ext
                .drain(&mut self.uev, &rel, super::external::Role::Read);
            self.ext
                .drain(&mut self.cev, &rel, super::external::Role::Read);
            let Ok(h) = elaborated else {
                self.put_env(parent);
                self.conf = outer;
                self.scope = outer_scope;
                self.next_process = outer_next;
                return ChildKind::Failed;
            };
            // The ports of the block of mode out, inout, buffer or linkage
            // are sources of the signals of the enclosing block their
            // actuals name (LRM 6.4.2.3), evaluated there (11.2).
            block_links = self.block_links(label, region, port_map, &h.ports);
            self.rel = format!("{outer_rel}:{}", super::walk::segment(label));
            let mut env = self.copy_env();
            // Each generic, then each port, has a place of its own within
            // the block statement (LRM 14.3.2, 14.3.3).
            let mut slot = 0;
            env.ext = self.ext.map(&self.rel);
            for (k, g) in &h.generics {
                slot += 1;
                let v = match g {
                    Generic::Value(v) => v.clone(),
                    Generic::Type { sub, res } => {
                        out.items.push(Item {
                            kind: ItemKind::Generic,
                            name: k.name.clone(),
                            text: ": ?".to_owned(),
                            fact: None,
                            bounds: None,
                        });
                        env.decls
                            .insert(k.clone(), DeclVal::Subtype(Ok(sub.clone())));
                        self.sigs.types.insert(k.clone(), res.clone());
                        continue;
                    }
                    Generic::Package(p) => {
                        env.bind_package(resolve::Container::Decl(k.clone()), p);
                        Err(Stop::NotStatic(crate::eval::Why::Unsupported))
                    }
                    Generic::Subprogram(_) | Generic::Other => {
                        Err(Stop::NotStatic(crate::eval::Why::Unsupported))
                    }
                };
                let text = match &v {
                    Ok(c) => format!(
                        ": {} = {}",
                        self.show.sub(&c.sub),
                        self.show.value(&c.value, &c.sub)
                    ),
                    Err(_) => ": ?".to_owned(),
                };
                out.items.push(Item {
                    kind: ItemKind::Generic,
                    name: k.name.clone(),
                    text,
                    fact: None,
                    bounds: None,
                });
                if let Ok(c) = &v {
                    debug_assert!(!c.value.holds_object(), "a kept generic holds an object");
                }
                if self.ext.on {
                    self.ext.object(super::external::Obj {
                        rel: Arc::from(self.rel.as_str()),
                        name: k.name.clone(),
                        class: super::external::Class::Constant,
                        key: k.clone(),
                        sub: None,
                        value: Some(v.clone()),
                        tick: self.ext.tick,
                        place: slot,
                    });
                }
                env.decls.insert(k.clone(), DeclVal::Constant(v));
            }
            // Every port is elaborated before any port association (LRM
            // 14.3.1, 14.3.4), so all have one place, after the generics.
            slot += 1;
            for (k, s) in &h.ports {
                let mode = self
                    .table
                    .find(k)
                    .map(|d| match self.tree.decl(d).kind {
                        DeclKind::InterfaceObject { mode, .. } => mode,
                        _ => Mode::In,
                    })
                    .unwrap_or(Mode::In);
                let sub = match s {
                    Ok(s) => self.show.sub(s),
                    Err(_) => UNKNOWN.to_owned(),
                };
                out.items.push(Item {
                    kind: ItemKind::Port,
                    name: k.name.clone(),
                    text: format!(": {} {sub}", mode_word(mode)),
                    fact: None,
                    bounds: None,
                });
                let at = self
                    .table
                    .find(k)
                    .and_then(|d| match self.data.decls.get(d.0 as usize) {
                        Some(DeclData::Object { subtype, .. }) => {
                            Some((Arena::Unit(self.arch), *subtype))
                        }
                        _ => None,
                    });
                let rel = self.rel.clone();
                let id = self
                    .sigs
                    .declare(&rel, k.clone(), s.as_ref().ok().cloned(), false, at);
                if let Some(l) = block_links.remove(k) {
                    self.sigs.roots[id as usize].up = l;
                }
                let from = self.ext.incoming(&rel, &k.name);
                self.sigs.incoming(id, from);
                if self.ext.on {
                    self.ext.object(super::external::Obj {
                        rel: Arc::from(rel.as_str()),
                        name: k.name.clone(),
                        class: super::external::Class::Signal,
                        key: k.clone(),
                        sub: s.as_ref().ok().cloned(),
                        value: None,
                        tick: self.ext.tick,
                        place: slot,
                    });
                }
                env.decls.insert(k.clone(), DeclVal::Object(s.clone()));
            }
            self.put_env(Rc::new(env));
            self.typing.subprograms(&h.generics);
            self.typing.types = TypeScope::new(h.types, outer_types.as_ref());
            out.typed.push(Typed {
                generics: h.generics,
                ports: h.ports,
                types: self.typing.types.clone(),
                ..Typed::new(self.arch, region)
            });
        } else {
            let mut copy = self.copy_env();
            copy.ext = self
                .ext
                .map(&format!("{outer_rel}:{}", super::walk::segment(label)));
            self.put_env(Rc::new(copy));
        }
        if !has_header {
            self.rel = format!("{outer_rel}:{}", super::walk::segment(label));
        }
        // The implicit signal GUARD of a block with a guard condition
        // (LRM 11.2) is a declaration of the block.
        let guard = self
            .tree
            .region(region)
            .entries
            .iter()
            .filter_map(|e| match e.kind {
                EntryKind::Decl(d) => Some(d),
                _ => None,
            })
            .find(|&d| matches!(self.tree.decl(d).kind, DeclKind::Guard));
        if guard.is_some() {
            out.items.push(Item {
                kind: ItemKind::Guard,
                name: Name::new("guard"),
                text: ": boolean".to_owned(),
                fact: None,
                bounds: None,
            });
        }
        self.ext
            .open
            .push((self.arch, region, std::sync::Arc::from(self.rel.as_str())));
        self.declarations(region, generated, &mut out);
        self.statements(stmts, region, generated, &mut out);
        self.externals(region, &mut out);
        self.ext.open.pop();
        self.leave(mark, &mut out.issues);
        self.rel = outer_rel;
        self.next_process = outer_next;
        self.put_env(parent);
        self.conf = outer;
        self.scope = outer_scope;
        self.typing.types = outer_types;
        ChildKind::Block(Box::new(out))
    }

    /// Leave the regions opened since `mark`, checking the sources of the
    /// signals they declare (LRM 6.4.2.3).
    pub(super) fn leave(&mut self, mark: usize, issues: &mut Vec<ElabIssue>) {
        let show = Show::new(self.db, self.project);
        self.sigs.leave(self.db, self.project, &show, mark, issues);
    }

    /// The links of the ports of a block statement of mode out, inout,
    /// buffer or linkage associated as a whole, by port, after adding
    /// each as a source of the signal of the enclosing block its actual
    /// names (LRM 6.4.2.3).
    fn block_links(
        &mut self,
        label: &Name,
        region: RegionId,
        port_map: Option<&[hir::Assoc]>,
        ports: &[(DeclKey, Result<Sub, Stop>)],
    ) -> FastMap<DeclKey, Vec<super::drivers::Link>> {
        let mut out: FastMap<DeclKey, Vec<super::drivers::Link>> = FastMap::default();
        let Some(port_map) = port_map else {
            return out;
        };
        let formals = self.port_formals(self.arch, region);
        let known: FastMap<&DeclKey, Option<u64>> = ports
            .iter()
            .map(|(k, s)| (k, s.as_ref().ok().and_then(crate::eval::scalars)))
            .collect();
        let sizes: Vec<Option<u64>> = formals
            .iter()
            .map(|(k, _)| known.get(k).copied().flatten())
            .collect();
        for (j, l) in self.association_sources(&formals, &sizes, port_map, "block", label) {
            out.entry(formals[j].0.clone()).or_default().extend(l);
        }
        out
    }

    /// Add each association element of a port map whose formal has mode
    /// out, inout, buffer or linkage as a source of the signal of this
    /// block its actual names (LRM 6.4.2.3), and give the links of the
    /// formals associated as a whole without a conversion, by formal.
    /// `sizes` holds the number of scalars of each formal, when known.
    fn association_sources(
        &mut self,
        formals: &[(DeclKey, Mode)],
        sizes: &[Option<u64>],
        port_map: &[hir::Assoc],
        what: &str,
        label: &Name,
    ) -> FastMap<usize, Vec<super::drivers::Link>> {
        let index: FastMap<DeclKey, usize> = formals
            .iter()
            .enumerate()
            .map(|(j, (k, _))| (k.clone(), j))
            .collect();
        let mut links: FastMap<usize, Vec<super::drivers::Link>> = FastMap::default();
        for (i, a) in port_map.iter().enumerate() {
            let hir::Actual::Expr(x) = a.actual else {
                continue;
            };
            let Some((j, formal)) = self.formal_of(&index, i, a) else {
                continue;
            };
            if formals[j].1 == Mode::In {
                continue;
            }
            // An actual of the form of a conversion names its signal in
            // its argument (LRM 6.5.7.1).
            let mut x = x;
            let mut converted = false;
            if let Some(crate::infer::Via::Overload(_) | crate::infer::Via::Conversion) =
                self.cev.fact_via(x)
                && let hir::Expr::Apply { args, .. } = self.body.expr(x)
                && let [arg] = args.as_slice()
                && let hir::Actual::Expr(y) = arg.actual
            {
                x = y;
                converted = true;
            }
            let Some(p) = self.cev.signal_place(x) else {
                continue;
            };
            // A port associated with a signal of another instance through an
            // external name, or an alias of one, is a source of that signal
            // (LRM 8.7, 6.4.2.3).
            let remote = p
                .ext
                .clone()
                .map(|t| (t, 0))
                .or_else(|| self.sigs.find_remote(&p.key).map(|(t, b, _)| (t, b)));
            if let Some((t, b)) = remote {
                let mut hi = p.hi;
                if formal == FormalPart::Whole
                    && !converted
                    && let Some(n) = sizes.get(j).copied().flatten()
                {
                    hi = hi.min(p.lo.saturating_add(n));
                }
                let element = if formal == FormalPart::Part {
                    format!(", association {}", i + 1)
                } else {
                    String::new()
                };
                self.ext.remote.push(super::external::Remote {
                    target: t,
                    lo: b.saturating_add(p.lo),
                    hi: b.saturating_add(hi),
                    who: (
                        format!(
                            "port {} of {what}",
                            super::walk::segment(&formals[j].0.name)
                        ),
                        format!("{}{element}", process_path(&self.rel, label)),
                    ),
                    at: (self.carena, crate::eval::Loc::Expr(x)),
                });
                continue;
            }
            let Some((root, base)) = self.sigs.find(&p.key) else {
                continue;
            };
            // A formal associated as a whole with an actual with more
            // scalars is associated with those from the left (6.5.7.1).
            let plain = formal == FormalPart::Whole && !converted;
            let mut hi = p.hi;
            if plain && let Some(n) = sizes.get(j).copied().flatten() {
                hi = hi.min(p.lo.saturating_add(n));
            }
            let (Some(alo), Some(ahi)) = (base.checked_add(p.lo), base.checked_add(hi)) else {
                continue;
            };
            // Each association element is a source of its own: two ports,
            // or two parts of one, associated with one scalar are two
            // sources of it (6.4.2.3). A part of a port is named with its
            // association element.
            let element = if formal == FormalPart::Part {
                format!(", association {}", i + 1)
            } else {
                String::new()
            };
            let who = self.sigs.who(format!(
                "port {} of {what} {}{element}",
                super::walk::segment(&formals[j].0.name),
                process_path(&self.rel, label)
            ));
            self.sigs.source(
                root,
                alo,
                ahi,
                who,
                (self.carena, crate::eval::Loc::Expr(x)),
            );
            if plain {
                links.entry(j).or_default().push(super::drivers::Link {
                    flo: 0,
                    fhi: u64::MAX,
                    root,
                    alo,
                });
            }
        }
        links
    }
    /// Elaborate one block a generate statement represents: its region's
    /// declarations, each elaborated again, then its statements (LRM
    /// 14.5.3). `env` holds the generate parameter, if any; `conf` is the
    /// block configuration that applies to the block (3.4.2).
    pub(super) fn generated_block(
        &mut self,
        region: RegionId,
        stmts: &[StmtId],
        mut env: Env,
        conf: Option<super::config::Conf>,
        rel: String,
        mut out: Region,
    ) -> Region {
        env.ext = self.ext.map(&rel);
        let mark = self.sigs.mark();
        let outer_rel = std::mem::replace(&mut self.rel, rel);
        let outer_next = std::mem::replace(&mut self.next_process, 0);
        let parent = self.env.clone();
        let outer_scope = self.scope;
        self.scope = conf.or(self.scope);
        let outer = std::mem::replace(&mut self.conf, conf);
        let decls = std::mem::take(&mut self.region_decls[region.0 as usize]);
        self.uev.forget(&decls);
        self.region_decls[region.0 as usize] = decls;
        self.put_env(Rc::new(env));
        self.ext
            .open
            .push((self.arch, region, std::sync::Arc::from(self.rel.as_str())));
        self.declarations(region, true, &mut out);
        self.statements(stmts, region, true, &mut out);
        self.externals(region, &mut out);
        self.ext.open.pop();
        self.leave(mark, &mut out.issues);
        self.rel = outer_rel;
        self.next_process = outer_next;
        self.put_env(parent);
        self.conf = outer;
        self.scope = outer_scope;
        out
    }
}

/// Why no architecture is chosen: a diagnostic, unless the fault is a
/// duplicate unit the unit index reports already.
pub(super) struct ArchError {
    pub(super) code: &'static str,
    pub(super) message: String,
    /// One of the duplicates.
    pub(super) reported: Option<UnitSource>,
}

/// The architecture of `entity`: the one named, or else the one the
/// policy chooses (LRM 11.7.1, 7.3.3).
pub(super) fn architecture_of(
    db: &dyn Db,
    project: Project,
    entity: &index::UnitId,
    named: Option<&Name>,
    policy: ArchDefault,
) -> Result<UnitSource, ArchError> {
    if let Some(a) = named {
        return match index::lookup_unit(
            db,
            project,
            entity.library.clone(),
            Expect::Architecture,
            entity.primary.clone(),
            Some(a.clone()),
        ) {
            UnitLookup::Found(_, src) => Ok(src),
            // The unit index reports the duplicate (DT0201); an instance
            // adds nothing to it, and the root names the reason.
            UnitLookup::Ambiguous(units) => Err(ArchError {
                code: code::NO_ARCHITECTURE,
                message: format!(
                    "entity {}.{} has more than one architecture {a}, so it names no single design entity",
                    entity.library, entity.primary
                ),
                reported: units.first().copied(),
            }),
            _ => Err(ArchError {
                code: code::NO_ARCHITECTURE,
                message: format!(
                    "entity {}.{} has no architecture {a} (LRM 11.7.1)",
                    entity.library, entity.primary
                ),
                reported: None,
            }),
        };
    }
    let mut found: Vec<(usize, u32, UnitSource, Name)> = Vec::new();
    let files = project.files(db);
    for s in index::secondaries(db, project, entity.clone()).iter() {
        if s.kind != UnitKind::Architecture {
            continue;
        }
        let Some(a) = s.secondary.clone() else {
            continue;
        };
        if let UnitLookup::Found(_, src) = index::lookup_unit(
            db,
            project,
            entity.library.clone(),
            Expect::Architecture,
            entity.primary.clone(),
            Some(a.clone()),
        ) {
            let file = files.iter().position(|f| *f == src.file).unwrap_or(0);
            let ordinal = index::file_units(db, src.file)
                .get(src.ast)
                .map_or(0, |u| u.ordinal);
            found.push((file, ordinal, src, a));
        }
    }
    match (found.len(), policy) {
        (0, _) => Err(ArchError {
            code: code::NO_ARCHITECTURE,
            message: format!(
                "entity {}.{} has no architecture body (LRM 7.3.3, 14.5.4)",
                entity.library, entity.primary
            ),
            reported: None,
        }),
        (1, _) => Ok(found[0].2),
        (_, ArchDefault::LastInFileOrder) => {
            found.sort_by_key(|f| (f.0, f.1));
            Ok(found[found.len() - 1].2)
        }
        (_, ArchDefault::Sole) => {
            let names: Vec<String> = found.iter().map(|f| f.3.to_string()).collect();
            Err(ArchError {
                code: code::ARCHITECTURE_CHOICE,
                message: format!(
                    "entity {}.{} has architectures {}; name one, since the most recently analysed one is not known here (LRM 7.3.3)",
                    entity.library,
                    entity.primary,
                    names.join(", ")
                ),
                reported: None,
            })
        }
    }
}

/// The formal a name of a formal part denotes.
fn formal_key(r: Option<&Res>) -> Option<DeclKey> {
    match r? {
        Res::Formal(Some(Def::Decl(k))) | Res::Def(Def::Decl(k)) => Some(k.uninstantiated()),
        _ => None,
    }
}

/// How the formal part of an association element names its formal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormalPart {
    /// As a whole.
    Whole,
    /// Through a conversion of the whole formal (LRM 6.5.7.1).
    Converted,
    /// An element or slice of it.
    Part,
}
