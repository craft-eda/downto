//! External names (LRM 8.7): each one bound, at elaboration, to the object
//! its pathname denotes in the design hierarchy.
//!
//! One query elaborates one design entity for one header, and an external
//! name may denote an object of any other instance, so binding happens
//! between queries. Each query records the objects its concurrent regions
//! declare and the external names it meets: those evaluated during
//! elaboration, with the place in the order of elaboration where each is
//! read, and those left to simulation. The walk indexes every region of
//! the hierarchy by path, binds every name, checks it, and gives each
//! instance what its names were bound to as part of its header: the value
//! of each external constant, the object of each signal or variable, and
//! the drivers that processes elsewhere have on its signals through
//! external names. A name whose object is in its own instance or below it
//! is read within the query as elaboration reaches the object, and the
//! walk gives each instance the values the instances before it have in the
//! same walk. The walk is repeated until no header changes.
use super::block::Block;
use super::{ElabIssue, code};
use crate::base::Name;
use crate::db::{Db, Project};
use crate::eval::subtype::Pairs;
use crate::eval::{Const, ExtBind, ExtKey, ExtMap, ExtWhat, HomeName, Severity, Stop, Sub};
use crate::hir::{self, BodyId, DeclKind, Expr, ExprId, ExternalClass, Owner, PathKind, RegionId};
use crate::index::UnitSource;
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey, Def, Res, Site};
use std::rc::Rc;
use std::sync::Arc;

/// The class of an object a concurrent region declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    Constant,
    Signal,
    /// A variable, and whether it is shared.
    Variable(bool),
    /// Another named entity: the word for it.
    Other(&'static str),
}

impl Class {
    fn word(self) -> &'static str {
        match self {
            Class::Constant => "a constant",
            Class::Signal => "a signal",
            Class::Variable(true) => "a shared variable",
            Class::Variable(false) => "a variable",
            Class::Other(w) => w,
        }
    }
}

/// One object of a concurrent region of an instance: a generic, port,
/// signal, constant or shared variable, or another declaration whose
/// simple name an external name may give.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Obj {
    /// The path of the region relative to the instance.
    pub rel: Arc<str>,
    pub name: Name,
    pub class: Class,
    pub key: DeclKey,
    /// The subtype of a signal, variable or constant.
    pub sub: Option<Sub>,
    /// The value of a constant, or why it is not known.
    pub value: Option<Result<Const, Stop>>,
    /// Its place in the order of elaboration of the instance: the
    /// declaration or statement, and within a header the generic or port
    /// (LRM 14.3.2, 14.3.3), or 0.
    pub tick: u32,
    pub place: u32,
}

/// How an external name is met during the elaboration of its instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    /// Only in code that runs during simulation.
    Runtime,
    /// Elaboration needs the object, but not its value: an alias, a
    /// sensitivity list, the target of a driver.
    Bind,
    /// Read during elaboration, or associated as a port actual: each such
    /// read is an [`ExtRead`].
    Read,
}

/// The value of the index of a pathname element, its type, and the value
/// as a literal.
pub type IndexValue = (i64, crate::ty::Ty, String);

/// One external name of an instance, as its query meets it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtUse {
    /// The path of the innermost concurrent region of the name, relative
    /// to the instance; for a name in an instance above, of the region
    /// whose elaboration reads it.
    pub rel: Arc<str>,
    pub key: ExtKey,
    pub role: Role,
    /// The value and type of the index of each pathname element that has
    /// one, by element.
    pub index: Vec<Option<Result<IndexValue, Stop>>>,
    /// The subtype of its subtype indication.
    pub view: Result<Sub, Stop>,
}

/// Where an external name is read during elaboration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReadKind {
    /// In a declaration, a header or a statement of a concurrent region,
    /// or in a subprogram called there.
    #[default]
    Elab,
    /// In the declarative part of a process (LRM 14.5.5).
    Process,
}

/// One read, during elaboration, of an external name or of an alias of
/// one (LRM 14.2): the object must be elaborated already.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtRead {
    /// The name, by its index in the instance's names.
    pub name: usize,
    /// Its place in the order of elaboration of the instance.
    pub tick: u32,
    pub place: u32,
    /// The name that reads: the external name, or a name of an alias.
    pub arena: Arena,
    pub at: crate::eval::Loc,
    /// The alias read, if it is one.
    pub alias: Option<Name>,
    pub kind: ReadKind,
}

/// A driver that a process of one instance has, through an external
/// name, on a signal of another.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Remote {
    /// The path of the signal.
    pub target: Arc<str>,
    pub lo: u64,
    pub hi: u64,
    /// The process or port, as a word and its path relative to its
    /// instance.
    pub who: (String, String),
    pub at: (Arena, crate::eval::Loc),
}

/// A driver on a signal of an instance from a process of another.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Incoming {
    pub rel: Arc<str>,
    pub name: Name,
    pub lo: u64,
    pub hi: u64,
    /// The process, by its path.
    pub who: String,
    pub at: (Arena, crate::eval::Loc),
}

/// What the walk gives an instance of the binding of external names: what
/// each of its names was bound to, by region, and the drivers that other
/// instances have on its signals.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ExtIn {
    pub binds: Vec<(Arc<str>, ExtKey, ExtBind)>,
    pub incoming: Vec<Incoming>,
    /// The object aliases of signals that library packages declare.
    pub aliases: Arc<[LibraryAlias]>,
    /// The values elaboration gave the declarations of library packages
    /// that static evaluation left to it (LRM 14.2), in the order of
    /// their elaboration.
    pub lib: crate::eval::LibValues,
    /// What the walk gives each instance below this one that an external
    /// name of this one reaches through, by its path from this one: what a
    /// read of such a name during elaboration elaborates it with.
    pub below: Vec<(Arc<str>, Arc<ExtIn>)>,
}

/// One external name of a region, for the dump: its class, pathname and
/// subtype as written and evaluated, and the path of its object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtLine {
    pub class: &'static str,
    pub path: String,
    pub view: String,
    pub target: Option<Arc<str>>,
}

/// One external name of a design unit and the concurrent region of the
/// unit it occurs in.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtSite {
    pub arena: Arena,
    pub expr: ExprId,
    pub region: RegionId,
    /// Whether it is in the generic or port clause of an entity, whose
    /// instance's header is elaborated by the instance above.
    pub header: bool,
}

/// The external names of a design unit, each with its innermost
/// concurrent region (LRM 8.7): the unit, a block statement or the body of
/// a generate statement.
#[salsa::tracked(returns(clone))]
pub fn external_sites_query(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<[ExtSite]> {
    let mut out = Vec::new();
    for arena in crate::eval::unit_arenas(db, unit) {
        let n = match arena {
            Arena::Unit(u) => hir::decl_exprs(db, u)
                .exprs
                .iter()
                .filter(|e| matches!(e, Expr::External { .. }))
                .count(),
            Arena::Body(b) => hir::body(db, b)
                .exprs
                .iter()
                .filter(|e| matches!(e, Expr::External { .. }))
                .count(),
        };
        if n == 0 {
            continue;
        }
        let header = match arena {
            Arena::Unit(u) => header_exprs(db, u),
            Arena::Body(_) => crate::base::FastSet::default(),
        };
        let resolved = crate::ty::narrowed(db, project, arena);
        let mut seen = crate::base::FastSet::default();
        for u in &resolved.uses {
            let Site::Path(a, e, _) = u.site else {
                continue;
            };
            if a != arena || !seen.insert(e) {
                continue;
            }
            let Some(f) = u.at else {
                continue;
            };
            if let Some(region) = concurrent_region(db, f.scope.arena, f.scope.region) {
                out.push(ExtSite {
                    arena,
                    expr: e,
                    region,
                    header: header.contains(&e),
                });
            }
        }
    }
    out.sort_by_key(|s| (s.region.0, s.expr.0));
    Arc::from(out)
}

/// The expressions of the generic and port clauses of the root region of
/// unit `u`, those of an entity's header: their subtype indications and
/// default expressions with every expression within them.
fn header_exprs(db: &dyn Db, u: UnitSource) -> crate::base::FastSet<ExprId> {
    let tree = hir::item_tree(db, u);
    let data = hir::decl_exprs(db, u);
    let mut todo = Vec::new();
    for (i, d) in data.decls.iter().enumerate() {
        let r = tree.region_of_decl(hir::DeclId(i as u32));
        let in_list = tree.regions.get(r.0 as usize).is_some_and(|x| {
            matches!(x.owner, Owner::Interface(_)) && x.parent == Some(hir::ItemTree::ROOT)
        });
        if let (true, hir::DeclData::Object { subtype, init }) = (in_list, d) {
            todo.push(*subtype);
            todo.extend(*init);
        }
    }
    let mut out = crate::base::FastSet::default();
    while let Some(e) = todo.pop() {
        if !out.insert(e) {
            continue;
        }
        if let Some(x) = data.exprs.get(e.0 as usize) {
            crate::infer::expr_children(x, &mut todo);
        }
    }
    out
}

/// Whether `r` is a concurrent region (LRM 8.7): the unit, a block, the
/// block of a generate statement, or a package declared immediately within
/// a concurrent region.
fn concurrent(tree: &hir::ItemTree, r: RegionId) -> bool {
    let mut r = r;
    for _ in 0..4096 {
        let Some(data) = tree.regions.get(r.0 as usize) else {
            return false;
        };
        match data.owner {
            Owner::Unit(_)
            | Owner::Block { .. }
            | Owner::ForGenerate { .. }
            | Owner::Alternative { .. } => return true,
            Owner::Decl(d) if matches!(tree.decl(d).kind, DeclKind::Package { generic: false }) => {
                let Some(p) = data.parent else {
                    return false;
                };
                r = p;
            }
            _ => return false,
        }
    }
    false
}

/// The innermost concurrent region around `region` of `arena`, in the
/// item tree of the unit.
fn concurrent_region(db: &dyn Db, arena: Arena, region: RegionId) -> Option<RegionId> {
    let (mut arena, mut region) = (arena, region);
    for _ in 0..256 {
        match arena {
            Arena::Body(BodyId::Concurrent(u)) => arena = Arena::Unit(u),
            Arena::Body(_) => (arena, region) = crate::resolve::body_parent(db, arena)?,
            Arena::Unit(u) => {
                let tree = hir::item_tree(db, u);
                let mut r = region;
                for _ in 0..4096 {
                    if concurrent(&tree, r) {
                        return Some(r);
                    }
                    r = tree.regions.get(r.0 as usize)?.parent?;
                }
                return None;
            }
        }
    }
    None
}

/// The design unit `arena` is in.
fn unit_of(db: &dyn Db, arena: Arena) -> Option<UnitSource> {
    let mut arena = arena;
    for _ in 0..256 {
        match arena {
            Arena::Unit(u) | Arena::Body(BodyId::Concurrent(u)) => return Some(u),
            Arena::Body(_) => arena = crate::resolve::body_parent(db, arena)?.0,
        }
    }
    None
}

/// The concurrent regions of the instance at `home` around a place in it,
/// `inner` from it.
struct Around<'i> {
    db: &'i dyn Db,
    home: &'i str,
    inner: &'i str,
    /// The entity and architecture of the instance.
    units: &'i [UnitSource],
}

impl Around<'_> {
    /// The path of the concurrent region `r` of `unit`, one of the units of
    /// the instance, which is around the place or a package declared in one
    /// that is.
    fn region(&self, unit: UnitSource, r: RegionId) -> Option<String> {
        if !self.units.contains(&unit) {
            return None;
        }
        let tree = hir::item_tree(self.db, unit);
        let mut packages = Vec::new();
        let mut blocks = 0;
        let mut at = Some(r);
        for _ in 0..4096 {
            let Some(id) = at else { break };
            let data = tree.regions.get(id.0 as usize)?;
            match data.owner {
                Owner::Block { .. } | Owner::ForGenerate { .. } | Owner::Alternative { .. } => {
                    blocks += 1;
                }
                Owner::Decl(d) if blocks == 0 => {
                    packages.push(super::walk::segment(tree.decl(d).name.as_ref()?));
                }
                _ => {}
            }
            at = data.parent;
        }
        let end = match blocks {
            0 => 0,
            n => (self.inner.match_indices(':').map(|(i, _)| i))
                .chain([self.inner.len()])
                .nth(n)?,
        };
        let mut out = format!("{}{}", self.home, &self.inner[..end]);
        for p in packages.iter().rev() {
            out.push(':');
            out.push_str(p);
        }
        Some(out)
    }

    /// The path of the innermost concurrent region within the package
    /// instance `c`: the instance, or the region around the declaration it
    /// is in when it is not immediately within one.
    fn instance(&self, c: &crate::resolve::Container) -> Option<String> {
        let crate::resolve::Container::Decl(k) = c else {
            return None;
        };
        let outer = match &k.instance {
            Some(j) => self.instance(&j.container)?,
            None => {
                let base = k.uninstantiated();
                let (f, a, kk) = crate::infer::split(base.arena);
                let d = crate::resolve::table_query(self.db, f, a, kk).find(&base)?;
                let unit = unit_of(self.db, k.arena)?;
                let at = match k.arena {
                    Arena::Unit(u) => hir::item_tree(self.db, u).region_of_decl(d),
                    Arena::Body(_) => hir::ItemTree::ROOT,
                };
                let r = concurrent_region(self.db, k.arena, at)?;
                let region = self.region(unit, r)?;
                if r != at || !matches!(k.arena, Arena::Unit(_)) {
                    return Some(region);
                }
                region
            }
        };
        Some(format!("{outer}:{}", super::walk::segment(&k.name)))
    }
}

/// The external name `e` of `arena`.
pub(super) fn external_of(
    db: &dyn Db,
    arena: Arena,
    e: ExprId,
) -> Option<(ExternalClass, hir::ExternalPath, ExprId)> {
    let x = match arena {
        Arena::Unit(u) => hir::decl_exprs(db, u).exprs.get(e.0 as usize).cloned(),
        Arena::Body(b) => hir::body(db, b).exprs.get(e.0 as usize).cloned(),
    };
    match x {
        Some(Expr::External {
            class,
            path,
            subtype,
        }) => Some((class, path, subtype)),
        _ => None,
    }
}

/// What an external name bound to object `obj` reads of it: the value of a
/// constant, or the subtype of another object.
pub(super) fn what_of(obj: &Obj) -> ExtWhat {
    let Some(sub) = obj
        .sub
        .clone()
        .or_else(|| obj.value.clone().and_then(|v| v.ok()).map(|c| c.sub))
    else {
        // A constant whose value is not known, after a fault reported for
        // it.
        return ExtWhat::None(Stop::Failed);
    };
    match (obj.class, &obj.value) {
        (Class::Constant, Some(Ok(c))) => ExtWhat::Constant(c.clone()),
        (Class::Constant, Some(Err(s))) => ExtWhat::None(*s),
        _ => ExtWhat::Object {
            sub,
            key: obj.key.clone(),
        },
    }
}

