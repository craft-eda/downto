//! The order in which arenas and package instances are evaluated when their
//! evaluations nest.
//!
//! Evaluating the declarations of an arena reads the values of other
//! arenas, and a function call it interprets may read those of the arena
//! of the called body: each read evaluates that arena first, inside the
//! evaluation that reads it. A chain of such reads, as package bodies whose
//! functions call the functions of the next, would nest one evaluation per
//! arena on the native stack. Once evaluations nest [`DEEP`] arenas, the
//! next arena is prepared: the arenas its names and the bodies of the
//! subprograms it names can read are evaluated first, deepest first, with a
//! stack of their own, so that each later read finds its arena evaluated.
//! Arenas on a cycle of such reads, or that can reach an arena being
//! evaluated or the arena prepared, keep the order of the reads, so that
//! what they read on the cycle is what it was.
//!
//! The evaluation of an instance of a generic package counts as one too: that
//! of its generics, whose actuals may name constants of other instances, and
//! that of its declarations, which may read the instances declared in its
//! package, each seen through it (LRM 4.9).

use std::cell::RefCell;

use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project};
use crate::hir::{self, Actual as HirActual, BodyId, DeclData, DeclId, DeclKind, ExprId};
use crate::resolve::{Arena, Container, DeclKey, Instance};
use crate::ty::{self, Uninstantiated};
use std::sync::Arc;

/// What is evaluated as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Step {
    /// The declarations of an arena.
    Arena(Arena),
    /// The generics of an instance.
    Info(Container),
    /// The declarations of an instance in an arena of its package.
    Values(Container, Arena),
    /// The instances an instance holds.
    Held(Container),
}

/// How many evaluations deep the next one is prepared first.
const DEEP: usize = 8;

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

#[derive(Default)]
struct State {
    /// The database and revision `seen` holds steps for.
    tag: (u64, Option<salsa::Revision>),
    /// The steps evaluated, or walked by a preparation, in that revision,
    /// each with whether it is evaluated.
    seen: FastMap<Step, bool>,
    /// The steps being evaluated on this thread, outermost first.
    active: Vec<Step>,
}

fn tag(db: &dyn Db) -> (u64, Option<salsa::Revision>) {
    (db.identity(), Some(salsa::plumbing::current_revision(db)))
}

fn with<T>(db: &dyn Db, f: impl FnOnce(&mut FastMap<Step, bool>) -> T) -> T {
    let t = tag(db);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.tag != t {
            s.tag = t;
            s.seen.clear();
        }
        f(&mut s.seen)
    })
}

/// Marks a step as being evaluated until dropped.
pub(super) struct Active;

impl Active {
    pub(super) fn enter(step: Step) -> Self {
        STATE.with(|s| s.borrow_mut().active.push(step));
        Active
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        STATE.with(|s| {
            s.borrow_mut().active.pop();
        });
    }
}

/// Note that `step` is evaluated in this revision.
pub(super) fn evaluated(db: &dyn Db, step: Step) {
    with(db, |seen| {
        seen.insert(step, true);
    });
}

/// Before `step` is evaluated: when evaluations nest deep already and it is
/// not evaluated yet, evaluate first what it can read.
pub(super) fn before(db: &dyn Db, project: Project, step: impl FnOnce() -> Step) {
    if STATE.with(|s| s.borrow().active.len() < DEEP) {
        return;
    }
    let step = step();
    if !with(db, |seen| seen.contains_key(&step)) {
        prepare(db, project, step);
    }
}

/// Whether an arena is evaluated as a whole: a subprogram body is only
/// interpreted, by calls.
fn evaluated_whole(step: &Step) -> bool {
    !matches!(step, Step::Arena(Arena::Body(BodyId::Subprogram(..))))
}

fn bundled(db: &dyn Db, arena: Arena) -> bool {
    let (file, _, _) = crate::infer::split(arena);
    matches!(file.origin(db), crate::db::Origin::Bundled(_))
}

