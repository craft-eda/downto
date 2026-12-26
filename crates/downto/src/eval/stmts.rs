//! The checks of the statements of a body that need values: the choices of
//! case statements and selected assignments ([`super::choices`]), the
//! direction of slices, and violations that the execution of a statement
//! would meet with what analysis knows.
//!
//! An index value outside the index range of its prefix (LRM 8.4), a slice
//! outside it (8.5), a value outside the subtype of the target of an
//! assignment (10.5.2.2, 10.6.2.1) and an array value of
//! another length than the target (10.5.2.2, 10.6.2.2) are errors of the
//! evaluation or execution that meets them. The design is legal, so each is
//! a warning, and none is given for a statement that analysis knows never
//! to be executed: after a return, exit or next statement, under a
//! condition that is FALSE, in the body of a loop with a null range, or in
//! a generate statement that represents no block. A slice whose direction
//! is not that of its prefix is an error wherever it is written (8.5), and
//! so are the faults of choices (10.9).
//!
//! What is known is what the declarations tell without an elaborated
//! instance: a value or bound that depends on a generic, a parameter, a
//! signal or a variable is not known. The declarations of subprograms and
//! of generate statements, which [`super::arena_values`] leaves to
//! elaboration, are read as if elaborated once; a fault in one of them is
//! its own and is not reported here. A call of a declared function is
//! evaluated only for the packages of LRM 9.4.2 e. Values given by
//! aggregates are not compared with their targets.
use super::choices::{ChoiceValues, Selection};
use super::direct::{Ev, Own, Slot};
use super::ops::{self, Fault, code};
use super::subtype::Pairs;
use super::value::{Bounds, Dir, Value};
use super::{ArenaValues, DeclVal, GenChoice, Issue, Loc, Severity, Stop, Sub, Why, arena_values};
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual, BinaryOp, Body, BodyId, BodyKey, Constraint, DeclData, DeclId, DeclKind, Expr,
    ExprId, Literal, RegionId, Scheme, StmtId, StmtKind, UnaryOp, Values, Waveform, Waveforms,
};
use crate::index::{FileAstId, UnitSource};
use crate::infer::{Classes, Via};
use crate::resolve::{Arena, DeclKey};
use crate::ty::{self, AliasTy, DeclTy, Lang, Overload};
use std::sync::Arc;

/// How deep expressions are followed where a value of a part decides what
/// is evaluated. Deeper ones are only searched for names.
const DEPTH: u32 = 128;

/// How many aliases of aliases are followed.
const ALIASES: u32 = 64;

/// The attributes whose value depends on a signal as the design runs (LRM
/// 16.2.4).
const OF_SIGNALS: [&str; 11] = [
    "active",
    "delayed",
    "driving",
    "driving_value",
    "event",
    "last_active",
    "last_event",
    "last_value",
    "quiet",
    "stable",
    "transaction",
];

/// The direction of the only index range in `dims`.
fn one_direction(dims: Option<&[Bounds]>) -> Option<Dir> {
    match dims {
        Some([b]) => Some(b.dir),
        _ => None,
    }
}

/// What an evaluator that reads declarations as if elaborated keeps.
#[derive(Default)]
pub(super) struct Open<'a> {
    /// The evaluators of the arenas around this one.
    outer: FastMap<Arena, Box<Ev<'a>>>,
    /// The subtypes that aliases of objects view them with.
    aliases: FastMap<DeclKey, Option<Sub>>,
    depth: u32,
    /// The discrete range of the last slice found to run against its
    /// prefix.
    pub(super) against: Option<ExprId>,
}

/// Whether static evaluation left `v` to an elaboration that may never
/// happen.
fn conditional(v: &DeclVal) -> bool {
    let left = |s: &Stop| {
        matches!(
            s,
            Stop::NotStatic(Why::Generate | Why::Subprogram | Why::Protected)
        )
    };
    match v {
        DeclVal::Constant(Err(s))
        | DeclVal::Subtype(Err(s))
        | DeclVal::Object(Err(s))
        | DeclVal::Unit(Err(s)) => left(s),
        _ => false,
    }
}

