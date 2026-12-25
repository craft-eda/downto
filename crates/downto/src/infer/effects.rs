//! What a procedure does through the procedures it calls, for the rules
//! that hold for every subprogram a process or subprogram is a parent of
//! (LRM 1076-2008 4.3): a wait statement (LRM 10.2, 11.3), and the
//! references a pure function's procedures may not contain (LRM 4.3).
//!
//! Each procedure body has a summary computed from its own statements and
//! expressions and from the summaries of the procedures it calls. Both list
//! what a walk of the calls meets, depth first in the order of the call
//! statements, each body once, from the procedure itself: a rule names the
//! first body found, so the message does not depend on which summary is
//! asked first. Procedures that call each other, directly or through others,
//! would need each other's summaries. They are found from the calls alone
//! ([`recursions_query`]), and the summary of each walks the bodies of its
//! recursion itself, so no summary waits for itself. A summary depends on
//! the typing of its own body, or of the bodies of its recursion, and on the
//! summaries of the procedures these call, so an edit to one body recomputes
//! the summaries of that body and of its callers, and a summary that comes
//! out equal stops the recomputation there.
//!
//! The rules that read the summaries run per body in a query of their own,
//! after the body is typed, so that typing a body never waits on the
//! summaries of the procedures it calls.
use std::collections::HashMap;
use std::sync::Arc;

use super::code;
use super::model::{Fact, StmtIssue, Via};
use super::stmt::{self, Denotes, ObjClass, Origin};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{self, BodyId, BodyKey, DeclKind, Expr, ExprId, Purity, StmtKind, SubprogramForm};
use crate::index::{Expect, FileAstId, UnitKind, UnitLookup, UnitSource};
use crate::resolve::{Arena, DeclKey, Def, RegionSeg, Res, Site};
use crate::ty::Overload;

/// What a procedure body references that a pure function, as a parent of
/// the procedure, may not (LRM 4.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    /// A signal or variable declared outside the procedure that
    /// references it.
    Outer,
    /// An explicitly declared file object.
    File,
    /// A shared variable.
    Shared,
    /// A call of an impure function.
    Impure,
}

/// One reference of a procedure body or of a procedure it calls.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reference {
    pub effect: Effect,
    /// The object or impure function referenced.
    pub target: DeclKey,
    /// Words for the object, for messages.
    pub what: &'static str,
    /// The procedure whose body holds the reference.
    pub by: Name,
}

/// The summary of a procedure body: whether it executes a wait statement,
/// in its own body or in a procedure it calls, and what it references.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Effects {
    /// The procedure whose body holds a wait statement, if any.
    pub waits: Option<Name>,
    /// The procedure whose body holds a signal assignment, force or
    /// release, if any: a process that is its parent is not passive (LRM
    /// 11.3).
    pub assigns: Option<Name>,
    /// In order of their first occurrence.
    pub references: Vec<Reference>,
}

/// The body of the procedure a declaration denotes: the declaration
/// itself when it has a body, else the body that completes it in the same
/// declarative part or in the package body of its package (LRM 4.3, 4.8).
/// A procedure of a package instance has the body of the procedure of the
/// uninstantiated package, and a procedure instance that of its
/// uninstantiated procedure: an instance's body holds the statements of
/// the uninstantiated body (LRM 4.4, 4.9), and an instantiated subprogram
/// is a parent where its uninstantiated subprogram is (LRM 4.3). None for a
/// method of a protected type and for a procedure whose body is not found.
#[salsa::tracked(returns(clone), cycle_result = body_cycle)]
pub fn procedure_body_query(db: &dyn Db, project: Project, key: DeclKey) -> Option<BodyId> {
    if key.instance.is_some() {
        return procedure_body_query(db, project, key.uninstantiated());
    }
    let Some(DeclKind::Subprogram {
        function: false,
        form,
        ..
    }) = stmt::kind_of(db, &key)
    else {
        return None;
    };
    if form == SubprogramForm::Instance {
        let generic = uninstantiated_procedure(db, project, &key)?;
        return procedure_body_query(db, project, generic);
    }
    let mut arenas = vec![key.arena];
    if form == SubprogramForm::Declaration
        && let Arena::Unit(u) = key.arena
        && let Some(id) = crate::resolve::unit_id(db, u)
        && id.kind == UnitKind::Package
        && let UnitLookup::Found(_, body) = crate::index::lookup_unit(
            db,
            project,
            id.library.clone(),
            Expect::PackageBody,
            id.primary.clone(),
            None,
        )
    {
        arenas.push(Arena::Unit(body));
    }
    let wanted = (
        key.region.clone(),
        key.name.clone(),
        key.which.profile.clone(),
    );
    arenas.into_iter().find_map(|arena| {
        let (file, ast, k) = super::split(arena);
        procedure_bodies_query(db, file, ast, k)
            .get(&wanted)
            .copied()
    })
}