/// The objects one query has elaborated so far, and the headers of the
/// instances it has elaborated, so that an external name of the instance
/// bound to an object of it or of an instance below it reads that object in
/// the order of elaboration (LRM 14.2) within the one query: the value then
/// flows down a chain of such names in one walk.
#[derive(Debug)]
pub(super) struct LocalState {
    project: Project,
    policy: super::ArchDefault,
    limit: usize,
    input: Arc<ExtIn>,
    own: std::cell::RefCell<FastMap<(Arc<str>, Name), ExtWhat>>,
    children: std::cell::RefCell<FastMap<Arc<str>, super::block::Header>>,
    meter: Rc<crate::eval::Meter>,
    /// The instances below, by path, whose work the meter counts.
    counted: std::cell::RefCell<crate::base::FastSet<String>>,
}

impl LocalState {
    /// The state of a query whose names `input` binds, when one of them
    /// reads an object of the instance or of one below it.
    pub(super) fn new(
        project: Project,
        policy: super::ArchDefault,
        limit: usize,
        input: Option<&Arc<ExtIn>>,
        meter: &Rc<crate::eval::Meter>,
    ) -> Option<Rc<Self>> {
        let input = input?;
        if !input.binds.iter().any(|b| b.2.local.is_some()) {
            return None;
        }
        Some(Rc::new(Self {
            project,
            policy,
            limit,
            input: input.clone(),
            own: Default::default(),
            children: Default::default(),
            meter: meter.clone(),
            counted: Default::default(),
        }))
    }

    /// `header` as the walk elaborates it below an instance whose input is
    /// `above`, at `rel` from it.
    fn header(
        &self,
        mut header: super::block::Header,
        above: &ExtIn,
        rel: &str,
    ) -> super::block::Header {
        let below = above
            .below
            .binary_search_by(|(p, _)| (**p).cmp(rel))
            .ok()
            .map(|i| above.below[i].1.clone());
        header.ext = below;
        if !self.input.aliases.is_empty() || !self.input.lib.is_empty() {
            let mut e = header.ext.as_deref().cloned().unwrap_or_default();
            e.aliases = self.input.aliases.clone();
            e.lib = self.input.lib.clone();
            header.ext = Some(Arc::new(e));
        }
        header
    }
}

impl crate::eval::LocalObjects for LocalState {
    fn object(&self, db: &dyn Db, local: &crate::eval::Local) -> Option<ExtWhat> {
        let Some((first, rest)) = local.hops.split_first() else {
            return self
                .own
                .borrow()
                .get(&(local.rel.clone(), local.name.clone()))
                .cloned();
        };
        let raw = self.children.borrow().get(first)?.clone();
        let mut header = self.header(raw, &self.input, first);
        let mut hops = rest.iter();
        let mut path = first.to_string();
        let block = loop {
            let above = header.ext.clone().unwrap_or_default();
            let block =
                super::block::elab_block_query(db, self.project, header, self.policy, self.limit);
            // The walk counts each instance below in its turn; what is
            // elaborated of it here is work of this one too, once.
            if self.counted.borrow_mut().insert(path.clone()) {
                self.meter.spend_below(block.work);
            }
            if self.meter.over() {
                return None;
            }
            let Some(hop) = hops.next() else {
                break block;
            };
            path.push_str(hop);
            let raw = child_header(&block.region, hop)?.clone();
            header = self.header(raw, &above, hop);
        };
        block
            .objs
            .iter()
            .find(|o| o.rel == local.rel && o.name == local.name)
            .map(what_of)
    }
}

/// The header of the instance at `rel` within `region`, a path relative to
/// the block of the region.
fn child_header<'r>(
    region: &'r super::block::Region,
    rel: &str,
) -> Option<&'r super::block::Header> {
    use super::block::ChildKind;
    for c in &region.children {
        let cpath = format!(":{}", super::walk::segment(&c.label));
        let Some(after) = rel.strip_prefix(cpath.as_str()) else {
            continue;
        };
        match &c.kind {
            ChildKind::Instance { header, .. } if after.is_empty() => return Some(header),
            ChildKind::Block(inner) if after.starts_with(':') => {
                return child_header(inner, after);
            }
            ChildKind::Generate { blocks, .. } => {
                for g in blocks {
                    let gpath = match &g.index {
                        Some(i) => format!("({i})"),
                        None => String::new(),
                    };
                    if let Some(inner) = after.strip_prefix(gpath.as_str())
                        && inner.starts_with(':')
                    {
                        return child_header(&g.region, inner);
                    }
                }
            }
            _ => {}
        }
    }
    None
}

/// The external names an instance's query meets and the objects its
/// regions declare, while it elaborates.
#[derive(Default)]
pub(super) struct Rec {
    /// What the walk bound the names of the instance to.
    pub(super) input: Option<Arc<ExtIn>>,
    /// The objects elaborated so far, for the names of the instance that
    /// read objects of it or of instances below it.
    pub(super) local: Option<Rc<LocalState>>,
    /// The bindings of the names of each region.
    maps: FastMap<Arc<str>, Rc<ExtMap>>,
    /// The drivers from other instances on each signal, by region and name.
    by_signal: FastMap<(Arc<str>, Name), Vec<usize>>,
    /// Whether the project has an external name anywhere: without one,
    /// no object is recorded and no alias watched.
    pub(super) on: bool,
    pub(super) tick: u32,
    pub(super) objs: Vec<Obj>,
    pub(super) uses: Vec<ExtUse>,
    /// The use of each name, by region.
    seen: FastMap<(Arc<str>, ExtKey), usize>,
    pub(super) remote: Vec<Remote>,
    project: Option<Project>,
    /// The external names of the architecture and of the entity.
    pub(super) sites: Vec<(UnitSource, Arc<[ExtSite]>)>,
    /// The concurrent region of each external name of the design entity.
    site_region: FastMap<(Arena, ExprId), (UnitSource, RegionId)>,
    /// The concurrent regions being elaborated, innermost last, with their
    /// paths.
    pub(super) open: Vec<(UnitSource, RegionId, Arc<str>)>,
    /// The external name each object alias of one denotes, by alias.
    pub(super) aliases: FastMap<DeclKey, usize>,
    /// The name last noted of each expression.
    last: FastMap<(Arena, ExprId), usize>,
    /// The packages and package instances declared in each region, by
    /// region and name.
    pub(super) packages: Vec<(Arc<str>, Name)>,
    /// The reads of the names during elaboration, each once per place.
    pub(super) reads: Vec<ExtRead>,
    read_seen: crate::base::FastSet<(usize, Arena, crate::eval::Loc)>,
    /// Where the reads being met are.
    pub(super) kind: ReadKind,
    /// Whether the instance above elaborated the header.
    nested: bool,
}

impl Rec {
    pub(super) fn new(db: &dyn Db, project: Project, h: &super::block::Header) -> Self {
        Self::of(db, project, &[h.entity, h.arch], h.ext.clone(), h.nested)
    }

    /// The record of the units `units`, with what the walk bound their
    /// names to.
    fn of(
        db: &dyn Db,
        project: Project,
        units: &[UnitSource],
        ext: Option<Arc<ExtIn>>,
        nested: bool,
    ) -> Self {
        let mut sites = Vec::new();
        for &u in units {
            let s = external_sites_query(db, project, u);
            if !s.is_empty() {
                sites.push((u, s));
            }
        }
        let mut site_region = FastMap::default();
        for (u, s) in &sites {
            // The names of the header of an instance are in the region of
            // the instance, which the caller of [`Rec::note`] gives.
            for x in s.iter().filter(|x| !x.header) {
                site_region.insert((x.arena, x.expr), (*u, x.region));
            }
        }
        let mut maps: FastMap<Arc<str>, ExtMap> = FastMap::default();
        let mut by_signal: FastMap<(Arc<str>, Name), Vec<usize>> = FastMap::default();
        if let Some(input) = &ext {
            db.note_steps(
                "elab external input",
                input.binds.len() + input.incoming.len(),
            );
            for (r, k, b) in &input.binds {
                maps.entry(r.clone())
                    .or_default()
                    .insert(k.clone(), b.clone());
            }
            for (i, x) in input.incoming.iter().enumerate() {
                by_signal
                    .entry((x.rel.clone(), x.name.clone()))
                    .or_default()
                    .push(i);
            }
        }
        Self {
            maps: maps.into_iter().map(|(k, v)| (k, Rc::new(v))).collect(),
            by_signal,
            site_region,
            open: units
                .iter()
                .map(|u| (*u, hir::ItemTree::ROOT, Arc::from("")))
                .collect(),
            input: ext,
            nested,
            sites,
            on: *crate::eval::project_externals_query(db, project),
            project: Some(project),
            ..Self::default()
        }
    }

    /// Record object `o` as elaborated.
    pub(super) fn object(&mut self, o: Obj) {
        if !self.on {
            return;
        }
        if let Some(l) = &self.local {
            l.own
                .borrow_mut()
                .insert((o.rel.clone(), o.name.clone()), what_of(&o));
        }
        self.objs.push(o);
    }

    /// Record the header of the instance at `rel` as elaborated.
    pub(super) fn child(&mut self, rel: &str, header: &super::block::Header) {
        if let Some(l) = &self.local {
            l.children
                .borrow_mut()
                .insert(Arc::from(rel), header.clone());
        }
    }

    /// Whether the design entity has no external name.
    pub(super) fn none(&self) -> bool {
        self.sites.is_empty()
    }

    /// The bindings of the external names of region `rel`; the
    /// environments of the regions around it hold theirs.
    pub(super) fn map(&self, rel: &str) -> Option<Rc<ExtMap>> {
        self.maps.get(rel).cloned()
    }

    /// The drivers other instances have on signal `name` of region `rel`.
    pub(super) fn incoming(&self, rel: &str, name: &Name) -> Vec<Incoming> {
        if self.by_signal.is_empty() {
            return Vec::new();
        }
        match (
            &self.input,
            self.by_signal.get(&(Arc::from(rel), name.clone())),
        ) {
            (Some(i), Some(v)) => v.iter().map(|&j| i.incoming[j].clone()).collect(),
            _ => Vec::new(),
        }
    }

    /// The object of an external name the walk bound, by region.
    pub(super) fn bound(&self, rel: &str, name: &ExtKey) -> Option<&ExtBind> {
        // The innermost region around `rel` that binds the name.
        std::iter::successors(Some(rel), |r| r.rfind(':').map(|i| &r[..i]))
            .find_map(|r| self.maps.get(r)?.get(name))
    }

    /// Note the names `ev` met since the last call, in region `rel`, with
    /// role `role`, and with [`Role::Read`] the reads of aliases of them.
    pub(super) fn drain(&mut self, ev: &mut crate::eval::Ev<'_>, rel: &str, role: Role) {
        let met = ev.take_externals();
        let homes = ev.take_home_names();
        let alias_reads = ev.take_alias_reads();
        if self.none() && met.is_empty() && homes.is_empty() && alias_reads.is_empty() {
            return;
        }
        for (arena, e, place) in met {
            self.note(ev, rel, arena, e, role, place);
        }
        for n in homes {
            self.note_name(ev, rel, n.key.clone(), Some(&n), role, n.place);
        }
        if role != Role::Read {
            return;
        }
        for (k, arena, e, place) in alias_reads {
            let Some(&i) = self.aliases.get(&k) else {
                continue;
            };
            self.read(
                i,
                arena,
                crate::eval::Loc::Expr(e),
                place,
                Some(k.name.clone()),
            );
        }
    }

    /// Note alias `key`, declared with the name `target`
    /// of `ev`'s arena, when that name is an external name, a part of one,
    /// or an alias of one, or a part of such an alias: its reads during
    /// elaboration are then reads of that external name (LRM 6.6.2, 14.2).
    pub(super) fn alias(&mut self, ev: &mut crate::eval::Ev<'_>, key: &DeclKey, target: ExprId) {
        if !self.on {
            return;
        }
        let arena = ev.arena();
        let mut e = target;
        let mut name = None;
        for _ in 0..256 {
            if let Some(k) = ev.denotes(e) {
                name = self.aliases.get(&k).cloned();
                break;
            }
            match ev.expr_of(e) {
                Expr::External { .. } => {
                    name = self.last.get(&(arena, e)).copied();
                    break;
                }
                Expr::Paren(x) => e = x,
                Expr::Apply { prefix, .. } | Expr::Selected { prefix, .. } => e = prefix,
                _ => break,
            }
        }
        if let Some(n) = name {
            self.aliases.insert(key.clone(), n);
            ev.watch_alias(key.clone());
        }
    }

    /// Note as reads at the current place the external names written in
    /// the expressions `roots` of `ev`'s arena, and the names in them of
    /// aliases of external names.
    pub(super) fn actuals(&mut self, ev: &mut crate::eval::Ev<'_>, rel: &str, roots: Vec<ExprId>) {
        let arena = ev.arena();
        let mut todo = roots;
        while let Some(e) = todo.pop() {
            let x = ev.expr_of(e);
            match &x {
                Expr::External { .. } => {
                    self.note(ev, rel, arena, e, Role::Read, 0);
                    continue;
                }
                Expr::Name(_) => {
                    if let Some(k) = ev.denotes(e)
                        && let Some(&i) = self.aliases.get(&k)
                    {
                        self.read(i, arena, crate::eval::Loc::Expr(e), 0, Some(k.name.clone()));
                    }
                }
                _ => {}
            }
            crate::infer::expr_children(&x, &mut todo);
        }
    }

    /// Note the package or package instance `key` declared in region
    /// `rel` at the current place, with the constants, signals and shared
    /// variables it declares (LRM 8.7).
    pub(super) fn package(
        &mut self,
        ev: &mut crate::eval::Ev<'_>,
        rel: &str,
        key: &DeclKey,
        region: Option<(UnitSource, RegionId)>,
    ) {
        let Some(project) = self.project else {
            return;
        };
        let db = ev.db();
        let prel: Arc<str> = Arc::from(format!("{rel}:{}", super::walk::segment(&key.name)));
        self.packages.push((Arc::from(rel), key.name.clone()));
        let exports = crate::resolve::exports_query(
            db,
            project,
            crate::resolve::Container::Decl(key.clone()),
        );
        // Its objects, in the order of their declarations, each with a place
        // of its own (LRM 14.4.1).
        let mut objs = Vec::new();
        for (name, defs) in &exports.names {
            let [Def::Decl(k)] = defs.as_slice() else {
                continue;
            };
            let class = match crate::infer::decl_denotes(db, project, k) {
                crate::infer::Denotes::Object(o) => match o.class {
                    crate::infer::ObjClass::Signal => Class::Signal,
                    crate::infer::ObjClass::Constant => Class::Constant,
                    crate::infer::ObjClass::Variable => Class::Variable(true),
                    _ => continue,
                },
                _ => continue,
            };
            let base = k.uninstantiated();
            let (f, a, kk) = crate::infer::split(base.arena);
            let order = crate::resolve::table_query(db, f, a, kk)
                .find(&base)
                .map_or(u32::MAX, |d| d.0);
            objs.push((order, name.clone(), k.clone(), class));
        }
        objs.sort_by_key(|o| o.0);
        if let Some((u, r)) = region {
            self.open.push((u, r, prel.clone()));
        }
        // The bindings of the names of the package.
        let saved = ev.env_rc();
        let inner = self.map(&prel);
        if let (Some(m), Some(env)) = (&inner, &saved) {
            let mut e = crate::eval::Env::inside(env.clone());
            e.ext = Some(m.clone());
            ev.set_env(Rc::new(e));
        }
        for (j, (_, name, k, class)) in objs.into_iter().enumerate() {
            let place = u32::try_from(j + 1).unwrap_or(u32::MAX);
            ev.place = place;
            let v = ev.decl_value(&k);
            ev.place = 0;
            self.drain(ev, &prel, Role::Read);
            let (sub, value) = match v {
                crate::eval::DeclVal::Constant(c) => (None, Some(c)),
                crate::eval::DeclVal::Object(Ok(s)) => (Some(s), None),
                _ => (None, None),
            };
            self.object(Obj {
                rel: prel.clone(),
                name,
                class,
                key: k,
                sub,
                value,
                tick: self.tick,
                place,
            });
        }
        if let (Some(_), Some(env)) = (inner, saved) {
            ev.set_env(env);
        }
        // The names of the package that its objects do not read.
        if let Some((u, r)) = region {
            let sites = self
                .sites
                .iter()
                .find(|(x, _)| *x == u)
                .map(|(_, s)| s.clone())
                .unwrap_or_default();
            let arena = ev.arena();
            for s in sites.iter().filter(|s| s.region == r && s.arena == arena) {
                if !self
                    .seen
                    .contains_key(&(prel.clone(), ExtKey::here(s.arena, s.expr)))
                {
                    self.note(ev, &prel, s.arena, s.expr, Role::Runtime, 0);
                }
            }
            self.open.pop();
        }
    }