impl<'a> Ev<'a> {
    /// An evaluator of `arena` that reads the declarations static
    /// evaluation leaves to a conditional elaboration as if they were
    /// elaborated.
    pub(super) fn opened(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        values: Arc<ArenaValues>,
    ) -> Ev<'a> {
        let mut ev = Self::reading(db, project, arena, values.clone());
        let n = ev.decl_count();
        if values.decls.iter().any(conditional) {
            let slots = (0..n)
                .map(|i| match values.decls.get(i) {
                    Some(v) if !conditional(v) => Slot::Shared,
                    _ => Slot::Todo,
                })
                .collect();
            ev.own = Own::Lazy(slots);
            ev.global_subtypes = vec![false; n];
            ev.conditional = vec![None; n];
        }
        ev.shared = Some(values);
        ev.open = Some(Box::default());
        ev
    }

    /// Evaluate `f` in the evaluator of `arena`, which this one keeps.
    fn in_outer<T>(&mut self, arena: Arena, f: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let kept = self.open.as_mut()?.outer.remove(&arena);
        let mut ev = kept.unwrap_or_else(|| {
            let values = arena_values(self.db, self.project, arena);
            Box::new(Self::opened(self.db, self.project, arena, values))
        });
        let r = f(&mut ev);
        // A fault of a declaration is reported where it is elaborated.
        ev.issues.clear();
        self.open.as_mut()?.outer.insert(arena, ev);
        Some(r)
    }

    /// The value `v` of declaration `key` of another arena, or, where
    /// static evaluation left it to a conditional elaboration, its value as
    /// if elaborated.
    pub(super) fn opened_decl(&mut self, key: &DeclKey, d: DeclId, v: DeclVal) -> DeclVal {
        if self.open.is_none() || !conditional(&v) {
            return v;
        }
        self.in_outer(key.arena, |ev| ev.own_decl(d)).unwrap_or(v)
    }

    /// [`Ev::object_sub`], where the object an access value designates has
    /// the designated subtype of the access type: every object that a value
    /// of the type can designate belongs to it (LRM 5.4.1).
    pub(super) fn opened_object_sub(
        &mut self,
        e: ExprId,
        constants: bool,
    ) -> Result<Option<Sub>, Stop> {
        self.each_link(e, constants, |_, _, _| ())
    }

    /// [`Ev::opened_object_sub`], which hands each index, slice and element
    /// in the name `e` to `f`, from the root on, with the subtype of the
    /// object it is a part of.
    fn each_link(
        &mut self,
        e: ExprId,
        constants: bool,
        mut f: impl FnMut(&mut Self, ExprId, Option<&Sub>),
    ) -> Result<Option<Sub>, Stop> {
        let mut links = Vec::new();
        let (mut root, parts) = self.parts(e);
        links.extend(parts.into_iter().rev());
        while let (Expr::Selected { prefix, .. }, Some(Via::Dereference)) =
            (self.expr(root), self.via_ref(root))
        {
            links.push(root);
            let (r, parts) = self.parts(prefix);
            links.extend(parts.into_iter().rev());
            root = r;
        }
        self.db.note_steps("statement name link", links.len());
        let mut sub = self.part_sub_of(root, constants, None);
        for x in links.into_iter().rev() {
            let (Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. }) = self.expr(x) else {
                return Ok(None);
            };
            if !matches!(
                sub,
                Ok(Some(Sub::Array(_) | Sub::Record(_))) | Err(Stop::Failed)
            ) && let Some(ty) = self.type_of(prefix)
                && self.class_of(&ty) == Some(ty::Class::Access)
            {
                sub = self.designated_sub(&ty).map(Some);
            }
            if matches!(self.via_ref(x), Some(Via::Dereference)) {
                continue;
            }
            f(self, x, sub.as_ref().ok().and_then(Option::as_ref));
            // The links after one without a subtype may still have one.
            sub = match sub {
                Ok(whole) => self.part_sub_of(x, constants, whole),
                failed => failed,
            };
        }
        sub
    }

    /// The subtype the alias `key` of an object views it with, where this
    /// evaluator reads declarations as if elaborated.
    pub(super) fn opened_alias(&mut self, key: &DeclKey) -> Option<Sub> {
        let open = self.open.as_mut()?;
        if let Some(s) = open.aliases.get(key) {
            return s.clone();
        }
        if open.depth >= ALIASES || key.instance.is_some() {
            return None;
        }
        if !matches!(
            ty::decl_type(self.db, self.project, key),
            DeclTy::Alias(AliasTy::Object(_))
        ) {
            return None;
        }
        let view = |ev: &mut Self| {
            let d = ev.root_table_find(key)?;
            let Some(DeclData::Alias {
                subtype, target, ..
            }) = ev.decl_data(d)
            else {
                return None;
            };
            let kept = ev.issues.len();
            let s = ev.alias_view(subtype, target).ok().flatten();
            ev.issues.truncate(kept);
            s
        };
        let depth = open.depth + 1;
        open.depth = depth;
        let s = if key.arena == self.root_arena() {
            view(self)
        } else {
            self.in_outer(key.arena, |ev| {
                if let Some(o) = &mut ev.open {
                    o.depth = depth;
                }
                view(ev)
            })
            .flatten()
        };
        if let Some(open) = &mut self.open {
            open.depth = depth - 1;
            open.aliases.insert(key.clone(), s.clone());
        }
        s
    }

    /// The direction of the discrete range `r`, where it is written or a
    /// declaration gives it.
    fn range_direction(&mut self, r: ExprId, depth: u32) -> Option<Dir> {
        if depth > ALIASES {
            return None;
        }
        let (at, one) = match self.expr(r) {
            Expr::Paren(x) => return self.range_direction(x, depth + 1),
            Expr::Range { direction, .. } => {
                return Some(match direction {
                    hir::Direction::To => Dir::To,
                    hir::Direction::Downto => Dir::Downto,
                });
            }
            Expr::Subtype(ind) => match ind.constraint {
                Some(Constraint::Range(r)) => return self.range_direction(r, depth + 1),
                _ => (r, true),
            },
            Expr::Apply { prefix, args } => (prefix, args.is_empty()),
            _ => (r, true),
        };
        if let Expr::Attribute {
            prefix,
            designator: Some(d),
            ..
        } = self.expr(at)
            && matches!(d.as_str(), "range" | "reverse_range")
        {
            if !one {
                return None;
            }
            let dir = self.index_direction(prefix, depth + 1)?;
            return Some(match d.as_str() {
                "range" => dir,
                _ => dir.reversed(),
            });
        }
        self.range(r).ok().map(|(r, _)| r.dir)
    }

    /// The slices of the name `e` that run against the index range of their
    /// prefix: their discrete ranges and directions. The name is followed
    /// once, from its root on.
    fn slices_against(&mut self, e: ExprId) -> Vec<(ExprId, Dir)> {
        let mut found = Vec::new();
        // The slice before, and the direction of its range.
        let mut before: Option<(ExprId, Option<Dir>)> = None;
        let _ = self.each_link(e, true, |ev, x, whole| {
            let last = before.take();
            let (Expr::Apply { prefix, args }, Some(Via::Slice)) = (ev.expr(x), ev.via_ref(x))
            else {
                return;
            };
            let [a] = args.as_slice() else { return };
            let Actual::Expr(r) = a.actual else { return };
            let have = ev.range_direction(r, 0);
            before = Some((x, have));
            let mut p = prefix;
            while let Expr::Paren(y) = ev.expr(p) {
                p = y;
            }
            let want = match (last, whole) {
                (Some((slice, dir)), _) if slice == p => dir,
                (_, Some(Sub::Array(a))) if a.bounds.is_some() => {
                    one_direction(a.bounds.as_deref())
                }
                _ => ev.written_direction(p, 0),
            };
            if let (Some(have), Some(want)) = (have, want)
                && have != want
            {
                found.push((r, have));
            }
        });
        found
    }

    /// Whether the index range of the one-dimensional array `p` names is
    /// ascending or descending, where its bounds are known or its declaration
    /// writes the direction.
    fn index_direction(&mut self, mut p: ExprId, depth: u32) -> Option<Dir> {
        if depth > ALIASES {
            return None;
        }
        while let Expr::Paren(x) = self.expr(p) {
            p = x;
        }
        if let Ok(Some(Sub::Array(a))) = self.object_sub(p, true)
            && a.bounds.is_some()
        {
            return one_direction(a.bounds.as_deref());
        }
        self.written_direction(p, depth)
    }

    /// [`Ev::index_direction`] where the bounds of `p` are not known.
    fn written_direction(&mut self, p: ExprId, depth: u32) -> Option<Dir> {
        match (self.expr(p), self.via_ref(p)) {
            (Expr::Apply { args, .. }, Some(Via::Slice)) => match args.as_slice() {
                [a] => match a.actual {
                    Actual::Expr(r) => self.range_direction(r, depth + 1),
                    _ => None,
                },
                _ => None,
            },
            (Expr::Name(_) | Expr::Selected { .. }, Some(Via::Value)) => {
                let k = self.name_ref(p)?.clone();
                self.declared_direction(&k, depth + 1)
            }
            _ => None,
        }
    }

    /// [`Ev::index_direction`] of the object, or of the objects of the
    /// subtype, that `k` declares.
    fn declared_direction(&mut self, k: &DeclKey, depth: u32) -> Option<Dir> {
        if depth > ALIASES || k.instance.is_some() {
            return None;
        }
        if k.arena != self.root_arena() {
            return self
                .in_outer(k.arena, |ev| ev.declared_direction(k, depth))
                .flatten();
        }
        let d = self.root_table_find(k)?;
        match self.decl_data(d)? {
            DeclData::Object { subtype, .. } | DeclData::Subtype(subtype) => {
                self.indicated_direction(subtype, depth + 1)
            }
            DeclData::Alias {
                subtype, target, ..
            } => match subtype {
                Some(s) => self.indicated_direction(s, depth + 1),
                None => self.index_direction(target, depth + 1),
            },
            DeclData::Type(hir::TypeDef::Array { indices, .. }) => match indices.as_slice() {
                [hir::Index::Constrained(r)] => self.range_direction(*r, depth + 1),
                _ => None,
            },
            _ => None,
        }
    }

    /// [`Ev::index_direction`] of the objects of the subtype indication `e`.
    fn indicated_direction(&mut self, e: ExprId, depth: u32) -> Option<Dir> {
        let (mark, constraint) = match self.expr(e) {
            Expr::Subtype(ind) => (ind.mark, ind.constraint),
            Expr::Apply { .. } => {
                let (mark, c) = hir::applied_constraint(&|x| self.expr(x), e)?.ok()?;
                (mark, Some(c))
            }
            _ => (e, None),
        };
        if let Some(Constraint::Array {
            index: Some(list), ..
        }) = constraint
        {
            return match list.as_slice() {
                [r] => self.range_direction(*r, depth + 1),
                _ => None,
            };
        }
        let k = self.name_ref(mark)?.clone();
        self.declared_direction(&k, depth + 1)
    }
}

