//! The declarations of subprogram bodies as a name that holds in every call
//! reads them, for sensitivity sets and drivers (LRM 8.1, 10.2, 14.7.2).
//!
//! A call elaborates the declarative part of the body (LRM 14.6). A static
//! name in the body can go by a constant, a subtype or an alias declared
//! there, or in a process or subprogram around it. These are evaluated
//! without the parameters, so what a parameter decides has no value and the
//! name stays unknown. A body of a package instance is evaluated with the
//! generics and the declarations of that (4.9).
use super::process::Lsp;
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project};
use crate::eval::{Contexts, Env, Ev, SignalPlace};
use crate::hir::{self, BodyId, DeclData};
use crate::resolve::{Arena, Instance};
use crate::ty::Subst;
use std::rc::Rc;
use std::sync::Arc;

/// A body, and for that of a subprogram of a package instance where the names
/// need it, the instance.
pub(super) type Key = (Arena, Option<Arc<Instance>>);

/// What the declarations of the package are in the instance, for the design
/// stage.
type Seen<'a> = Option<Rc<Subst<'a>>>;

/// The bodies that the names of the processes of one block are in, but for
/// those that a process declares: they are the same for all its processes.
#[derive(Default)]
pub(super) struct Shared<'a>(Option<(Rc<Env>, Bodies<'a>)>);

impl<'a> Shared<'a> {
    /// Those of the block with the environment `env`.
    pub fn of(&mut self, db: &'a dyn Db, project: Project, env: &Rc<Env>) -> &mut Bodies<'a> {
        if self.0.as_ref().is_none_or(|(of, _)| !Rc::ptr_eq(of, env)) {
            self.0 = None;
        }
        let new = || (env.clone(), Bodies::new(db, project));
        &mut self.0.get_or_insert_with(new).1
    }

    /// The evaluator of `key` in the block last asked for.
    pub fn ev(&mut self, key: &Key) -> Option<&mut Ev<'a>> {
        self.0.as_mut()?.1.evs.get_mut(key)
    }
}

/// The evaluators of the bodies that the names of one process are in, or of
/// those that all of a block share.
pub(super) struct Bodies<'a> {
    db: &'a dyn Db,
    project: Project,
    pub evs: FastMap<Key, Ev<'a>>,
    /// The subprogram bodies whose declarative part is elaborated.
    elaborated: FastSet<Key>,
    /// The environments of what these and the process declare.
    kept: FastMap<Key, Rc<Env>>,
}

impl<'a> Bodies<'a> {
    pub fn new(db: &'a dyn Db, project: Project) -> Self {
        Self {
            db,
            project,
            evs: FastMap::default(),
            elaborated: FastSet::default(),
            kept: FastMap::default(),
        }
    }