    /// Note a read of name `i` by the name at `at` of `arena`, at the
    /// current place, through `alias` if given.
    fn read(
        &mut self,
        i: usize,
        arena: Arena,
        at: crate::eval::Loc,
        place: u32,
        alias: Option<Name>,
    ) {
        if !self.read_seen.insert((i, arena, at)) {
            return;
        }
        self.reads.push(ExtRead {
            name: i,
            tick: self.tick,
            place,
            arena,
            at,
            alias,
            kind: self.kind,
        });
    }

    /// Note one name, met in region `rel` with role `role` at header place
    /// `place`.
    pub(super) fn note(
        &mut self,
        ev: &mut crate::eval::Ev<'_>,
        rel: &str,
        arena: Arena,
        e: ExprId,
        role: Role,
        place: u32,
    ) {
        self.note_name(ev, rel, ExtKey::here(arena, e), None, role, place);
    }

    /// [`Self::note`] for the name `name`, which `home` gives when it was
    /// met in the home of a package instance passed to the block.
    fn note_name(
        &mut self,
        ev: &mut crate::eval::Ev<'_>,
        rel: &str,
        name: ExtKey,
        home: Option<&HomeName>,
        role: Role,
        place: u32,
    ) {
        let (arena, e) = (name.arena, name.expr);
        // The region of the name is where it is written, which may enclose
        // the one being elaborated: an alias read in an inner block. That of
        // one in an instance above is found when it is bound.
        let rel: &str = match self.site_region.get(&(arena, e)) {
            Some(r) if name.up == 0 => self
                .open
                .iter()
                .rev()
                .find(|(u, x, _)| (*u, *x) == *r)
                .map_or(rel, |(_, _, s)| &**s),
            _ => rel,
        };
        let rel = Arc::<str>::from(rel);
        let key = (rel, name);
        let i = match self.seen.get(&key) {
            Some(&i) => i,
            None => {
                let Some((_, path, subtype)) = external_of(ev.db(), arena, e) else {
                    return;
                };
                // A name of another arena, such as the body of a function
                // called while a declaration is elaborated, is evaluated
                // with the expressions of its own arena; a fault doing so is
                // no fault of the place being elaborated.
                let issues = ev.issues.len();
                let project = self.project;
                let read = |ev: &mut crate::eval::Ev<'_>| {
                    ev.in_arena(arena, |ev| {
                        let index = path
                            .segments
                            .iter()
                            .map(|s| s.index.map(|x| index_value(ev, project, x)))
                            .collect::<Vec<_>>();
                        (index, ev.indication(subtype))
                    })
                };
                let (index, view) = match home {
                    Some(n) => ev.at_home(n, read),
                    None => read(ev),
                };
                if ev.arena() != arena {
                    ev.issues.truncate(issues);
                }
                let _ = ev.take_externals();
                let _ = ev.take_alias_reads();
                let i = self.uses.len();
                self.seen.insert(key.clone(), i);
                if key.1.up == 0 {
                    self.last.insert((arena, e), i);
                }
                self.uses.push(ExtUse {
                    rel: key.0,
                    key: key.1,
                    role,
                    index,
                    view,
                });
                i
            }
        };
        if role == Role::Read {
            self.read(i, arena, crate::eval::Loc::Expr(e), place, None);
        }
    }

    /// The external names of region `rel`, and of the packages it
    /// declares, for the dump.
    pub(super) fn lines(
        &self,
        db: &dyn Db,
        show: &super::show::Show<'_>,
        rel: &str,
    ) -> Vec<ExtLine> {
        let packages: Vec<String> = self
            .packages
            .iter()
            .filter(|(p, _)| &**p == rel)
            .map(|(p, n)| format!("{p}:{}", super::walk::segment(n)))
            .collect();
        self.uses
            .iter()
            .filter(|u| &*u.rel == rel || packages.iter().any(|p| **p == *u.rel))
            .filter_map(|u| {
                let (class, path, _) = external_of(db, u.key.arena, u.key.expr)?;
                Some(ExtLine {
                    class: class_word(class),
                    path: written(&path, &u.index),
                    view: u
                        .view
                        .as_ref()
                        .map_or_else(|_| "?".to_owned(), |s| show.sub(s)),
                    target: self.bound(&u.rel, &u.key).and_then(|b| b.target.clone()),
                })
            })
            .collect()
    }

    /// Note the names of the concurrent region `region` of `unit`, whose
    /// path is `rel`, that elaboration did not meet: they are evaluated
    /// during simulation.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn rest(
        &mut self,
        db: &dyn Db,
        project: Project,
        cxs: &mut crate::eval::Contexts,
        env: &Rc<crate::eval::Env>,
        unit: UnitSource,
        region: RegionId,
        rel: &str,
    ) {
        let Some(sites) = self
            .sites
            .iter()
            .find(|(u, _)| *u == unit)
            .map(|(_, s)| s.clone())
        else {
            return;
        };
        let start = sites.partition_point(|s| s.region.0 < region.0);
        let mut evs: FastMap<Arena, crate::eval::Ev<'_>> = FastMap::default();
        for s in sites[start..].iter().take_while(|s| s.region == region) {
            // The header of an instance is elaborated by the instance above,
            // which binds its names.
            if s.header && self.nested {
                continue;
            }
            // Met already, here or in a region around this one: as the range
            // of a for generate statement, evaluated before its blocks.
            let met =
                std::iter::successors(Some(rel), |r| r.rfind(':').map(|i| &r[..i])).any(|r| {
                    self.seen
                        .contains_key(&(Arc::<str>::from(r), ExtKey::here(s.arena, s.expr)))
                });
            if met {
                continue;
            }
            let ev = evs.entry(s.arena).or_insert_with(|| {
                crate::eval::Ev::elaborating(db, project, s.arena, env.clone(), cxs)
            });
            self.note(ev, rel, s.arena, s.expr, Role::Runtime, 0);
        }
    }
}

/// The value of the generate parameter `x` of a pathname element, its
/// type and its text as the dump shows it.
fn index_value(
    ev: &mut crate::eval::Ev<'_>,
    project: Option<Project>,
    x: ExprId,
) -> Result<IndexValue, Stop> {
    ev.global = false;
    let ty = ev.type_of(x).unwrap_or(crate::ty::Ty::Error);
    let v = ev.expr_in(x, None)?;
    let i = v
        .int()
        .ok_or(Stop::NotStatic(crate::eval::Why::Unsupported))?;
    let s = ev.base_scalar(&ty).ok();
    let text = match (project, &s) {
        (Some(p), Some(s)) => super::show::Show::new(ev.db(), p).bound(i, Some(s)),
        _ => i.to_string(),
    };
    Ok((i, ty, text))
}

/// The class of the declaration `kind` as a region declares it.
pub(super) fn class_of(kind: &DeclKind) -> Class {
    match kind {
        DeclKind::Constant { .. } => Class::Constant,
        DeclKind::Signal(_) | DeclKind::Guard => Class::Signal,
        DeclKind::Variable { shared } => Class::Variable(*shared),
        DeclKind::File => Class::Other("a file"),
        DeclKind::Alias { .. } => Class::Other("an alias"),
        DeclKind::Component => Class::Other("a component"),
        _ => Class::Other("not an object"),
    }
}

// ---------------------------------------------------------------------
// Binding, between the queries of the walk.

/// One elaborated instance, as the walk visits it.
pub(super) struct Inst {
    pub(super) path: Arc<str>,
    /// Its place in the order of elaboration of the hierarchy: the places
    /// of the statements that lead to it, each within its instance.
    pub(super) key: Vec<u32>,
    pub(super) block: Arc<Block>,
    /// Its entity and architecture.
    pub(super) units: Vec<UnitSource>,
    /// Whether it is a library package, elaborated with the first block that
    /// uses it.
    pub(super) lib: bool,
}

/// What a pathname element names within a region.
#[derive(Debug, Clone)]
pub(super) enum Kid {
    /// A block statement, or an instance bound to a design entity.
    Region(Arc<str>),
    /// A for generate statement: its blocks by the value of the parameter,
    /// with the type and range of the parameter.
    For {
        param: Option<Param>,
        blocks: FastMap<i64, Arc<str>>,
    },
    /// An if or case generate statement and the block it represents.
    Alt(Option<Arc<str>>),
    /// A component instance bound to no design entity.
    Unbound,
    /// A statement not elaborated, after a fault reported for it.
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Param {
    pub ty: crate::ty::Ty,
    pub left: i64,
    pub right: i64,
    pub ascending: bool,
    /// The type mark, for messages.
    pub mark: String,
    /// Whether the parameter is of an integer type, so that a universal
    /// integer index converts to it (LRM 12.5).
    pub integer: bool,
    /// The range, for messages.
    pub range: String,
}

/// One concurrent region of the hierarchy.
#[derive(Default)]
struct Reg {
    /// The instance it belongs to.
    inst: usize,
    children: FastMap<Name, Kid>,
    /// Each object with its instance, which is another than `inst` when two
    /// statements have one label.
    objs: FastMap<Name, (usize, usize)>,
    /// Whether its statements were not elaborated, after a fault reported
    /// for the instance.
    gone: bool,
}

/// Every region of the hierarchy by path.
#[derive(Default)]
pub(super) struct Index {
    pub(super) insts: Vec<Inst>,
    regions: FastMap<Arc<str>, Reg>,
    root: Option<(Name, Arc<str>)>,
    /// Whether the project has no external name, so that nothing is
    /// indexed.
    pub(super) off: bool,
}

/// The outcome of binding every external name of the hierarchy.
#[derive(Default)]
pub(super) struct Bound {
    pub(super) inputs: FastMap<Arc<str>, Arc<ExtIn>>,
    pub(super) issues: Vec<(String, ElabIssue)>,
}

/// An instance below another that a name reaches through: its path from
/// that one, and its own path.
type Edge = (Arc<str>, Arc<str>);

/// Where a name was bound.
struct Target {
    inst: usize,
    obj: usize,
    path: Arc<str>,
}

impl Index {
    /// An empty index; with `off`, one that indexes nothing.
    pub(super) fn new(off: bool) -> Self {
        Self {
            off,
            ..Self::default()
        }
    }

    /// Index instance `block` at `path`, whose regions' children the walk
    /// adds with [`Index::kid`].
    pub(super) fn instance(
        &mut self,
        path: &str,
        key: Vec<u32>,
        block: Arc<Block>,
        root: Option<Name>,
        units: Vec<UnitSource>,
    ) {
        if self.off {
            return;
        }
        let i = self.insts.len();
        if let Some(n) = root {
            self.root = Some((n, Arc::from(path)));
        }
        self.regions.entry(Arc::from(path)).or_default().inst = i;
        for (o, obj) in block.objs.iter().enumerate() {
            let rpath: Arc<str> = Arc::from(format!("{path}{}", obj.rel));
            let r = self.regions.entry(rpath).or_default();
            r.inst = i;
            r.objs.entry(obj.name.clone()).or_insert((i, o));
        }
        for (parent, label) in &block.packages {
            let p: Arc<str> = Arc::from(format!("{path}{parent}:{}", super::walk::segment(label)));
            self.regions.entry(p.clone()).or_default().inst = i;
            let r = self
                .regions
                .entry(Arc::from(format!("{path}{parent}")))
                .or_default();
            r.inst = i;
            r.children.insert(label.clone(), Kid::Region(p));
        }
        self.insts.push(Inst {
            path: Arc::from(path),
            key,
            block,
            units,
            lib: false,
        });
    }

    /// Where each library package of the index is elaborated: at the start
    /// of the first instance in the order of elaboration whose units use
    /// it, directly or through other packages, before its header (LRM
    /// 14.2); its place, and the path of that instance.
    fn library_points(
        &self,
        db: &dyn Db,
        project: Project,
    ) -> FastMap<UnitSource, (Vec<u32>, Arc<str>)> {
        let mut out: FastMap<UnitSource, (Vec<u32>, Arc<str>)> = FastMap::default();
        let libs: crate::base::FastSet<UnitSource> = self
            .insts
            .iter()
            .filter(|i| i.lib)
            .filter_map(|i| i.units.first().copied())
            .collect();
        if libs.is_empty() {
            return out;
        }
        // The library packages each set of units reaches, computed once per
        // design entity however many instances it has.
        let mut memo: FastMap<&[UnitSource], Vec<UnitSource>> = FastMap::default();
        for inst in self.insts.iter().filter(|i| !i.lib) {
            let reached = memo.entry(&inst.units).or_insert_with(|| {
                let mut seen = crate::base::FastSet::default();
                let mut todo = inst.units.clone();
                let mut found = Vec::new();
                while let Some(u) = todo.pop() {
                    if !seen.insert(u) {
                        continue;
                    }
                    if libs.contains(&u) {
                        found.push(u);
                    }
                    todo.extend(unit_packages_query(db, project, u).iter().copied());
                }
                found
            });
            for &p in reached.iter() {
                match out.get(&p) {
                    Some((k, _)) if *k <= inst.key => {}
                    _ => {
                        out.insert(p, (inst.key.clone(), inst.path.clone()));
                    }
                }
            }
        }
        out
    }

    /// Index the external names of library package `unit`, at `path`.
    pub(super) fn library(&mut self, path: Arc<str>, unit: UnitSource, block: Block) {
        self.insts.push(Inst {
            path,
            key: Vec::new(),
            block: Arc::new(block),
            units: vec![unit],
            lib: true,
        });
    }