fn body_cycle(_db: &dyn Db, _id: salsa::Id, _project: Project, _key: DeclKey) -> Option<BodyId> {
    None
}

/// Where a procedure body is found: its region, designator and profile.
type BodyAt = (Arc<[RegionSeg]>, Name, Arc<str>);

/// The procedure bodies declared in an arena, by region, designator and
/// profile, so that a declaration finds its body with one lookup. A body
/// that completes a specification shares its region, designator and
/// profile.
#[salsa::tracked(returns(clone))]
pub fn procedure_bodies_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<HashMap<BodyAt, BodyId>> {
    let arena = super::join(file, unit_ast, key);
    let tree = stmt::arena_tree(db, arena);
    let table = crate::resolve::table_query(db, file, unit_ast, key);
    let mut out = HashMap::new();
    for (i, decl) in tree.decls.iter().enumerate() {
        let d = hir::DeclId(i as u32);
        let (
            DeclKind::Subprogram {
                function: false,
                form: SubprogramForm::Body,
                ..
            },
            hir::Src::Ast(ast),
        ) = (&decl.kind, &decl.src)
        else {
            continue;
        };
        let Some(found) = table.key(d) else {
            continue;
        };
        let id = BodyId::Subprogram(arena.unit(), *ast);
        let scope = hir::body_scope(db, id);
        let parent = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
        if parent == arena && scope.decl == Some(d) {
            out.entry((
                found.region.clone(),
                found.name.clone(),
                found.which.profile.clone(),
            ))
            .or_insert(id);
        }
    }
    Arc::new(out)
}

/// The uninstantiated procedure a procedure instance names (LRM 4.4), as
/// typing chose it: by its signature among homographs, and seen through
/// the package instance it is named through.
fn uninstantiated_procedure(db: &dyn Db, project: Project, key: &DeclKey) -> Option<DeclKey> {
    crate::ty::instantiated_subprogram(db, project, key)
}

/// The summary of a procedure body (see [`Effects`]).
#[salsa::tracked(returns(ref))]
pub fn effects_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Effects {
    db.note_execution("effects");
    let Arena::Body(id) = super::join(file, unit_ast, Some(key)) else {
        return Effects::default();
    };
    let callees = calls(db, project, id);
    // Where no body called calls another, there is no recursion to look for
    // in the bodies of the unit.
    let recurs = callees.iter().any(|&c| !calls(db, project, c).is_empty());
    let peers = if recurs {
        recursions_query(db, project, file, unit_ast).get(&id)
    } else {
        None
    };
    let Some(peers) = peers else {
        let mut out = own_effects(db, project, id);
        for &callee in callees.iter() {
            out.append(summary(db, project, callee));
        }
        return out;
    };
    // The bodies of the recursion, depth first from this one.
    let mut out = Effects::default();
    let mut seen: FastSet<BodyId> = FastSet::default();
    let mut todo = vec![id];
    while let Some(b) = todo.pop() {
        if !peers.contains(&b) {
            out.append(summary(db, project, b));
            continue;
        }
        if !seen.insert(b) {
            continue;
        }
        let (file, ast, key) = super::split(Arena::Body(b));
        if let Some(key) = key {
            out.append(own_effects_query(db, project, file, ast, key));
        }
        todo.extend(calls(db, project, b).iter().rev().copied());
    }
    out
}

impl Effects {
    /// Add what a body met later in the walk of the calls does.
    fn append(&mut self, sub: &Effects) {
        if self.waits.is_none() {
            self.waits.clone_from(&sub.waits);
        }
        if self.assigns.is_none() {
            self.assigns.clone_from(&sub.assigns);
        }
        for r in &sub.references {
            if !self.references.contains(r) {
                self.references.push(r.clone());
            }
        }
    }
}

/// The summary of the procedure body `id`.
fn summary(db: &dyn Db, project: Project, id: BodyId) -> &Effects {
    static NONE: Effects = Effects {
        waits: None,
        assigns: None,
        references: Vec::new(),
    };
    match super::split(Arena::Body(id)) {
        (file, ast, Some(key)) => effects_query(db, project, file, ast, key),
        _ => &NONE,
    }
}

