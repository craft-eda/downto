//! The package instances of the libraries, elaborated (LRM 1076-2008 4.8,
//! 4.9, 14.2, 14.4.2.9): those that are library units and those declared in
//! library packages.
//!
//! An instance whose values wait for a deferred constant reads the package
//! bodies that hold the full declarations, which may read other instances
//! in turn, also each other's. The instances are elaborated by one table
//! with a list of those to elaborate, not inside each other: an instance is
//! elaborated with the values the others have so far, the table notes which
//! it reads, and it is elaborated again when one of them gains a value. An
//! instance without a value makes a reader unknown, never wrong, and a value
//! once found does not change, so the values are the least solution of what
//! the instances read of each other: they depend on neither the order of
//! elaboration nor which is asked for first, and only a declaration that
//! needs its own value stays without one. Each instance is elaborated after
//! those its names lead to, so that without a cycle it is elaborated once.
//!
//! While library packages are elaborated ([`super::env::Library`]), a part
//! reads instances whose actuals read other parts. The same table then
//! elaborates an instance when a part reads it; one that met a part not
//! elaborated yet makes the part wait for it, and is elaborated again when
//! it is read after that.
use super::direct::Ev;
use super::env::{Contexts, Env, LibMap, Library};
use super::packages::ElabPackage;
use super::{
    Issue,
    instance::{InNested, instance_info},
};
use crate::base::{FastMap, FastSet, strict};
use crate::db::{Db, Project};
use crate::hir::{DeclId, DeclKind};
use crate::index::{UnitKind, UnitSource};
use crate::resolve::{Arena, Container, DeclKey};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// An instance elaborated, with the failures found; None when static
/// evaluation gives all its values, or before it is elaborated.
type Found = Option<(Arc<ElabPackage>, Arc<[Issue]>)>;

/// The library package instances elaborated so far.
#[derive(Default)]
pub(crate) struct Instances {
    entries: RefCell<FastMap<Container, Entry>>,
    /// The instances the one being elaborated reads.
    reads: RefCell<Vec<Container>>,
    /// The arenas whose names were followed.
    followed: RefCell<FastSet<Arena>>,
    contexts: RefCell<Contexts>,
    /// While library parts are elaborated, the reports of the reads that
    /// left an instance without a value, each with the arena of the
    /// instance, for a declaration of a part that has none for it.
    unknown: RefCell<Vec<(Arena, Issue)>>,
    /// The one being elaborated.
    current: RefCell<Option<Container>>,
    /// The instances that wait for each other, while their reads of each
    /// other are reported.
    waiting: RefCell<FastSet<Container>>,
}

impl std::fmt::Debug for Instances {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Instances({})", self.entries.borrow().len())
    }
}

struct Entry {
    found: Found,
    until: Until,
}

/// How long the values of an instance hold.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Until {
    /// For good.
    End,
    /// While the library parts make no progress: it read a declaration of a
    /// part not elaborated yet. When that part must be elaborated first,
    /// only for the declaration being elaborated, which waits for it: once
    /// that read is given up, the instance is elaborated again, to report
    /// it.
    Progress { at: Progress, waits: bool },
}

/// Whether `issue` says why a read or call while library packages are
/// elaborated has no value.
pub(crate) fn left_unknown(issue: &Issue) -> bool {
    use super::ops::code;
    matches!(
        issue.code,
        code::DEFERRED_EARLY | code::EARLY | code::NOT_ELABORATED | strict::EARLY_READ
    )
}

/// How far the elaboration of the library parts is.
type Progress = (usize, usize, Option<UnitSource>);

/// An instance in the table being solved.
#[derive(Default)]
struct Node {
    readers: Vec<usize>,
    reads: FastSet<usize>,
    elaborated: bool,
    queued: bool,
    /// Whether it read a declaration of a library part not elaborated yet.
    open: bool,
    /// How often its values changed.
    changes: usize,
}

