//! The rule of LRM 1076-2008 11.3 for the subprograms that a process with
//! `all` is a parent of: one that another design unit declares reads no
//! signal but its formal parameters and those of its parents.
//!
//! A process is a parent of each subprogram that it calls, and of those that
//! these call in turn (4.3). An instance of a package or subprogram is a
//! declaration of its own, with the declarations of its uninstantiated one
//! (4.4, 4.9). So the unit that declares a subprogram of an instance is the
//! one with the instance, and the walk of the calls keeps where the instances
//! around each body are declared.
use super::calls::{self, Call, Within, body_calls};
use crate::base::{FastSet, Severity};
use crate::db::{Db, Project, SourceFile};
use crate::eval::{self, Issue, Loc};
use crate::hir::{self, BodyId, DeclKind, Expr, ExprId, Sensitivity, SubprogramForm};
use crate::index::{FileAstId, UnitKind, UnitSource};
use crate::resolve::{self, Arena, Container, DeclKey};
use crate::ty::{self, AliasTy, DeclTy, Overload, Uninstantiated};
use std::sync::Arc;

/// The unit that declares something. None where it is not known, as for a
/// declaration seen through an interface package.
type Home = Option<UnitSource>;

/// A subprogram that breaks the rule for a process of a unit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reader {
    pub body: BodyId,
    pub key: DeclKey,
    pub home: UnitSource,
    /// Where its body reads a signal.
    pub at: ExprId,
}

/// The subprograms that break the rule for a process of the unit `own_ast`
/// that calls `key`, whose body is that of `body`, depth first in the order of
/// the calls.
#[salsa::tracked(returns(clone))]
pub fn readers_query(
    db: &dyn Db,
    project: Project,
    own: SourceFile,
    own_ast: FileAstId,
    key: DeclKey,
) -> Arc<[Reader]> {
    db.note_execution("signal_readers");
    let own = UnitSource {
        file: own,
        ast: own_ast,
    };
    let body = calls::called_subprogram(db, project, &key).and_then(|o| match o {
        Overload::Decl(k) => crate::ir::subprogram_body_query(db, project, k),
        Overload::Implicit(..) => None,
    });
    let Some(body) = body else {
        return Arc::from([]);
    };
    let call = Call {
        body,
        key,
        at: ExprId(0),
        within: None,
    };
    let found = Walk { db, project, own }.follow(&[&call]);
    found.into_iter().map(|(_, r)| r).collect()
}

/// How many calls a process can have for what each leads to to be found for
/// each and kept, so that processes that call the same subprogram share it.
const KEPT: usize = 8;

/// The subprograms that break the rule for the process `id` with `all`, one
/// issue each, at the call that leads to it first.
pub(super) fn issues(db: &dyn Db, project: Project, arena: Arena) -> Vec<Issue> {
    let Arena::Body(id @ BodyId::Process(own, _)) = arena else {
        return Vec::new();
    };
    if !matches!(hir::body(db, id).sensitivity, Some(Sensitivity::All)) {
        return Vec::new();
    }
    let calls = &body_calls(db, project, id).calls;
    let mut found: Vec<(usize, Reader)> = Vec::new();
    if calls.len() > KEPT || calls.iter().any(|c| c.within.is_some()) {
        let all: Vec<&Call> = calls.iter().collect();
        found = Walk { db, project, own }.follow(&all);
    } else {
        for (i, c) in calls.iter().enumerate() {
            let one = readers_query(db, project, own.file, own.ast, c.key.clone());
            found.extend(one.iter().map(|r| (i, r.clone())));
        }
    }
    let mut seen: FastSet<(BodyId, UnitSource)> = FastSet::default();
    found.retain(|(_, r)| seen.insert((r.body, r.home)));
    found
        .into_iter()
        .map(|(i, r)| issue(db, &calls[i], &r))
        .collect()
}

