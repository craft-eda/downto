//! One design entity elaborated for one header: the block equivalent to
//! the entity and architecture (LRM 11.7.3), with its declarative parts and
//! its statement part (14.4, 14.5), and within it every block statement
//! (11.2, 14.5.2) and every block a generate statement represents (14.5.3).
use super::header::{self, Actuals};
use super::show::{Show, UNKNOWN};
use super::{ArchDefault, ElabIssue, code};
use crate::base::FastSet;
use crate::base::Name;
use crate::db::{Db, Project};
use crate::eval::{Const, Contexts, DeclVal, Env, Ev, Severity, Stop, Sub, needs_instance};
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
    /// A generic type, subprogram or package: not elaborated in this slice.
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
    /// The block configuration that applies to the design entity's block
    /// (LRM 3.4.2); none for an implicit one.
    pub config: Option<super::config::Conf>,
    /// Without one, the place within a configuration declaration of the
    /// implicit block configuration of the design entity (3.4.3): that of
    /// the explicit configuration item that holds it. Its default bindings
    /// are made within the scope of the use clauses there (3.4.2, 7.3.3).
    pub place: Option<super::config::Conf>,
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
        component: Option<Name>,
        /// The configuration declaration the instance is bound through.
        configuration: Option<Name>,
    },
    /// A component instance bound to no design entity, whose elaboration
    /// has no effect (LRM 7.3.3, 14.5.4).
    Unbound { component: Name },
    /// A block statement.
    Block(Box<Region>),
    /// The blocks a generate statement represents, in order (LRM 14.5.3).
    Generate {
        what: &'static str,
        blocks: Vec<Generated>,
    },
    /// A construct of a later slice, or one whose elaboration needs a value
    /// that is not known: `configuration` or `generate`.
    Pending(&'static str),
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
    pub region: Region,
}

/// A statement of a statement part that is a block, a generate statement
/// or an instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Child {
    pub label: Name,
    pub kind: ChildKind,
    /// The instantiated unit's name, in the concurrent body; for another
    /// statement, the statement.
    pub at: crate::eval::Loc,
    /// The issues of the child's header, reported with its path.
    pub issues: Vec<ElabIssue>,
}

/// The declarations and statements of one block.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Region {
    pub items: Vec<Item>,
    pub children: Vec<Child>,
    /// Process statements and the concurrent statements equivalent to
    /// processes: elaborated by a later slice.
    pub processes: usize,
    /// The issues of the block's own declarations and statements, reported
    /// with its path.
    pub issues: Vec<ElabIssue>,
}

/// How a design entity instance is reached: through a component, and
/// through a configuration declaration, whose block configuration, or a
/// block configuration of a component configuration, applies to it.
#[derive(Debug, Clone, Default)]
pub(super) struct Through {
    pub(super) component: Option<Name>,
    pub(super) configuration: Option<Name>,
    pub(super) conf: Option<super::config::Conf>,
    /// The place of the implicit block configuration of the design entity
    /// when `conf` is none.
    pub(super) place: Option<super::config::Conf>,
}

/// A design entity elaborated for one header.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Block {
    pub region: Region,
    pub unknown_generics: usize,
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
    pub(super) conf_units: FastMap<UnitSource, Rc<super::config::ConfUnit>>,
    pub(super) conf_items: FastMap<super::config::Conf, Rc<super::config::Items>>,
    pub(super) conf_evs: FastMap<UnitSource, Ev<'a>>,
    /// The design entity each component configuration with a block
    /// configuration binds the instances of the block being elaborated to.
    pub(super) cc_bound: FastMap<super::config::Conf, UnitSource>,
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

