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
use crate::index::UnitKind;
use crate::resolve::{Arena, Container, DeclKey, Instance, RegionSeg};
use crate::ty::{Overload, Ty, decl_kind};
use std::rc::{Rc, Weak};
use std::sync::Arc;

/// What elaboration gave the declarations visible at a place of a block.
#[derive(Debug)]
pub(crate) struct Home {
    hash: u64,
    /// The arena of the place.
    pub(super) arena: Arena,
    decls: FastMap<DeclKey, DeclVal>,
    aliases: FastMap<DeclKey, Sub>,
    packages: FastMap<Container, PackageActual>,
}

/// The home of the packages declared at one place, as last captured: the
/// environment and the number of declarations evaluated then, and the
/// region of the place.
pub(super) type Captured = (Weak<Env>, usize, Arc<[RegionSeg]>, Arc<Home>);

/// The home of a package instance, and its name there.
pub(super) type AtHome = (Arc<Home>, Container);

impl PartialEq for Home {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::eq(self, o)
            || self.hash == o.hash
                && self.arena == o.arena
                && self.decls == o.decls
                && self.aliases == o.aliases
                && self.packages == o.packages
    }
}

impl Eq for Home {}

impl std::hash::Hash for Home {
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

/// What a call runs in a home, and that home, if it needs one.
pub(super) type Homed = Option<(Arc<Home>, DeclKey)>;

impl Home {
    /// The declarations of `env`, and `own` of the block evaluated since,
    /// visible where `at` is declared.
    fn new(db: &dyn Db, env: Option<&Env>, own: Vec<(DeclKey, DeclVal)>, at: &DeclKey) -> Self {
        let entity = unit_kind(db, at.arena) == Some(UnitKind::Entity);
        let visible = |k: &DeclKey| {
            if k.arena == at.arena {
                at.region.starts_with(&k.region)
            } else {
                // An entity declaration sees nothing of its architecture.
                !entity || unit_kind(db, k.arena) != Some(UnitKind::Architecture)
            }
        };
        let mut out = Self {
            hash: 0,
            arena: at.arena,
            decls: FastMap::default(),
            aliases: FastMap::default(),
            packages: FastMap::default(),
        };
        out.decls
            .extend(own.into_iter().filter(|(k, _)| visible(k)));
        let mut next = env;
        while let Some(env) = next {
            // The innermost block comes first.
            for (k, v) in env.decls.iter().filter(|(k, _)| visible(k)) {
                out.decls.entry(k.clone()).or_insert_with(|| v.clone());
            }
            for (k, v) in env.aliases.iter().filter(|(k, _)| visible(k)) {
                out.aliases.entry(k.clone()).or_insert_with(|| v.clone());
            }
            for (c, p) in &env.packages {
                if declared(c).is_none_or(visible) {
                    out.packages.entry(c.clone()).or_insert_with(|| p.clone());
                }
            }
            next = env.parent.as_deref();
        }
        out.hash = hash_map(&out.decls)
            .wrapping_add(hash_map(&out.aliases).rotate_left(1))
            .wrapping_add(hash_map(&out.packages).rotate_left(2));
        out
    }

    /// The environment of code that runs there.
    pub(super) fn env(&self, lib: Option<super::env::LibMap>) -> Env {
        let mut env = Env {
            decls: self.decls.clone(),
            aliases: self.aliases.clone(),
            lib,
            ..Env::default()
        };
        for (c, p) in &self.packages {
            env.bind_placed(c.clone(), p.clone());
        }
        env
    }
}

fn unit_kind(db: &dyn Db, arena: Arena) -> Option<UnitKind> {
    crate::resolve::unit_id(db, arena.unit()).map(|i| i.kind)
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

impl Ev<'_> {
    /// The home of the package instance `c`, as the block being evaluated
    /// names it: this block. None for one that belongs to a library.
    pub(super) fn home_of(&mut self, c: &Container) -> Option<AtHome> {
        let at = declared(c)?;
        if library_arena(self.db, at.arena) {
            return None;
        }
        let env = self.env.clone();
        let own = self.evaluated();
        // The packages one place passes are passed with one home.
        let known = self.journal.len();
        if let Some((e, n, region, h)) = &self.captured
            && *n == known
            && h.arena == at.arena
            && *region == at.region
            && env
                .as_ref()
                .is_some_and(|x| std::ptr::eq(Rc::as_ptr(x), e.as_ptr()))
        {
            return Some((h.clone(), c.clone()));
        }
        let home = Arc::new(Home::new(self.db, env.as_deref(), own, at));
        self.db
            .note_steps("elab package home", home.decls.len() + home.packages.len());
        // Not kept alive here: a block extends its environment in place.
        self.captured = env.map(|e| (Rc::downgrade(&e), known, at.region.clone(), home.clone()));
        Some((home, c.clone()))
    }

    /// The home a call of `key` runs in, and what it calls there, when the
    /// subprogram belongs to a package instance passed to this block and
    /// needs the block that declares the instance.
    pub(super) fn homed_call(&mut self, key: &DeclKey) -> Option<(Arc<Home>, DeclKey)> {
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

    fn find_homed(&mut self, key: &DeclKey) -> Option<(Arc<Home>, DeclKey)> {
        let (s, k) = self.scoped(key)?;
        let sc = self.inst.get(s)?;
        let depth = sc.shape()?.inst.depth;
        if let Some((h, name)) = self.closed_home(s) {
            return Some((h, inside(&k, &name, depth)));
        }
        if !matches!(
            decl_kind(self.db, &k),
            Some(DeclKind::InterfaceSubprogram { .. })
        ) {
            return None;
        }
        let (_, o) = sc.info.subprograms.iter().find(|(f, _)| *f == k)?;
        if block_operation(self.db, o)
            && let Some((h, name)) = sc.elab.as_ref().and_then(|p| p.home.clone())
        {
            return Some((h, inside(&k, &name, depth)));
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
        let (h, name) = self.closed_home(outer)?;
        Some((h, Container::Decl(inside(k, &name, j.depth))))
    }
}