    /// Note what `label` names in the region at `path`.
    pub(super) fn kid(&mut self, path: &str, label: &Name, kid: Kid) {
        if self.off {
            return;
        }
        let inst = self.insts.len().saturating_sub(1);
        let r = self.regions.entry(Arc::from(path)).or_default();
        if r.children.is_empty() && r.objs.is_empty() {
            r.inst = inst;
        }
        r.children.insert(label.clone(), kid);
    }

    /// Note that the statements of the instance at `path` were not
    /// elaborated.
    pub(super) fn gone(&mut self, path: &str) {
        if self.off {
            return;
        }
        self.regions.entry(Arc::from(path)).or_default().gone = true;
    }

    /// Note a block region at `path`.
    pub(super) fn region(&mut self, path: &str) {
        if self.off {
            return;
        }
        let inst = self.insts.len().saturating_sub(1);
        self.regions.entry(Arc::from(path)).or_default().inst = inst;
    }

    /// Whether any instance has an external name.
    pub(super) fn any(&self) -> bool {
        self.insts.iter().any(|i| !i.block.uses.is_empty())
    }

    /// Bind every external name of the hierarchy and check it.
    pub(super) fn bind(&self, db: &dyn Db, project: Project) -> Bound {
        let mut out = Bound::default();
        let points = self.library_points(db, project);
        let mut ins: FastMap<Arc<str>, ExtIn> = FastMap::default();
        let mut edges: FastMap<Arc<str>, Vec<Edge>> = FastMap::default();
        for (ii, inst) in self.insts.iter().enumerate() {
            let mut binds: Vec<(ExtBind, Option<(usize, usize)>)> =
                Vec::with_capacity(inst.block.uses.len());
            for u in &inst.block.uses {
                let issue = |code: &'static str, message: String| ElabIssue {
                    arena: u.key.arena,
                    at: crate::eval::Loc::Expr(u.key.expr),
                    code: if u.role == Role::Runtime {
                        code::EXTERNAL_AT_RUNTIME
                    } else {
                        code
                    },
                    severity: if u.role == Role::Runtime {
                        Severity::Warning
                    } else {
                        Severity::Error
                    },
                    message: if u.role == Role::Runtime {
                        format!("{message}; the name is evaluated only during simulation")
                    } else {
                        message
                    },
                    related: None,
                    more: Vec::new(),
                };
                let (bind, at) = match self.bind_one(db, project, ii, u) {
                    Ok(b) => b,
                    Err(Some((code, message))) => {
                        out.issues
                            .push((inst.path.to_string(), issue(code, message)));
                        (
                            ExtBind {
                                target: None,
                                what: ExtWhat::None(Stop::Failed),
                                local: None,
                                late: false,
                            },
                            None,
                        )
                    }
                    Err(None) => (
                        ExtBind {
                            target: None,
                            what: ExtWhat::None(Stop::Failed),
                            local: None,
                            late: false,
                        },
                        None,
                    ),
                };
                // A view whose elements outnumber the object's.
                if let (Some(_), Ok(view)) = (&bind.target, &u.view)
                    && let Some(longer) = self.longer(&bind, view)
                {
                    let mut i = issue(code::VIEW_LONGER, longer);
                    i.severity = Severity::Warning;
                    i.code = code::VIEW_LONGER;
                    out.issues.push((inst.path.to_string(), i));
                }
                let mut bind = bind;
                if let Some((ti, oi)) = at {
                    bind.local = self.local(ii, ti, oi).map(Arc::new);
                }
                binds.push((bind, at));
            }
            // Each read during elaboration of an object not yet elaborated
            // (LRM 14.2). Such a read gets no value, so a value only ever
            // flows from an object to a place after it in the order of
            // elaboration.
            for r in &inst.block.reads {
                let Some((b, Some((ti, oi)))) = binds.get_mut(r.name) else {
                    continue;
                };
                let (ti, oi) = (*ti, *oi);
                let obj = &self.insts[ti].block.objs[oi];
                // A library package is elaborated at the start of the first
                // block that uses it, before its header (LRM 14.2).
                let lib = if inst.lib && !self.insts[ti].lib {
                    match inst.units.first().and_then(|u| points.get(u)) {
                        Some(p) => Some(p),
                        None => continue,
                    }
                } else {
                    None
                };
                let own = if let Some((at, _)) = lib {
                    if late(at, 0, 0, &self.insts[ti].key, obj).is_none() {
                        continue;
                    }
                    false
                } else if let Some(own) = late(&inst.key, r.tick, r.place, &self.insts[ti].key, obj)
                {
                    own
                } else {
                    continue;
                };
                let how = match &r.alias {
                    Some(a) => format!(
                        "alias {} of the external name is read",
                        super::walk::segment(a)
                    ),
                    None => "the external name is read".to_owned(),
                };
                let path = b.target.clone().unwrap_or_else(|| Arc::from("?"));
                let why = if let Some((_, user)) = lib {
                    format!("the package is elaborated at the start of {user}, which uses it")
                } else if own {
                    "the name is in its own declaration".to_owned()
                } else {
                    "it is elaborated after this place".to_owned()
                };
                let (code, message) = match r.kind {
                    ReadKind::Elab => {
                        b.what = ExtWhat::None(Stop::Failed);
                        b.late = true;
                        (
                            code::NOT_YET_ELABORATED,
                            format!(
                                "{} at {path} is not yet elaborated where {how} during elaboration: {why} (LRM 14.2)",
                                super::walk::segment(&obj.name)
                            ),
                        )
                    }
                    ReadKind::Process => (
                        crate::base::strict::PROCESS_EARLY_EXTERNAL,
                        format!(
                            "{} at {path} is not yet elaborated where {how} in the declarative part of a process: {why} (LRM 14.2, 14.5.5)",
                            super::walk::segment(&obj.name)
                        ),
                    ),
                };
                out.issues.push((
                    inst.path.to_string(),
                    ElabIssue {
                        arena: r.arena,
                        at: r.at,
                        code,
                        severity: Severity::Error,
                        message,
                        related: None,
                        more: Vec::new(),
                    },
                ));
            }
            // The instances below this one that its names reach through.
            for (b, _) in &binds {
                let Some(l) = &b.local else { continue };
                let mut p = inst.path.clone();
                for h in &l.hops {
                    let c: Arc<str> = Arc::from(format!("{p}{h}"));
                    edges.entry(p).or_default().push((h.clone(), c.clone()));
                    p = c;
                }
            }
            if !binds.is_empty() {
                let entry = ins.entry(inst.path.clone()).or_default();
                for (u, (bind, _)) in inst.block.uses.iter().zip(binds) {
                    entry.binds.push((u.rel.clone(), u.key.clone(), bind));
                }
            }
            for r in &inst.block.remote {
                let Some(t) = self.target_of(&r.target) else {
                    continue;
                };
                let (ti, obj) = t;
                let o = &self.insts[ti].block.objs[obj];
                // The process as the messages of the instance of the signal
                // name its own sources: by its label within that instance,
                // by the path from it below it, else by its full path.
                let there = &self.insts[ti].path;
                let who = if inst.path == *there {
                    format!("{} {}", r.who.0, r.who.1)
                } else if let Some(below) = inst
                    .path
                    .strip_prefix(&**there)
                    .and_then(|p| p.strip_prefix(':'))
                {
                    format!("{} {} of instance {below}", r.who.0, r.who.1)
                } else {
                    format!("{} {} of instance {}", r.who.0, r.who.1, inst.path)
                };
                ins.entry(self.insts[ti].path.clone())
                    .or_default()
                    .incoming
                    .push(Incoming {
                        rel: o.rel.clone(),
                        name: o.name.clone(),
                        lo: r.lo,
                        hi: r.hi,
                        who,
                        at: r.at,
                    });
            }
        }
        // Each instance after those below it, so that what it gives the
        // instances below it is what the walk gives them.
        let mut keys: Vec<Arc<str>> = ins.keys().chain(edges.keys()).cloned().collect();
        keys.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        keys.dedup();
        for k in keys {
            let mut below: Vec<(Arc<str>, Arc<ExtIn>)> = edges
                .get(&k)
                .into_iter()
                .flatten()
                .filter_map(|(rel, c)| Some((rel.clone(), out.inputs.get(c)?.clone())))
                .collect();
            below.sort_by(|a, b| a.0.cmp(&b.0));
            below.dedup_by(|a, b| a.0 == b.0);
            let v = ins.remove(&k);
            if v.is_none() && below.is_empty() {
                continue;
            }
            let mut v = v.unwrap_or_default();
            v.binds
                .sort_by(|a, b| (&a.0, a.1.expr.0).cmp(&(&b.0, b.1.expr.0)));
            v.incoming.sort_by(|a, b| {
                (&a.rel, &a.name, a.lo, &a.who).cmp(&(&b.rel, &b.name, b.lo, &b.who))
            });
            v.below = below;
            out.inputs.insert(k, Arc::new(v));
        }
        out.issues.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Object `oi` of instance `ti` as instance `ii` reaches it, when `ti`
    /// is `ii` or below it: the instances between them, then the object.
    fn local(&self, ii: usize, ti: usize, oi: usize) -> Option<crate::eval::Local> {
        let reader = &self.insts[ii];
        let target = &self.insts[ti];
        let obj = &target.block.objs[oi];
        let local = |hops| crate::eval::Local {
            hops,
            rel: obj.rel.clone(),
            name: obj.name.clone(),
        };
        if ti == ii {
            return Some(local(Vec::new()));
        }
        let below = target
            .path
            .strip_prefix(&*reader.path)
            .is_some_and(|r| r.starts_with(':'));
        if !below {
            return None;
        }
        // Each instance on the way down, by its path from the one above.
        let mut hops = Vec::new();
        let mut from = reader.path.len();
        let path = &*target.path;
        let mut cuts: Vec<usize> = path[from + 1..]
            .match_indices(':')
            .map(|(i, _)| from + 1 + i)
            .collect();
        cuts.push(path.len());
        for cut in cuts {
            let prefix = &path[..cut];
            let is_instance = self
                .regions
                .get(prefix)
                .is_some_and(|r| &*self.insts[r.inst].path == prefix);
            if is_instance {
                hops.push(Arc::from(&path[from..cut]));
                from = cut;
            }
        }
        (from == path.len()).then(|| local(hops))
    }

    /// `input` with each name bound to an object of an instance indexed
    /// already reading that object as binding would: in the order of
    /// elaboration, the instances before one are indexed before it, so its
    /// names read the values of this walk rather than those of the last.
    pub(super) fn refresh(&self, input: &Arc<ExtIn>) -> Option<Arc<ExtIn>> {
        let mut out: Option<ExtIn> = None;
        for (j, (_, _, b)) in input.binds.iter().enumerate() {
            let Some(t) = &b.target else { continue };
            // A read before its object has no value (LRM 14.2); a library
            // package is indexed after the walk.
            if b.late {
                continue;
            }
            let Some((ti, oi)) = self.target_of(t) else {
                continue;
            };
            let w = what_of(&self.insts[ti].block.objs[oi]);
            if w != b.what {
                out.get_or_insert_with(|| (**input).clone()).binds[j].2.what = w;
            }
        }
        out.map(Arc::new)
    }

    /// The instance and object at the object path `target`.
    fn target_of(&self, target: &str) -> Option<(usize, usize)> {
        let (region, name) = target.rsplit_once(':')?;
        let r = self.regions.get(region)?;
        r.objs.get(&Name::new(name)).copied().or_else(|| {
            r.objs
                .iter()
                .find(|(n, _)| super::walk::segment(n) == name)
                .map(|(_, o)| *o)
        })
    }

    /// Bind external name `u` of instance `ii`: the object, with its
    /// instance and index there when it is in the hierarchy, or the fault,
    /// or None for a fault reported already.
    #[allow(clippy::type_complexity)]
    fn bind_one(
        &self,
        db: &dyn Db,
        project: Project,
        ii: usize,
        u: &ExtUse,
    ) -> Result<(ExtBind, Option<(usize, usize)>), Option<(&'static str, String)>> {
        db.note_steps("elab external bind", 1);
        let (class, path, _) = external_of(db, u.key.arena, u.key.expr).ok_or(None)?;
        if path.kind == PathKind::Package {
            return self
                .bind_package(db, project, u, class, &path)
                .map(|b| (b, None));
        }
        let t = self.locate(db, project, ii, u, &path)?;
        let inst = &self.insts[t.inst];
        let obj = &inst.block.objs[t.obj];
        let name = &obj.name;
        let wanted = match class {
            ExternalClass::Constant => Class::Constant,
            ExternalClass::Signal => Class::Signal,
            ExternalClass::Variable => Class::Variable(true),
        };
        let ok = match (wanted, obj.class) {
            (Class::Variable(_), Class::Variable(true)) => true,
            (a, b) => a == b,
        };
        if !ok {
            return Err(Some((
                code::EXTERNAL_CLASS,
                format!(
                    "the external name is of class {}, but {} at {} is {} (LRM 8.7)",
                    class_word(class),
                    super::walk::segment(name),
                    t.path,
                    obj.class.word()
                ),
            )));
        }
        let late = Some((t.inst, t.obj));
        let Some(sub) = obj
            .sub
            .clone()
            .or_else(|| obj.value.clone().and_then(|v| v.ok()).map(|c| c.sub))
        else {
            // A constant whose value is not known, after a fault reported
            // for it.
            return Ok((
                ExtBind {
                    target: Some(t.path),
                    what: ExtWhat::None(Stop::Failed),
                    local: None,
                    late: false,
                },
                late,
            ));
        };
        if let Ok(view) = &u.view
            && !crate::eval::same_ty(view.ty(), sub.ty())
        {
            let show = super::show::Show::new(db, project);
            return Err(Some((
                code::EXTERNAL_TYPE,
                format!(
                    "the subtype {} of the external name is not of the type of {} at {}, {} (LRM 8.7)",
                    show.sub(view),
                    super::walk::segment(name),
                    t.path,
                    show.sub(&sub)
                ),
            )));
        }
        if let Ok(view) = &u.view
            && let Some(m) = view_mismatch(db, project, view, &sub)
        {
            return Err(Some((
                code::EXTERNAL_VIEW,
                format!(
                    "the external name views {} at {} with {m} (LRM 8.7)",
                    super::walk::segment(name),
                    t.path
                ),
            )));
        }
        let what = match (class, &obj.value) {
            (ExternalClass::Constant, Some(Ok(c))) => ExtWhat::Constant(c.clone()),
            (ExternalClass::Constant, Some(Err(s))) => ExtWhat::None(*s),
            _ => ExtWhat::Object {
                sub,
                key: obj.key.clone(),
            },
        };
        Ok((
            ExtBind {
                target: Some(t.path),
                what,
                local: None,
                late: false,
            },
            late,
        ))
    }