/// The bodies of the procedures that the call statements of procedure body
/// `id` call, each once, in the order of the statements.
fn calls(db: &dyn Db, project: Project, id: BodyId) -> Arc<[BodyId]> {
    match super::split(Arena::Body(id)) {
        (file, ast, Some(key)) => calls_query(db, project, file, ast, key),
        _ => Arc::from([]),
    }
}

/// See [`calls`].
#[salsa::tracked(returns(clone))]
pub fn calls_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Arc<[BodyId]> {
    let arena = super::join(file, unit_ast, Some(key));
    let Arena::Body(id) = arena else {
        return Arc::from([]);
    };
    let body = hir::body(db, id);
    let called: Vec<ExprId> = body
        .stmts
        .iter()
        .filter_map(|s| match &s.kind {
            StmtKind::Call(e) | StmtKind::InstanceOrCall(e) => Some(*e),
            _ => None,
        })
        .collect();
    if called.is_empty() {
        return Arc::from([]);
    }
    let inferred = super::infer_arena(db, project, arena);
    let res = resolution(db, project, arena);
    let mut seen: FastSet<BodyId> = FastSet::default();
    called
        .into_iter()
        .filter_map(|e| callee(db, inferred.facts.get(e.0 as usize), &res, &body, e))
        .filter_map(|k| procedure_body_query(db, project, k))
        .filter(|b| seen.insert(*b))
        .collect()
}

/// The procedure bodies of a design unit that call themselves, directly or
/// through others, each with the bodies of its recursion, itself included:
/// its strongly connected component in the graph of the calls. It is a
/// property of the calls, whichever body is asked for first.
#[salsa::tracked(returns(ref))]
pub fn recursions_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
) -> FastMap<BodyId, Arc<FastSet<BodyId>>> {
    let unit = UnitSource {
        file,
        ast: unit_ast,
    };
    let mut nodes: Vec<BodyId> = Vec::new();
    let mut ids: FastMap<BodyId, usize> = FastMap::default();
    let mut todo: Vec<BodyId> = hir::bodies(db, unit).iter().rev().copied().collect();
    // The procedure bodies declared in the unit, at any depth.
    while let Some(b) = todo.pop() {
        let body = hir::body(db, b);
        todo.extend(hir::nested_bodies(&body, unit));
        if is_procedure(db, b) {
            ids.insert(b, nodes.len());
            nodes.push(b);
        }
    }
    // Those they reach.
    let own = nodes.len();
    let mut edges: Vec<Vec<usize>> = Vec::new();
    while let Some(&b) = nodes.get(edges.len()) {
        let mut out = Vec::new();
        for &c in calls(db, project, b).iter() {
            out.push(*ids.entry(c).or_insert_with(|| {
                nodes.push(c);
                nodes.len() - 1
            }));
        }
        edges.push(out);
    }
    let mut out = FastMap::default();
    for component in crate::resolve::components(&edges) {
        if let [one] = component.as_slice()
            && !edges[*one].contains(one)
        {
            continue;
        }
        let members: Arc<FastSet<BodyId>> = Arc::new(component.iter().map(|&i| nodes[i]).collect());
        for i in component {
            if i < own {
                out.insert(nodes[i], members.clone());
            }
        }
    }
    out
}

/// Whether `id` is the body of a procedure.
fn is_procedure(db: &dyn Db, id: BodyId) -> bool {
    let scope = hir::body_scope(db, id);
    let parent = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
    scope.decl.is_some_and(|d| {
        matches!(
            stmt::arena_tree(db, parent).decl(d).kind,
            DeclKind::Subprogram {
                function: false,
                ..
            }
        )
    })
}

/// What the statements and expressions of a procedure body do themselves,
/// for a body whose recursion several summaries walk.
#[salsa::tracked(returns(ref))]
pub fn own_effects_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Effects {
    match super::join(file, unit_ast, Some(key)) {
        Arena::Body(id) => own_effects(db, project, id),
        Arena::Unit(_) => Effects::default(),
    }
}