/// The faults of the statements of `arena`.
pub(crate) fn statement_issues(db: &dyn Db, project: Project, arena: Arena) -> Arc<Vec<Issue>> {
    match arena {
        Arena::Unit(_) => Arc::default(),
        Arena::Body(_) => {
            let (file, ast, key) = crate::infer::split(arena);
            statement_issues_query(db, project, file, ast, key)
        }
    }
}

#[salsa::tracked(returns(clone))]
pub(crate) fn statement_issues_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<Vec<Issue>> {
    db.note_execution("statement_issues");
    let arena = super::join(file, unit_ast, key);
    let Arena::Body(id) = arena else {
        return Arc::default();
    };
    let body = hir::body(db, id);
    if body.top.is_empty() {
        return Arc::default();
    }
    let mut w = Walk::new(db, project, arena, body);
    w.live = !never_elaborated(db, project, id);
    let top = w.body.top.clone();
    w.list(&top);
    Arc::new(w.out)
}

/// The processes and the regions of the generate statements of a unit that
/// analysis knows to represent no block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Dead {
    processes: FastSet<FileAstId>,
    regions: FastSet<RegionId>,
}

#[salsa::tracked(returns(clone))]
pub(crate) fn dead_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
) -> Arc<Dead> {
    db.note_execution("dead_generates");
    let id = BodyId::Concurrent(UnitSource {
        file,
        ast: unit_ast,
    });
    let body = hir::body(db, id);
    let mut w = Walk::new(db, project, Arena::Body(id), body);
    w.search = Some(Dead::default());
    let top = w.body.top.clone();
    w.list(&top);
    Arc::new(w.search.unwrap_or_default())
}

/// Whether the body `id` lies in a generate statement that represents no
/// block.
fn never_elaborated(db: &dyn Db, project: Project, id: BodyId) -> bool {
    let unit = id.unit();
    let dead = || dead_query(db, project, unit.file, unit.ast);
    let mut at = id;
    for _ in 0..256 {
        if let BodyId::Process(_, ast) = at {
            return super::generated_processes_query(db, unit.file, unit.ast).contains(&ast)
                && dead().processes.contains(&ast);
        }
        let scope = hir::body_scope(db, at);
        if let Some(p) = scope.parent {
            at = p;
            continue;
        }
        if matches!(at, BodyId::Concurrent(_)) {
            return false;
        }
        let tree = hir::item_tree(db, unit);
        let mut region = Some(scope.region);
        while let Some(r) = region {
            let x = tree.region(r);
            if matches!(
                x.owner,
                hir::Owner::ForGenerate { .. } | hir::Owner::Alternative { .. }
            ) && dead().regions.contains(&r)
            {
                return true;
            }
            region = x.parent;
        }
        return false;
    }
    false
}

/// A walk over the statements of a body.
struct Walk<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    ev: Ev<'a>,
    body: Arc<Body>,
    /// How static the subtypes of expressions are, once asked.
    classes: Option<Classes<'a>>,
    /// Whether the statement may be executed.
    live: bool,
    /// Only the generate statements that represent no block are wanted.
    search: Option<Dead>,
    out: Vec<Issue>,
    seen: FastSet<(&'static str, ExprId)>,
}

impl<'a> Walk<'a> {
    fn new(db: &'a dyn Db, project: Project, arena: Arena, body: Arc<Body>) -> Self {
        let values = arena_values(db, project, arena);
        Self {
            db,
            project,
            arena,
            ev: Ev::opened(db, project, arena, values),
            body,
            classes: None,
            live: true,
            search: None,
            out: Vec::new(),
            seen: FastSet::default(),
        }
    }

    // -----------------------------------------------------------------
    // Statements

    /// Walk `list`; whether what follows it may be executed.
    fn list(&mut self, list: &[StmtId]) -> bool {
        let live = self.live;
        for &s in list {
            if !self.stmt(s) {
                self.live = false;
            }
        }
        let falls = self.live;
        self.live = live;
        falls || !live
    }

    /// Walk `list` as one of the ways of a statement that is taken only if
    /// `taken`; whether what follows the statement may be executed after
    /// it.
    fn way(&mut self, list: &[StmtId], taken: bool) -> bool {
        let live = self.live;
        self.live &= taken;
        let falls = self.list(list);
        self.live = live;
        falls && taken
    }