    /// The path of the innermost concurrent region of the name `u` that the
    /// elaboration of instance `ii` reads (LRM 8.7), if it is known.
    fn region_of(&self, db: &dyn Db, project: Project, ii: usize, u: &ExtUse) -> Option<String> {
        let here = format!("{}{}", self.insts[ii].path, u.rel);
        if u.key.up == 0 && u.key.within.is_none() {
            return Some(here);
        }
        // The instance the name is in, by its path.
        let mut home = &*self.insts[ii].path;
        for _ in 0..u.key.up {
            home = std::iter::successors(home.rfind(':').map(|i| &home[..i]), |p| {
                p.rfind(':').map(|i| &p[..i])
            })
            .find(|p| (self.regions.get(*p)).is_some_and(|r| &*self.insts[r.inst].path == *p))?;
        }
        // The regions around the place that reads it, within that instance.
        let around = Around {
            db,
            home,
            inner: here.strip_prefix(home)?,
            units: &self.insts[self.regions.get(home)?.inst].units,
        };
        let r = match &u.key.within {
            Some(c) => around.instance(c)?,
            None => {
                let sites = external_sites_query(db, project, unit_of(db, u.key.arena)?);
                let at = sites
                    .iter()
                    .find(|s| (s.arena, s.expr) == (u.key.arena, u.key.expr))?;
                around.region(unit_of(db, u.key.arena)?, at.region)?
            }
        };
        Some(r)
    }

    /// Follow the pathname of `u`, of instance `ii`, to its object.
    fn locate(
        &self,
        db: &dyn Db,
        project: Project,
        ii: usize,
        u: &ExtUse,
        path: &hir::ExternalPath,
    ) -> Result<Target, Option<(&'static str, String)>> {
        let n = path.segments.len();
        db.note_steps("elab external step", path.segments.len());
        let names: Vec<&Name> = path
            .segments
            .iter()
            .filter_map(|s| s.name.as_ref())
            .collect();
        if names.len() != n || n == 0 {
            return Err(None);
        }
        let shown = |_: usize| -> String { written(path, &u.index) };
        let (mut region, first): (Arc<str>, usize) = match path.kind {
            PathKind::Absolute => {
                let Some((root, rpath)) = &self.root else {
                    return Err(None);
                };
                if n < 2 || names[0] != root {
                    return Err(Some((
                        code::PATH_REGION,
                        format!(
                            "the absolute pathname {} does not start with the root design entity {} (LRM 8.7)",
                            shown(n),
                            super::walk::segment(root)
                        ),
                    )));
                }
                if path.segments[0].index.is_some() {
                    return Err(Some((
                        code::GENERATE_ELEMENT,
                        format!(
                            "{} names the root design entity, which takes no index (LRM 8.7)",
                            super::walk::segment(root)
                        ),
                    )));
                }
                (rpath.clone(), 1)
            }
            // A library package is declared in no concurrent region, so a
            // name in it has no innermost concurrent region.
            PathKind::Relative(_) if self.insts[ii].lib => {
                return Err(Some((
                    code::PATH_REGION,
                    format!(
                        "the relative pathname {} is in a library package, which is in no concurrent region (LRM 8.7)",
                        shown(n)
                    ),
                )));
            }
            PathKind::Relative(ups) => {
                let mut r = self.region_of(db, project, ii, u).ok_or(None)?;
                for _ in 0..ups {
                    match r.rfind(':') {
                        Some(i) if i > 0 => r.truncate(i),
                        _ => {
                            return Err(Some((
                                code::PATH_REGION,
                                format!(
                                    "the pathname {} goes up past the root of the design hierarchy (LRM 8.7)",
                                    shown(n)
                                ),
                            )));
                        }
                    }
                }
                (Arc::from(r), 0)
            }
            PathKind::Package => return Err(None),
        };
        for (i, label) in names.iter().copied().enumerate().take(n - 1).skip(first) {
            let Some(reg) = self.regions.get(&region) else {
                return Err(None);
            };
            if reg.gone {
                return Err(None);
            }
            let Some(kid) = reg.children.get(label) else {
                return Err(Some((
                    code::PATH_REGION,
                    format!(
                        "{} at {} is no block, generate statement, instance or package; the pathname {} names no region (LRM 8.7)",
                        super::walk::segment(label),
                        region,
                        shown(n)
                    ),
                )));
            };
            let idx = u.index.get(i).cloned().flatten();
            region = match kid {
                Kid::Region(p) => {
                    if idx.is_some() {
                        return Err(Some((
                            code::GENERATE_ELEMENT,
                            format!(
                                "{} at {region} is not a for generate statement, so its pathname element takes no index (LRM 8.7)",
                                super::walk::segment(label)
                            ),
                        )));
                    }
                    p.clone()
                }
                Kid::Alt(Some(p)) => p.clone(),
                Kid::Alt(None) => {
                    return Err(Some((
                        code::PATH_REGION,
                        format!(
                            "generate statement {} at {region} represents no block, so the pathname {} names no region (LRM 8.7)",
                            super::walk::segment(label),
                            shown(n)
                        ),
                    )));
                }
                Kid::Unbound => {
                    return Err(Some((
                        code::PATH_REGION,
                        format!(
                            "component instance {} at {region} is bound to no design entity, so the pathname {} names no region (LRM 8.7)",
                            super::walk::segment(label),
                            shown(n)
                        ),
                    )));
                }
                Kid::Gone => return Err(None),
                Kid::For { param, blocks } => {
                    let Some(idx) = idx else {
                        return Err(Some((
                            code::GENERATE_ELEMENT,
                            format!(
                                "{} at {region} is a for generate statement, so its pathname element needs the value of its parameter (LRM 8.7)",
                                super::walk::segment(label)
                            ),
                        )));
                    };
                    let (v, ty, text) = idx.map_err(|_| None)?;
                    if let Some(p) = param {
                        let universal = matches!(ty, crate::ty::Ty::UniversalInteger);
                        if (universal && !p.integer)
                            || (!universal
                                && ty != crate::ty::Ty::Error
                                && !crate::eval::same_ty(&ty, &p.ty))
                        {
                            return Err(Some((
                                code::GENERATE_ELEMENT,
                                format!(
                                    "the index of {} is not of type {}, the type of the parameter of the generate statement (LRM 8.7)",
                                    super::walk::segment(label),
                                    p.mark
                                ),
                            )));
                        }
                        let (lo, hi) = if p.ascending {
                            (p.left, p.right)
                        } else {
                            (p.right, p.left)
                        };
                        if v < lo || v > hi {
                            return Err(Some((
                                code::GENERATE_ELEMENT,
                                format!(
                                    "the index {text} of {} is outside the range {} of the generate parameter (LRM 8.7)",
                                    super::walk::segment(label),
                                    p.range
                                ),
                            )));
                        }
                    }
                    match blocks.get(&v) {
                        Some(p) => p.clone(),
                        None => return Err(None),
                    }
                }
            };
        }
        let name = names[n - 1];
        let Some(reg) = self.regions.get(&region) else {
            return Err(Some((
                code::NO_OBJECT,
                format!(
                    "{} declares no object {} (LRM 8.7)",
                    region,
                    super::walk::segment(name)
                ),
            )));
        };
        let Some(&(inst, obj)) = reg.objs.get(name) else {
            return Err(Some((
                code::NO_OBJECT,
                format!(
                    "{region} declares no object {} (LRM 8.7)",
                    super::walk::segment(name)
                ),
            )));
        };
        Ok(Target {
            inst,
            obj,
            path: Arc::from(format!("{region}:{}", super::walk::segment(name))),
        })
    }

    /// Bind a package pathname, which analysis resolved to its object.
    fn bind_package(
        &self,
        db: &dyn Db,
        project: Project,
        u: &ExtUse,
        class: ExternalClass,
        path: &hir::ExternalPath,
    ) -> Result<ExtBind, Option<(&'static str, String)>> {
        let n = path.segments.len() as u32;
        if n < 3 {
            return Err(None);
        }
        let resolved = crate::ty::narrowed(db, project, u.key.arena);
        let at = |i: u32| {
            resolved
                .uses
                .iter()
                .find(|x| x.site == Site::Path(u.key.arena, u.key.expr, i))
                .map(|x| x.res.clone())
        };
        // The package must not be an uninstantiated one (LRM 8.7).
        if let Some(Res::Def(Def::Unit(p))) = at(n - 2)
            && generic(db, p)
        {
            return Err(Some((
                code::PATH_REGION,
                format!(
                    "{} is an uninstantiated package, so the pathname {} names no object (LRM 8.7)",
                    pathname(path, n as usize - 1),
                    pathname(path, n as usize)
                ),
            )));
        }
        let Some(Res::Def(Def::Decl(k))) = at(n - 1) else {
            return Err(None);
        };
        let (f, a, kk) = crate::infer::split(k.arena);
        let table = crate::resolve::table_query(db, f, a, kk);
        let d = table.find(&k).ok_or(None)?;
        let kind = match k.arena {
            Arena::Unit(x) => hir::item_tree(db, x).decl(d).kind.clone(),
            Arena::Body(b) => hir::body(db, b).locals.decl(d).kind.clone(),
        };
        let oc = class_of(&kind);
        let ok = matches!(
            (class, oc),
            (ExternalClass::Constant, Class::Constant)
                | (ExternalClass::Signal, Class::Signal)
                | (ExternalClass::Variable, Class::Variable(true))
        );
        let target: Arc<str> = Arc::from(format!(
            "@{}",
            path.segments
                .iter()
                .filter_map(|s| s.name.as_ref())
                .map(super::walk::segment)
                .collect::<Vec<_>>()
                .join(".")
        ));
        if !ok {
            return Err(Some((
                code::EXTERNAL_CLASS,
                format!(
                    "the external name is of class {}, but {} is {} (LRM 8.7)",
                    class_word(class),
                    target,
                    oc.word()
                ),
            )));
        }
        let statics = crate::eval::arena_values(db, project, k.arena);
        let what = match statics.decls.get(d.0 as usize) {
            Some(crate::eval::DeclVal::Constant(Ok(c))) => ExtWhat::Constant(c.clone()),
            Some(crate::eval::DeclVal::Constant(Err(_))) => ExtWhat::Decl(k.clone()),
            // A deferred constant is read at elaboration, where it has the
            // value of its full declaration (LRM 4.8, 14.2).
            Some(crate::eval::DeclVal::Deferred(crate::eval::Why::DeferredConstant)) => {
                match crate::eval::deferred_full_query(db, project, k.clone()).and_then(
                    |(body, full)| {
                        crate::eval::arena_values(db, project, body)
                            .decls
                            .get(full.0 as usize)
                            .cloned()
                    },
                ) {
                    Some(crate::eval::DeclVal::Constant(Ok(c))) => ExtWhat::Constant(c),
                    _ => ExtWhat::Decl(k.clone()),
                }
            }
            Some(crate::eval::DeclVal::Object(Ok(s))) => ExtWhat::Object {
                sub: s.clone(),
                key: k.clone(),
            },
            _ => return Err(None),
        };
        let sub = match &what {
            ExtWhat::Constant(c) => Some(c.sub.clone()),
            ExtWhat::Object { sub, .. } => Some(sub.clone()),
            ExtWhat::None(_) | ExtWhat::Decl(_) => None,
        };
        if let (Some(sub), Ok(view)) = (&sub, &u.view) {
            if !crate::eval::same_ty(view.ty(), sub.ty()) {
                let show = super::show::Show::new(db, project);
                return Err(Some((
                    code::EXTERNAL_TYPE,
                    format!(
                        "the subtype {} of the external name is not of the type of {target}, {} (LRM 8.7)",
                        show.sub(view),
                        show.sub(sub)
                    ),
                )));
            }
            if let Some(m) = view_mismatch(db, project, view, sub) {
                return Err(Some((
                    code::EXTERNAL_VIEW,
                    format!("the external name views {target} with {m} (LRM 8.7)"),
                )));
            }
        }
        Ok(ExtBind {
            target: Some(target),
            what,
            local: None,
            late: false,
        })
    }

    /// Why a view has elements the object lacks, if it has.
    fn longer(&self, b: &ExtBind, view: &Sub) -> Option<String> {
        let sub = match &b.what {
            ExtWhat::Constant(c) => &c.sub,
            ExtWhat::Object { sub, .. } => sub,
            ExtWhat::None(_) | ExtWhat::Decl(_) => return None,
        };
        let (v, o) = first_length_difference(view, sub, &mut Pairs::default())?;
        (v > o).then(|| {
            format!(
                "the external name views {} with {v} elements where the object has {o}: the elements beyond those of the object match none (LRM 8.7, 9.2.3)",
                b.target.as_deref().unwrap_or("?")
            )
        })
    }
}

/// Whether object `obj` of the instance whose key is `there` is elaborated
/// at or after place `tick`, `place` of the instance whose key is `here`
/// (LRM 14.2): the places of the statements that lead to each, then the
/// place within its instance. Some(true) when the object is declared at
/// that place, so the read is part of its own elaboration.
fn late(here: &[u32], tick: u32, place: u32, there: &[u32], obj: &Obj) -> Option<bool> {
    let read: Vec<u32> = here.iter().copied().chain([tick, place]).collect();
    let object: Vec<u32> = there.iter().copied().chain([obj.tick, obj.place]).collect();
    (object >= read).then(|| object.starts_with(&read))
}

/// Whether package unit `p` has a generic clause.
fn generic(db: &dyn Db, p: UnitSource) -> bool {
    let tree = hir::item_tree(db, p);
    tree.region(hir::ItemTree::ROOT).entries.iter().any(|e| {
        matches!(e.kind, hir::EntryKind::Interface(r)
            if matches!(tree.region(r).owner, Owner::Interface(hir::ListKind::Generic)))
    })
}

fn class_word(c: ExternalClass) -> &'static str {
    match c {
        ExternalClass::Constant => "constant",
        ExternalClass::Signal => "signal",
        ExternalClass::Variable => "variable",
    }
}

/// The pathname as written, through its element `upto`.
pub(super) fn pathname(path: &hir::ExternalPath, upto: usize) -> String {
    let names: Vec<String> = path
        .segments
        .iter()
        .take(upto)
        .map(|s| {
            let n = s
                .name
                .as_ref()
                .map_or_else(|| "?".to_owned(), super::walk::segment);
            if s.index.is_some() {
                format!("{n}(..)")
            } else {
                n
            }
        })
        .collect();
    match path.kind {
        PathKind::Package => format!("@{}", names.join(".")),
        PathKind::Absolute => format!(".{}", names.join(".")),
        PathKind::Relative(0) => names.join("."),
        PathKind::Relative(n) => format!("{}.{}", vec!["^"; n as usize].join("."), names.join(".")),
    }
}

/// The pathname with the value of each index, `?` for one not known.
fn written(path: &hir::ExternalPath, index: &[Option<Result<IndexValue, Stop>>]) -> String {
    let names: Vec<String> = path
        .segments
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let n = s
                .name
                .as_ref()
                .map_or_else(|| "?".to_owned(), super::walk::segment);
            match index.get(i) {
                Some(Some(Ok((_, _, v)))) => format!("{n}({v})"),
                Some(Some(Err(_))) => format!("{n}(?)"),
                _ => n,
            }
        })
        .collect();
    match path.kind {
        PathKind::Package => format!("@{}", names.join(".")),
        PathKind::Absolute => format!(".{}", names.join(".")),
        PathKind::Relative(0) => names.join("."),
        PathKind::Relative(n) => format!("{}.{}", vec!["^"; n as usize].join("."), names.join(".")),
    }
}

