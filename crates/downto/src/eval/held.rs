//! The instances that a package instance holds: those its package and
//! package body declare, those declared in theirs, and so on. The
//! elaboration of the instance elaborates them all (LRM 1076-2008
//! 14.4.2.9).
//!
//! Packages that each declare two instances of the next hold a number of
//! instances exponential in the number of packages. Instances of one package
//! whose generics have the same values have the same declarations, with the
//! same values, failures and instances in them, so the walk here follows one
//! of them: its work grows with the number of different instances, of which
//! it follows at most [`MAX_HELD`].
use super::instance::{InNested, InstanceInfo, instance_info, instance_values, instances_in};
use super::ops::code;
use super::order::{self, Step};
use super::packages::waits;
use super::{DeclVal, Issue, Severity};
use crate::base::FastMap;
use crate::db::{Db, Project};
use crate::hir::{DeclId, ExprId};
use crate::resolve::{Arena, Container, DeclKey};
use crate::ty::{Overload, Shape};
use std::sync::Arc;

/// How many different instances the walk follows in one that no other
/// instance holds.
pub(crate) const MAX_HELD: usize = 1 << 14;

/// How many instances, equal ones each, elaboration elaborates with one that
/// waits for the hierarchy: it gives each its own values.
pub(crate) const MAX_ELABORATED: usize = 1 << 16;

/// What static evaluation leaves to the elaboration of an instance and of
/// those it holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Left {
    /// Whether a generic or a declaration waits for a value.
    pub(super) values: bool,
    /// Whether it holds more instances than elaboration follows, or nests
    /// them more deeply: only its own declarations are elaborated then.
    pub(super) many: bool,
}

/// The instances one instance holds, equal ones once.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Held {
    /// The instance itself, then those it holds.
    nodes: Vec<Node>,
    /// The failures of those it holds, each with its arena.
    pub(super) issues: Vec<(Arena, Issue)>,
    /// Whether it holds more different ones than the walk follows.
    pub(super) limited: bool,
    /// The limit on [`Node::levels`], where the instance is past it.
    deep: Option<u32>,
}

#[derive(Debug, PartialEq, Eq)]
struct Node {
    left: Left,
    /// How many instances it is, with those it holds.
    count: usize,
    /// How many instances deep it nests those that wait for elaboration,
    /// itself included.
    levels: u32,
    /// The node of each instance declared in its package.
    held: FastMap<DeclKey, usize>,
}

/// What the declarations of an instance depend on.
#[derive(PartialEq, Eq, Hash)]
struct Identity {
    spec: Arena,
    prefix: Arc<[crate::resolve::RegionSeg]>,
    subprogram: Option<DeclKey>,
    values: Vec<(DeclId, DeclVal)>,
    subprograms: Vec<(DeclKey, Overload)>,
    packages: Vec<(DeclKey, Named)>,
    /// The instances whose declarations its code sees around its own.
    around: [Option<Named>; 2],
}

/// An instance named by another.
#[derive(PartialEq, Eq, Hash)]
enum Named {
    Node(usize),
    Other(Container),
}

/// What static evaluation leaves of the instance `site` to elaboration.
pub(super) fn instance_left(db: &dyn Db, project: Project, site: &Container) -> Left {
    // The instances around it, innermost first.
    let mut way = Vec::new();
    let mut root = site;
    while let Container::Decl(k) = root
        && let Some(i) = &k.instance
    {
        way.push(k.uninstantiated());
        root = &i.container;
    }
    let held = held(db, project, root.clone());
    let mut at = 0;
    for k in way.iter().rev() {
        match held.nodes.get(at).and_then(|n| n.held.get(k)) {
            Some(&next) => at = next,
            // Past the limit, which is reported.
            None if held.limited => return Left::default(),
            // In one whose evaluation led back to it.
            None => break,
        }
    }
    held.nodes.get(at).map_or(Left::default(), |n| n.left)
}

pub(super) fn held(db: &dyn Db, project: Project, root: Container) -> Arc<Held> {
    order::before(db, project, || Step::Held(root.clone()));
    held_query(db, project, root)
}

#[salsa::tracked(returns(clone))]
pub(crate) fn held_query(db: &dyn Db, project: Project, root: Container) -> Arc<Held> {
    db.note_execution("held_instances");
    let _active = order::Active::enter(Step::Held(root.clone()));
    let out = Arc::new(walk(db, project, &root));
    order::evaluated(db, Step::Held(root));
    out
}