/// What evaluating `step` can read. For the declarations of an instance of a
/// library package that depends on the values the package itself has, which
/// are read first: once those are evaluated, with `late`, the rest is known.
fn reads(db: &dyn Db, project: Project, step: &Step, late: bool) -> Vec<Step> {
    db.note_steps("eval arena order read", 1);
    let mut r = Reads {
        db,
        project,
        out: Vec::new(),
        keys: FastSet::default(),
    };
    match step {
        Step::Values(c, a) if late => {
            r.values(c, *a);
        }
        Step::Arena(a) => r.arena(*a),
        Step::Info(c) => {
            r.info(c);
        }
        Step::Values(c, a) => {
            // Its declarations that wait for no generic keep the values the
            // arena has.
            r.out.push(Step::Info(c.clone()));
            if r.shape(c).is_some_and(|s| library(&s)) {
                r.out.push(Step::Arena(*a));
            }
        }
        Step::Held(c) => r.held(c),
    }
    let mut once = FastSet::default();
    r.out.retain(|x| {
        let arena = match x {
            Step::Arena(a) | Step::Values(_, a) => Some(*a),
            Step::Info(_) | Step::Held(_) => None,
        };
        x != step && once.insert(x.clone()) && arena.is_none_or(|a| !bundled(db, a))
    });
    r.out
}

/// Whether an instance of `shape` is one of a library package, whose arenas
/// are evaluated apart from it.
fn library(shape: &ty::Shape) -> bool {
    shape.prefix.is_empty() && shape.subprogram.is_none()
}

struct Reads<'a> {
    db: &'a dyn Db,
    project: Project,
    out: Vec<Step>,
    keys: FastSet<DeclKey>,
}