/// See [`own_effects_query`].
fn own_effects(db: &dyn Db, project: Project, id: BodyId) -> Effects {
    let arena = Arena::Body(id);
    let body = hir::body(db, id);
    let owner = stmt::owner_of(db, id, &body);
    let name = procedure_name(db, id);
    let mut out = Effects::default();
    if body
        .stmts
        .iter()
        .any(|s| matches!(s.kind, StmtKind::Wait { .. }))
    {
        out.waits = Some(name.clone());
    }
    if body.stmts.iter().any(|s| {
        matches!(
            s.kind,
            StmtKind::SignalAssign { .. } | StmtKind::Force { .. } | StmtKind::Release { .. }
        )
    }) {
        out.assigns = Some(name.clone());
    }
    let inferred = super::infer_arena(db, project, arena);
    let res = resolution(db, project, arena);
    let fact = |e: ExprId| inferred.facts.get(e.0 as usize);
    // The prefix of an attribute name is not taken as a reference, as
    // for the pure function itself (see `Engine::purity`).
    let mut prefix = vec![false; body.exprs.len()];
    for x in &body.exprs {
        if let Expr::Attribute {
            prefix: p,
            designator,
            ..
        } = x
            && !stmt::reads_prefix(designator.as_ref())
        {
            let mut p = *p;
            loop {
                if let Some(slot) = prefix.get_mut(p.0 as usize) {
                    *slot = true;
                }
                match body.expr(p) {
                    Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. } => p = *prefix,
                    _ => break,
                }
            }
        }
    }
    for (i, x) in body.exprs.iter().enumerate() {
        let e = ExprId(i as u32);
        if prefix[i] {
            continue;
        }
        if let Some(Fact::Typed(t)) = fact(e)
            && let Via::Overload(Overload::Decl(f)) = &t.via
            && let Some(DeclKind::Subprogram {
                function: true,
                purity: Some(Purity::Impure),
                ..
            }) = stmt::kind_of(db, f)
        {
            push(
                &mut out,
                Effect::Impure,
                f.clone(),
                "the impure function",
                &name,
            );
            continue;
        }
        if !matches!(x, Expr::Name(_) | Expr::Selected { .. }) {
            continue;
        }
        let Some(Res::Def(Def::Decl(k))) = res.get(&e) else {
            continue;
        };
        let Denotes::Object(o) = stmt::decl_denotes(db, project, k) else {
            continue;
        };
        let effect = match (o.class, o.origin) {
            (ObjClass::File, Origin::Declared) => Effect::File,
            (ObjClass::Variable, Origin::Shared) => Effect::Shared,
            (ObjClass::Signal | ObjClass::Variable, Origin::Designated) => continue,
            (ObjClass::Signal | ObjClass::Variable, _)
                if !stmt::within(db, k, id, &owner.params) =>
            {
                Effect::Outer
            }
            _ => continue,
        };
        push(&mut out, effect, k.clone(), stmt::what(&o), &name);
    }
    out
}

fn push(out: &mut Effects, effect: Effect, target: DeclKey, what: &'static str, by: &Name) {
    let r = Reference {
        effect,
        target,
        what,
        by: by.clone(),
    };
    if !out.references.contains(&r) {
        out.references.push(r);
    }
}

/// The designator of the subprogram a body completes.
fn procedure_name(db: &dyn Db, id: BodyId) -> Name {
    let scope = hir::body_scope(db, id);
    let parent = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
    scope
        .decl
        .and_then(|d| stmt::arena_tree(db, parent).decl(d).name.clone())
        .unwrap_or_else(|| Name::new("subprogram"))
}

/// The resolution of the names of an arena, narrowed by profile, as
/// expression typing reads it.
fn resolution(db: &dyn Db, project: Project, arena: Arena) -> HashMap<ExprId, Res> {
    let resolved = crate::ty::narrowed(db, project, arena);
    let mut res = HashMap::new();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == arena
        {
            res.entry(*e).or_insert_with(|| u.res.clone());
        }
    }
    res
}