    fn stmt(&mut self, s: StmtId) -> bool {
        let body = self.body.clone();
        let kind = &body.stmt(s).kind;
        self.db.note_steps("statement check", 1);
        if self.search.is_none() {
            let concurrent = matches!(self.arena, Arena::Body(BodyId::Concurrent(_)));
            if let Some(sel) = Selection::of(kind, concurrent) {
                return self.selection(&sel, kind);
            }
        }
        match kind {
            StmtKind::Block { guard, body, .. } => {
                if let Some(g) = guard {
                    self.visit(*g);
                }
                self.list(body);
            }
            StmtKind::ForGenerate {
                region,
                parameter,
                body,
            } => {
                let taken = !parameter.is_some_and(|d| self.null_range(d));
                self.generated(*region, body, taken);
            }
            StmtKind::IfGenerate { alternatives } => {
                let mut open = true;
                for (c, region, body) in alternatives {
                    let v = match c {
                        Some(c) => self.truth(*c),
                        None => Some(true),
                    };
                    self.generated(*region, body, open && v != Some(false));
                    open &= v != Some(true);
                }
            }
            StmtKind::CaseGenerate {
                selector,
                alternatives,
            } => {
                let sel = Selection::new(
                    super::choices::Form::Generate,
                    false,
                    *selector,
                    alternatives.iter().map(|(c, _, _)| c),
                );
                let chosen = if self.fixed(*selector) {
                    let values = self.ev.choice_values(&sel);
                    self.chosen(&sel, &values)
                } else {
                    None
                };
                self.ev.issues.clear();
                for (i, (_, region, body)) in alternatives.iter().enumerate() {
                    self.generated(*region, body, chosen.is_none_or(|c| c == i));
                }
            }
            StmtKind::Process { ast } => {
                if !self.live
                    && let Some(d) = &mut self.search
                {
                    d.processes.insert(*ast);
                }
            }
            _ if self.search.is_some() => {}
            _ => return self.sequential(kind),
        }
        true
    }

    /// The blocks of a generate statement or of one alternative of it.
    fn generated(&mut self, region: RegionId, body: &[StmtId], taken: bool) {
        let live = self.live;
        self.live &= taken;
        if !self.live
            && let Some(d) = &mut self.search
        {
            d.regions.insert(region);
        }
        self.list(body);
        self.live = live;
    }

    /// A statement that is no concurrent statement alone.
    fn sequential(&mut self, kind: &StmtKind) -> bool {
        match kind {
            StmtKind::Wait { on, until, timeout } => {
                for e in on.iter().chain(until).chain(timeout) {
                    self.visit(*e);
                }
                return !on.is_empty() || until.is_some() || timeout.is_some();
            }
            StmtKind::Assert {
                condition,
                report,
                severity,
            } => {
                let holds = self.condition(*condition) == Some(true);
                let live = self.live;
                self.live &= !holds;
                for e in report.iter().chain(severity) {
                    self.visit(*e);
                }
                self.live = live;
            }
            StmtKind::Report { message, severity } => {
                self.visit(*message);
                severity.iter().for_each(|e| self.visit(*e));
            }
            StmtKind::SignalAssign {
                target,
                delay,
                value,
                ..
            } => {
                if let Some(hir::Delay::Inertial { reject: Some(e) }) = delay {
                    self.visit(*e);
                }
                self.visit(*target);
                match value {
                    Waveforms::Simple(w) => self.waveform(*target, w),
                    Waveforms::Conditional(list) => {
                        self.conditionals(list, |s, w| s.waveform(*target, w));
                    }
                    Waveforms::Selected { .. } => {}
                }
            }
            StmtKind::Force { target, value, .. } => {
                self.visit(*target);
                self.values(*target, value, "10.5.2.2");
            }
            StmtKind::Release { target, .. } => self.visit(*target),
            StmtKind::VariableAssign { target, value } => {
                self.visit(*target);
                self.values(*target, value, "10.6.2");
            }
            StmtKind::Call(e) | StmtKind::InstanceOrCall(e) => self.visit(*e),
            StmtKind::If { branches } => {
                let live = self.live;
                let (mut open, mut falls) = (true, false);
                for (c, list) in branches {
                    self.live = live && open;
                    let v = match c {
                        Some(c) => self.condition(*c),
                        None => Some(true),
                    };
                    falls |= self.way(list, v != Some(false)) && open;
                    open &= v != Some(true);
                }
                self.live = live;
                return falls || open;
            }
            StmtKind::Loop { scheme, body } => {
                let taken = match scheme {
                    Scheme::Forever => true,
                    Scheme::While(c) => self.condition(*c) != Some(false),
                    Scheme::For { parameter, .. } => {
                        if let Some(DeclData::Parameter(r)) = self.ev.decl_data(*parameter) {
                            self.visit(r);
                        }
                        !self.null_range(*parameter)
                    }
                };
                // An exit statement may end the loop at any iteration.
                self.way(body, taken);
            }
            StmtKind::Next { condition, .. } | StmtKind::Exit { condition, .. } => {
                return match condition {
                    Some(c) => self.condition(*c) != Some(true),
                    None => false,
                };
            }
            StmtKind::Return(e) => {
                e.iter().for_each(|e| self.visit(*e));
                return false;
            }
            _ => {}
        }
        true
    }

    /// A case statement or a selected assignment.
    fn selection(&mut self, sel: &Selection, kind: &StmtKind) -> bool {
        self.visit(sel.selector);
        let classes = self
            .classes
            .get_or_insert_with(|| Classes::new(self.db, self.project, self.arena));
        let checked = self.ev.check_selection(sel, classes);
        if let Some(l) = checked.as_ref().and_then(|c| c.length)
            && let Some(have) = self.shape(sel.selector, 0).and_then(|s| s.length())
            && have != l as u128
        {
            self.ev.wrong_length(sel, have, l);
        }
        let faults = std::mem::take(&mut self.ev.issues);
        self.out.extend(
            faults
                .into_iter()
                .filter(|i| i.severity == Severity::Error || self.live),
        );
        let chosen = match &checked {
            Some(c) if self.fixed(sel.selector) => self.chosen(sel, &c.values),
            _ => None,
        };
        self.ev.issues.clear();
        let taken = |i: usize| chosen.is_none_or(|c| c == i);
        let live = self.live;
        match kind {
            StmtKind::Case { alternatives, .. } => {
                let mut falls = alternatives.is_empty();
                for (i, (_, list)) in alternatives.iter().enumerate() {
                    falls |= self.way(list, taken(i));
                }
                return falls;
            }
            StmtKind::SignalAssign { target, value, .. } => {
                self.visit(*target);
                if let Waveforms::Selected { alternatives, .. } = value {
                    for (i, (w, _)) in alternatives.iter().enumerate() {
                        self.live = live && taken(i);
                        self.waveform(*target, w);
                    }
                }
            }
            StmtKind::VariableAssign { target, value } | StmtKind::Force { target, value, .. } => {
                self.visit(*target);
                let clause = match kind {
                    StmtKind::Force { .. } => "10.5.2.2",
                    _ => "10.6.2",
                };
                if let Values::Selected { alternatives, .. } = value {
                    for (i, (e, _)) in alternatives.iter().enumerate() {
                        self.live = live && taken(i);
                        self.assigned(*target, *e, clause);
                    }
                }
            }
            _ => {}
        }
        self.live = live;
        true
    }