/// The lengths of the first dimension where a view and its object differ:
/// the view's and the object's.
fn first_length_difference(view: &Sub, object: &Sub, met: &mut Pairs) -> Option<(u128, u128)> {
    if !met.first(view, object) {
        return None;
    }
    match (view, object) {
        (Sub::Array(v), Sub::Array(o)) => {
            if let (Some(vb), Some(ob)) = (&v.bounds, &o.bounds) {
                for (a, b) in vb.iter().zip(ob) {
                    if a.len() != b.len() {
                        return Some((a.len(), b.len()));
                    }
                }
            }
            first_length_difference(&v.element, &o.element, met)
        }
        (Sub::Record(v), Sub::Record(o)) => v
            .fields
            .iter()
            .zip(&o.fields)
            .find_map(|((_, a), (_, b))| first_length_difference(a, b, met)),
        _ => None,
    }
}

/// How a view fails its object, if it does (LRM 8.7): a scalar view with
/// other bounds or direction, or a composite view without a matching
/// element for some element of the object (9.2.3).
fn view_mismatch(db: &dyn Db, project: Project, view: &Sub, object: &Sub) -> Option<String> {
    let show = super::show::Show::new(db, project);
    if let (Sub::Scalar(v), Sub::Scalar(o)) = (view, object) {
        return (v.range != o.range).then(|| {
            format!(
                "the scalar subtype {}, whose bounds or direction differ from those of its subtype {}",
                show.sub(view),
                show.sub(object)
            )
        });
    }
    let (v, o) = first_length_difference(view, object, &mut Pairs::default())?;
    (v < o).then(|| {
        format!(
            "{v} elements where it has {o}: some of its elements have no matching element in the view"
        )
    })
}

// ---------------------------------------------------------------------
// Library packages, each elaborated at the start of the first block that
// uses it (LRM 14.2).

/// The packages of the project, outside the bundled libraries, whose
/// elaboration gives values static evaluation does not: those whose
/// declarations or bodies hold an external name (LRM 8.7), those with a
/// declaration that reads a deferred constant (4.8), and those that static
/// evaluation leaves without values because their declarations wait for
/// each other through the bodies they call.
#[salsa::tracked(returns(clone))]
pub fn external_packages_query(db: &dyn Db, project: Project) -> Arc<[UnitSource]> {
    let mut out = Vec::new();
    let externals = *crate::eval::project_externals_query(db, project);
    let deferred = *deferred_constants_query(db, project);
    // Only a call of a body, or a deferred constant, leads back from a
    // package to one that depends on it (LRM 13.5).
    let bodies = package_bodies_query(db, project);
    if !externals && bodies.is_empty() {
        return Arc::from(out);
    }
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), crate::db::Origin::Bundled(_)) {
            continue;
        }
        for s in crate::index::file_units(db, file).units().iter() {
            let u = UnitSource { file, ast: s.ast };
            if s.kind != crate::index::UnitKind::Package {
                continue;
            }
            let units = || std::iter::once(u).chain(bodies.get(&u).copied());
            if externals
                && units()
                    .flat_map(|x| crate::eval::unit_arenas(db, x))
                    .any(|a| crate::eval::arena_externals(db, a))
                || deferred
                    && !crate::resolve::uninstantiated_unit(db, u)
                    && units().any(|x| crate::eval::waits_for_deferred(db, project, x))
                || !bodies.is_empty()
                    && !crate::resolve::uninstantiated_unit(db, u)
                    && units().any(|x| crate::eval::on_static_cycle(db, project, x))
            {
                out.push(u);
            }
        }
    }
    Arc::from(out)
}

/// Whether a package of the project outside the bundled libraries
/// declares a deferred constant (LRM 4.8).
#[salsa::tracked]
pub fn deferred_constants_query(db: &dyn Db, project: Project) -> bool {
    project.files(db).iter().any(|&file| {
        !matches!(file.origin(db), crate::db::Origin::Bundled(_))
            && crate::index::file_units(db, file).units().iter().any(|s| {
                s.kind == crate::index::UnitKind::Package
                    && hir::item_tree(db, UnitSource { file, ast: s.ast })
                        .decls
                        .iter()
                        .any(|d| matches!(d.kind, hir::DeclKind::Constant { deferred: true }))
            })
    })
}

/// The package body of each package of the project outside the bundled
/// libraries.
#[salsa::tracked(returns(clone))]
pub fn package_bodies_query(db: &dyn Db, project: Project) -> Arc<FastMap<UnitSource, UnitSource>> {
    let mut packages: FastMap<(Name, Name), UnitSource> = FastMap::default();
    let mut bodies = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), crate::db::Origin::Bundled(_)) {
            continue;
        }
        for s in crate::index::file_units(db, file).units().iter() {
            let u = UnitSource { file, ast: s.ast };
            let Some(id) = crate::resolve::unit_id(db, u) else {
                continue;
            };
            match id.kind {
                crate::index::UnitKind::Package => {
                    packages.insert((id.library.clone(), id.primary.clone()), u);
                }
                crate::index::UnitKind::PackageBody => {
                    bodies.push(((id.library.clone(), id.primary.clone()), u));
                }
                _ => {}
            }
        }
    }
    let mut out = FastMap::default();
    for (k, b) in bodies {
        if let Some(&p) = packages.get(&k) {
            out.insert(p, b);
        }
    }
    Arc::new(out)
}