impl Reads<'_> {
    /// The arenas of the declarations the names of `arena` denote, the
    /// package bodies with the full declarations of deferred constants it
    /// names (LRM 4.8), the bodies of the subprograms it names, and the
    /// instances whose declarations it names. What an uninstantiated
    /// package reads of an instance declared in it waits for its generics:
    /// it is what the package of that instance has.
    fn arena(&mut self, arena: Arena) {
        let (file, ast, key) = crate::infer::split(arena);
        let names = super::arena_names_query(self.db, self.project, file, ast, key);
        let uninstantiated = matches!(arena, Arena::Unit(u)
            if super::packages::generic_unit(self.db, self.project, u));
        for k in names.decls() {
            let Some(i) = &k.instance else {
                self.plain(k, arena);
                continue;
            };
            let waits = uninstantiated
                && matches!(&i.container, Container::Decl(q)
                    if q.instance.is_none() && q.arena == arena);
            if waits {
                // The values of its package that wait for no generic.
                self.out.push(Step::Info(i.container.clone()));
                if let Some(s) = self.shape(&i.container) {
                    self.out.push(Step::Arena(s.spec));
                }
            } else {
                self.instance(&i.container);
            }
        }
    }

    /// What naming `k`, seen through no instance, in `arena` reads.
    fn plain(&mut self, k: &DeclKey, arena: Arena) {
        if !self.keys.insert(k.clone()) {
            return;
        }
        let p = &k.which.profile;
        if p.starts_with("function(") || p.starts_with("procedure(") {
            if let Some(b) = crate::ir::subprogram_body_query(self.db, self.project, k.clone()) {
                self.out.push(Step::Arena(Arena::Body(b)));
            }
            return;
        }
        if k.arena == arena {
            return;
        }
        self.out.push(Step::Arena(k.arena));
        if let Some((body, _)) = super::deferred_full_query(self.db, self.project, k.clone()) {
            self.out.push(Step::Arena(body));
        }
    }

    /// The declarations of the instance `c`, where it is known.
    fn instance(&mut self, c: &Container) {
        if let Container::Decl(k) = c
            && !matches!(ty::decl_kind(self.db, k), Some(DeclKind::PackageInstance))
        {
            return;
        }
        if let Some(s) = self.shape(c) {
            self.out.push(Step::Values(c.clone(), s.spec));
        }
    }

    fn shape(&self, c: &Container) -> Option<ty::Shape> {
        let types = ty::instance_types(self.db, self.project, c.clone());
        ty::shape(self.db, self.project, c, types.of.as_ref()?)
    }

    /// The generics of the instance `c`: the names in its generic map, and
    /// in the declarations of its arena they read, which are evaluated
    /// with them.
    fn info(&mut self, c: &Container) -> Option<()> {
        let types = ty::instance_types(self.db, self.project, c.clone());
        if let Some(Uninstantiated::Package(Container::Decl(p)) | Uninstantiated::Subprogram(p)) =
            &types.of
            && let Some(i) = &p.instance
        {
            self.out.push(Step::Info(i.container.clone()));
        }
        let outer = match c {
            Container::Decl(k) => k.instance.as_ref().map(|i| i.container.clone()),
            Container::Unit(_) => None,
        };
        if let Some(o) = &outer {
            self.out.push(Step::Info(o.clone()));
        }
        let (arena, _, map) = ty::generic_map(self.db, c)?;
        let roots = map
            .iter()
            .filter_map(|a| match a.actual {
                HirActual::Expr(x) => Some(x),
                _ => None,
            })
            .collect();
        self.trees(arena, roots, outer.as_ref(), true)
    }

    /// The declarations of `arena`, the declaration or the body of the
    /// package of the instance `c`.
    fn values(&mut self, c: &Container, arena: Arena) -> Option<()> {
        let shape = self.shape(c)?;
        let (file, ast, key) = crate::infer::split(arena);
        let step = Step::Arena(arena);
        let base = (library(&shape) && with(self.db, |seen| seen.get(&step) == Some(&true)))
            .then(|| super::arena_values_query(self.db, self.project, file, ast, key));
        let kept = |i: usize| {
            let v = base.as_ref().and_then(|b| b.decls.get(i));
            v.is_some_and(|v| !super::instance::of_instance(v))
        };
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let nested = super::instance::InNested::new(self.db, self.project, arena, &shape);
        let data = Data::of(self.db, arena);
        let mut roots = Vec::new();
        for i in 0..data.len() {
            let d = DeclId(i as u32);
            if !kept(i) && !nested.has(i) && table.key(d).is_some_and(|k| shape.inside(k)) {
                data.roots(d, &mut roots);
            }
        }
        self.trees(arena, roots, Some(c), false)
    }

    /// The declarations of the instance `c`: those of the instances it holds
    /// are evaluated in turn.
    fn held(&mut self, c: &Container) {
        let Some(shape) = self.shape(c) else { return };
        for a in std::iter::once(shape.spec).chain(shape.body) {
            self.out.push(Step::Values(c.clone(), a));
        }
    }

    /// The names in the expressions `roots` of `arena`, seen through the
    /// instance `c`; with `follow`, also in the declarations of the arena
    /// they name.
    fn trees(
        &mut self,
        arena: Arena,
        mut roots: Vec<ExprId>,
        c: Option<&Container>,
        follow: bool,
    ) -> Option<()> {
        let (file, ast, key) = crate::infer::split(arena);
        let names = super::arena_names_query(self.db, self.project, file, ast, key);
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let data = Data::of(self.db, arena);
        let mut followed: FastSet<DeclId> = FastSet::default();
        while !roots.is_empty() {
            let tree = hir::expr_trees(|e| data.expr(e), std::mem::take(&mut roots));
            for e in tree {
                let Some(k) = names.decl(e) else { continue };
                if let Some(i) = &k.instance {
                    let seen = match c {
                        Some(c) => self.view(&i.container, c),
                        None => Some(i.container.clone()),
                    };
                    if let Some(x) = seen {
                        self.instance(&x);
                    }
                    continue;
                }
                self.plain(k, arena);
                if follow
                    && k.arena == arena
                    && let Some(d) = table.find(k)
                    && followed.insert(d)
                {
                    data.roots(d, &mut roots);
                }
            }
        }
        Some(())
    }

    /// The package `x`, named in the package of the instance `c`, as that
    /// instance sees it: an instance the package declares is seen through
    /// `c`, and a generic package is its actual (LRM 4.9, 6.5.5). None for an
    /// instance that leads back to the package it is declared in, which has
    /// no values.
    fn view(&self, x: &Container, c: &Container) -> Option<Container> {
        let Container::Decl(k) = x else {
            return Some(x.clone());
        };
        if let Some(j) = &k.instance {
            let outer = self.view(&j.container, c)?;
            return Some(if outer == j.container {
                x.clone()
            } else {
                Container::Decl(DeclKey {
                    instance: Some(Arc::new(Instance::new(outer, j.depth))),
                    ..k.clone()
                })
            });
        }
        let mut at = Some(c);
        while let Some(s) = at {
            let types = ty::instance_types(self.db, self.project, s.clone());
            let of = types.of.as_ref()?;
            let shape = ty::shape(self.db, self.project, s, of)?;
            if shape.inside(k) {
                if let Some(ty::Actual::Package(p)) = types.actual(k) {
                    return Some(p.clone());
                }
                let of_x = ty::instance_types(self.db, self.project, x.clone());
                if let (Uninstantiated::Package(around), Some(Uninstantiated::Package(p))) =
                    (of, &of_x.of)
                    && super::instance::leads_to(self.db, self.project, p, around).is_some()
                {
                    return None;
                }
                return Some(Container::Decl(DeclKey {
                    instance: Some(shape.inst.clone()),
                    ..k.clone()
                }));
            }
            at = match s {
                Container::Decl(k) => k.instance.as_ref().map(|i| &i.container),
                Container::Unit(_) => None,
            };
        }
        Some(x.clone())
    }
}