    /// The alternative the value of the expression of `sel` chooses, where
    /// both it and the choices are known.
    fn chosen(&mut self, sel: &Selection, values: &ChoiceValues) -> Option<usize> {
        if values.stop.is_some() {
            return None;
        }
        let v = self.ev.expr_in(sel.selector, None).ok()?;
        // Over STD_ULOGIC a matching statement compares by `?=`.
        let matching = sel.matching
            && self
                .ev
                .type_of(sel.selector)
                .is_some_and(|t| self.ev.is_ulogic_ty(&t));
        values
            .values
            .iter()
            .find(|(_, _, c)| match c {
                GenChoice::Value(w) if matching => super::choices::matches(&v, w),
                GenChoice::Range(r) if matching => super::choices::matches_in(&v, r),
                GenChoice::Value(w) => ops::equal(&v, w),
                GenChoice::Range(r) => r.contains(&v),
            })
            .map(|(i, _, _)| *i)
            .or(sel.others)
    }

    /// Whether the discrete range of the loop or generate parameter `d` is
    /// known to be null.
    fn null_range(&mut self, d: DeclId) -> bool {
        let arena = match self.arena {
            Arena::Body(BodyId::Concurrent(u)) => Arena::Unit(u),
            a => a,
        };
        // The range of a generate parameter is an expression of the unit.
        let null = |ev: &mut Ev| {
            let Some(DeclData::Parameter(r)) = ev.decl_data(d) else {
                return false;
            };
            matches!(ev.discrete_range(r), Ok(s) if s.range.is_null())
        };
        if arena == self.arena {
            let r = null(&mut self.ev);
            self.ev.issues.clear();
            r
        } else {
            self.ev.in_outer(arena, null).unwrap_or(false)
        }
    }

    fn conditionals<T>(&mut self, list: &[(T, Option<ExprId>)], mut f: impl FnMut(&mut Self, &T)) {
        let live = self.live;
        let mut open = true;
        for (w, c) in list {
            self.live = live && open;
            let v = c.map_or(Some(true), |c| self.condition(c));
            self.live &= v != Some(false);
            f(self, w);
            open &= v != Some(true);
        }
        self.live = live;
    }

    fn waveform(&mut self, target: ExprId, w: &Waveform) {
        if let Waveform::Elements(list) = w {
            for (v, after) in list {
                self.assigned(target, *v, "10.5.2.2");
                after.iter().for_each(|e| self.visit(*e));
            }
        }
    }

    fn values(&mut self, target: ExprId, value: &Values, clause: &'static str) {
        match value {
            Values::Simple(e) => self.assigned(target, *e, clause),
            Values::Conditional(list) => {
                self.conditionals(list, |s, e| s.assigned(target, *e, clause));
            }
            Values::Selected { .. } => {}
        }
    }

    // -----------------------------------------------------------------
    // Values

    /// Whether `e` may have a value that analysis knows: it reads no
    /// signal, variable, parameter or generic.
    fn fixed(&self, e: ExprId) -> bool {
        self.fixed_in(e, 0)
    }

    fn fixed_in(&self, mut e: ExprId, depth: u32) -> bool {
        if depth > DEPTH {
            return false;
        }
        loop {
            let via = self.ev.via_ref(e);
            match self.body.expr(e) {
                Expr::Literal(_) | Expr::Physical { .. } | Expr::Subtype(_) => return true,
                Expr::Paren(x) => e = *x,
                Expr::Qualified { operand, .. } | Expr::Unary { operand, .. } => {
                    if !self.known_operator(via) {
                        return false;
                    }
                    e = *operand;
                }
                Expr::Binary { lhs, rhs, .. } => {
                    if !self.known_operator(via) || !self.fixed_in(*rhs, depth + 1) {
                        return false;
                    }
                    e = *lhs;
                }
                Expr::Range { left, right, .. } => {
                    return self.fixed_in(*left, depth + 1) && self.fixed_in(*right, depth + 1);
                }
                Expr::Selected { prefix, .. } if matches!(via, Some(Via::Element(_))) => {
                    e = *prefix;
                }
                Expr::Name(_) | Expr::Selected { .. } => {
                    return match via {
                        Some(Via::Overload(Overload::Decl(k))) => {
                            matches!(ty::decl_kind(self.db, k), Some(DeclKind::EnumLiteral))
                        }
                        Some(Via::Value) => self.ev.name_ref(e).is_some_and(|k| {
                            matches!(
                                ty::decl_kind(self.db, k),
                                Some(
                                    DeclKind::Constant { .. }
                                        | DeclKind::Alias { .. }
                                        | DeclKind::PhysicalUnit { .. }
                                )
                            )
                        }),
                        Some(Via::Range) => true,
                        _ => false,
                    };
                }
                Expr::Attribute { designator, .. } => {
                    return designator
                        .as_ref()
                        .is_some_and(|d| !OF_SIGNALS.contains(&d.as_str()));
                }
                Expr::Apply { prefix, args } => {
                    let parts = match via {
                        Some(Via::Index | Via::Slice) => true,
                        Some(Via::Attribute(_) | Via::Range) => true,
                        Some(Via::Conversion) => false,
                        Some(Via::Overload(_)) if self.known_operator(via) => false,
                        _ => return false,
                    };
                    let known = args.iter().all(|a| match a.actual {
                        Actual::Expr(x) => self.fixed_in(x, depth + 1),
                        _ => false,
                    });
                    if !known || !parts {
                        return known;
                    }
                    e = *prefix;
                }
                _ => return false,
            }
        }
    }