fn issue(db: &dyn Db, call: &Call, r: &Reader) -> Issue {
    let direct = r.key == call.key && call.within.is_none();
    let word = |k: &DeclKey| match calls::kind_of(db, k) {
        Some(DeclKind::Subprogram { function: true, .. }) => "function",
        Some(DeclKind::Subprogram { .. }) => "procedure",
        _ => "subprogram",
    };
    let through = if direct {
        String::new()
    } else if let Some(Within { instance, .. }) = &call.within {
        format!(" through package {}", instance.name)
    } else {
        format!(" through {} {}", word(&call.key), call.key.name)
    };
    Issue {
        code: eval::ops::code::PARENT_READS,
        severity: Severity::Error,
        expr: call.at,
        message: format!(
            "{} {} of {} reads the signal {}, so a process of another design unit with the sensitivity list all cannot call it{through} (LRM 11.3)",
            word(&r.key),
            r.key.name,
            unit_name(db, r.home),
            signal_name(db, r),
        ),
        related: Some((Arena::Body(r.body), Loc::Expr(r.at))),
    }
}

/// The name of the signal that the body of `r` reads.
fn signal_name(db: &dyn Db, r: &Reader) -> String {
    let name = match hir::body(db, r.body).expr(r.at) {
        Expr::Name(n) => Some(n.to_string()),
        Expr::Selected { suffix, .. } => suffix.as_ref().map(ToString::to_string),
        Expr::External { path, .. } => {
            let last = path.segments.last().and_then(|s| s.name.as_ref());
            last.map(ToString::to_string)
        }
        _ => None,
    };
    name.unwrap_or_default()
}

fn unit_name(db: &dyn Db, u: UnitSource) -> String {
    let Some(id) = resolve::unit_id(db, u) else {
        return "a unit".to_owned();
    };
    let (library, name) = (&id.library, &id.primary);
    match (id.kind, &id.secondary) {
        (UnitKind::Architecture, Some(a)) => format!("architecture {library}.{name}({a})"),
        (UnitKind::Entity, _) => format!("entity {library}.{name}"),
        (UnitKind::PackageInstance, _) => format!("package instance {library}.{name}"),
        (UnitKind::PackageBody, _) => format!("package body {library}.{name}"),
        _ => format!("package {library}.{name}"),
    }
}

/// An uninstantiated package or subprogram around a body, and where the
/// instance of it that is called is declared.
#[derive(Clone)]
struct Around {
    scope: Scope,
    home: Home,
}

#[derive(Clone)]
enum Scope {
    Package(Arc<ty::Shape>),
    Subprogram(BodyId),
}

struct Walk<'a> {
    db: &'a dyn Db,
    project: Project,
    /// The unit with the process.
    own: UnitSource,
}