impl Instances {
    /// Why the instances read since the last call had no value: the reads
    /// that close a cycle of the library parts, or else the first without
    /// a value.
    pub(crate) fn take_unknown(&self) -> Vec<(Arena, Issue)> {
        let mut found = self.unknown.take();
        let cycle = |i: &Issue| {
            matches!(
                i.code,
                super::ops::code::DEFERRED_EARLY | super::ops::code::EARLY | strict::EARLY_READ
            )
        };
        if found.iter().any(|(_, i)| cycle(i)) {
            found.retain(|(_, i)| cycle(i));
        } else {
            found.truncate(1);
        }
        found
    }

    /// The instance `site` as the one being elaborated reads it.
    pub(super) fn read(&self, site: &Container) -> Option<Arc<ElabPackage>> {
        self.reads.borrow_mut().push(site.clone());
        let entries = self.entries.borrow();
        let (p, _) = entries.get(site)?.found.as_ref()?;
        Some(p.clone())
    }

    /// The instance `site` as a library part being elaborated reads it.
    pub(super) fn read_by_part(
        self: &Rc<Self>,
        db: &dyn Db,
        project: Project,
        library: &Rc<Library>,
        site: &Container,
    ) -> Option<Arc<ElabPackage>> {
        if !self.holds(site, Some(library)) {
            let env = Env {
                library: Some(library.clone()),
                ..Env::default()
            };
            self.solve(db, project, env, vec![site.clone()]);
        }
        let entries = self.entries.borrow();
        let (p, _) = entries.get(site)?.found.as_ref()?;
        Some(p.clone())
    }

    /// Whether the entry of `site` holds.
    fn holds(&self, site: &Container, library: Option<&Rc<Library>>) -> bool {
        match self.entries.borrow().get(site).map(|e| e.until) {
            None => false,
            Some(Until::End) => true,
            Some(Until::Progress { at, waits }) => {
                library.is_some_and(|l| at == progress(l) && (!waits || l.probing()))
            }
        }
    }