    /// Whether an operator or call is a predefined operation or one of the
    /// packages of LRM 9.4.2 e.
    fn known_operator(&self, via: Option<&Via>) -> bool {
        match via {
            Some(Via::Overload(Overload::Decl(k))) => crate::infer::static_package(self.db, k),
            _ => true,
        }
    }

    /// The value of the condition `e`, a BOOLEAN.
    fn truth(&mut self, e: ExprId) -> Option<bool> {
        if !self.fixed(e) || !self.boolean(e) {
            return None;
        }
        let v = self.ev.expr_in(e, None).ok()?.int()?;
        Some(v == 1)
    }

    fn boolean(&mut self, e: ExprId) -> bool {
        self.ev
            .type_of(e)
            .is_some_and(|t| self.ev.is(&t, Lang::Boolean))
    }

    /// Search `e` as [`Self::visit`] does, without the operands that a
    /// short-circuit operation does not evaluate (LRM 9.2.2), and give its
    /// value where it is a known BOOLEAN.
    fn condition(&mut self, e: ExprId) -> Option<bool> {
        self.condition_in(e, 0)
    }

    fn condition_in(&mut self, e: ExprId, depth: u32) -> Option<bool> {
        let body = self.body.clone();
        if depth > DEPTH {
            self.search_names(e, depth);
            return None;
        }
        let predefined = matches!(
            self.ev.via_ref(e),
            Some(Via::Overload(Overload::Implicit(..)))
        );
        match body.expr(e) {
            Expr::Paren(x) => self.condition_in(*x, depth + 1),
            Expr::Unary {
                op: UnaryOp::Not,
                operand,
            } if predefined => {
                let v = self.condition_in(*operand, depth + 1);
                if self.boolean(e) { v.map(|v| !v) } else { None }
            }
            Expr::Binary { op, .. } if predefined && short(*op).is_some() && self.boolean(e) => {
                // The operands of a chain of one operator, the first last.
                let op = *op;
                let (stop, negated) = short(op)?;
                let chained = matches!(op, BinaryOp::And | BinaryOp::Or);
                let mut operands = Vec::new();
                let mut at = e;
                while let Expr::Binary { op: o, lhs, rhs } = body.expr(at)
                    && *o == op
                    && (chained || at == e)
                    && matches!(
                        self.ev.via_ref(at),
                        Some(Via::Overload(Overload::Implicit(..)))
                    )
                {
                    operands.push(*rhs);
                    at = *lhs;
                }
                operands.push(at);
                let live = self.live;
                let mut all = true;
                let mut met = false;
                while let Some(x) = operands.pop() {
                    match self.condition_in(x, depth + 1) {
                        Some(v) if v == stop => {
                            met = true;
                            self.live = false;
                        }
                        Some(_) => {}
                        None => all = false,
                    }
                }
                self.live = live;
                if met {
                    Some(stop != negated)
                } else if all {
                    Some(stop == negated)
                } else {
                    None
                }
            }
            _ => {
                self.search_names(e, depth);
                let v = self.truth(e);
                self.collect(None);
                v
            }
        }
    }

    /// Search `e` for names whose evaluation is an error.
    fn visit(&mut self, e: ExprId) {
        self.search_names(e, 0);
    }