/// Each instance is evaluated after the one that declares it, so that a
/// chain of them does not nest.
fn walk(db: &dyn Db, project: Project, root: &Container) -> Held {
    let mut out = Held::default();
    // The node of each instance met, and of each identity.
    let mut sites: FastMap<Container, usize> = FastMap::default();
    let mut known: FastMap<Identity, usize> = FastMap::default();
    // The nodes that hold each node.
    let mut holders: Vec<Vec<usize>> = vec![Vec::new()];
    let info = instance_info(db, project, root.clone());
    out.nodes.push(Node {
        left: own_left(db, project, root, &info),
        count: 1,
        levels: 1,
        held: FastMap::default(),
    });
    sites.insert(root.clone(), 0);
    let mut todo: Vec<(usize, Shape)> = info.shape.clone().map(|s| (0, s)).into_iter().collect();
    'walk: while let Some((at, shape)) = todo.pop() {
        for (arena, site) in instances_in(db, project, &shape) {
            if out.nodes.len() >= MAX_HELD {
                out.limited = true;
                break 'walk;
            }
            let info = instance_info(db, project, site.clone());
            out.issues
                .extend(info.issues.iter().map(|i| (arena, i.clone())));
            let new = out.nodes.len();
            let node = match &info.shape {
                Some(s) => *known.entry(identity(&info, s, &sites)).or_insert(new),
                None => new,
            };
            if node == new {
                out.nodes.push(Node {
                    left: own_left(db, project, &site, &info),
                    count: 1,
                    levels: 1,
                    held: FastMap::default(),
                });
                holders.push(Vec::new());
                if let Some(s) = &info.shape {
                    for a in std::iter::once(s.spec).chain(s.body) {
                        let values = instance_values(db, project, site.clone(), a);
                        out.issues
                            .extend(values.issues.iter().map(|i| (a, i.clone())));
                    }
                    // The packages a subprogram declares are elaborated by
                    // its calls.
                    if s.subprogram.is_none() {
                        todo.push((node, s.clone()));
                    }
                }
            }
            holders[node].push(at);
            if let Container::Decl(k) = &site {
                out.nodes[at].held.insert(k.uninstantiated(), node);
            }
            sites.insert(site, node);
        }
    }
    // What one leaves to elaboration, those that hold it do. Each comes after
    // those it holds; none holds itself.
    let mut open: Vec<usize> = out.nodes.iter().map(|n| n.held.len()).collect();
    let mut todo: Vec<usize> = (0..open.len()).filter(|&i| open[i] == 0).collect();
    while let Some(i) = todo.pop() {
        let Node {
            left,
            count,
            levels,
            ..
        } = out.nodes[i];
        for &h in &holders[i] {
            let n = &mut out.nodes[h];
            n.left.values |= left.values;
            n.count = n.count.saturating_add(count);
            // One with every value it has is not elaborated.
            if left.values {
                n.levels = n.levels.max(levels.saturating_add(1));
            }
            open[h] -= 1;
            if open[h] == 0 {
                todo.push(h);
            }
        }
    }
    let most = project.max_nesting(db);
    for n in &mut out.nodes {
        n.left.many = n.count > MAX_ELABORATED || n.levels > most;
    }
    out.deep = (out.nodes.first())
        .is_some_and(|n| n.levels > most)
        .then_some(most);
    let mut once = crate::base::FastSet::default();
    out.issues.retain(|i| once.insert(i.clone()));
    out
}

impl Held {
    /// The report at `name`, the package of the instance, when it holds more
    /// instances than are followed.
    pub(super) fn over_limit(&self, name: ExprId) -> Option<Issue> {
        let left = self.nodes.first()?.left;
        let message = if self.limited {
            format!(
                "evaluation stopped: this package instance holds more than {MAX_HELD} different \
                 instances, and those past them are not checked and have static values only"
            )
        } else if left.values
            && let Some(most) = self.deep
        {
            format!(
                "evaluation stopped: this package instance waits for values of the hierarchy and \
                 nests more than {most} instances, so those have static values only"
            )
        } else if left.values && left.many {
            format!(
                "evaluation stopped: this package instance waits for values of the hierarchy and \
                 holds more than {MAX_ELABORATED} instances, so those have static values only"
            )
        } else {
            return None;
        };
        Some(Issue {
            code: code::LIMIT,
            severity: Severity::Warning,
            expr: name,
            message,
            related: None,
        })
    }
}

fn identity(info: &InstanceInfo, shape: &Shape, sites: &FastMap<Container, usize>) -> Identity {
    let named = |c: &Container| match sites.get(c) {
        Some(&n) => Named::Node(n),
        None => Named::Other(c.clone()),
    };
    // The code of a library package sees no declaration around its instance.
    let library = shape.prefix.is_empty() && shape.subprogram.is_none();
    Identity {
        spec: shape.spec,
        prefix: shape.prefix.clone(),
        subprogram: shape.subprogram.clone(),
        values: info.values.clone(),
        subprograms: info.subprograms.clone(),
        packages: (info.packages.iter())
            .map(|(k, c)| (k.clone(), named(c)))
            .collect(),
        around: [
            info.within.as_ref().map(named),
            info.outer.as_ref().filter(|_| !library).map(named),
        ],
    }
}

/// What static evaluation leaves of the instance `site` itself.
fn own_left(db: &dyn Db, project: Project, site: &Container, info: &InstanceInfo) -> Left {
    let values = info.recursive
        || info.values.iter().any(|(_, v)| waits(v))
        || info.shape.as_ref().is_some_and(|shape| {
            std::iter::once(shape.spec).chain(shape.body).any(|a| {
                let values = instance_values(db, project, site.clone(), a);
                let (file, ast, key) = crate::infer::split(a);
                let table = crate::resolve::table_query(db, file, ast, key);
                let nested = InNested::new(db, project, a, shape);
                // There are none on a cycle of evaluations.
                values.decls.len() < table.keys.len()
                    || values.decls.iter().enumerate().any(|(i, v)| {
                        waits(v)
                            && !nested.has(i)
                            && !matches!(v, DeclVal::Deferred(_))
                            && table.key(DeclId(i as u32)).is_some_and(|k| shape.inside(k))
                    })
            })
        });
    Left {
        values,
        many: false,
    }
}