fn block(db: &dyn Db, project: Project, h: &Header, policy: ArchDefault, limit: usize) -> Block {
    let show = Show::new(db, project);
    let mut cxs = Contexts::default();
    let mut env = Env::default();
    let mut items = Vec::new();
    let mut issues: Vec<ElabIssue> = Vec::new();
    let mut unknown_generics = 0;
    let etree = hir::item_tree(db, h.entity);
    let (ef, ea, ek) = crate::infer::split(Arena::Unit(h.entity));
    let etable = resolve::table_query(db, ef, ea, ek);
    for (k, g) in h.generics.iter() {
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
            // A generic type, subprogram or package: no generic constant,
            // so no fact (0030).
            Generic::Other => (": ?".to_owned(), None),
        };
        if fact.as_deref().is_none_or(|f| f == UNKNOWN) {
            unknown_generics += 1;
        }
        items.push(Item {
            kind: ItemKind::Generic,
            name: k.name.clone(),
            text,
            fact,
            bounds: None,
        });
    }
    for (k, s) in h.ports.iter() {
        env.decls.insert(k.clone(), DeclVal::Object(s.clone()));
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
    // The entity declarative part (LRM 11.7.3, 14.4.1).
    {
        let arena = Arena::Unit(h.entity);
        db.note_steps("elab environment copy", env.decls.len());
        let mut ev = Ev::elaborating(db, project, arena, Rc::new(env.clone()), &mut cxs);
        let added = declarations(
            db,
            project,
            &show,
            &mut ev,
            h.entity,
            ItemTree::ROOT,
            false,
            &mut items,
        );
        for (k, v) in added.decls {
            env.decls.insert(k, v);
        }
        env.aliases.extend(added.aliases);
        issues.extend(
            ev.take_issues()
                .into_iter()
                .map(|i| ElabIssue::of(arena, i)),
        );
    }
    // The entity statement part holds only passive processes and
    // statements equivalent to them.
    let ebody = hir::body(db, BodyId::Concurrent(h.entity));
    let processes = ebody
        .top
        .iter()
        .filter(|&&s| is_process(&ebody.stmt(s).kind))
        .count();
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
        // header it is.
        if matches!(tree.region(r).owner, hir::Owner::Interface(_))
            && let Some(p) = tree.region(r).parent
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
        conf_units: FastMap::default(),
        conf_items: FastMap::default(),
        conf_evs: FastMap::default(),
        cc_bound: FastMap::default(),
    };
    let mut region = Region {
        items,
        children: Vec::new(),
        processes: 0,
        issues,
    };
    el.declarations(ItemTree::ROOT, false, &mut region);
    el.statements(&body.top, ItemTree::ROOT, false, &mut region);
    region.processes += processes;
    Block {
        region,
        unknown_generics,
    }
}

/// Whether a concurrent statement is a process or equivalent to one (LRM
/// 11.3 to 11.6).
fn is_process(k: &StmtKind) -> bool {
    matches!(
        k,
        StmtKind::Process { .. }
            | StmtKind::SignalAssign { .. }
            | StmtKind::Assert { .. }
            | StmtKind::Call(_)
            | StmtKind::Psl
    )
}

/// The component declaration a name of a component instantiation
/// denotes.
pub(super) fn component_of(
    db: &dyn Db,
    res: &FastMap<hir::ExprId, Res>,
    e: hir::ExprId,
) -> Option<DeclKey> {
    let Some(Res::Def(Def::Decl(k))) = res.get(&e) else {
        return None;
    };
    let (file, ast, key) = crate::infer::split(k.arena);
    let table = resolve::table_query(db, file, ast, key);
    let d = table.find(k)?;
    let kind = match k.arena {
        Arena::Unit(u) => hir::item_tree(db, u).decl(d).kind.clone(),
        Arena::Body(b) => hir::body(db, b).locals.decl(d).kind.clone(),
    };
    matches!(kind, DeclKind::Component).then(|| k.clone())
}