    fn search_names(&mut self, e: ExprId, depth: u32) {
        let body = self.body.clone();
        let mut stack = vec![e];
        while let Some(e) = stack.pop() {
            match body.expr(e) {
                Expr::Binary { op, lhs, rhs } => {
                    if depth < DEPTH && short(*op).is_some() && self.boolean(e) {
                        self.condition_in(e, depth + 1);
                    } else {
                        stack.push(*rhs);
                        stack.push(*lhs);
                    }
                }
                Expr::Paren(x) | Expr::Unary { operand: x, .. } => stack.push(*x),
                Expr::Qualified { operand, .. } => stack.push(*operand),
                Expr::Allocator(x) => stack.push(*x),
                Expr::Range { left, right, .. } => stack.extend([*right, *left]),
                Expr::Aggregate(list) => {
                    for el in list {
                        stack.push(el.value);
                    }
                }
                Expr::Selected { prefix, .. } => {
                    if self.part(e) {
                        self.name(&body, e, &mut stack);
                    } else if matches!(self.ev.via_ref(e), Some(Via::Dereference)) {
                        stack.push(*prefix);
                    }
                }
                Expr::Attribute { prefix, .. } => stack.push(*prefix),
                Expr::Apply { prefix, args } => {
                    if self.part(e) {
                        self.name(&body, e, &mut stack);
                        continue;
                    }
                    for a in args {
                        if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                            stack.push(x);
                        }
                    }
                    // The prefix of an attribute with a parameter.
                    if matches!(body.expr(*prefix), Expr::Attribute { .. }) {
                        stack.push(*prefix);
                    }
                }
                _ => {}
            }
        }
    }

    /// Whether `e` is an element, slice or record element of its prefix.
    fn part(&self, e: ExprId) -> bool {
        matches!(
            self.ev.via_ref(e),
            Some(Via::Index | Via::Slice | Via::Element(_))
        )
    }

    /// Check the indexes and slices of the name `e`, and leave its index
    /// expressions and what it is a part of on `stack`.
    fn name(&mut self, body: &Body, e: ExprId, stack: &mut Vec<ExprId>) {
        let mut at = e;
        let (mut known, mut slice, mut slices) = (false, false, false);
        while self.part(at) || matches!(self.ev.via_ref(at), Some(Via::Dereference)) {
            match body.expr(at) {
                Expr::Apply { prefix, args } => {
                    for a in args {
                        if let Actual::Expr(x) = a.actual {
                            stack.push(x);
                            let of = matches!(self.ev.via_ref(at), Some(Via::Slice));
                            slices |= of;
                            if self.fixed(x) {
                                known = true;
                                slice |= of;
                            }
                        }
                    }
                    at = *prefix;
                }
                Expr::Selected { prefix, .. } | Expr::Paren(prefix) => at = *prefix,
                _ => break,
            }
            while let Expr::Paren(x) = body.expr(at) {
                at = *x;
            }
        }
        stack.push(at);
        if known && (self.live || slice) {
            let whole = matches!(self.ev.object_sub(e, true), Ok(Some(_)));
            self.collect(None);
            if whole {
                return;
            }
        }
        if slices {
            self.directions(e);
        }
    }

    /// Check that each slice in the name `e` has the direction of the index
    /// range of its prefix, which the declarations tell where the bounds are
    /// not known (LRM 8.5).
    fn directions(&mut self, e: ExprId) {
        let found = self.ev.slices_against(e);
        self.ev.issues.clear();
        if let Some(open) = &mut self.ev.open {
            open.against = None;
        }
        let word = |d: Dir| match d {
            Dir::To => "ascending",
            Dir::Downto => "descending",
        };
        for (r, have) in found {
            if !self.seen.insert((code::INDEX, r)) {
                continue;
            }
            let (have, want) = (word(have), word(have.reversed()));
            self.ev.report(
                Some(Loc::Expr(r)),
                Fault::new(
                    code::INDEX,
                    format!(
                        "this slice is {have}, but the index range of its prefix is {want} (LRM 8.5)"
                    ),
                ),
                Severity::Error,
            );
        }
        self.out.append(&mut self.ev.issues);
    }

    /// Move the faults the evaluator met to the report: those of an
    /// evaluation, as warnings, when it may happen, and slices that run
    /// against their prefixes, which are errors of the text. `assigned` is the
    /// value of an assignment with the clause that asks it to fit its target.
    fn collect(&mut self, assigned: Option<(ExprId, &'static str)>) {
        if self.ev.issues.is_empty() {
            return;
        }
        let against = self.ev.open.as_mut().and_then(|o| o.against.take());
        for mut i in std::mem::take(&mut self.ev.issues) {
            if i.severity != Severity::Error {
                continue;
            }
            if i.code == code::INDEX && Some(i.expr) == against {
                i.message.push_str(" (LRM 8.5)");
            } else {
                let clause = match i.code {
                    code::INDEX if i.message.starts_with("slice") => "8.5",
                    code::INDEX => "8.4",
                    code::RANGE | code::LENGTH => match assigned {
                        Some((e, clause)) if e == i.expr => clause,
                        _ => "9.2, 9.3",
                    },
                    code::DIVISION | code::OVERFLOW | code::EXPONENT => "9.2, 9.5",
                    code::ATTRIBUTE => "16.2",
                    _ => continue,
                };
                if !self.live {
                    continue;
                }
                i.severity = Severity::Warning;
                i.message
                    .push_str(&format!(": executing this is an error (LRM {clause})"));
            }
            if self.seen.insert((i.code, i.expr)) {
                self.out.push(i);
            }
        }
    }

    // -----------------------------------------------------------------
    // Assignments

    /// Check the value `e` assigned to `target`: it belongs to the subtype
    /// of a scalar target, and has an element for each element of an array
    /// target (LRM 10.5.2.2, 10.6.2).
    fn assigned(&mut self, target: ExprId, e: ExprId, clause: &'static str) {
        self.visit(e);
        if !self.live || matches!(self.body.expr(target), Expr::Aggregate(_)) {
            return;
        }
        let Some(ty) = self.ev.type_of(e) else {
            return;
        };
        if self.fits_any(target, &ty) {
            return;
        }
        let scalar = match self.ev.first_subtype(&ty) {
            Ok(Sub::Scalar(_)) => true,
            Ok(Sub::Array(_) | Sub::Record(_)) => false,
            _ => return,
        };
        if scalar || self.literal(e) {
            if !self.fixed(e) {
                return;
            }
            let hint = self.target(target);
            let v = self.ev.expr_in(e, hint.as_ref());
            if let (Ok(v), Some(sub)) = (v, hint) {
                let _ = self.ev.conform(e, v, &sub);
            }
            self.collect(Some((e, clause)));
            return;
        }
        let Some(have) = self.shape(e, 0) else {
            self.ev.issues.clear();
            return;
        };
        let want = self.target(target);
        self.ev.issues.clear();
        let Some(want) = want else {
            return;
        };
        if let Some((n, m)) = have.misses(&want) {
            self.ev.report(
                Some(Loc::Expr(e)),
                Fault::new(
                    code::LENGTH,
                    format!("value of length {n} does not match the length {m} of the target"),
                ),
                Severity::Error,
            );
            self.collect(Some((e, clause)));
        }
    }

    /// Whether every value of the enumeration type `ty` belongs to the
    /// subtype of `target`, as its declaration writes it, without a range.
    fn fits_any(&self, target: ExprId, ty: &ty::Ty) -> bool {
        let (db, project) = (self.db, self.project);
        if !matches!(
            ty::type_def(db, project, ty).map(|t| t.kind),
            Some(ty::TypeKind::Enumeration { .. })
        ) {
            return false;
        }
        let mut subtype = match (self.body.expr(target), self.ev.via_ref(target)) {
            (Expr::Name(_) | Expr::Selected { .. }, Some(Via::Value)) => {
                let Some(k) = self.ev.name_ref(target) else {
                    return false;
                };
                match ty::decl_type(db, project, k) {
                    DeclTy::Object(s) => s,
                    _ => return false,
                }
            }
            (Expr::Apply { prefix, .. }, Some(Via::Index)) => {
                let array = self.ev.type_of(*prefix);
                match array
                    .and_then(|t| ty::type_def(db, project, &t))
                    .map(|t| t.kind)
                {
                    Some(ty::TypeKind::Array { element, .. }) => element,
                    _ => return false,
                }
            }
            _ => return false,
        };
        for _ in 0..ALIASES {
            if subtype.constraint.is_some() {
                return false;
            }
            let Some(m) = subtype.mark else {
                return false;
            };
            match ty::decl_type(db, project, &m) {
                DeclTy::Type(_) => return true,
                DeclTy::Subtype(s) => subtype = s,
                _ => return false,
            }
        }
        false
    }

    /// The subtype of the target of an assignment; what evaluating its name
    /// meets is reported where the name is searched.
    fn target(&mut self, target: ExprId) -> Option<Sub> {
        let s = self.ev.object_sub(target, false).ok().flatten();
        self.ev.issues.clear();
        s
    }

    /// Whether the composite expression `e` is a literal, whose value is
    /// compared whole.
    fn literal(&self, mut e: ExprId) -> bool {
        while let Expr::Paren(x) = self.body.expr(e) {
            e = *x;
        }
        matches!(self.body.expr(e), Expr::Literal(_))
    }

    /// What is known of the shape of the value of the composite expression
    /// `e`.
    fn shape(&mut self, mut e: ExprId, depth: u32) -> Option<Shape> {
        if depth > DEPTH {
            return None;
        }
        let body = self.body.clone();
        while let Expr::Paren(x) = body.expr(e) {
            e = *x;
        }
        let implicit = matches!(
            self.ev.via_ref(e),
            Some(Via::Overload(Overload::Implicit(..)))
        );
        match body.expr(e) {
            Expr::Literal(Literal::String(s) | Literal::BitString(s)) => {
                Some(Shape::Length(s.chars().count() as u128))
            }
            Expr::Name(_) | Expr::Selected { .. } | Expr::Apply { .. }
                if self.part(e) || matches!(self.ev.via_ref(e), Some(Via::Value)) =>
            {
                let s = self.ev.object_sub(e, true).ok().flatten()?;
                Some(Shape::Sub(s))
            }
            // A call of a function of LRM 9.4.2 e.
            Expr::Apply { .. }
                if matches!(self.ev.via_ref(e), Some(Via::Overload(Overload::Decl(_))))
                    && self.fixed(e) =>
            {
                match self.ev.expr_in(e, None).ok()? {
                    Value::Array(a) => Some(Shape::Length(a.len() as u128)),
                    _ => None,
                }
            }
            Expr::Qualified { mark, operand } => match self.ev.indication(*mark).ok()? {
                Sub::Array(a) if a.bounds.is_none() => self.shape(*operand, depth + 1),
                s => Some(Shape::Sub(s)),
            },
            Expr::Apply { prefix, args } if matches!(self.ev.via_ref(e), Some(Via::Conversion)) => {
                match self.ev.indication(*prefix).ok()? {
                    Sub::Array(a) if a.bounds.is_none() => match args.as_slice() {
                        [a] => match a.actual {
                            Actual::Expr(x) => {
                                self.shape(x, depth + 1)?.length().map(Shape::Length)
                            }
                            _ => None,
                        },
                        _ => None,
                    },
                    s => Some(Shape::Sub(s)),
                }
            }
            Expr::Unary {
                op: UnaryOp::Not,
                operand,
            } if implicit => self.shape(*operand, depth + 1)?.length().map(Shape::Length),
            Expr::Binary { op, lhs, rhs } if implicit => match op {
                BinaryOp::Concat => {
                    let ty = self.ev.type_of(e)?;
                    let mut n = 0u128;
                    let mut at = e;
                    loop {
                        while let Expr::Paren(x) = body.expr(at) {
                            at = *x;
                        }
                        match body.expr(at) {
                            Expr::Binary {
                                op: BinaryOp::Concat,
                                lhs,
                                rhs,
                            } if matches!(
                                self.ev.via_ref(at),
                                Some(Via::Overload(Overload::Implicit(..)))
                            ) && self.ev.type_of(at).as_ref() == Some(&ty) =>
                            {
                                n = n.checked_add(self.operand_length(*rhs, &ty, depth)?)?;
                                at = *lhs;
                            }
                            _ => {
                                n = n.checked_add(self.operand_length(at, &ty, depth)?)?;
                                break;
                            }
                        }
                    }
                    Some(Shape::Length(n))
                }
                BinaryOp::And
                | BinaryOp::Or
                | BinaryOp::Nand
                | BinaryOp::Nor
                | BinaryOp::Xor
                | BinaryOp::Xnor => {
                    // One operand may be a scalar applied to each element.
                    let ty = self.ev.type_of(e)?;
                    let x = if self.ev.type_of(*lhs).as_ref() == Some(&ty) {
                        *lhs
                    } else {
                        *rhs
                    };
                    self.shape(x, depth + 1)?.length().map(Shape::Length)
                }
                BinaryOp::Sll
                | BinaryOp::Srl
                | BinaryOp::Sla
                | BinaryOp::Sra
                | BinaryOp::Rol
                | BinaryOp::Ror => self.shape(*lhs, depth + 1)?.length().map(Shape::Length),
                _ => None,
            },
            _ => None,
        }
    }

    /// The number of elements the operand `x` of a concatenation of type
    /// `ty` gives (LRM 9.2.5).
    fn operand_length(&mut self, x: ExprId, ty: &ty::Ty, depth: u32) -> Option<u128> {
        if self.ev.type_of(x)? == *ty {
            self.shape(x, depth + 1)?.length()
        } else {
            Some(1)
        }
    }
}