impl Walk<'_> {
    /// The subprograms that `calls` lead to that break the rule, each with
    /// the index of the call that leads to it first.
    fn follow(&self, calls: &[&Call]) -> Vec<(usize, Reader)> {
        let (db, project) = (self.db, self.project);
        let mut out = Vec::new();
        let mut seen: FastSet<(BodyId, Home, Vec<Home>)> = FastSet::default();
        let none: Arc<[Around]> = Arc::from([]);
        let mut todo: Vec<(usize, &Call, Arc<[Around]>)> = Vec::new();
        let first = calls.iter().enumerate().rev();
        todo.extend(first.map(|(i, c)| (i, *c, none.clone())));
        while let Some((i, call, around)) = todo.pop() {
            let (key, home, around) = self.enter(call, &around);
            let homes = around.iter().map(|a| a.home).collect();
            if !seen.insert((call.body, home, homes)) {
                continue;
            }
            let own = body_calls(db, project, call.body);
            db.note_steps("sensitivity of calls", 1 + own.calls.len());
            if let (Some(at), Some(home)) = (own.reads, home)
                && home != self.own
            {
                out.push((
                    i,
                    Reader {
                        body: call.body,
                        key,
                        home,
                        at,
                    },
                ));
            }
            let around: Arc<[Around]> = around.into();
            todo.extend(own.calls.iter().rev().map(|c| (i, c, around.clone())));
        }
        out
    }

    /// The subprogram that `call` calls, the unit that declares it, and the
    /// scopes around its body, where the call is in the scopes `around`.
    fn enter(&self, call: &Call, around: &[Around]) -> (DeclKey, Home, Vec<Around>) {
        let (db, project) = (self.db, self.project);
        let mut outer = around.to_vec();
        if let Some(Within { instance, packages }) = &call.within {
            let home = self.home(instance, around, &mut Vec::new(), 0);
            for p in packages.iter() {
                self.push_package(p, home, &mut outer);
            }
        }
        let mut key = call.key.clone();
        if matches!(calls::kind_of(db, &key), Some(DeclKind::Alias { .. }))
            && let DeclTy::Alias(AliasTy::Subprogram {
                target: Overload::Decl(k),
                ..
            }) = ty::decl_type(db, project, &key)
        {
            key = k;
        }
        let mut inner = Vec::new();
        let mut home = self.home(&key, &outer, &mut inner, 0);
        match calls::kind_of(db, &key) {
            Some(DeclKind::Subprogram {
                form: SubprogramForm::Instance,
                ..
            }) => {
                outer.extend(inner.iter().cloned());
                let types = ty::instance_types(db, project, Container::Decl(key.clone()));
                if let Some(Uninstantiated::Subprogram(g)) = &types.of {
                    self.home(g, &outer, &mut inner, 0);
                }
                let scope = Scope::Subprogram(call.body);
                inner.push(Around { scope, home });
            }
            Some(DeclKind::Subprogram { generic: true, .. }) => {
                // In its own body the name of a generic subprogram is that of
                // the instance (4.4).
                let itself =
                    |a: &&Around| matches!(a.scope, Scope::Subprogram(b) if b == call.body);
                if let Some(a) = outer.iter().rev().find(itself) {
                    home = a.home;
                    inner.push(a.clone());
                }
            }
            _ => {}
        }
        // The names in an uninstantiated declaration are those of no unit.
        if home == Some(key.arena.unit())
            && key.instance.is_none()
            && inner.is_empty()
            && calls::is_generic(db, project, call.body)
        {
            home = None;
        }
        (key, home, inner)
    }

    fn push_package(&self, of: &Container, home: Home, to: &mut Vec<Around>) {
        let shape = ty::shape(
            self.db,
            self.project,
            of,
            &Uninstantiated::Package(of.clone()),
        );
        if let Some(shape) = shape {
            to.push(Around {
                scope: Scope::Package(Arc::new(shape)),
                home,
            });
        }
    }

    /// The unit that declares `k`, a name in the scopes `around`. Those that
    /// are around the declaration of `k` are added to `inner`, the innermost
    /// last.
    fn home(&self, k: &DeclKey, around: &[Around], inner: &mut Vec<Around>, depth: u32) -> Home {
        // An instance of itself is an error.
        if depth > 256 {
            return None;
        }
        let Some(i) = &k.instance else {
            return self.declared(k, around, inner);
        };
        let home = match &i.container {
            Container::Unit(u) => Some(*u),
            Container::Decl(c) => match calls::kind_of(self.db, c) {
                Some(DeclKind::InterfacePackage { .. }) => None,
                _ => self.home(c, around, &mut Vec::new(), depth + 1),
            },
        };
        let types = ty::instance_types(self.db, self.project, i.container.clone());
        if let Some(Uninstantiated::Package(p)) = &types.of {
            if let Container::Decl(p) = p {
                self.home(p, around, inner, depth + 1);
            }
            self.push_package(p, home, inner);
        }
        home
    }

    /// [`Self::home`] for a declaration that is seen through no instance.
    fn declared(&self, k: &DeclKey, around: &[Around], inner: &mut Vec<Around>) -> Home {
        let mut found: Vec<Around> = Vec::new();
        let (mut arena, mut region) = (k.arena, k.region.clone());
        while !around.is_empty() {
            let mut here: Vec<(usize, &Around)> = Vec::new();
            for a in around {
                match &a.scope {
                    Scope::Package(s) if s.holds(arena, &region) => {
                        here.push((s.prefix.len() + 1, a));
                    }
                    Scope::Subprogram(b) if arena == Arena::Body(*b) => here.push((0, a)),
                    _ => {}
                }
            }
            // The last of two for one scope is that of the innermost instance.
            here.sort_by_key(|(n, _)| *n);
            here.reverse();
            here.dedup_by_key(|(n, _)| *n);
            found.extend(here.into_iter().map(|(_, a)| a.clone()));
            let Arena::Body(b) = arena else { break };
            let scope = hir::body_scope(self.db, b);
            arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
            let (file, ast, key) = crate::infer::split(arena);
            let table = resolve::table_query(self.db, file, ast, key);
            let Some(parent) = scope.decl.and_then(|d| table.key(d)) else {
                break;
            };
            region = parent.region.clone();
        }
        let home = found.first().map_or(Some(k.arena.unit()), |a| a.home);
        inner.extend(found.into_iter().rev());
        home
    }
}