/// The procedure a call statement calls: as typing chose it, or, when
/// typing did not settle the call, the one procedure name resolution found.
/// A procedure instance is followed so whatever its call's fact; an
/// ordinary procedure only when typing deferred the call, as a call typing
/// rejected may name another.
fn callee(
    db: &dyn Db,
    fact: Option<&Fact>,
    res: &HashMap<ExprId, Res>,
    body: &hir::Body,
    e: ExprId,
) -> Option<DeclKey> {
    if let Some(Fact::Typed(t)) = fact
        && let Via::Overload(Overload::Decl(k)) = &t.via
    {
        return Some(k.clone());
    }
    let name = match body.expr(e) {
        Expr::Apply { prefix, .. } => *prefix,
        _ => e,
    };
    let Some(Res::Def(Def::Decl(k))) = res.get(&name) else {
        return None;
    };
    match stmt::kind_of(db, k) {
        Some(DeclKind::Subprogram {
            function: false,
            form,
            ..
        }) if form == SubprogramForm::Instance || matches!(fact, Some(Fact::Deferred(_))) => {
            Some(k.clone())
        }
        _ => None,
    }
}
/// The rules of a body that follow its procedure calls: no wait statement
/// where none may be executed, through any procedure the body is a parent
/// of (LRM 10.2, 11.3), and in a pure function no procedure it is a parent
/// of that references a signal or variable declared outside both of them,
/// an explicitly declared file or a shared variable, or that calls an
/// impure function (LRM 4.3). One diagnostic per call statement, at the
/// call.
#[salsa::tracked(returns(clone))]
pub fn call_rules_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Arc<[StmtIssue]> {
    let arena = super::join(file, unit_ast, Some(key));
    let Arena::Body(id) = arena else {
        return Arc::from([]);
    };
    let body = hir::body(db, id);
    let owner = stmt::owner_of(db, id, &body);
    let why = owner.no_wait();
    // A process or concurrent procedure call in an entity statement part
    // calls no procedure that contains a signal assignment (LRM 11.3,
    // 11.4, 3.2.4).
    let passive = owner.entity;
    if !passive && (!owner.sequential() || (why.is_none() && !owner.pure)) {
        return Arc::from([]);
    }
    let inferred = super::infer_arena(db, project, arena);
    let res = resolution(db, project, arena);
    let mut out = Vec::new();
    let mut reported: Vec<DeclKey> = Vec::new();
    for (i, s) in body.stmts.iter().enumerate() {
        let (StmtKind::Call(e) | StmtKind::InstanceOrCall(e)) = &s.kind else {
            continue;
        };
        let fact = inferred.facts.get(e.0 as usize);
        let Some(k) = callee(db, fact, &res, &body, *e) else {
            continue;
        };
        let Some(callee) = procedure_body_query(db, project, k.clone()) else {
            continue;
        };
        let sub = summary(db, project, callee);
        let at = hir::StmtId(i as u32);
        let through = |by: &Name| {
            if *by == k.name {
                format!("procedure {}", k.name)
            } else {
                format!("procedure {}, through procedure {by},", k.name)
            }
        };
        if let Some(why) = why
            && let Some(w) = &sub.waits
        {
            out.push(StmtIssue {
                code: code::WAIT,
                stmt: at,
                message: format!(
                    "{} contains a wait statement, which cannot be executed {why}",
                    through(w)
                ),
            });
            continue;
        }
        if passive && let Some(a) = &sub.assigns {
            let what = if owner.sequential() {
                "a process in an entity statement part"
            } else {
                "a concurrent procedure call in an entity statement part"
            };
            out.push(StmtIssue {
                code: code::PASSIVE,
                stmt: at,
                message: format!(
                    "{} contains a signal assignment, so {what}, which must be passive, cannot call it (LRM 11.3, 3.2.4)",
                    through(a)
                ),
            });
            continue;
        }
        if !owner.pure {
            continue;
        }
        let bad = sub.references.iter().find(|r| match r.effect {
            Effect::Outer => !stmt::within(db, &r.target, id, &owner.params),
            _ => true,
        });
        let Some(r) = bad else { continue };
        if reported.contains(&r.target) {
            continue;
        }
        reported.push(r.target.clone());
        let object = &r.target.name;
        let message = match r.effect {
            Effect::Outer => format!(
                "{} references {object}, {} declared outside this pure function, which cannot call it (LRM 4.3)",
                through(&r.by),
                r.what
            ),
            Effect::File => format!(
                "{} references the file {object}, so a pure function cannot call it (LRM 4.3)",
                through(&r.by)
            ),
            Effect::Shared => format!(
                "{} references the shared variable {object}, so a pure function cannot call it (LRM 4.3)",
                through(&r.by)
            ),
            Effect::Impure => format!(
                "{} calls the impure function {object}, so a pure function cannot call it (LRM 4.3)",
                through(&r.by)
            ),
        };
        out.push(StmtIssue {
            code: code::PURITY,
            stmt: at,
            message,
        });
    }
    Arc::from(out)
}

/// The issues of [`call_rules_query`] for an arena.
pub fn call_rules(db: &dyn Db, project: Project, arena: Arena) -> Arc<[StmtIssue]> {
    match super::split(arena) {
        (file, ast, Some(key)) => call_rules_query(db, project, file, ast, key),
        _ => Arc::from([]),
    }
}
