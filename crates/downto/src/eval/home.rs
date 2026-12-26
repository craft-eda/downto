//! The block that declares a package instance, for the instance passed out
//! of it (LRM 1076-2008 6.5.5, 14.3.3.5).
//!
//! The subprogram associated with a generic subprogram is named where the
//! instantiation is (LRM 4.9, 6.5.6.2), and the code of a package declared
//! in a block reads what is around that package (LRM 12.3). A package
//! instance passed to another block keeps both, though the names of the
//! block that declares it mean nothing in the other, or something else in
//! a design entity that instantiates itself. So it is passed with its
//! [`Home`], the declarations visible where it is declared, and a call that
//! needs them runs there (`interp/home.rs`).
use super::DeclVal;
use super::direct::Ev;
use super::env::Env;
use super::packages::{PackageActual, library_arena, library_key, library_level};
use super::subtype::Sub;
use crate::base::FastMap;
use crate::db::Db;
use crate::hir::DeclKind;
use crate::resolve::{Arena, Container, DeclKey, Instance};
use crate::ty::{Overload, Ty, decl_kind};
use std::rc::{Rc, Weak};
use std::sync::Arc;

/// The place of a block a package instance is declared at.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Home {
    /// The arena of the place.
    pub(super) arena: Arena,
    /// What elaboration gave the declarations of the block and of those
    /// around it; none when it gave them nothing.
    pub(super) around: Option<Arc<Layer>>,
}

/// What elaboration gave the declarations of one block, inside those of the
/// blocks around it, which every block in them shares.
#[derive(Debug)]
pub(crate) struct Layer {
    hash: u64,
    decls: FastMap<DeclKey, DeclVal>,
    aliases: FastMap<DeclKey, Sub>,
    packages: FastMap<Container, PackageActual>,
    parent: Option<Arc<Layer>>,
    /// Whether a package bound here or around has a home.
    homes: bool,
}

/// The home of a package instance, and its name there.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct AtHome {
    pub home: Arc<Home>,
    pub name: Container,
    /// How many instances of design entities above the one being evaluated
    /// the home is in: how a name of the design hierarchy written there
    /// finds the block (LRM 8.7). Counted when the project has such names.
    pub up: u32,
}

/// What a call runs in a home, and that home.
#[derive(Debug, Clone)]
pub(super) struct HomeCall {
    pub home: Arc<Home>,
    pub up: u32,
    pub key: DeclKey,
}

impl PartialEq for Layer {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
            || self.hash == o.hash
                && self.decls == o.decls
                && self.aliases == o.aliases
                && self.packages == o.packages
                && self.parent == o.parent
    }
}

impl Eq for Layer {}

impl std::hash::Hash for Layer {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}

/// The hash of a map, whatever the order of its entries.
fn hash_map<K: std::hash::Hash, V: std::hash::Hash>(m: &FastMap<K, V>) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    m.iter().fold(0, |sum: u64, entry| {
        let mut h = DefaultHasher::new();
        entry.hash(&mut h);
        sum.wrapping_add(h.finish())
    })
}

impl Layer {
    fn new(env: &Env, parent: Option<Arc<Layer>>) -> Self {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        hash_map(&env.decls).hash(&mut h);
        hash_map(&env.aliases).hash(&mut h);
        hash_map(&env.packages).hash(&mut h);
        parent.hash(&mut h);
        Self {
            hash: h.finish(),
            decls: env.decls.clone(),
            aliases: env.aliases.clone(),
            packages: env.packages.clone(),
            homes: env.homes || parent.as_ref().is_some_and(|p| p.homes),
            parent,
        }
    }

    /// The layer of the block of `env`, made once for each environment.
    fn of(db: &dyn Db, env: &Rc<Env>) -> Option<Arc<Layer>> {
        let mut todo = Vec::new();
        let mut next = Some(env);
        let mut out = None;
        while let Some(e) = next {
            if let Some(known) = e.layer.get(e) {
                out = known;
                break;
            }
            todo.push(e);
            if e.parent.is_none() {
                out = e.around.clone();
            }
            next = e.parent.as_ref();
        }
        for e in todo.into_iter().rev() {
            let n = e.decls.len() + e.aliases.len() + e.packages.len();
            if n > 0 {
                db.note_steps("elab package home", n);
                out = Some(Arc::new(Layer::new(e, out)));
            }
            e.layer.set(e, out.clone());
        }
        out
    }

    fn find<'l, T>(&'l self, read: impl Fn(&'l Layer) -> Option<T>) -> Option<T> {
        std::iter::successors(Some(self), |l| l.parent.as_deref()).find_map(read)
    }

    pub(super) fn decl(&self, k: &DeclKey) -> Option<&DeclVal> {
        self.find(|l| l.decls.get(k))
    }

    pub(super) fn alias(&self, k: &DeclKey) -> Option<&Sub> {
        self.find(|l| l.aliases.get(k))
    }

    pub(super) fn package(&self, c: &Container) -> Option<&PackageActual> {
        self.find(|l| l.packages.get(c))
    }

    pub(super) fn has_packages(&self) -> bool {
        self.find(|l| (!l.packages.is_empty()).then_some(()))
            .is_some()
    }

    pub(super) fn has_homes(&self) -> bool {
        self.homes
    }
}