/// The expressions and declarations of an arena.
pub(super) enum Data {
    Unit(Arc<hir::DeclExprs>, Arc<hir::ItemTree>),
    Body(Arc<hir::Body>),
}

impl Data {
    pub(super) fn of(db: &dyn Db, arena: Arena) -> Self {
        match arena {
            Arena::Unit(u) => Data::Unit(hir::decl_exprs(db, u), hir::item_tree(db, u)),
            Arena::Body(b) => Data::Body(hir::body(db, b)),
        }
    }

    fn len(&self) -> usize {
        match self {
            Data::Unit(x, _) => x.decls.len(),
            Data::Body(b) => b.decl_data.len(),
        }
    }

    pub(super) fn expr(&self, e: ExprId) -> hir::Expr {
        let list = match self {
            Data::Unit(x, _) => &x.exprs,
            Data::Body(b) => &b.exprs,
        };
        list.get(e.0 as usize)
            .cloned()
            .unwrap_or(hir::Expr::Missing)
    }

    /// The expressions the value or subtype of the declaration `d` is
    /// computed from.
    pub(super) fn roots(&self, d: DeclId, out: &mut Vec<ExprId>) {
        let list = match self {
            Data::Unit(x, _) => &x.decls,
            Data::Body(b) => &b.decl_data,
        };
        let tree = match self {
            Data::Unit(_, tree) => tree,
            Data::Body(b) => &b.locals,
        };
        match list.get(d.0 as usize) {
            Some(DeclData::Object { subtype, init }) => {
                out.push(*subtype);
                out.extend(*init);
            }
            Some(DeclData::Subtype(e) | DeclData::Unit(e)) => out.push(*e),
            Some(DeclData::Alias {
                subtype, target, ..
            }) => {
                out.extend(*subtype);
                out.push(*target);
            }
            Some(DeclData::Type(def)) => match def {
                hir::TypeDef::Range(e) | hir::TypeDef::Physical(e) | hir::TypeDef::Access(e) => {
                    out.push(*e);
                }
                hir::TypeDef::Array { indices, element } => {
                    out.extend(indices.iter().map(|i| match i {
                        hir::Index::Unbounded(e) | hir::Index::Constrained(e) => *e,
                    }));
                    out.push(*element);
                }
                // The subtypes of the elements.
                hir::TypeDef::Record => {
                    let region = tree.decl(d).region.map(|r| tree.region(r));
                    for e in region.iter().flat_map(|r| &r.entries) {
                        if let hir::EntryKind::Decl(f) = e.kind
                            && let Some(DeclData::Object { subtype, .. }) = list.get(f.0 as usize)
                        {
                            out.push(*subtype);
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
}

/// A node [`prepare`] has not entered.
const NEW: usize = usize::MAX;

/// A step [`prepare`] meets.
struct Node {
    step: Step,
    /// The steps it reads.
    edges: Vec<usize>,
    next: usize,
    /// Whether what it reads late, if anything, is among the edges.
    late: bool,
    index: usize,
    low: usize,
    on_stack: bool,
    /// The component, once it is complete.
    comp: Option<usize>,
}

impl Node {
    fn new(step: Step) -> Self {
        Self {
            late: !matches!(step, Step::Values(..)),
            step,
            edges: Vec::new(),
            next: 0,
            index: NEW,
            low: NEW,
            on_stack: false,
            comp: None,
        }
    }
}

/// Add edges from the node `v` to the steps `found`, but to those evaluated or
/// walked before.
fn link(
    db: &dyn Db,
    nodes: &mut Vec<Node>,
    at: &mut FastMap<Step, usize>,
    v: usize,
    found: Vec<Step>,
) {
    for a in found {
        let w = match at.get(&a) {
            Some(&w) => w,
            None if with(db, |seen| seen.contains_key(&a)) => continue,
            None => {
                let w = nodes.len();
                nodes.push(Node::new(a.clone()));
                at.insert(a, w);
                w
            }
        };
        nodes[v].edges.push(w);
    }
}

/// Evaluate what `root` can read, transitively, that is not on a cycle with
/// `root` or a step being evaluated, deepest first. The
/// strongly connected components of the reads are found with an explicit
/// stack (Tarjan), each after those it reads.
fn prepare(db: &dyn Db, project: Project, root: Step) {
    let active: FastSet<Step> = STATE.with(|s| s.borrow().active.iter().cloned().collect());
    let mut nodes = vec![Node::new(root.clone())];
    let mut at: FastMap<Step, usize> = FastMap::default();
    at.insert(root.clone(), 0);
    // Whether each complete component keeps the order of the reads.
    let mut tainted: Vec<bool> = Vec::new();
    let mut order: Vec<usize> = Vec::new();
    let mut call: Vec<usize> = Vec::new();
    let mut counter = 0;
    let mut todo = vec![0];
    while let Some(v) = todo.pop() {
        // Enter `v`: number it and list its reads.
        nodes[v].index = counter;
        nodes[v].low = counter;
        counter += 1;
        nodes[v].on_stack = true;
        order.push(v);
        call.push(v);
        let found = reads(db, project, &nodes[v].step, false);
        link(db, &mut nodes, &mut at, v, found);
        while let Some(&v) = call.last() {
            let k = nodes[v].next;
            if let Some(&w) = nodes[v].edges.get(k) {
                nodes[v].next += 1;
                if nodes[w].index == NEW {
                    todo.push(w);
                    break;
                }
                if nodes[w].on_stack {
                    nodes[v].low = nodes[v].low.min(nodes[w].index);
                }
                continue;
            }
            if !nodes[v].late {
                nodes[v].late = true;
                let found = reads(db, project, &nodes[v].step, true);
                link(db, &mut nodes, &mut at, v, found);
                continue;
            }
            call.pop();
            if let Some(&u) = call.last() {
                nodes[u].low = nodes[u].low.min(nodes[v].low);
            }
            if nodes[v].low != nodes[v].index {
                continue;
            }
            // `v` closes a component: the nodes above it on `order`.
            let c = tainted.len();
            let mut members = Vec::new();
            while let Some(w) = order.pop() {
                nodes[w].on_stack = false;
                nodes[w].comp = Some(c);
                members.push(w);
                if w == v {
                    break;
                }
            }
            let whole = members
                .iter()
                .filter(|&&w| evaluated_whole(&nodes[w].step))
                .count();
            let bad = whole > 1
                || members.iter().any(|&w| {
                    let a = &nodes[w].step;
                    *a == root
                        || active.contains(a)
                        || nodes[w]
                            .edges
                            .iter()
                            .any(|&x| nodes[x].comp.is_some_and(|d| d != c && tainted[d]))
                });
            tainted.push(bad);
            with(db, |seen| {
                for &w in &members {
                    seen.entry(nodes[w].step.clone()).or_insert(false);
                }
            });
            if bad {
                continue;
            }
            // Evaluate the component now, after those it reads.
            for &w in &members {
                let step = nodes[w].step.clone();
                if !evaluated_whole(&step) {
                    continue;
                }
                match step {
                    Step::Arena(a) => {
                        let (file, ast, key) = crate::infer::split(a);
                        let _ = super::arena_values_query(db, project, file, ast, key);
                    }
                    Step::Info(c) => {
                        let _ = super::instance_info_query(db, project, c);
                    }
                    Step::Values(c, a) => {
                        let _ = super::instance_values_query(db, project, c, a);
                    }
                    Step::Held(c) => {
                        let _ = super::held_query(db, project, c);
                    }
                }
            }
        }
    }
}