/// The packages that the names of unit `unit` denote declarations of or
/// select from, in any of its bodies; for a package, also those of its
/// package body, which is elaborated with it (LRM 14.2). A package instance
/// is one of them, since its actuals may name others (4.9).
#[salsa::tracked(returns(clone))]
pub fn unit_packages_query(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<[UnitSource]> {
    let mut arenas = crate::eval::unit_arenas(db, unit);
    if matches!(
        crate::resolve::unit_id(db, unit).map(|i| i.kind),
        Some(crate::index::UnitKind::Package)
    ) && let Some(&b) = package_bodies_query(db, project).get(&unit)
    {
        arenas.extend(crate::eval::unit_arenas(db, b));
    }
    // In the order of the first use of each, so that the order does not
    // depend on the names of the packages or where they are declared.
    let mut seen = crate::base::FastSet::default();
    let mut out = Vec::new();
    let mut add = |u: UnitSource| {
        if u != unit
            && matches!(
                crate::resolve::unit_id(db, u).map(|i| i.kind),
                Some(crate::index::UnitKind::Package | crate::index::UnitKind::PackageInstance)
            )
            && seen.insert(u)
        {
            out.push(u);
        }
    };
    for arena in arenas {
        let resolved = crate::ty::narrowed(db, project, arena);
        for x in &resolved.uses {
            match &x.res {
                Res::Def(Def::Unit(u)) => add(*u),
                Res::Def(Def::Decl(k)) => add(k.arena.unit()),
                _ => {}
            }
        }
    }
    Arc::from(out)
}

/// The library packages the units of the hierarchy use, directly or
/// through other packages, that hold an external name or use, directly or
/// through other packages, one that does: their elaboration gives values
/// that static evaluation leaves to it (LRM 14.2). Packages whose
/// declarations or bodies use each other form one component and are listed
/// together, after the components they use, in the order elaboration
/// first meets them, whatever their names or where they are declared.
pub(super) fn library_packages(db: &dyn Db, project: Project, index: &Index) -> Vec<UnitSource> {
    let candidates = external_packages_query(db, project);
    if candidates.is_empty() {
        return Vec::new();
    }
    let candidates: crate::base::FastSet<UnitSource> = candidates.iter().copied().collect();
    // The units of the hierarchy in the order of elaboration.
    let roots: Vec<UnitSource> = index
        .insts
        .iter()
        .filter(|i| !i.lib)
        .flat_map(|i| i.units.iter().copied())
        .collect();
    // The units the hierarchy reaches, each once, with the packages each
    // uses.
    let mut ids: FastMap<UnitSource, usize> = FastMap::default();
    let mut units: Vec<UnitSource> = Vec::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    for &r in &roots {
        ids.entry(r).or_insert_with(|| {
            units.push(r);
            units.len() - 1
        });
    }
    let mut next = 0;
    while next < units.len() {
        let deps = unit_packages_query(db, project, units[next]);
        let mut out = Vec::with_capacity(deps.len());
        for &d in deps.iter() {
            let id = *ids.entry(d).or_insert_with(|| {
                units.push(d);
                units.len() - 1
            });
            out.push(id);
        }
        adj.push(out);
        next += 1;
    }
    // The order in which elaboration first meets each unit: depth first
    // from the units of the hierarchy, along the uses of each in order, as
    // the packages a unit uses are elaborated before it (LRM 14.2).
    let mut rank = vec![usize::MAX; units.len()];
    let mut ranked = 0usize;
    let mut todo: Vec<usize> = Vec::new();
    for r in 0..units.len() {
        todo.push(r);
        while let Some(n) = todo.pop() {
            if rank[n] != usize::MAX {
                continue;
            }
            rank[n] = ranked;
            ranked += 1;
            todo.extend(adj[n].iter().rev().copied());
        }
    }
    // A package is listed when its component holds a candidate or reaches
    // a listed one; each component comes after those it reaches.
    let comps = components(&adj);
    let mut comp_of = vec![0usize; units.len()];
    for (c, nodes) in comps.iter().enumerate() {
        for &n in nodes {
            comp_of[n] = c;
        }
    }
    let mut listed = vec![false; comps.len()];
    let mut out = Vec::new();
    for (c, nodes) in comps.iter().enumerate() {
        listed[c] = nodes.iter().any(|&n| {
            candidates.contains(&units[n])
                || adj[n]
                    .iter()
                    .any(|&w| comp_of[w] != c && listed[comp_of[w]])
        });
        if listed[c] {
            let mut mine: Vec<usize> = nodes
                .iter()
                .copied()
                .filter(|&n| is_package(db, units[n]))
                .collect();
            mine.sort_by_key(|&n| rank[n]);
            out.extend(mine.into_iter().map(|n| units[n]));
        }
    }
    out
}

/// Whether `unit` is a package declaration.
fn is_package(db: &dyn Db, unit: UnitSource) -> bool {
    matches!(
        crate::resolve::unit_id(db, unit).map(|i| i.kind),
        Some(crate::index::UnitKind::Package)
    )
}

/// The strongly connected components of the graph whose node `n` has the
/// successors `adj[n]`, each listed after every component it reaches:
/// Tarjan's algorithm, iterative, linear in nodes and edges.
fn components(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    const NONE: usize = usize::MAX;
    let n = adj.len();
    let mut index = vec![NONE; n];
    let mut low = vec![0usize; n];
    let mut on = vec![false; n];
    let mut stack = Vec::new();
    let mut call: Vec<(usize, usize)> = Vec::new();
    let mut out = Vec::new();
    let mut next = 0usize;
    for s in 0..n {
        if index[s] != NONE {
            continue;
        }
        index[s] = next;
        low[s] = next;
        next += 1;
        stack.push(s);
        on[s] = true;
        call.push((s, 0));
        while let Some(&(v, i)) = call.last() {
            if let Some(&w) = adj[v].get(i) {
                if let Some(top) = call.last_mut() {
                    top.1 += 1;
                }
                if index[w] == NONE {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on[w] = true;
                    call.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            call.pop();
            if let Some(&(u, _)) = call.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                let mut c = Vec::new();
                while let Some(w) = stack.pop() {
                    on[w] = false;
                    c.push(w);
                    if w == v {
                        break;
                    }
                }
                c.reverse();
                out.push(c);
            }
        }
    }
    out
}

/// The path under which the walk binds the names of library package
/// `unit`.
pub(super) fn library_path(db: &dyn Db, unit: UnitSource) -> Arc<str> {
    match crate::resolve::unit_id(db, unit) {
        Some(id) => Arc::from(format!(
            "@{}.{}",
            super::walk::segment(&id.library),
            super::walk::segment(&id.primary)
        )),
        None => Arc::from("@?"),
    }
}

/// An object alias, declared in a library package, of a signal an
/// external name denotes: the alias, the path of the signal, and the
/// subtype the alias views it with.
pub type LibraryAlias = (DeclKey, Arc<str>, Sub);

/// What the elaboration of the library packages gives the hierarchy: per
/// package, its external names and their reads; the object aliases of
/// signals they declare; the values elaboration gave the declarations that
/// static evaluation left to it; and the faults of those values, each with
/// the path of its package.
#[derive(Default)]
pub(super) struct LibraryBlocks {
    pub(super) blocks: Vec<(Arc<str>, UnitSource, Block)>,
    pub(super) aliases: Vec<LibraryAlias>,
    pub(super) values: Vec<(DeclKey, crate::eval::DeclVal)>,
    pub(super) issues: Vec<(String, ElabIssue)>,
}

/// The state of one library package while its declaration and body are
/// elaborated.
struct LibraryState {
    unit: UnitSource,
    rec: Rec,
    cxs: crate::eval::Contexts,
    aliases: Vec<LibraryAlias>,
}

/// Elaborate library packages `libs` (LRM 14.2, 14.4.2.9), with what the
/// walk bound their external names to. Every name in a declaration is read
/// when the package or its body is elaborated, except the name of an
/// object alias, which is bound for later reads; a name in a subprogram is
/// read where a call runs it. A deferred constant has the value of its full
/// declaration in the body (LRM 4.8).
///
/// Each part, a package declaration or body, is elaborated once, when
/// elaboration first needs it: the declarations in the order of `libs`,
/// each followed by its body, unless a part elaborated before needs it
/// first. A part needs another when the evaluation of one of its
/// declarations reads a value only that part gives, reads a deferred
/// constant whose full declaration that body holds, or calls a subprogram
/// whose body that body holds; a body needs its own declaration first. The
/// declaration being evaluated then waits: it is undone, the part it needs
/// is elaborated, on an explicit stack of the parts waiting, and it is
/// evaluated again (LRM 14.2 lets a body wait for what it depends on;
/// 14.4.2.1 requires a body before a call). A read or call that elaboration
/// does not make needs nothing. A part that needs a part still in progress
/// closes a cycle. A read of a deferred constant or a call of a body in
/// progress is reported and has no value. A read of a declaration in
/// progress sets aside the parts above the first part on the cycle that
/// waits for a body; that part goes on with the read or call it waits for
/// reported, and the parts set aside go on when they are needed again or
/// once it is elaborated.
pub(super) fn library_blocks(
    db: &dyn Db,
    project: Project,
    libs: &[UnitSource],
    inputs: &FastMap<Arc<str>, Arc<ExtIn>>,
    meter: &Rc<crate::eval::Meter>,
) -> LibraryBlocks {
    let mut out = LibraryBlocks::default();
    if libs.is_empty() {
        return out;
    }
    let paths: Vec<Arc<str>> = libs.iter().map(|&u| library_path(db, u)).collect();
    let bodies: Vec<Option<UnitSource>> =
        libs.iter().map(|&u| package_body(db, project, u)).collect();
    let mut states: Vec<LibraryState> = libs
        .iter()
        .zip(&paths)
        .zip(&bodies)
        .map(|((&unit, path), body)| {
            let units: Vec<UnitSource> = std::iter::once(unit).chain(*body).collect();
            LibraryState {
                unit,
                rec: Rec::of(db, project, &units, inputs.get(path).cloned(), false),
                cxs: crate::eval::Contexts::metered(meter.clone()),
                aliases: Vec::new(),
            }
        })
        .collect();
    // The package of each part.
    let mut package: FastMap<UnitSource, usize> = FastMap::default();
    let mut library = crate::eval::Library::default();
    for (i, &u) in libs.iter().enumerate() {
        package.insert(u, i);
        library
            .parts
            .get_mut()
            .insert(u, crate::eval::Part::Waiting);
        if let Some(b) = bodies[i] {
            package.insert(b, i);
            library
                .parts
                .get_mut()
                .insert(b, crate::eval::Part::Waiting);
            library.decl_of.insert(b, u);
        }
    }
    let library = Rc::new(library);
    let starts: Vec<UnitSource> = libs
        .iter()
        .zip(&bodies)
        .flat_map(|(&u, &b)| std::iter::once(u).chain(b))
        .collect();
    // The parts being elaborated, innermost last, each waiting for the one
    // above it; those set aside; and those done, in the order they were
    // done.
    let mut stack: Vec<LibraryFrame> = Vec::new();
    let mut paused: FastMap<UnitSource, LibraryFrame> = FastMap::default();
    let mut done: Vec<(usize, UnitSource, Rc<crate::eval::Env>)> = Vec::new();
    let mut steps = 0usize;
    let mut turn = 0usize;
    // The last cycle met without a part going on since, and the guard
    // that elaboration always makes progress.
    let mut last_cycle: Option<(UnitSource, crate::eval::Need, usize)> = None;
    let mut guard = Stall::new(starts.len());
    // Progress: declarations elaborated, parts done, and what the
    // scheduler consumed besides (`moved`): parts started, early parts
    // taken up for a need not found ahead, and reads or calls given up
    // that the declaration had not given up yet. Each counts distinct
    // members of a finite set, so progress is bounded.
    let mut moved = 0usize;
    let progress = |library: &crate::eval::Library, done: usize, moved: usize| {
        library.elaborated.borrow().len() + done + moved
    };
    loop {
        if stack.is_empty() {
            // Each part in turn, then those still set aside, in the same
            // order. A part started only for needs found ahead and set
            // aside is started in its turn.
            let next = loop {
                if let Some(&u) = starts.get(turn) {
                    turn += 1;
                    if fresh(&library, &paused, u) {
                        break Some(u);
                    }
                } else {
                    break starts.iter().copied().find(|u| paused.contains_key(u));
                }
            };
            let Some(u) = next else { break };
            moved += usize::from(push_part(
                db,
                project,
                &library,
                &mut states,
                &package,
                &mut stack,
                &mut paused,
                u,
                false,
            ));
            continue;
        }
        let Some(top) = stack.last_mut() else { break };
        drop_met(&library, &mut top.pending);
        if let Some(need) = top.pending.front().cloned() {
            let part = library.part_for(&need);
            match library.state(part) {
                Some(crate::eval::Part::Waiting | crate::eval::Part::Paused) => {
                    let ahead = need.ahead || top.ahead;
                    moved += usize::from(push_part(
                        db,
                        project,
                        &library,
                        &mut states,
                        &package,
                        &mut stack,
                        &mut paused,
                        part,
                        ahead,
                    ));
                }
                // A need found ahead does not close a cycle: the
                // evaluation done again finds it again if it reaches it.
                Some(crate::eval::Part::Running) if need.ahead => {
                    top.pending.pop_front();
                }
                // A cycle met by parts on the stack for needs found ahead
                // is not met by the evaluation done again if the statement
                // before those needs fails: those parts are set aside, as
                // if never needed, and the need that put the first of them
                // on the stack is dropped. The evaluation done again finds
                // it again if it reaches it.
                Some(crate::eval::Part::Running) if part != top.part.unit && top.ahead => {
                    // The parts on the stack for such needs are those above
                    // the last one that is not.
                    let k = stack.iter().rposition(|f| !f.ahead).map_or(0, |j| j + 1);
                    set_aside(&library, &mut stack, &mut paused, k);
                    if let Some(below) = stack.last_mut()
                        && below.pending.front().is_some_and(|x| x.ahead)
                    {
                        below.pending.pop_front();
                    }
                }
                Some(crate::eval::Part::Running) if part != top.part.unit => {
                    let now = progress(&library, done.len(), moved);
                    let again = last_cycle.as_ref() == Some(&(top.part.unit, need.clone(), now));
                    if guard.stalled(now, again) {
                        out.issues
                            .push(stalled(&paths[top.part.package], &top.part));
                        break;
                    }
                    last_cycle = Some((top.part.unit, need, now));
                    moved += usize::from(cycle(&library, &mut stack, &mut paused, part));
                }
                _ => {
                    top.pending.pop_front();
                }
            }
            continue;
        }
        // What is elaborated is given up once the limit on work is passed.
        meter.spend(1);
        if meter.over() {
            break;
        }
        steps += 1;
        last_cycle = None;
        let i = top.part.package;
        let mut issues = Vec::new();
        library.current.set(Some(top.part.unit));
        *library.give_up.borrow_mut() = std::mem::take(&mut top.give_up);
        let r = top.part.step(
            db,
            project,
            &mut states[i],
            &library,
            &mut out.values,
            &mut issues,
        );
        top.give_up = std::mem::take(&mut *library.give_up.borrow_mut());
        library.current.set(None);
        let path = paths[i].to_string();
        out.issues
            .extend(issues.into_iter().map(|x| (path.clone(), x)));
        match r {
            Some(needs) => {
                // The declaration waits for what it needs; it waits again
                // only after some part made progress.
                let now = progress(&library, done.len(), moved);
                let again = top.last.as_ref() == Some(&(now, needs.clone()));
                if guard.stalled(now, again) {
                    out.issues.push(stalled(&paths[i], &top.part));
                    break;
                }
                top.last = Some((now, needs.clone()));
                top.pending = needs.into();
            }
            None => {
                if let Some(f) = stack.pop() {
                    library
                        .parts
                        .borrow_mut()
                        .insert(f.part.unit, crate::eval::Part::Done);
                    done.push((i, f.part.unit, f.part.env.clone()));
                }
            }
        }
    }
    db.note_steps("elab library accesses", library.accesses.get());
    db.note_steps("elab library parts", steps);
    // The names in subprograms that elaboration did not call are bound with
    // every value of the library packages (LRM 8.7).
    for (i, u, env) in done {
        let st = &mut states[i];
        st.rec
            .rest(db, project, &mut st.cxs, &env, u, hir::ItemTree::ROOT, "");
    }
    for (st, path) in states.into_iter().zip(paths) {
        let LibraryState {
            unit,
            mut rec,
            aliases,
            ..
        } = st;
        out.aliases.extend(aliases);
        let block = Block {
            region: super::block::Region::default(),
            unknown_generics: 0,
            work: 0,
            roots: Vec::new(),
            objs: Vec::new(),
            uses: std::mem::take(&mut rec.uses),
            reads: std::mem::take(&mut rec.reads),
            packages: Vec::new(),
            remote: Vec::new(),
        };
        out.blocks.push((path, unit, block));
    }
    out
}

/// A part of a library package being elaborated, the declaration or the
/// body `unit` of package `package`: its evaluator, and the regions being
/// walked with the next entry of each.
/// Drop the needs at the front of `pending` that are met, so that the
/// first one left is the next to wait for; each need is checked again only
/// while it is at the front.
fn drop_met(
    library: &crate::eval::Library,
    pending: &mut std::collections::VecDeque<crate::eval::Need>,
) {
    while pending.front().is_some_and(|x| library.satisfied(x)) {
        pending.pop_front();
    }
}

/// A part on the stack of the parts being elaborated, or set aside.
struct LibraryFrame<'a> {
    part: LibraryPart<'a>,
    /// What the declaration at its cursor waits for, in the order met.
    pending: std::collections::VecDeque<crate::eval::Need>,
    /// The reads and calls of that declaration that close a cycle.
    give_up: Vec<crate::eval::Target>,
    /// The progress of elaboration and the needs when it last waited.
    last: Option<(usize, Vec<crate::eval::Need>)>,
    /// The needs given up for the declaration it waits at, and that
    /// declaration.
    gave: Vec<crate::eval::Target>,
    gave_at: Option<crate::hir::DeclId>,
    /// On the stack for a need found ahead, past a statement that lacked a
    /// value, or for a need of a part that is.
    ahead: bool,
    /// Started for such a need, and not on the stack for another since:
    /// set aside, it is as a part not started yet.
    early: bool,
}

/// Put part `u` on top of `stack`, `ahead` when it is for a need found
/// ahead: one set aside goes on, any other starts. Whether it consumed
/// something the scheduler has a bounded supply of: a part started, or an
/// early part taken up for a need not found ahead.
#[allow(clippy::too_many_arguments)]
fn push_part<'a>(
    db: &'a dyn Db,
    project: Project,
    library: &Rc<crate::eval::Library>,
    states: &mut [LibraryState],
    package: &FastMap<UnitSource, usize>,
    stack: &mut Vec<LibraryFrame<'a>>,
    paused: &mut FastMap<UnitSource, LibraryFrame<'a>>,
    u: UnitSource,
    ahead: bool,
) -> bool {
    library
        .parts
        .borrow_mut()
        .insert(u, crate::eval::Part::Running);
    if let Some(mut f) = paused.remove(&u) {
        let early = f.early;
        f.ahead = ahead;
        f.early &= ahead;
        let taken = early && !f.early;
        stack.push(f);
        return taken;
    }
    let i = package[&u];
    stack.push(LibraryFrame {
        part: LibraryPart::new(db, project, &mut states[i], i, u, library),
        pending: std::collections::VecDeque::new(),
        give_up: Vec::new(),
        last: None,
        gave: Vec::new(),
        gave_at: None,
        ahead,
        early: ahead,
    });
    true
}

/// The bound on the elaboration of library packages without progress: a
/// part that waits again for what it waited for, the same cycle met twice
/// with no step in between, or more waits and cycles than four per part,
/// all at one value of the progress measure. That measure counts the
/// declarations elaborated, the parts done, the parts started, the parts
/// started early and taken up for a need not found ahead, and the reads
/// and calls a declaration gives up for the first time; each is bounded,
/// and each wait or cycle past the bound at one value stops elaboration,
/// so elaboration always ends. At one value a part steps at most once: the
/// first need it waits for is never found ahead, so only progress removes
/// it. A part thus waits at most once, and a cycle either gives up a read
/// or call for the first time, which is progress, or sets aside the parts
/// above one that goes on, which then steps; correct elaboration stays
/// within the bound, and past it elaboration stops with an internal error.
struct Stall {
    bound: usize,
    seen: usize,
    count: usize,
}

impl Stall {
    fn new(parts: usize) -> Self {
        Self {
            bound: 4 * (parts + 1),
            seen: usize::MAX,
            count: 0,
        }
    }

    /// After a wait or a cycle at progress `now`, `again` when it repeats
    /// the last one without progress: whether elaboration stalls.
    fn stalled(&mut self, now: usize, again: bool) -> bool {
        if now != self.seen {
            self.seen = now;
            self.count = 0;
        }
        self.count += 1;
        again || self.count > self.bound
    }
}

/// The internal error that stops the elaboration of library packages
/// without progress, at the declaration `part` waits at, in package
/// `path`.
fn stalled(path: &str, part: &LibraryPart<'_>) -> (String, ElabIssue) {
    let at = part.at.map_or(
        crate::eval::Loc::Region(hir::ItemTree::ROOT),
        crate::eval::Loc::Decl,
    );
    (
        path.to_string(),
        ElabIssue {
            arena: Arena::Unit(part.unit),
            at,
            code: code::LIBRARY_STALLED,
            severity: Severity::Error,
            message: "internal error: the elaboration of library packages makes no progress \
                      at this declaration and stops; the declarations it did not elaborate \
                      keep their static values"
                .to_string(),
            related: None,
            more: Vec::new(),
        },
    )
}

/// Whether part `u` is as one not started yet: waiting, or set aside
/// after it was started only for needs found ahead.
fn fresh(
    library: &crate::eval::Library,
    paused: &FastMap<UnitSource, LibraryFrame<'_>>,
    u: UnitSource,
) -> bool {
    match library.state(u) {
        Some(crate::eval::Part::Waiting) => true,
        Some(crate::eval::Part::Paused) => paused.get(&u).is_some_and(|f| f.early),
        _ => false,
    }
}

/// Set aside the parts of `stack` from `from` up.
fn set_aside<'a>(
    library: &crate::eval::Library,
    stack: &mut Vec<LibraryFrame<'a>>,
    paused: &mut FastMap<UnitSource, LibraryFrame<'a>>,
    from: usize,
) {
    while stack.len() > from {
        let Some(f) = stack.pop() else { break };
        library
            .parts
            .borrow_mut()
            .insert(f.part.unit, crate::eval::Part::Paused);
        paused.insert(f.part.unit, f);
    }
}