/// The layer made of an environment, with that environment: another one the
/// layer came to by a copy or a move has none. An environment does not
/// change in place while this refers to it.
#[derive(Default)]
pub(crate) struct Layered(std::cell::RefCell<Option<Made>>);

type Made = (Weak<Env>, Option<Arc<Layer>>);

impl Layered {
    fn get(&self, env: &Rc<Env>) -> Option<Option<Arc<Layer>>> {
        match &*self.0.borrow() {
            Some((e, l)) if std::ptr::eq(e.as_ptr(), Rc::as_ptr(env)) => Some(l.clone()),
            _ => None,
        }
    }

    fn set(&self, env: &Rc<Env>, l: Option<Arc<Layer>>) {
        *self.0.borrow_mut() = Some((Rc::downgrade(env), l));
    }
}

impl Clone for Layered {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl std::fmt::Debug for Layered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Layered")
    }
}

impl Home {
    /// The environment of code that runs there.
    pub(super) fn env(&self, lib: Option<super::env::LibMap>) -> Env {
        Env {
            around: self.around.clone(),
            lib,
            ..Env::default()
        }
    }
}

/// The declaration of `c`, or of the outermost instance it is seen through.
fn declared(c: &Container) -> Option<&DeclKey> {
    let Container::Decl(k) = c else { return None };
    match &k.instance {
        Some(j) => declared(&j.container),
        None => Some(k),
    }
}

/// `k` of the uninstantiated package, in the instance `site`.
fn inside(k: &DeclKey, site: &Container, depth: u32) -> DeclKey {
    DeclKey {
        instance: Some(Arc::new(Instance::new(site.clone(), depth))),
        ..k.clone()
    }
}

/// Whether the operation `o` associated with a generic subprogram depends
/// on the block that names it.
pub(super) fn block_operation(db: &dyn Db, o: &Overload) -> bool {
    match o {
        Overload::Decl(k) | Overload::Implicit(Ty::Decl(k), _) => !library_key(db, k),
        Overload::Implicit(..) => false,
    }
}

impl AtHome {
    /// The call there of `k` of the uninstantiated package.
    fn call(self, k: &DeclKey, depth: u32) -> HomeCall {
        HomeCall {
            key: inside(k, &self.name, depth),
            home: self.home,
            up: self.up,
        }
    }
}

impl Ev<'_> {
    /// The home of the package instance `c`, as the block being evaluated
    /// names it: this block. None for one that belongs to a library.
    pub(super) fn home_of(&mut self, c: &Container) -> Option<AtHome> {
        let at = declared(c)?;
        if library_arena(self.db, at.arena) {
            return None;
        }
        let around = self.env.as_ref().and_then(|e| Layer::of(self.db, e));
        Some(AtHome {
            home: Arc::new(Home {
                arena: at.arena,
                around,
            }),
            name: c.clone(),
            up: 0,
        })
    }

    /// The home a call of `key` runs in, and what it calls there, when the
    /// subprogram belongs to a package instance passed to this block and
    /// needs the block that declares the instance.
    pub(super) fn homed_call(&mut self, key: &DeclKey) -> Option<HomeCall> {
        if !self.homes_bound {
            return None;
        }
        let at = (self.inst.cur, key.clone());
        if let Some(found) = self.inst.homed.get(&at) {
            return found.clone();
        }
        let found = self.find_homed(key);
        self.inst.homed.insert(at, found.clone());
        found
    }

    fn find_homed(&mut self, key: &DeclKey) -> Option<HomeCall> {
        let (s, k) = self.scoped(key)?;
        let sc = self.inst.get(s)?;
        let depth = sc.shape()?.inst.depth;
        if let Some(h) = self.closed_home(s) {
            return Some(h.call(&k, depth));
        }
        if !matches!(
            decl_kind(self.db, &k),
            Some(DeclKind::InterfaceSubprogram { .. })
        ) {
            return None;
        }
        let (_, o) = sc.info.subprograms.iter().find(|(f, _)| *f == k)?;
        if block_operation(self.db, o)
            && let Some(h) = sc.elab.as_ref().and_then(|p| p.home.clone())
        {
            return Some(h.call(&k, depth));
        }
        // One named where this instance is declared, which may belong to
        // such a package in turn.
        let Overload::Decl(a) = o else { return None };
        let outer = match &sc.info.outer {
            Some(o) => self.scope_id(o)?,
            None => 0,
        };
        let saved = std::mem::replace(&mut self.inst.cur, outer);
        let found = self.find_homed(a);
        self.inst.cur = saved;
        found
    }

    /// The home of the instance of scope `s`, with its name there, when its
    /// code, or that of an instance it is declared in, reads the block that
    /// declares it.
    fn closed_home(&mut self, s: u32) -> Option<AtHome> {
        let sc = self.inst.get(s)?;
        if let Some(p) = &sc.elab
            && p.opaque
        {
            return p.home.clone();
        }
        if library_level(self.db, &sc.site) {
            return None;
        }
        let Container::Decl(k) = &sc.site else {
            return None;
        };
        let j = k.instance.as_ref()?;
        let outer = self.scope_id(&j.container)?;
        let h = self.closed_home(outer)?;
        Some(AtHome {
            name: Container::Decl(inside(k, &h.name, j.depth)),
            ..h
        })
    }
}