    /// Elaborate `roots` and every instance they read in the environment
    /// `env`, until no value changes.
    fn solve(self: &Rc<Self>, db: &dyn Db, project: Project, mut env: Env, roots: Vec<Container>) {
        let library = env.library.clone();
        env.instances = Some(self.clone());
        let env = Rc::new(env);
        let mut sites: Vec<Container> = Vec::new();
        let mut nodes: Vec<Node> = Vec::new();
        let mut ids: FastMap<Container, usize> = FastMap::default();
        // The next to elaborate last.
        let mut todo: Vec<usize> = Vec::new();
        let mut found = roots;
        loop {
            // New instances, those their names lead to on top.
            let mut order = Vec::new();
            let mut listed: FastSet<Container> = FastSet::default();
            for site in std::mem::take(&mut found) {
                for s in self.order(db, project, site) {
                    if !ids.contains_key(&s)
                        && !self.holds(&s, library.as_ref())
                        && listed.insert(s.clone())
                    {
                        order.push(s);
                    }
                }
            }
            while let Some(s) = order.pop() {
                self.entries.borrow_mut().remove(&s);
                ids.insert(s.clone(), sites.len());
                todo.push(sites.len());
                sites.push(s);
                nodes.push(Node {
                    queued: true,
                    ..Node::default()
                });
            }
            let Some(i) = todo.pop() else { break };
            nodes[i].queued = false;
            self.reads.borrow_mut().clear();
            let before = library.as_ref().map(|l| l.unsettled.get());
            let value = self.elaborate(db, project, &env, &sites[i]);
            nodes[i].open |= library.as_ref().map(|l| l.unsettled.get()) != before;
            if library.is_some()
                && let Some((_, issues)) = &value
            {
                let arena = arena_of(&sites[i]);
                let mut unknown = self.unknown.borrow_mut();
                for x in issues.iter() {
                    let x = (arena, x.clone());
                    if left_unknown(&x.1) && !unknown.contains(&x) {
                        unknown.push(x);
                    }
                }
            }
            nodes[i].elaborated = true;
            for r in self.reads.take() {
                match ids.get(&r) {
                    Some(&j) => {
                        if nodes[i].reads.insert(j) {
                            nodes[j].readers.push(i);
                        }
                    }
                    None if self.holds(&r, library.as_ref()) => {
                        let entries = self.entries.borrow();
                        let lasts = entries.get(&r).is_some_and(|e| e.until == Until::End);
                        // What it takes from values that may change may
                        // change with them.
                        nodes[i].open |= !lasts;
                    }
                    None => {
                        // Not elaborated yet: this one is elaborated again
                        // if that gives it a value.
                        let j = sites.len();
                        ids.insert(r.clone(), j);
                        sites.push(r.clone());
                        nodes.push(Node {
                            readers: vec![i],
                            queued: true,
                            ..Node::default()
                        });
                        nodes[i].reads.insert(j);
                        todo.push(j);
                        found.push(r);
                    }
                }
            }
            let mut entries = self.entries.borrow_mut();
            let entry = entries.entry(sites[i].clone()).or_insert(Entry {
                found: None,
                until: Until::End,
            });
            let changed = match (&entry.found, &value) {
                (Some((a, _)), Some((b, _))) => a != b,
                (None, None) => false,
                _ => true,
            };
            let size = value.as_ref().map_or(0, |(p, _)| p.size());
            entry.found = value;
            drop(entries);
            if !changed {
                continue;
            }
            // Each change gives a value to a declaration without one.
            nodes[i].changes += 1;
            let known = nodes[i].changes <= size + 2;
            debug_assert!(known, "the values of a package instance do not settle");
            if !known {
                continue;
            }
            for r in nodes[i].readers.clone() {
                if nodes[r].elaborated && !nodes[r].queued {
                    nodes[r].queued = true;
                    todo.push(r);
                }
            }
        }
        // What an instance reads of one whose values may still change may
        // change too.
        let Some(library) = library else {
            self.report_cycles(db, project, &env, &sites, &nodes);
            return;
        };
        let mut open: Vec<usize> = (0..nodes.len()).filter(|&i| nodes[i].open).collect();
        let until = Until::Progress {
            at: progress(&library),
            waits: library.probing(),
        };
        while let Some(i) = open.pop() {
            for r in std::mem::take(&mut nodes[i].readers) {
                if !std::mem::replace(&mut nodes[r].open, true) {
                    open.push(r);
                }
            }
            if let Some(e) = self.entries.borrow_mut().get_mut(&sites[i]) {
                e.until = until;
            }
        }
    }

    /// Report the reads that leave declarations of instances that read each
    /// other without a value: each is of a declaration whose elaboration
    /// waits, in every order of the instances, for the one that reads it
    /// (LRM 14.2, 14.4.1).
    fn report_cycles(
        &self,
        db: &dyn Db,
        project: Project,
        env: &Rc<Env>,
        sites: &[Container],
        nodes: &[Node],
    ) {
        let reads: Vec<Vec<usize>> = nodes
            .iter()
            .map(|n| {
                let mut to: Vec<usize> = n.reads.iter().copied().collect();
                to.sort_unstable();
                to
            })
            .collect();
        for cycle in crate::resolve::components(&reads) {
            let lacks = |&i: &usize| {
                let entries = self.entries.borrow();
                let found = entries.get(&sites[i]).and_then(|e| e.found.as_ref());
                found.is_some_and(|(p, _)| p.lacks_values())
            };
            if cycle.len() < 2 || !cycle.iter().any(lacks) {
                continue;
            }
            *self.waiting.borrow_mut() = cycle.iter().map(|&i| sites[i].clone()).collect();
            for i in cycle {
                let value = self.elaborate(db, project, env, &sites[i]);
                if let (Some((_, issues)), Some(e)) =
                    (value, self.entries.borrow_mut().get_mut(&sites[i]))
                    && let Some(found) = &mut e.found
                {
                    found.1 = issues;
                }
            }
            self.waiting.borrow_mut().clear();
        }
    }