    /// The evaluator for the name `l` in the block with the environment `env`.
    /// None where evaluation does not follow the instance it is of.
    pub fn ev(&mut self, l: &Lsp, env: &Rc<Env>, contexts: &mut Contexts) -> Option<&mut Ev<'a>> {
        let key = (l.arena, l.site.clone());
        if l.local || l.site.is_some() {
            self.elaborate(&key, env, None, contexts);
            return self.evs.get_mut(&key);
        }
        let (db, project) = (self.db, self.project);
        let new = || Ev::elaborating(db, project, l.arena, env.clone(), contexts);
        Some(self.evs.entry(key).or_insert_with(new))
    }

    /// The evaluators of the bodies whose declarative part is not elaborated
    /// here. What is wrong with the declarations of a body is found where
    /// these are elaborated: the call can be one that is never executed.
    pub fn others(self) -> impl Iterator<Item = (Arena, Ev<'a>)> {
        let Self {
            evs, elaborated, ..
        } = self;
        evs.into_iter()
            .filter(move |(k, _)| !elaborated.contains(k))
            .map(|((arena, _), ev)| (arena, ev))
    }

    pub fn is_kept(&self, process: Arena) -> bool {
        self.kept.contains_key(&(process, None))
    }

    /// Take `env` for what the process `arena` declares.
    pub fn keep(&mut self, process: Arena, env: Rc<Env>) {
        self.kept.insert((process, None), env);
    }

    /// The environment of the body that the name `l` is in, in a process of
    /// the block with the environment `env`, once elaborated.
    pub fn enter(
        &mut self,
        l: &Lsp,
        env: &Rc<Env>,
        seen: Seen<'a>,
        contexts: &mut Contexts,
    ) -> Option<Rc<Env>> {
        let key = (l.arena, l.site.clone());
        self.elaborate(&key, env, seen, contexts);
        self.evs.get(&key)?.env_rc()
    }

    /// Elaborate the declarative part of the subprogram body `of`, after
    /// those of the subprograms around it.
    fn elaborate(&mut self, of: &Key, env: &Rc<Env>, seen: Seen<'a>, contexts: &mut Contexts) {
        if self.elaborated.contains(of) {
            return;
        }
        let mut todo = Vec::new();
        let mut env = env.clone();
        let mut at = of.0;
        while let Some(a) = body_around(self.db, at) {
            let key = (a, of.1.clone());
            if let Some(e) = self.kept.get(&key) {
                env = e.clone();
                break;
            }
            todo.push(key);
            at = a;
        }
        while let Some(a) = todo.pop() {
            self.open(&a, &env, seen.clone(), contexts);
            if let Some(ev) = self.evs.get_mut(&a) {
                env = kept(ev);
                self.kept.insert(a, env.clone());
            }
        }
        self.open(of, &env, seen, contexts);
    }

    fn open(&mut self, of: &Key, env: &Rc<Env>, seen: Seen<'a>, contexts: &mut Contexts) {
        // The process is elaborated already.
        if !matches!(of.0, Arena::Body(BodyId::Subprogram(..)))
            || !self.elaborated.insert(of.clone())
        {
            return;
        }
        self.evs.remove(of);
        let (db, project) = (self.db, self.project);
        if let Arena::Body(b) = of.0 {
            let declared = hir::body(db, b).decl_data.len();
            db.note_steps("elab body of a set", 1 + declared);
        }
        let env = Rc::new(Env::inside(env.clone()));
        let ev = match &of.1 {
            None => Some(Ev::elaborating(db, project, of.0, env, contexts)),
            Some(i) => Ev::in_instance(db, project, &i.container, of.0, &[], env, contexts),
        };
        if let Some(mut ev) = ev {
            ev.seen = seen;
            ev.views = true;
            ev.forget_all();
            super::block::process_part(db, project, of.0, &mut ev);
            self.evs.insert(of.clone(), ev);
        }
    }

    /// The part `p` of a signal, where it is one of an alias that a
    /// subprogram declares, as the part of what the alias denotes (LRM 6.6.2).
    /// None where that is not known, or has no scalar.
    pub fn denoted(
        &mut self,
        mut p: SignalPlace,
        site: Option<&Arc<Instance>>,
    ) -> Option<SignalPlace> {
        while let Arena::Body(b @ BodyId::Subprogram(..)) = p.key.arena {
            self.db.note_steps("signal root", 1);
            let (file, ast, key) = crate::infer::split(p.key.arena);
            let d = crate::resolve::table_query(self.db, file, ast, key).find(&p.key)?;
            let body = hir::body(self.db, b);
            let DeclData::Alias { target, .. } = body.decl_data.get(d.0 as usize)? else {
                return None;
            };
            let of = self.evs.get_mut(&(p.key.arena, site.cloned()))?;
            let of = of.signal_place(*target)?;
            if of.hi - of.lo != p.whole.scalars()? || p.lo >= p.hi {
                return None;
            }
            p = SignalPlace {
                lo: of.lo + p.lo,
                hi: of.lo + p.hi,
                sub: p.sub,
                ..of
            };
        }
        Some(p)
    }
}

/// The process or subprogram that declares the subprogram with the body
/// `arena`.
pub(super) fn body_around(db: &dyn Db, arena: Arena) -> Option<Arena> {
    let (parent, _) = crate::resolve::body_parent(db, arena)?;
    let around = matches!(
        parent,
        Arena::Body(BodyId::Process(..) | BodyId::Subprogram(..))
    );
    around.then_some(parent)
}

/// The process that declares the subprogram with the body `arena`, or one
/// around it.
pub(super) fn process_around(db: &dyn Db, arena: Arena) -> Option<Arena> {
    std::iter::successors(Some(arena), |a| body_around(db, *a))
        .find(|a| matches!(a, Arena::Body(BodyId::Process(..))))
}

/// The environment `ev` has with the values of the declarations of its arena,
/// for the subprograms declared in it.
pub(super) fn kept(ev: &mut Ev<'_>) -> Rc<Env> {
    let declared = ev.declared();
    let outer = ev.env_rc().unwrap_or_default();
    let mut env = Env::inside(outer);
    env.decls.extend(declared);
    Rc::new(env)
}