/// The top of `stack` needs a declaration of part `target`, which is in
/// progress below it, so the parts from `target` up wait for each other,
/// with any part below that one of them waits for. The first of them whose
/// needs are met, or that needs a part not started yet, goes on, and those
/// above it are set aside. If none can, no order of elaboration resolves
/// the cycle. The parts on it are found from the top, each part on the
/// stack or set aside waiting for the part of its first need not met; a
/// part that waits for one of them while none of them waits for it only
/// leads into the cycle, and when the parts it waits for end at one that
/// can go on, there is no cycle: the last part on the stack that waits
/// for them goes on. The part on the cycle lowest on the stack, or else
/// the first set aside, that waits for a deferred constant or a subprogram
/// body gives up that need; on a cycle where each part waits for a
/// declaration, the highest gives up its read. The read or call has no
/// value when it is evaluated again, and is reported (LRM 4.8, 14.4.1,
/// 14.4.2.1).
/// Whether a need was given up.
fn cycle<'a>(
    library: &crate::eval::Library,
    stack: &mut Vec<LibraryFrame<'a>>,
    paused: &mut FastMap<UnitSource, LibraryFrame<'a>>,
    target: UnitSource,
) -> bool {
    let n = stack.len();
    let from = stack
        .iter()
        .position(|f| f.part.unit == target)
        .unwrap_or(n - 1);
    // A part below `target` that one of them waits for waits with them;
    // its needs may be met, as it waited for a declaration a part above it
    // elaborated since.
    let mut low = from;
    while let Some(q) = (low..n).find_map(|j| {
        let x = stack[j].pending.iter().find(|x| !library.satisfied(x))?;
        let part = library.part_for(x);
        stack[..low].iter().position(|f| f.part.unit == part)
    }) {
        low = q;
    }
    let ready = (low..n - 1).find(|&j| {
        let f = &mut stack[j];
        drop_met(library, &mut f.pending);
        f.pending
            .front()
            .is_none_or(|x| fresh(library, paused, library.part_for(x)))
    });
    let mut given = false;
    let keep = match ready {
        Some(j) => j + 1,
        None => {
            // The parts that wait for each other: from the top, each part,
            // on the stack or set aside, waits for the part of its first
            // need not met, until a part is met again. A part that only
            // leads into the cycle waits for it and is not on it.
            let waits = |u: UnitSource| {
                let f = match stack.iter().find(|f| f.part.unit == u) {
                    Some(f) => f,
                    None => paused.get(&u).filter(|f| !f.early)?,
                };
                let x = f.pending.iter().find(|x| !library.satisfied(x))?;
                Some(library.part_for(x))
            };
            let at = |u: UnitSource| stack.iter().position(|f| f.part.unit == u);
            let mut chain = vec![stack[n - 1].part.unit];
            let start = loop {
                let Some(&last) = chain.last() else {
                    break None;
                };
                let Some(w) = waits(last) else { break None };
                if let Some(k) = chain.iter().position(|&u| u == w) {
                    break Some(k);
                }
                chain.push(w);
            };
            // The chain ends at a part that can go on: the last part of it
            // on the stack goes on, and the parts it waits for set aside
            // are taken up again.
            let Some(start) = start else {
                let k = chain
                    .iter()
                    .rev()
                    .find_map(|&u| at(u))
                    .expect("the chain starts at the top");
                set_aside(library, stack, paused, k + 1);
                return false;
            };
            // The part on the cycle lowest on the stack, or else the first
            // set aside, that waits for a deferred constant or a subprogram
            // body gives that need up. On a cycle where each part waits for a
            // declaration, as a call in one declaration reads a declaration
            // of a part that waits for it, the highest gives up its read: the
            // part on the stack last, or else the last set aside.
            let kind = |u: UnitSource| {
                let f = match at(u) {
                    Some(j) => &stack[j],
                    None => &paused[&u],
                };
                f.pending
                    .iter()
                    .find(|x| !library.satisfied(x))
                    .map(|x| x.kind)
            };
            let on = &chain[start..];
            let body =
                |u: &&UnitSource| kind(**u).is_some_and(|k| k != crate::eval::NeedKind::Decl);
            let g = on
                .iter()
                .filter(body)
                .min_by_key(|&&u| at(u).unwrap_or(usize::MAX))
                .or_else(|| on.iter().max_by_key(|&&u| at(u).map_or(0, |j| j + 1)))
                .copied()
                .expect("a cycle has a part");
            // The part that waits for it on the chain goes on.
            let k = match at(g) {
                Some(j) => j,
                None => {
                    let i = on.iter().position(|&u| u == g).map_or(0, |i| start + i);
                    chain[..i]
                        .iter()
                        .rev()
                        .find_map(|&u| at(u))
                        .expect("the chain starts at the top")
                }
            };
            let f = match at(g) {
                Some(j) => &mut stack[j],
                None => paused.get_mut(&g).expect("a part set aside"),
            };
            drop_met(library, &mut f.pending);
            if let Some(x) = f.pending.pop_front() {
                if f.gave_at != f.part.at {
                    f.gave.clear();
                    f.gave_at = f.part.at;
                }
                let new = !f.gave.contains(&x.target);
                if new {
                    f.gave.push(x.target.clone());
                }
                if !f.give_up.contains(&x.target) {
                    f.give_up.push(x.target);
                }
                given = new;
            }
            k + 1
        }
    };
    set_aside(library, stack, paused, keep);
    given
}

struct LibraryPart<'a> {
    package: usize,
    unit: UnitSource,
    env: Rc<crate::eval::Env>,
    ev: crate::eval::Ev<'a>,
    regions: Vec<(RegionId, usize)>,
    /// Whether the entry at the cursor was met already, by an evaluation
    /// that waited for another part.
    again: bool,
    /// The declaration being elaborated, recorded as elaborated once the
    /// cursor moves on without waiting.
    current: Option<crate::hir::DeclId>,
    /// The declaration at the cursor, when the part last waited there.
    at: Option<crate::hir::DeclId>,
}

impl<'a> LibraryPart<'a> {
    fn new(
        db: &'a dyn Db,
        project: Project,
        st: &mut LibraryState,
        package: usize,
        unit: UnitSource,
        library: &Rc<crate::eval::Library>,
    ) -> Self {
        let env = Rc::new(crate::eval::Env {
            ext: st.rec.map(""),
            library: Some(library.clone()),
            ..Default::default()
        });
        let ev =
            crate::eval::Ev::elaborating(db, project, Arena::Unit(unit), env.clone(), &mut st.cxs);
        Self {
            package,
            unit,
            env,
            ev,
            regions: vec![(hir::ItemTree::ROOT, 0)],
            again: false,
            current: None,
            at: None,
        }
    }

    /// Elaborate the declarations of the part from the cursor on, until
    /// the part is done (None) or a declaration needs another part first:
    /// the evaluation of that declaration is undone and the cursor stays
    /// on it. Each value that static evaluation left to elaboration goes to
    /// `values` and to the values of `library`, also under the key of its
    /// deferred constant for a full declaration, and its faults to
    /// `issues`.
    fn step(
        &mut self,
        db: &dyn Db,
        project: Project,
        st: &mut LibraryState,
        library: &crate::eval::Library,
        values: &mut Vec<(DeclKey, crate::eval::DeclVal)>,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<Vec<crate::eval::Need>> {
        let u = self.unit;
        let unit = st.unit;
        let arena = Arena::Unit(u);
        let tree = hir::item_tree(db, u);
        let data = hir::decl_exprs(db, u);
        let (f, a, k) = crate::infer::split(arena);
        let table = crate::resolve::table_query(db, f, a, k);
        let statics = crate::eval::arena_values(db, project, arena);
        let rec = &mut st.rec;
        let ev = &mut self.ev;
        let mut bind = |ev: &mut crate::eval::Ev<'_>, k: DeclKey, v: crate::eval::DeclVal| {
            ev.bind_instance(k.clone(), v.clone());
            library.live.borrow_mut().insert(k.clone(), v.clone());
            values.push((k, v));
        };
        // The declaration the cursor left is elaborated (LRM 14.4.2.1): its
        // value, if a deferred constant's full declaration, may be read, and
        // a subprogram body called, whatever the rest of the part.
        let elaborated = |d: Option<crate::hir::DeclId>| {
            let Some(d) = d else { return };
            // What it gave up is given up for it alone.
            library.give_up.borrow_mut().clear();
            if let Some(key) = table.key(d) {
                library.elaborated.borrow_mut().insert(key.clone());
            }
            if let hir::Src::Ast(a) = tree.decl(d).src {
                library
                    .bodies
                    .borrow_mut()
                    .insert(crate::hir::BodyId::Subprogram(u, a));
            }
        };
        loop {
            elaborated(self.current.take());
            let Some(top) = self.regions.last_mut() else {
                break;
            };
            let (region, at) = *top;
            let Some(e) = tree.region(region).entries.get(at) else {
                self.regions.pop();
                continue;
            };
            let hir::EntryKind::Decl(d) = e.kind else {
                top.1 += 1;
                continue;
            };
            self.current = Some(d);
            let Some(key) = table.key(d) else {
                top.1 += 1;
                continue;
            };
            if !std::mem::replace(&mut self.again, false) {
                rec.tick += 1;
            }
            let decl = tree.decl(d);
            let kind = &decl.kind;
            if let (DeclKind::Package { generic: false }, Some(r)) = (kind, decl.region) {
                top.1 += 1;
                self.regions.push((r, 0));
                continue;
            }
            let mark = ev.checkpoint();
            library.begin();
            let reports = library.reports.get();
            // Undo the evaluation of the entry when it needs another part
            // elaborated first.
            macro_rules! wait {
                () => {
                    let needs = std::mem::take(&mut *library.needs.borrow_mut());
                    library.needed.borrow_mut().clear();
                    if !needs.is_empty() {
                        ev.rollback(mark);
                        self.again = true;
                        self.at = self.current.take();
                        return Some(needs);
                    }
                };
            }
            top.1 += 1;
            if *kind == DeclKind::PackageInstance {
                // The objects of a package instance have the values its
                // actuals give them here, where static evaluation left an
                // actual to elaboration (LRM 14.4.2.9).
                let site = crate::resolve::Container::Decl(key.clone());
                let found = crate::eval::elaborated_instance(ev, &site);
                if library.probing() {
                    if let Some(top) = self.regions.last_mut() {
                        top.1 -= 1;
                    }
                    wait!();
                }
                if let Some((spec, inst, nested)) = found {
                    rec.drain(ev, "", Role::Read);
                    for (k, v) in instance_exports(db, project, &site, spec, &inst, &nested) {
                        bind(ev, k, v);
                    }
                    let found = ev.take_issues().into_iter().chain(inst.issues);
                    issues.extend(found.map(|i| ElabIssue::of(arena, i)));
                }
                continue;
            }
            if let (
                DeclKind::Alias { .. },
                Some(hir::DeclData::Alias {
                    subtype, target, ..
                }),
            ) = (kind, data.decls.get(d.0 as usize))
            {
                let view = ev.alias_view(*subtype, *target);
                if library.probing() {
                    if let Some(top) = self.regions.last_mut() {
                        top.1 -= 1;
                    }
                    wait!();
                }
                rec.drain(ev, "", Role::Bind);
                rec.alias(ev, key, *target);
                if let (Ok(Some(s)), Some(&i)) = (view, rec.aliases.get(key)) {
                    let x = &rec.uses[i];
                    if let Some(t) = rec.bound("", &x.key).and_then(|b| b.target.clone()) {
                        st.aliases.push((key.clone(), t, s));
                    }
                }
                continue;
            }
            if !matches!(
                kind,
                DeclKind::Constant { .. }
                    | DeclKind::Signal(_)
                    | DeclKind::Variable { .. }
                    | DeclKind::Type(_)
                    | DeclKind::Subtype
            ) {
                continue;
            }
            let v = ev.decl(d);
            if library.probing() {
                if let Some(top) = self.regions.last_mut() {
                    top.1 -= 1;
                }
                wait!();
            }
            rec.drain(ev, "", Role::Read);
            let found = ev.take_issues();
            // Why the library package instances it reads have no value.
            let through = library.instances.take_unknown();
            if found.is_empty()
                && crate::eval::unknown(&v)
                && !matches!(kind, DeclKind::Constant { deferred: true })
                && !crate::resolve::uninstantiated_unit(db, unit)
            {
                issues.extend(through.into_iter().map(|(a, i)| ElabIssue::of(a, i)));
            }
            let stat = statics.decls.get(d.0 as usize);
            // A declaration static evaluation gave no value, as one on a
            // cycle of parts, is left to elaboration as well.
            let left = library.reports.get() != reports
                || stat.is_none_or(crate::eval::left_to_elaboration);
            if !left {
                // Static evaluation reports what it computes alone.
                continue;
            }
            // What static evaluation found before it stopped, as an
            // assertion in a function called first, it reported itself.
            issues.extend(
                found
                    .into_iter()
                    .filter(|i| !statics.issues.contains(i))
                    // Nothing elaborates a generic package itself: what it reads
                    // too early is reported for its instances.
                    .filter(|i| {
                        !crate::eval::left_unknown(i)
                            || !crate::resolve::uninstantiated_unit(db, unit)
                    })
                    .map(|i| ElabIssue::of(arena, i)),
            );
            // An instance has the values of a generic package, not the package.
            if stat == Some(&v) || crate::resolve::uninstantiated_unit(db, unit) {
                continue;
            }
            // A deferred constant has no value of its own: its users read
            // that of its full declaration (LRM 4.8).
            if matches!(kind, DeclKind::Constant { deferred: true })
                && v == crate::eval::DeclVal::Deferred(crate::eval::Why::DeferredConstant)
            {
                continue;
            }
            // The full declaration of a deferred constant gives the value
            // of the constant users of the package see.
            let deferred = (u != unit && matches!(kind, DeclKind::Constant { deferred: false }))
                .then(|| deferred_of(db, unit, &key.name))
                .flatten();
            for k in std::iter::once(key.clone()).chain(deferred) {
                bind(ev, k, v.clone());
            }
        }
        None
    }
}

/// The package body of library package `unit`, if the project has one.
fn package_body(db: &dyn Db, project: Project, unit: UnitSource) -> Option<UnitSource> {
    package_bodies_query(db, project).get(&unit).copied()
}

/// The deferred constant named `name` that package `unit` declares.
fn deferred_of(db: &dyn Db, unit: UnitSource, name: &Name) -> Option<DeclKey> {
    let tree = hir::item_tree(db, unit);
    let (f, a, k) = crate::infer::split(Arena::Unit(unit));
    let table = crate::resolve::table_query(db, f, a, k);
    tree.region(hir::ItemTree::ROOT)
        .entries
        .iter()
        .find_map(|e| match e.kind {
            hir::EntryKind::Decl(d)
                if matches!(tree.decl(d).kind, DeclKind::Constant { deferred: true })
                    && tree.decl(d).name.as_ref() == Some(name) =>
            {
                table.key(d).cloned()
            }
            _ => None,
        })
}

/// The values of the declarations a name of package instance `site`
/// denotes, of those elaborated with its actuals (LRM 14.4.2.9): of its
/// specification `spec`, given `values`, and of the package instances
/// declared in it, `nested`, elaborated with it. A declaration without a
/// value is left out.
pub(super) fn instance_exports(
    db: &dyn Db,
    project: Project,
    site: &crate::resolve::Container,
    spec: Arena,
    values: &crate::eval::ArenaValues,
    nested: &crate::eval::Nested,
) -> Vec<(DeclKey, crate::eval::DeclVal)> {
    let mut out = Vec::new();
    let all =
        std::iter::once((site, spec, values)).chain(nested.iter().map(|(c, a, v)| (c, *a, &**v)));
    for (site, spec, values) in all {
        let (f, a, k) = crate::infer::split(spec);
        let stable = crate::resolve::table_query(db, f, a, k);
        let exports = crate::resolve::exports_query(db, project, site.clone());
        for defs in exports.names.values() {
            let [Def::Decl(k)] = defs.as_slice() else {
                continue;
            };
            let base = k.uninstantiated();
            if base.arena != spec {
                continue;
            }
            let Some(v) = stable
                .find(&base)
                .and_then(|x| values.decls.get(x.0 as usize))
            else {
                continue;
            };
            if matches!(v, crate::eval::DeclVal::None) {
                continue;
            }
            out.push((k.clone(), v.clone()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::Stall;

    /// The bound stops elaboration that repeats a wait, or waits and meets
    /// cycles more than four times per part, without progress; progress
    /// starts the count again.
    #[test]
    fn stall_bound() {
        let mut g = Stall::new(2);
        assert!(!g.stalled(7, false));
        assert!(g.stalled(7, true));
        let mut g = Stall::new(2);
        for _ in 0..12 {
            assert!(!g.stalled(7, false));
        }
        assert!(!g.stalled(8, false));
        for _ in 0..11 {
            assert!(!g.stalled(8, false));
        }
        assert!(g.stalled(8, false));
    }
}
