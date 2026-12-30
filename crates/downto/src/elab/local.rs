//! The declarations of subprogram bodies as a name that holds in every call
//! reads them, for sensitivity sets and drivers (LRM 8.1, 10.2, 14.7.2).
//!
//! A call elaborates the declarative part of the body (LRM 14.6). A static
//! name in the body can go by a constant, a subtype or an alias declared
//! there, or in a process or subprogram around it. These are evaluated
//! without the parameters, so what a parameter decides has no value and the
//! name stays unknown.
use super::process::Lsp;
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project};
use crate::eval::{Contexts, Env, Ev, SignalPlace};
use crate::hir::{self, BodyId, DeclData};
use crate::resolve::Arena;
use std::rc::Rc;

/// The evaluators of the bodies that the names of one process are in.
pub(super) struct Bodies<'a> {
    db: &'a dyn Db,
    project: Project,
    pub evs: FastMap<Arena, Ev<'a>>,
    /// The subprogram bodies whose declarative part is elaborated.
    elaborated: FastSet<Arena>,
    /// The environments of what these and the process declare.
    kept: FastMap<Arena, Rc<Env>>,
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
    pub fn ev(&mut self, l: &Lsp, env: &Rc<Env>, contexts: &mut Contexts) -> &mut Ev<'a> {
        if l.local && !self.elaborated.contains(&l.arena) {
            self.elaborate(l.arena, env, contexts);
        }
        let (db, project) = (self.db, self.project);
        let new = || Ev::elaborating(db, project, l.arena, env.clone(), contexts);
        self.evs.entry(l.arena).or_insert_with(new)
    }

    pub fn is_kept(&self, arena: Arena) -> bool {
        self.kept.contains_key(&arena)
    }

    /// Take `env` for what the process `arena` declares.
    pub fn keep(&mut self, arena: Arena, env: Rc<Env>) {
        self.kept.insert(arena, env);
    }

    /// The environment of the subprogram body `arena` in a process of the
    /// block with the environment `env`, once elaborated.
    pub fn enter(&mut self, arena: Arena, env: &Rc<Env>, contexts: &mut Contexts) -> Rc<Env> {
        if !self.elaborated.contains(&arena) {
            self.elaborate(arena, env, contexts);
        }
        let ev = self.evs.get(&arena);
        ev.and_then(Ev::env_rc).unwrap_or_else(|| env.clone())
    }

    /// Elaborate the declarative part of the subprogram body `arena`, after
    /// those of the subprograms around it.
    fn elaborate(&mut self, arena: Arena, env: &Rc<Env>, contexts: &mut Contexts) {
        let mut todo = Vec::new();
        let mut env = env.clone();
        let mut at = arena;
        while let Some(a) = body_around(self.db, at) {
            if let Some(e) = self.kept.get(&a) {
                env = e.clone();
                break;
            }
            todo.push(a);
            at = a;
        }
        while let Some(a) = todo.pop() {
            self.open(a, &env, contexts);
            if let Some(ev) = self.evs.get_mut(&a) {
                env = kept(ev);
                self.kept.insert(a, env.clone());
            }
        }
        self.open(arena, &env, contexts);
    }

    fn open(&mut self, arena: Arena, env: &Rc<Env>, contexts: &mut Contexts) {
        // The process is elaborated already.
        if matches!(arena, Arena::Body(BodyId::Subprogram(..))) && self.elaborated.insert(arena) {
            let ev = body(self.db, self.project, arena, env.clone(), contexts);
            self.evs.insert(arena, ev);
        }
    }

    /// The part `p` of a signal, where it is one of an alias that a
    /// subprogram declares, as the part of what the alias denotes (LRM 6.6.2).
    /// None where that is not known, or has no scalar.
    pub fn denoted(&mut self, mut p: SignalPlace) -> Option<SignalPlace> {
        while let Arena::Body(b @ BodyId::Subprogram(..)) = p.key.arena {
            self.db.note_steps("signal root", 1);
            let (file, ast, key) = crate::infer::split(p.key.arena);
            let d = crate::resolve::table_query(self.db, file, ast, key).find(&p.key)?;
            let body = hir::body(self.db, b);
            let DeclData::Alias { target, .. } = body.decl_data.get(d.0 as usize)? else {
                return None;
            };
            let of = self.evs.get_mut(&p.key.arena)?.signal_place(*target)?;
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

/// An evaluator of the subprogram body `arena`, whose declarative part is
/// elaborated in the environment `env`.
pub(super) fn body<'a>(
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    env: Rc<Env>,
    contexts: &mut Contexts,
) -> Ev<'a> {
    let mut ev = Ev::elaborating(db, project, arena, Rc::new(Env::inside(env)), contexts);
    ev.views = true;
    ev.forget_all();
    super::block::process_part(db, project, arena, &mut ev);
    ev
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