/// The value that decides a short-circuit operation, and whether the
/// result is the opposite of it (LRM 9.2.2).
fn short(op: BinaryOp) -> Option<(bool, bool)> {
    Some(match op {
        BinaryOp::And => (false, false),
        BinaryOp::Nand => (false, true),
        BinaryOp::Or => (true, false),
        BinaryOp::Nor => (true, true),
        _ => return None,
    })
}

/// What is known of the shape of a composite value.
enum Shape {
    Sub(Sub),
    /// The number of elements of a one-dimensional array.
    Length(u128),
}

impl Shape {
    fn length(&self) -> Option<u128> {
        match self {
            Shape::Length(n) => Some(*n),
            Shape::Sub(Sub::Array(a)) => match a.bounds.as_deref() {
                Some([b]) => Some(b.len()),
                _ => None,
            },
            Shape::Sub(_) => None,
        }
    }

    /// The lengths of the first array of this shape and of `want` that have
    /// no matching elements.
    fn misses(&self, want: &Sub) -> Option<(u128, u128)> {
        match self {
            Shape::Length(n) => match want {
                Sub::Array(a) => match a.bounds.as_deref() {
                    Some([b]) if b.len() != *n => Some((*n, b.len())),
                    _ => None,
                },
                _ => None,
            },
            Shape::Sub(have) => misses(have, want, 0, &mut Pairs::default()),
        }
    }
}

fn misses(have: &Sub, want: &Sub, depth: u32, met: &mut Pairs) -> Option<(u128, u128)> {
    if depth > DEPTH || !met.first(have, want) {
        return None;
    }
    match (have, want) {
        (Sub::Array(h), Sub::Array(w)) => {
            let (Some(a), Some(b)) = (&h.bounds, &w.bounds) else {
                return None;
            };
            if let Some((a, b)) = a.iter().zip(b).find(|(a, b)| a.len() != b.len()) {
                return Some((a.len(), b.len()));
            }
            // No element, no element that does not match.
            if a.iter().any(|b| b.len() == 0) {
                return None;
            }
            misses(&h.element, &w.element, depth + 1, met)
        }
        (Sub::Record(h), Sub::Record(w)) if h.fields.len() == w.fields.len() => h
            .fields
            .iter()
            .zip(&w.fields)
            .find_map(|((_, a), (_, b))| misses(a, b, depth + 1, met)),
        _ => None,
    }
}
