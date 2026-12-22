//! One design entity elaborated for one header: the block equivalent to
//! the entity and architecture (LRM 11.7.3), with its declarative parts and
//! its statement part (14.4, 14.5).
use super::header::{self, Actuals};
use super::show::{Show, UNKNOWN};
use super::{ArchDefault, ElabIssue, code};
use crate::base::Name;
use crate::db::{Db, Project};
use crate::eval::{
    Const, Contexts, DeclVal, Env, Ev, Severity, Stop, Sub, arena_values, needs_instance,
};
use crate::hir::{
    self, BodyId, DeclData, DeclKind, EntryKind, InstantiatedUnit, ItemTree, Mode, StmtKind,
};
use crate::index::{self, Expect, UnitKind, UnitLookup, UnitSource};
use crate::ir::FastMap;
use crate::resolve::{self, Arena, DeclKey, Def, Res, Site};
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Generic,
    Port,
    Signal,
    Constant,
}

/// One generic, port, signal or constant of an instance, printed.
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
    /// A direct entity instantiation, elaborated with this header.
    Instance {
        header: Header,
        library: Name,
        entity: Name,
        arch: Name,
    },
    /// A construct of a later slice: `component`, `configuration`,
    /// `block` or `generate`.
    Pending(&'static str),
    /// An instantiation that cannot be elaborated: a fault reported here
    /// or by an earlier stage.
    Failed,
}

/// A statement of the statement part that is a block or an instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Child {
    pub label: Name,
    pub kind: ChildKind,
    /// The instantiated unit's name, in the concurrent body.
    pub at: hir::ExprId,
}

/// A design entity elaborated for one header.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Block {
    pub items: Vec<Item>,
    pub children: Vec<Child>,
    /// Process statements and the concurrent statements equivalent to
    /// processes: elaborated by a later slice.
    pub processes: usize,
    pub unknown_generics: usize,
    /// Each issue with the child whose header it belongs to, or None for
    /// the block's own.
    pub issues: Vec<(Option<u32>, ElabIssue)>,
}

