//! The order in which arenas are evaluated when their evaluations nest.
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

use std::cell::RefCell;

use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project};
use crate::hir::BodyId;
use crate::resolve::Arena;

/// How many arena evaluations deep the next one is prepared first.
const DEEP: usize = 8;

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

#[derive(Default)]
struct State {
    /// The database and revision `seen` holds arenas for.
    tag: (u64, Option<salsa::Revision>),
    /// Arenas evaluated, or walked by a preparation, in that revision.
    seen: FastSet<Arena>,
    /// The arenas being evaluated on this thread, outermost first.
    active: Vec<Arena>,
}

fn tag(db: &dyn Db) -> (u64, Option<salsa::Revision>) {
    (db.identity(), Some(salsa::plumbing::current_revision(db)))
}

fn with<T>(db: &dyn Db, f: impl FnOnce(&mut FastSet<Arena>, &[Arena]) -> T) -> T {
    let t = tag(db);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.tag != t {
            s.tag = t;
            s.seen.clear();
        }
        let State { seen, active, .. } = &mut *s;
        f(seen, active)
    })
}

/// Marks an arena as being evaluated until dropped.
pub(super) struct Active;

impl Active {
    pub(super) fn enter(arena: Arena) -> Self {
        STATE.with(|s| s.borrow_mut().active.push(arena));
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

/// Note that `arena` is evaluated in this revision.
pub(super) fn evaluated(db: &dyn Db, arena: Arena) {
    with(db, |seen, _| {
        seen.insert(arena);
    });
}

/// Before `arena` is evaluated: when evaluations nest deep already and the
/// arena is not evaluated yet, evaluate first the arenas it can read.
pub(super) fn before(db: &dyn Db, project: Project, arena: Arena) {
    let deep = STATE.with(|s| s.borrow().active.len() >= DEEP);
    if deep && !with(db, |seen, _| seen.contains(&arena)) {
        prepare(db, project, arena);
    }
}

/// Whether an arena is evaluated as a whole: a subprogram body is only
/// interpreted, by calls.
fn evaluated_whole(arena: Arena) -> bool {
    !matches!(arena, Arena::Body(BodyId::Subprogram(..)))
}

fn bundled(db: &dyn Db, arena: Arena) -> bool {
    let (file, _, _) = crate::infer::split(arena);
    matches!(file.origin(db), crate::db::Origin::Bundled(_))
}

/// The arenas evaluating `arena`, or interpreting a call of a subprogram
/// whose body it is, can read: those of the declarations its names denote,
/// the package bodies with the full declarations of deferred constants it
/// names (LRM 4.8), and the bodies of the subprograms it names.
fn reads(db: &dyn Db, project: Project, arena: Arena) -> Vec<Arena> {
    db.note_steps("eval arena order read", 1);
    let (file, ast, key) = crate::infer::split(arena);
    let names = super::arena_names_query(db, project, file, ast, key);
    let mut out: Vec<Arena> = Vec::new();
    let mut keys: FastSet<&crate::resolve::DeclKey> = FastSet::default();
    for k in names.decls() {
        if k.instance.is_some() || !keys.insert(k) {
            continue;
        }
        let p = &k.which.profile;
        if p.starts_with("function(") || p.starts_with("procedure(") {
            if let Some(b) = crate::ir::subprogram_body_query(db, project, k.clone()) {
                out.push(Arena::Body(b));
            }
            continue;
        }
        if k.arena == arena {
            continue;
        }
        out.push(k.arena);
        if let Some((body, _)) = super::deferred_full_query(db, project, k.clone()) {
            out.push(body);
        }
    }
    let mut once = FastSet::default();
    out.retain(|&a| a != arena && once.insert(a) && !bundled(db, a));
    out
}

/// Evaluate the arenas `root` can read, transitively, that are not on a
/// cycle with `root` or an arena being evaluated, deepest first. The
/// strongly connected components of the reads are found with an explicit
/// stack (Tarjan), each after those it reads.
fn prepare(db: &dyn Db, project: Project, root: Arena) {
    const NEW: usize = usize::MAX;
    struct Node {
        arena: Arena,
        edges: Vec<usize>,
        next: usize,
        index: usize,
        low: usize,
        on_stack: bool,
        /// The component, once it is complete.
        comp: Option<usize>,
    }
    let active: FastSet<Arena> = STATE.with(|s| s.borrow().active.iter().copied().collect());
    let mut nodes: Vec<Node> = vec![Node {
        arena: root,
        edges: Vec::new(),
        next: 0,
        index: NEW,
        low: NEW,
        on_stack: false,
        comp: None,
    }];
    let mut at: FastMap<Arena, usize> = FastMap::default();
    at.insert(root, 0);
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
        let mut edges = Vec::new();
        for a in reads(db, project, nodes[v].arena) {
            if let Some(&w) = at.get(&a) {
                edges.push(w);
            } else if !with(db, |seen, _| seen.contains(&a)) {
                let w = nodes.len();
                nodes.push(Node {
                    arena: a,
                    edges: Vec::new(),
                    next: 0,
                    index: NEW,
                    low: NEW,
                    on_stack: false,
                    comp: None,
                });
                at.insert(a, w);
                edges.push(w);
            }
        }
        nodes[v].edges = edges;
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
                .filter(|&&w| evaluated_whole(nodes[w].arena))
                .count();
            let bad = whole > 1
                || members.iter().any(|&w| {
                    let a = nodes[w].arena;
                    a == root
                        || active.contains(&a)
                        || nodes[w]
                            .edges
                            .iter()
                            .any(|&x| nodes[x].comp.is_some_and(|d| d != c && tainted[d]))
                });
            tainted.push(bad);
            with(db, |seen, _| {
                for &w in &members {
                    seen.insert(nodes[w].arena);
                }
            });
            if bad {
                continue;
            }
            // Evaluate the component now, after those it reads.
            for &w in &members {
                let a = nodes[w].arena;
                if evaluated_whole(a) {
                    let (file, ast, key) = crate::infer::split(a);
                    let _ = super::arena_values_query(db, project, file, ast, key);
                }
            }
        }
    }
}