    /// Whether `site` is, or is declared in, one of the instances that wait
    /// for each other.
    pub(super) fn waits_with(&self, site: &Container) -> bool {
        let waiting = self.waiting.borrow();
        self.any_around(site, |c| waiting.contains(c))
    }

    /// Whether `site` is, or is declared in, the instance being elaborated.
    pub(super) fn elaborates(&self, site: &Container) -> bool {
        let current = self.current.borrow();
        self.any_around(site, |c| current.as_ref() == Some(c))
    }

    fn any_around(&self, site: &Container, is: impl Fn(&Container) -> bool) -> bool {
        let mut at = Some(site);
        while let Some(c) = at {
            if is(c) {
                return true;
            }
            at = match c {
                Container::Decl(k) => k.instance.as_ref().map(|i| &i.container),
                Container::Unit(_) => None,
            };
        }
        false
    }

    /// The instance `site` elaborated with the values the others have.
    fn elaborate(&self, db: &dyn Db, project: Project, env: &Rc<Env>, site: &Container) -> Found {
        db.note_execution("library_instance");
        let arena = arena_of(site);
        let mut at = Ev::elaborating(
            db,
            project,
            arena,
            env.clone(),
            &mut self.contexts.borrow_mut(),
        );
        // The declarations of the arena are reported where they are
        // elaborated; an actual that fails is reported here.
        at.inst.outside = vec![true; at.decl_count()];
        let outer = self.current.replace(Some(site.clone()));
        let found = at.elaborate_package(site);
        self.current.replace(outer);
        let (p, mut issues) = found?;
        issues.append(&mut at.issues);
        Some((p, issues.into()))
    }