/// What the declarations of a region add to the environment of its block:
/// the values of those elaborated again, and the subtypes object aliases
/// view their signals with.
#[derive(Default)]
pub(super) struct Added {
    pub(super) decls: Vec<(DeclKey, DeclVal)>,
    pub(super) aliases: Vec<(DeclKey, Sub)>,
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
) -> Added {
    let arena = Arena::Unit(unit);
    let tree = hir::item_tree(db, unit);
    let data = hir::decl_exprs(db, unit);
    let statics = crate::eval::arena_values(db, project, arena);
    let (f, a, k) = crate::infer::split(arena);
    let table = resolve::table_query(db, f, a, k);
    let mut added = Added::default();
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
        let stat = statics.decls.get(d.0 as usize);
        // An object alias of a signal: the subtype it views the signal
        // with, for its use as a port actual (LRM 6.6.2 c, 14.4.2.6).
        if let (
            DeclKind::Alias { .. },
            Some(DeclData::Alias {
                subtype, target, ..
            }),
        ) = (&decl.kind, data.decls.get(d.0 as usize))
            && (generated || matches!(stat, None | Some(DeclVal::None)))
        {
            if let Ok(Some(s)) = ev.alias_view(*subtype, *target) {
                added.aliases.push((key.clone(), s.clone()));
                ev.bind_alias(key.clone(), s);
            }
            continue;
        }
        let again = generated || stat.is_some_and(needs_instance);
        let v = if again {
            let v = ev.decl(d);
            added.decls.push((key.clone(), v.clone()));
            v
        } else {
            stat.cloned().unwrap_or_default()
        };
        match (&decl.kind, &v) {
            (DeclKind::Signal(_), DeclVal::Object(s)) => {
                if let (
                    Ok(sub),
                    Some(DeclData::Object {
                        init: Some(init), ..
                    }),
                ) = (s, data.decls.get(d.0 as usize))
                    && again
                {
                    // The initial value must belong to the subtype (LRM
                    // 14.4.2.5 b); static evaluation checked it when the
                    // subtype did not depend on a generic and the signal
                    // was not in a generate statement.
                    ev.global = false;
                    let _ = ev
                        .expr_in(*init, Some(sub))
                        .and_then(|x| ev.convert_to(*init, x, sub));
                }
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
        let added = declarations(
            self.db,
            self.project,
            &self.show,
            &mut self.uev,
            self.arch,
            region,
            generated,
            &mut out.items,
        );
        self.take_issues(&mut out.issues);
        if !added.decls.is_empty() || !added.aliases.is_empty() {
            let mut env = self.take_env();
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
            let st = body.stmt(s);
            let label = st.label.clone().unwrap_or_else(|| Name::new("?"));
            let mut issues = Vec::new();
            // Instances count against the limit with the generated blocks:
            // beyond it the walk reports the first one refused and visits
            // none after it.
            if matches!(st.kind, StmtKind::Instance { .. }) && self.budget(1).is_none() {
                out.children.push(Child {
                    label,
                    kind: ChildKind::Failed,
                    at: crate::eval::Loc::Stmt(s),
                    issues,
                });
                continue;
            }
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
                    if component_of(self.db, &self.res, *e).is_some() {
                        (
                            self.component_instance(&label, *e, region, None, None, &mut issues),
                            crate::eval::Loc::Expr(*e),
                        )
                    } else {
                        out.processes += 1;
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
                k => {
                    if is_process(k) {
                        out.processes += 1;
                    }
                    continue;
                }
            };
            out.children.push(Child {
                label,
                kind,
                at,
                issues,
            });
        }
        self.cc_bound = cc_bound;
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
        let configuration = resolve::unit_id(self.db, cfg).map(|i| i.primary);
        let entity = c.entity;
        let carena = self.carena;
        self.bind_entity(
            entity,
            c.arch.as_ref(),
            (carena, name),
            Through {
                component: None,
                configuration,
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
            Err(ArchError { reported: true, .. }) => return ChildKind::Failed,
            Err(ArchError { code, message, .. }) => {
                issues.push(ElabIssue {
                    arena: at.0,
                    at: crate::eval::Loc::Expr(at.1),
                    code,
                    severity: Severity::Error,
                    message,
                    related: None,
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
            });
            return ChildKind::Failed;
        }
        let mut ev = Ev::elaborating(
            self.db,
            self.project,
            Arena::Unit(entity),
            Rc::new(Env::default()),
            &mut self.cxs,
        );
        match elaborate(self, &mut ev, issues) {
            Ok(h) => ChildKind::Instance {
                header: self.share(Header {
                    entity,
                    arch,
                    generics: Arc::from(h.generics),
                    ports: Arc::from(h.ports),
                    config: through.conf,
                    place: through.conf.map_or(through.place, |_| None),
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
        let parent = self.env.clone();
        let mut out = Region::default();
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
                    generic_map,
                    port_map,
                },
                issues,
            );
            let Ok(h) = elaborated else {
                self.put_env(parent);
                self.conf = outer;
                self.scope = outer_scope;
                return ChildKind::Failed;
            };
            let mut env = self.copy_env();
            for (k, g) in &h.generics {
                let v = match g {
                    Generic::Value(v) => v.clone(),
                    Generic::Other => Err(Stop::NotStatic(crate::eval::Why::Unsupported)),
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
                env.decls.insert(k.clone(), DeclVal::Constant(v));
            }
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
                env.decls.insert(k.clone(), DeclVal::Object(s.clone()));
            }
            self.put_env(Rc::new(env));
        } else {
            let copy = self.copy_env();
            self.put_env(Rc::new(copy));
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
        self.declarations(region, generated, &mut out);
        self.statements(stmts, region, generated, &mut out);
        self.put_env(parent);
        self.conf = outer;
        self.scope = outer_scope;
        ChildKind::Block(Box::new(out))
    }

    /// Elaborate one block a generate statement represents: its region's
    /// declarations, each elaborated again, then its statements (LRM
    /// 14.5.3). `env` holds the generate parameter, if any; `conf` is the
    /// block configuration that applies to the block (3.4.2).
    pub(super) fn generated_block(
        &mut self,
        region: RegionId,
        stmts: &[StmtId],
        env: Env,
        conf: Option<super::config::Conf>,
        mut out: Region,
    ) -> Region {
        let parent = self.env.clone();
        let outer_scope = self.scope;
        self.scope = conf.or(self.scope);
        let outer = std::mem::replace(&mut self.conf, conf);
        let decls = std::mem::take(&mut self.region_decls[region.0 as usize]);
        self.uev.forget(&decls);
        self.region_decls[region.0 as usize] = decls;
        self.put_env(Rc::new(env));
        self.declarations(region, true, &mut out);
        self.statements(stmts, region, true, &mut out);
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
    pub(super) reported: bool,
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
            UnitLookup::Ambiguous(_) => Err(ArchError {
                code: code::NO_ARCHITECTURE,
                message: format!(
                    "entity {}.{} has more than one architecture {a}, so it names no single design entity",
                    entity.library, entity.primary
                ),
                reported: true,
            }),
            _ => Err(ArchError {
                code: code::NO_ARCHITECTURE,
                message: format!(
                    "entity {}.{} has no architecture {a} (LRM 11.7.1)",
                    entity.library, entity.primary
                ),
                reported: false,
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
            reported: false,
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
                reported: false,
            })
        }
    }
}