#[salsa::tracked(returns(clone))]
pub fn elab_block_query(
    db: &dyn Db,
    project: Project,
    header: Header,
    policy: ArchDefault,
) -> Arc<Block> {
    db.note_execution("elab_block");
    Arc::new(block(db, project, &header, policy))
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

fn block(db: &dyn Db, project: Project, h: &Header, policy: ArchDefault) -> Block {
    let show = Show::new(db, project);
    let mut cxs = Contexts::default();
    let mut env = Env::default();
    let mut items = Vec::new();
    let mut issues: Vec<(Option<u32>, ElabIssue)> = Vec::new();
    let mut unknown_generics = 0;
    let etree = hir::item_tree(db, h.entity);
    let edata = hir::decl_exprs(db, h.entity);
    let (ef, ea, ek) = crate::infer::split(Arena::Unit(h.entity));
    let etable = resolve::table_query(db, ef, ea, ek);
    for (k, g) in h.generics.iter() {
        let (text, fact) = match g {
            Generic::Value(Ok(c)) => {
                env.decls
                    .insert(k.clone(), DeclVal::Constant(Ok(c.clone())));
                let fact = show.fact_value(&c.value, &c.sub);
                (
                    format!(": {} = {}", show.sub(&c.sub), show.value(&c.value, &c.sub)),
                    fact,
                )
            }
            Generic::Value(Err(s)) => {
                env.decls.insert(k.clone(), DeclVal::Constant(Err(*s)));
                (": ?".to_owned(), UNKNOWN.to_owned())
            }
            Generic::Other => (": ?".to_owned(), UNKNOWN.to_owned()),
        };
        if fact == UNKNOWN {
            unknown_generics += 1;
        }
        items.push(Item {
            kind: ItemKind::Generic,
            name: k.name.clone(),
            text,
            fact: Some(fact),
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
    // The entity declarative part, then the architecture's (LRM 11.7.3,
    // 14.4.1).
    for unit in [h.entity, h.arch] {
        declarations(
            db,
            project,
            &show,
            &mut cxs,
            unit,
            &mut env,
            &mut items,
            &mut issues,
        );
    }
    let env = Rc::new(env);
    let mut children = Vec::new();
    let mut processes = 0;
    // The entity statement part holds only passive processes and
    // statements equivalent to them.
    let ebody = hir::body(db, BodyId::Concurrent(h.entity));
    processes += ebody
        .top
        .iter()
        .filter(|&&s| is_process(&ebody.stmt(s).kind))
        .count();
    let carena = Arena::Body(BodyId::Concurrent(h.arch));
    let body = hir::body(db, BodyId::Concurrent(h.arch));
    let resolved = crate::ty::narrowed(db, project, carena);
    let mut res: FastMap<hir::ExprId, Res> = FastMap::default();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == carena
        {
            res.entry(*e).or_insert_with(|| u.res.clone());
        }
    }
    let mut cev = Ev::elaborating(db, project, carena, env.clone(), &mut cxs);
    for &s in &body.top {
        let st = body.stmt(s);
        let label = st.label.clone().unwrap_or_else(|| Name::new("?"));
        let (kind, at) = match &st.kind {
            StmtKind::Instance {
                unit: InstantiatedUnit::Entity { name, architecture },
                generic_map,
                port_map,
            } => {
                let index = children.len() as u32;
                let mut found = Vec::new();
                let kind = instance(
                    db,
                    project,
                    &mut cxs,
                    policy,
                    InstanceSite {
                        ev: &mut cev,
                        arena: carena,
                        body: &body,
                        res: &res,
                        name: *name,
                        architecture: architecture.as_ref(),
                        generic_map: generic_map.as_deref(),
                        port_map: port_map.as_deref(),
                    },
                    &mut found,
                );
                issues.extend(found.into_iter().map(|i| (Some(index), i)));
                (kind, *name)
            }
            StmtKind::Instance {
                unit: InstantiatedUnit::Component { name, .. },
                ..
            } => (ChildKind::Pending("component"), *name),
            StmtKind::Instance {
                unit: InstantiatedUnit::Configuration(name),
                ..
            } => (ChildKind::Pending("configuration"), *name),
            StmtKind::InstanceOrCall(e) => {
                if is_component(db, &res, *e) {
                    (ChildKind::Pending("component"), *e)
                } else {
                    processes += 1;
                    continue;
                }
            }
            StmtKind::Block { .. } => (ChildKind::Pending("block"), hir::ExprId(u32::MAX)),
            StmtKind::ForGenerate { .. }
            | StmtKind::IfGenerate { .. }
            | StmtKind::CaseGenerate { .. } => {
                (ChildKind::Pending("generate"), hir::ExprId(u32::MAX))
            }
            k => {
                if is_process(k) {
                    processes += 1;
                }
                continue;
            }
        };
        children.push(Child { label, kind, at });
    }
    // A design entity without statements gives its ports no source, so
    // the driving value of each out, inout or buffer port is its
    // default value (LRM 6.5.2, 14.7.3.2 e), which must belong to its
    // subtype at initialisation (14.7.3.4, 14.7.5.2 c). With statements,
    // its sources decide, and nothing is checked here. A port of mode in
    // is checked where it is associated.
    if body.top.is_empty() && ebody.top.is_empty() {
        let earena = Arena::Unit(h.entity);
        let mut pev = Ev::elaborating(db, project, earena, env, &mut cxs);
        for (k, s) in h.ports.iter() {
            let Ok(s) = s else {
                continue;
            };
            let Some(d) = etable.find(k) else {
                continue;
            };
            let DeclKind::InterfaceObject {
                mode: Mode::Out | Mode::Inout | Mode::Buffer,
                ..
            } = etree.decl(d).kind
            else {
                continue;
            };
            if let Some(DeclData::Object { init: Some(e), .. }) = edata.decls.get(d.0 as usize)
                && !header::open(s)
            {
                pev.global = false;
                let _ = pev
                    .expr_in(*e, Some(s))
                    .and_then(|v| pev.convert_to(*e, v, s));
            }
        }
        issues.extend(
            pev.take_issues()
                .into_iter()
                .map(|i| (None, ElabIssue::of(earena, i))),
        );
    }
    Block {
        items,
        children,
        processes,
        unknown_generics,
        issues,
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

fn is_component(db: &dyn Db, res: &FastMap<hir::ExprId, Res>, e: hir::ExprId) -> bool {
    let Some(Res::Def(Def::Decl(k))) = res.get(&e) else {
        return false;
    };
    let (file, ast, key) = crate::infer::split(k.arena);
    let table = resolve::table_query(db, file, ast, key);
    let Some(d) = table.find(k) else {
        return false;
    };
    let kind = match k.arena {
        Arena::Unit(u) => hir::item_tree(db, u).decl(d).kind.clone(),
        Arena::Body(b) => hir::body(db, b).locals.decl(d).kind.clone(),
    };
    matches!(kind, DeclKind::Component)
}

/// Elaborate the declarations of the root region of `unit` in the
/// environment `env`, adding those that depend on a generic to it, and the
/// signals and constants to `items`.
#[allow(clippy::too_many_arguments)]
fn declarations(
    db: &dyn Db,
    project: Project,
    show: &Show<'_>,
    cxs: &mut Contexts,
    unit: UnitSource,
    env: &mut Env,
    items: &mut Vec<Item>,
    issues: &mut Vec<(Option<u32>, ElabIssue)>,
) {
    let arena = Arena::Unit(unit);
    let tree = hir::item_tree(db, unit);
    let data = hir::decl_exprs(db, unit);
    let statics = arena_values(db, project, arena);
    let (f, a, k) = crate::infer::split(arena);
    let table = resolve::table_query(db, f, a, k);
    db.note_steps("elab environment copy", env.decls.len());
    let mut ev = Ev::elaborating(db, project, arena, Rc::new(env.clone()), cxs);
    for e in &tree.region(ItemTree::ROOT).entries {
        let EntryKind::Decl(d) = e.kind else {
            continue;
        };
        let decl = tree.decl(d);
        if matches!(decl.kind, DeclKind::InterfaceObject { .. }) {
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
            && matches!(stat, None | Some(DeclVal::None))
        {
            if let Ok(Some(s)) = ev.alias_view(*subtype, *target) {
                env.aliases.insert(key.clone(), s.clone());
                ev.bind_alias(key.clone(), s);
            }
            continue;
        }
        let again = stat.is_some_and(needs_instance);
        let v = if again {
            let v = ev.decl(d);
            env.decls.insert(key.clone(), v.clone());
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
                    // subtype did not depend on a generic.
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
    issues.extend(
        ev.take_issues()
            .into_iter()
            .map(|i| (None, ElabIssue::of(arena, i))),
    );
}

/// A direct entity instantiation in the concurrent body of the
/// instantiating architecture.
struct InstanceSite<'x, 'a> {
    ev: &'x mut Ev<'a>,
    arena: Arena,
    body: &'x hir::Body,
    res: &'x FastMap<hir::ExprId, Res>,
    name: hir::ExprId,
    architecture: Option<&'x Name>,
    generic_map: Option<&'x [hir::Assoc]>,
    port_map: Option<&'x [hir::Assoc]>,
}

fn instance(
    db: &dyn Db,
    project: Project,
    cxs: &mut Contexts,
    policy: ArchDefault,
    site: InstanceSite<'_, '_>,
    issues: &mut Vec<ElabIssue>,
) -> ChildKind {
    let Some(Res::Def(Def::Unit(entity))) = site.res.get(&site.name) else {
        return ChildKind::Failed;
    };
    let entity = *entity;
    let Some(id) = resolve::unit_id(db, entity).filter(|i| i.kind == UnitKind::Entity) else {
        return ChildKind::Failed;
    };
    let arch = match architecture(db, project, &id, site.architecture, policy) {
        Ok(a) => a,
        Err(ArchError { reported: true, .. }) => return ChildKind::Failed,
        Err(ArchError { code, message, .. }) => {
            issues.push(ElabIssue {
                arena: site.arena,
                expr: site.name,
                code,
                severity: Severity::Error,
                message,
                related: None,
            });
            return ChildKind::Failed;
        }
    };
    let arch_name = resolve::unit_id(db, arch)
        .and_then(|i| i.secondary)
        .unwrap_or_else(|| Name::new("?"));
    let header = header::elaborate(
        db,
        project,
        cxs,
        entity,
        arch,
        Actuals::Map {
            ev: site.ev,
            arena: site.arena,
            body: site.body,
            res: site.res,
            generic_map: site.generic_map,
            port_map: site.port_map,
        },
        issues,
    );
    match header {
        Ok(header) => ChildKind::Instance {
            header,
            library: id.library.clone(),
            entity: id.primary.clone(),
            arch: arch_name,
        },
        Err(_) => ChildKind::Failed,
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
pub(super) fn architecture(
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