    /// `root` after the instances its names lead to, directly or through
    /// packages and subprograms: the order in which they are elaborated
    /// first, which only spares elaborating one again.
    fn order(&self, db: &dyn Db, project: Project, root: Container) -> Vec<Container> {
        enum Step {
            Site(Container),
            Arena(Arena),
            Leave(Container),
        }
        let mut out = Vec::new();
        let mut seen: FastSet<Container> = FastSet::default();
        let mut todo = vec![Step::Site(root)];
        while let Some(step) = todo.pop() {
            match step {
                Step::Leave(s) => out.push(s),
                Step::Site(s) => {
                    if !seen.insert(s.clone()) {
                        continue;
                    }
                    let arena = arena_of(&s);
                    let info = instance_info(db, project, s.clone());
                    // One declared in an uninstantiated package is
                    // elaborated with the instances of that package.
                    if !matches!(&s, Container::Decl(k) if in_uninstantiated(db, project, k)) {
                        todo.push(Step::Leave(s));
                    }
                    todo.push(Step::Arena(arena));
                    if let Some(shape) = &info.shape {
                        todo.push(Step::Arena(shape.spec));
                        todo.extend(shape.body.map(Step::Arena));
                    }
                }
                Step::Arena(a) => {
                    if bundled(db, a) || !self.followed.borrow_mut().insert(a) {
                        continue;
                    }
                    let (file, ast, key) = crate::infer::split(a);
                    let names = super::arena_names_query(db, project, file, ast, key);
                    for u in names.units() {
                        if crate::resolve::unit_id(db, u)
                            .is_some_and(|i| i.kind == UnitKind::PackageInstance)
                        {
                            todo.push(Step::Site(Container::Unit(u)));
                        }
                    }
                    let mut once: FastSet<&DeclKey> = FastSet::default();
                    for k in names.decls() {
                        if !once.insert(k) {
                            continue;
                        }
                        if let Some(j) = &k.instance {
                            let mut c = &j.container;
                            while let Container::Decl(d) = c
                                && let Some(j) = &d.instance
                            {
                                c = &j.container;
                            }
                            if super::packages::library_level(db, c) {
                                todo.push(Step::Site(c.clone()));
                            }
                        }
                        let base = k.uninstantiated();
                        // A bundled library names no instance of the project.
                        if bundled(db, base.arena) {
                            continue;
                        }
                        let p = &base.which.profile;
                        if (p.starts_with("function(") || p.starts_with("procedure("))
                            && let Some(b) =
                                crate::ir::subprogram_body_query(db, project, base.clone())
                        {
                            todo.push(Step::Arena(Arena::Body(b)));
                        }
                        if super::packages::library_arena(db, base.arena) {
                            todo.push(Step::Arena(base.arena));
                            if let Some((b, _)) = super::deferred_full_query(db, project, base) {
                                todo.push(Step::Arena(b));
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

fn progress(library: &Library) -> Progress {
    (
        library.elaborated.borrow().len(),
        library.given.get(),
        library.current.get(),
    )
}

/// The arena that declares the instance `site`.
fn arena_of(site: &Container) -> Arena {
    match site {
        Container::Unit(u) => Arena::Unit(*u),
        Container::Decl(k) => k.arena,
    }
}

fn bundled(db: &dyn Db, arena: Arena) -> bool {
    matches!(arena.unit().file.origin(db), crate::db::Origin::Bundled(_))
}

/// The library package instances of a project whose elaboration gives
/// values static evaluation does not, and the failures it finds, each with
/// the arena of the instantiation.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct LibraryInstances {
    pub(super) packages: FastMap<Container, Arc<ElabPackage>>,
    pub(crate) issues: Vec<(Arena, Issue)>,
}

impl LibraryInstances {
    /// Hash the instances in `state`, whatever the order of the map.
    pub(super) fn hash_packages(&self, state: &mut impl std::hash::Hasher) {
        use std::hash::{BuildHasher, Hash};
        let one = std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default();
        let all = (self.packages.iter()).fold(0u64, |h, p| h.wrapping_add(one.hash_one(p)));
        all.hash(state);
    }
}

/// Every library package instance of the project outside the bundled
/// libraries, elaborated with the values static evaluation gives library
/// packages.
#[salsa::tracked(returns(clone))]
pub(crate) fn library_instances_query(db: &dyn Db, project: Project) -> Arc<LibraryInstances> {
    db.note_execution("library_instances");
    Arc::new(library_instances(db, project, None))
}

/// The library package instance `site`, elaborated: None when static
/// evaluation gives all its values.
#[salsa::tracked(returns(clone))]
pub(crate) fn library_instance_query(
    db: &dyn Db,
    project: Project,
    site: Container,
) -> Option<Arc<ElabPackage>> {
    library_instances_query(db, project)
        .packages
        .get(&site)
        .cloned()
}

/// The library package instances of the project, elaborated with the values
/// `lib` elaboration gave library packages.
pub(crate) fn library_instances(
    db: &dyn Db,
    project: Project,
    lib: Option<LibMap>,
) -> LibraryInstances {
    let sites = library_sites(db, project);
    let table = Rc::new(Instances::default());
    if !sites.is_empty() {
        let env = Env {
            lib,
            ..Env::default()
        };
        table.solve(db, project, env, sites.clone());
    }
    let mut out = LibraryInstances::default();
    let mut entries = table.entries.take();
    for site in sites {
        let Some(Entry {
            found: Some((p, issues)),
            ..
        }) = entries.remove(&site)
        else {
            continue;
        };
        let arena = arena_of(&site);
        out.issues.extend(issues.iter().map(|i| (arena, i.clone())));
        out.packages.insert(site, p);
    }
    out
}

/// The package instances of the project outside the bundled libraries that
/// are library units or are declared in library packages, but not in
/// uninstantiated ones, in the order of the text.
fn library_sites(db: &dyn Db, project: Project) -> Vec<Container> {
    let mut out = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), crate::db::Origin::Bundled(_)) {
            continue;
        }
        for s in crate::index::file_units(db, file).units().iter() {
            let u = UnitSource { file, ast: s.ast };
            match s.kind {
                UnitKind::PackageInstance => out.push(Container::Unit(u)),
                UnitKind::Package | UnitKind::PackageBody => {
                    declared_sites(db, project, u, &mut out);
                }
                _ => {}
            }
        }
    }
    out
}

/// Whether the declaration `k` is in an uninstantiated package and seen
/// through no instance of it.
pub(crate) fn in_uninstantiated(db: &dyn Db, project: Project, k: &DeclKey) -> bool {
    k.instance.is_none()
        && (super::packages::generic_unit(db, project, k.arena.unit())
            || in_nested_uninstantiated(db, project, k))
}

/// Whether the declaration `k` is in an uninstantiated package that its own
/// arena declares, and seen through no instance of it.
pub(crate) fn in_nested_uninstantiated(db: &dyn Db, project: Project, k: &DeclKey) -> bool {
    let (file, ast, key) = crate::infer::split(k.arena);
    k.instance.is_none()
        && crate::resolve::table_query(db, file, ast, key)
            .find(k)
            .is_some_and(|d| InNested::of(db, project, k.arena).has(d.0 as usize))
}

/// Whether a package on the way to the declaration `k` is uninstantiated:
/// one that declares `k`, or the instance `k` is seen through, and so on.
/// `lowered` are the bodies of subprograms that are known to be of no such
/// package themselves.
pub(crate) fn by_uninstantiated(
    db: &dyn Db,
    project: Project,
    k: &DeclKey,
    lowered: &dyn Fn(Arena) -> bool,
) -> bool {
    let mut at = Some(k.clone());
    while let Some(k) = at.take() {
        let own = k.uninstantiated();
        let (file, ast, key) = crate::infer::split(own.arena);
        let depth = k.instance.as_ref().map_or(0, |i| i.depth as usize);
        let found = crate::resolve::table_query(db, file, ast, key).find(&own);
        // The package an instance is of has the region path of that length.
        let nested = InNested::of(db, project, own.arena);
        if found.is_some_and(|d| nested.depth(d.0 as usize) > depth) {
            return true;
        }
        at = match (&k.instance, own.arena) {
            (Some(i), _) => match &i.container {
                Container::Decl(c) => Some(c.clone()),
                // A generic package given for an instance, which is an error.
                Container::Unit(u) => return super::packages::generic_unit(db, project, *u),
            },
            (None, Arena::Unit(u)) => return super::packages::generic_unit(db, project, u),
            (None, Arena::Body(_)) if lowered(own.arena) => None,
            (None, Arena::Body(b)) => {
                let scope = crate::hir::body_scope(db, b);
                let arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
                let (file, ast, key) = crate::infer::split(arena);
                match scope.decl {
                    Some(d) => crate::resolve::table_query(db, file, ast, key)
                        .key(d)
                        .cloned(),
                    None => return super::packages::generic_unit(db, project, b.unit()),
                }
            }
        };
    }
    false
}

/// The package instances declared in the package or package body `u`, but
/// not in an uninstantiated package.
fn declared_sites(db: &dyn Db, project: Project, u: UnitSource, out: &mut Vec<Container>) {
    let tree = crate::hir::item_tree(db, u);
    if !tree
        .decls
        .iter()
        .any(|d| d.kind == DeclKind::PackageInstance)
        || super::packages::generic_unit(db, project, u)
    {
        return;
    }
    let (file, ast, key) = crate::infer::split(Arena::Unit(u));
    let table = crate::resolve::table_query(db, file, ast, key);
    let nested = InNested::of(db, project, Arena::Unit(u));
    for (i, d) in tree.decls.iter().enumerate() {
        if d.kind != DeclKind::PackageInstance || nested.has(i) {
            continue;
        }
        if let Some(k) = table.key(DeclId(i as u32)) {
            out.push(Container::Decl(k.clone()));
        }
    }
}
