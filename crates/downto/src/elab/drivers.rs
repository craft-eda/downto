//! The signals of one design entity's block and the sources of each
//! (LRM 6.4.2.3): the drivers its processes define (14.7.2) and the ports
//! of mode out, inout, buffer or linkage of the component instances and
//! block statements its signals are associated with.
//!
//! Each signal and port the block or a block within it declares is a root,
//! one per elaborated declaration, so the signal a generate statement body
//! declares is one root per block the statement represents. A source is an
//! interval of the scalar subelements of a root (see
//! [`crate::eval::scalars`]). When the region that declares a root is left,
//! its sources are sorted by their first scalar and swept once: two sources
//! that share a scalar of a signal that is not resolved there are an error.
//! The work is n log n in the number of sources of the root, and no source
//! is compared with more than the one that reaches farthest before it.
use super::ElabIssue;
use super::code;
use super::show::Show;
use crate::base::{FastSet, Name};
use crate::db::{Db, Project};
use crate::eval::subtype::Sizes;
use crate::eval::{Severity, Sub};
use crate::hir::{Expr, ExprId, Resolution};
use crate::ir::FastMap;
use crate::resolve::{self, Arena, DeclKey, Def};
use crate::ty::{self, DeclTy, ResolutionInd, Subtype, TypeKind};
use std::sync::Arc;

/// One elaborated signal or port of the block.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Root {
    /// The path of the region that declares it, relative to the instance:
    /// empty for the entity and architecture, `:b` for block `b`.
    pub rel: String,
    pub name: Name,
    pub key: DeclKey,
    pub sub: Option<Sub>,
    /// A port of the design entity, whose drivers belong to the signal its
    /// actual names.
    pub port: bool,
    /// For a port of a block statement, the part of each signal of the
    /// enclosing block its actuals name: the formal's scalars `flo..fhi`
    /// are the actual root's scalars from `alo`.
    pub up: Vec<Link>,
}

/// The association of the scalars `flo..fhi` of a formal port with the
/// scalars from `alo` of the signal `root` of the enclosing block.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Link {
    pub flo: u64,
    pub fhi: u64,
    pub root: u32,
    pub alo: u64,
}

/// The scalars `lo..hi` of a root that one process drives.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Drive {
    pub root: u32,
    pub lo: u64,
    pub hi: u64,
}

/// The signal of another instance an alias of an external name denotes:
/// its path, the first scalar of the part, and the subtype of the view.
type Remote = (Arc<str>, u64, Option<Sub>);

/// One source of a root.
#[derive(Debug, Clone)]
struct Source {
    lo: u64,
    hi: u64,
    /// Which process or port: sources with the same one are one source.
    by: u32,
    at: (Arena, crate::eval::Loc),
}

/// The signals of a block and their sources, while it is elaborated.
#[derive(Default)]
pub(super) struct Signals {
    pub roots: Vec<Root>,
    /// Where each root is reported: its subtype indication.
    decl_at: Vec<Option<(Arena, ExprId)>>,
    sources: Vec<Vec<Source>>,
    /// The roots each declaration denotes, innermost last.
    scope: FastMap<DeclKey, Vec<u32>>,
    /// Object aliases: the root and first scalar of the part each denotes.
    aliases: FastMap<DeclKey, Vec<(u32, u64)>>,
    /// The declarations of the open regions, in order, with whether each
    /// is an alias.
    declared: Vec<(DeclKey, bool)>,
    /// The names of the processes and ports that are sources, by `by`.
    pub who: Vec<String>,
    /// The generic types of the instance and its blocks, with how the
    /// subtype each denotes is resolved.
    pub types: FastMap<DeclKey, Res>,
    /// Object aliases of external signal names: the path of the signal and
    /// the first scalar of the part each denotes, with its subtype.
    remote: FastMap<DeclKey, Vec<Remote>>,
}

impl Signals {
    /// The mark of the open regions, to leave them with [`Signals::leave`].
    pub(super) fn mark(&self) -> usize {
        self.declared.len()
    }

    /// Declare a signal or port in the region being elaborated.
    pub(super) fn declare(
        &mut self,
        rel: &str,
        key: DeclKey,
        sub: Option<Sub>,
        port: bool,
        at: Option<(Arena, ExprId)>,
    ) -> u32 {
        let id = self.roots.len() as u32;
        self.roots.push(Root {
            rel: rel.to_owned(),
            name: key.name.clone(),
            key: key.clone(),
            sub,
            port,
            up: Vec::new(),
        });
        self.decl_at.push(at);
        self.sources.push(Vec::new());
        self.scope.entry(key.clone()).or_default().push(id);
        self.declared.push((key, false));
        id
    }

    /// Declare an object alias of the scalars from `lo` of `root`.
    pub(super) fn alias(&mut self, key: DeclKey, root: u32, lo: u64) {
        self.aliases
            .entry(key.clone())
            .or_default()
            .push((root, lo));
        self.declared.push((key, true));
    }

    /// Declare an object alias of the scalars from `lo` of the signal at
    /// `target` of another instance, which an external name denotes.
    pub(super) fn remote_alias(
        &mut self,
        key: DeclKey,
        target: Arc<str>,
        lo: u64,
        sub: Option<Sub>,
    ) {
        self.remote
            .entry(key.clone())
            .or_default()
            .push((target, lo, sub));
        self.declared.push((key, true));
    }

    /// The signal of another instance and the first scalar an object alias
    /// of an external name denotes.
    pub(super) fn find_remote(&self, key: &DeclKey) -> Option<Remote> {
        if self.remote.is_empty() {
            return None;
        }
        if self.scope.get(key).is_some_and(|v| !v.is_empty()) {
            return None;
        }
        self.remote.get(key).and_then(|v| v.last()).cloned()
    }

    /// Add the drivers that processes of other instances have on `root`
    /// through external names (LRM 14.7.2).
    pub(super) fn incoming(&mut self, root: u32, from: Vec<super::external::Incoming>) {
        for i in from {
            let by = self.who(i.who);
            self.source(root, i.lo, i.hi, by, i.at);
        }
    }

    /// The root and first scalar a declaration denotes in the open
    /// regions: a signal or port, or an object alias of a part of one.
    pub(super) fn find(&self, key: &DeclKey) -> Option<(u32, u64)> {
        if let Some(r) = self.scope.get(key).and_then(|v| v.last()) {
            return Some((*r, 0));
        }
        self.aliases.get(key).and_then(|v| v.last()).copied()
    }

    /// A name for a process or port that is a source, for messages.
    pub(super) fn who(&mut self, name: String) -> u32 {
        self.who.push(name);
        (self.who.len() - 1) as u32
    }

    /// Add a source of the scalars `lo..hi` of `root`.
    pub(super) fn source(
        &mut self,
        root: u32,
        lo: u64,
        hi: u64,
        by: u32,
        at: (Arena, crate::eval::Loc),
    ) {
        if lo >= hi {
            return;
        }
        if let Some(s) = self.sources.get_mut(root as usize) {
            s.push(Source { lo, hi, by, at });
        }
    }

    /// Leave the regions opened since `mark`, checking the sources of
    /// each root they declare (LRM 6.4.2.3).
    pub(super) fn leave(
        &mut self,
        db: &dyn Db,
        project: Project,
        show: &Show<'_>,
        mark: usize,
        issues: &mut Vec<ElabIssue>,
    ) {
        while self.declared.len() > mark {
            let Some((key, alias)) = self.declared.pop() else {
                break;
            };
            if alias {
                if let Some(v) = self.remote.get_mut(&key)
                    && v.pop().is_some()
                {
                    continue;
                }
                if let Some(v) = self.aliases.get_mut(&key) {
                    v.pop();
                }
                continue;
            }
            let Some(root) = self.scope.get_mut(&key).and_then(|v| v.pop()) else {
                continue;
            };
            if let Some(i) = self.check(db, project, show, root) {
                issues.push(i);
            }
        }
    }

    /// The first scalars with two sources of a root that is not resolved
    /// there, as a diagnostic at the root's declaration.
    fn check(
        &mut self,
        db: &dyn Db,
        project: Project,
        show: &Show<'_>,
        root: u32,
    ) -> Option<ElabIssue> {
        let mut sources = std::mem::take(self.sources.get_mut(root as usize)?);
        if sources.len() < 2 {
            return None;
        }
        db.note_steps("elab source", sources.len());
        sources.sort_by_key(|s| (s.lo, s.hi, s.by));
        let r = &self.roots[root as usize];
        let sub = r.sub.clone()?;
        let mut resolution: Option<Option<Res>> = None;
        let mut found = None;
        shared(&sources, |lo, hi| {
            let res =
                resolution.get_or_insert_with(|| resolution_of(db, project, &self.types, &r.key));
            found = res
                .as_ref()
                .and_then(|res| unresolved_run(res, &sub, lo, hi));
            found.is_some()
        });
        let part = found?;
        Some(self.report(db, show, root, &sub, &sources, part))
    }

    /// The report of the scalars `lo..hi` of a root that is not resolved,
    /// with every source of any of them: the first few named, the places
    /// of the first few noted, each place once with how many sources it
    /// holds, and how many there are.
    fn report(
        &self,
        db: &dyn Db,
        show: &Show<'_>,
        root: u32,
        sub: &Sub,
        sources: &[Source],
        (lo, hi): (u64, u64),
    ) -> ElabIssue {
        const NAMED: usize = 4;
        let r = &self.roots[root as usize];
        let what = if r.port { "port" } else { "signal" };
        let names: Vec<String> = parts(show, sub, lo, hi)
            .into_iter()
            .map(|p| format!("{}{p}", r.name))
            .collect();
        // The sources of the part, in order, one per process or
        // association element.
        let mut seen = crate::base::FastSet::default();
        let of: Vec<&Source> = sources
            .iter()
            .take_while(|s| s.lo < hi)
            .filter(|s| s.hi > lo && seen.insert(s.by))
            .collect();
        let who = |s: &Source| self.who.get(s.by as usize).cloned().unwrap_or_default();
        let mut listed: Vec<String> = of.iter().take(NAMED).map(|s| who(s)).collect();
        if of.len() > NAMED {
            listed.push(format!("{} more", of.len() - NAMED));
        }
        let list = match listed.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
            _ => listed.join(""),
        };
        // The processes of the blocks one generate statement represents
        // share a place: one note for each place.
        // The first few places in order, each with every source it holds.
        let mut places: Vec<((Arena, crate::eval::Loc), u32)> = Vec::new();
        let mut slot: FastMap<(Arena, crate::eval::Loc), usize> = FastMap::default();
        db.note_steps("elab report source", of.len());
        for s in &of {
            // The work of a lookup, counted as the places it could compare.
            db.note_steps("elab report place", places.len());
            match slot.get(&s.at) {
                Some(&i) => places[i].1 += 1,
                None if places.len() < NAMED => {
                    slot.insert(s.at, places.len());
                    places.push((s.at, 1));
                }
                None => {}
            }
        }
        let (arena, loc) = match self.decl_at.get(root as usize).copied().flatten() {
            Some((arena, e)) => (arena, crate::eval::Loc::Expr(e)),
            None => places.first().map_or(of[0].at, |p| p.0),
        };
        ElabIssue {
            arena,
            at: loc,
            code: code::MULTIPLE_SOURCES,
            severity: Severity::Error,
            message: format!(
                "{what} {} is not resolved and has {} sources: {list} (LRM 6.4.2.3)",
                names.join(", "),
                of.len(),
            ),
            related: None,
            more: places
                .into_iter()
                .map(|((a, l), n)| super::Note {
                    arena: a,
                    at: l,
                    count: n,
                })
                .collect(),
        }
    }
}

/// Call `f` with the scalars `lo..hi` each source of `sources`, sorted by
/// their first scalar, shares with a source before it, in order, until it
/// returns true. Every scalar with two sources is in one of the calls.
///
/// The sources of one process are merged into disjoint intervals, and
/// each association element is a source of its own, so two sources that
/// share a scalar are never of the same `by`; a scalar of a source that
/// some source before it has is a scalar of the one of those that reaches
/// farthest.
fn shared(sources: &[Source], f: impl FnMut(u64, u64) -> bool) {
    sweep(sources.iter().map(|s| (s.lo, s.hi, s.by)), f);
}

/// [`shared`] over `(lo, hi, by)` triples.
fn sweep(sources: impl Iterator<Item = (u64, u64, u32)>, mut f: impl FnMut(u64, u64) -> bool) {
    // The source that reaches farthest so far.
    let mut far: Option<(u64, u32)> = None;
    for (lo, hi, by) in sources {
        if let Some((fhi, fby)) = far
            && fhi > lo
        {
            debug_assert_ne!(fby, by, "one source overlaps itself");
            if f(lo, hi.min(fhi)) {
                return;
            }
        }
        if far.is_none_or(|(fhi, _)| hi > fhi) {
            far = Some((hi, by));
        }
    }
}

/// Where the subtype of a signal resolves its scalars (LRM 6.4.2.3). The
/// resolutions of elements are shared as the subtypes of elements are.
#[derive(Debug, Clone)]
pub enum Res {
    /// Resolved here and below.
    Yes,
    /// A scalar that is not resolved.
    No,
    /// An array whose elements resolve as this.
    Elements(Arc<Res>),
    /// A record whose elements resolve as these, in order.
    Fields(Arc<[Res]>),
    /// Not known, as after an error: never an error itself.
    Unknown,
}

impl PartialEq for Res {
    fn eq(&self, o: &Self) -> bool {
        fn same(a: &Res, b: &Res, met: &mut FastSet<(usize, usize)>) -> bool {
            match (a, b) {
                (Res::Yes, Res::Yes) | (Res::No, Res::No) | (Res::Unknown, Res::Unknown) => true,
                (Res::Elements(x), Res::Elements(y)) => {
                    Arc::ptr_eq(x, y)
                        || !met.insert((Arc::as_ptr(x) as usize, Arc::as_ptr(y) as usize))
                        || same(x, y, met)
                }
                (Res::Fields(x), Res::Fields(y)) => {
                    let at = |r: &Arc<[Res]>| r.as_ptr() as usize;
                    x.len() == y.len()
                        && (Arc::ptr_eq(x, y)
                            || !met.insert((at(x), at(y)))
                            || x.iter().zip(y.iter()).all(|(x, y)| same(x, y, met)))
                }
                _ => false,
            }
        }
        same(self, o, &mut FastSet::default())
    }
}

impl Eq for Res {}

/// The outermost level alone: the subtype beside it in a header tells types
/// apart.
impl std::hash::Hash for Res {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
    }
}

fn resolution_of(
    db: &dyn Db,
    project: Project,
    types: &FastMap<DeclKey, Res>,
    key: &DeclKey,
) -> Option<Res> {
    let s = match ty::decl_type(db, project, key) {
        DeclTy::Object(s) => s,
        DeclTy::Alias(ty::AliasTy::Object(s)) => s,
        _ => return None,
    };
    Some(of_subtype(&Cx { db, project, types }, &s, 0))
}

/// The resolution of the subtype the actual `x` of a generic type denotes
/// (LRM 6.5.3), read in the block that holds the map, where `types` are
/// the resolutions of the generic types in scope: a type mark, a mark with
/// a constraint, or a subtype indication with a resolution indication.
pub(super) fn actual_resolution(
    db: &dyn Db,
    project: Project,
    types: &FastMap<DeclKey, Res>,
    exprs: &[Expr],
    res: &FastMap<ExprId, resolve::Res>,
    x: ExprId,
) -> Res {
    let cx = Cx { db, project, types };
    let (mut mark, ind) = match exprs.get(x.0 as usize) {
        Some(Expr::Subtype(si)) => (si.mark, si.resolution.as_ref()),
        _ => (x, None),
    };
    // A constraint written as indexing names the mark in its prefix.
    loop {
        match exprs.get(mark.0 as usize) {
            Some(Expr::Apply { prefix, .. }) => mark = *prefix,
            Some(Expr::Paren(p)) => mark = *p,
            _ => break,
        }
    }
    let Some(resolve::Res::Def(Def::Decl(k))) = res.get(&mark) else {
        return Res::Unknown;
    };
    // A generic type of the enclosing instance is a type whose resolution
    // is that of its own actual (see [`of_type`]).
    let (of_mark, base) = match ty::decl_type(db, project, k) {
        DeclTy::Subtype(s) | DeclTy::Alias(ty::AliasTy::Type { subtype: s, .. }) => {
            (of_subtype(&cx, &s, 0), s.base)
        }
        DeclTy::Type(d) => (of_type(&cx, &d.ty, 0), d.ty),
        _ => return Res::Unknown,
    };
    match ind {
        None => of_mark,
        Some(r) => of_written(&cx, r, res, &base, 0),
    }
}

/// What the resolution of a subtype is read with.
struct Cx<'a> {
    db: &'a dyn Db,
    project: Project,
    types: &'a FastMap<DeclKey, Res>,
}

fn of_subtype(cx: &Cx<'_>, s: &Subtype, depth: u32) -> Res {
    if depth > 64 {
        return Res::Unknown;
    }
    if let Some(r) = &s.resolution {
        return of_indication(cx, r, &s.base, depth + 1);
    }
    if let Some(m) = &s.mark {
        // A generic type of the instance is resolved as its actual
        // (LRM 6.5.3).
        if let Some(r) = cx.types.get(m) {
            return r.clone();
        }
        if let DeclTy::Subtype(ms) = ty::decl_type(cx.db, cx.project, m) {
            return of_subtype(cx, &ms, depth + 1);
        }
    }
    of_type(cx, &s.base, depth + 1)
}

fn of_type(cx: &Cx<'_>, t: &ty::Ty, depth: u32) -> Res {
    if depth > 64 {
        return Res::Unknown;
    }
    if let ty::Ty::Decl(k) = t
        && let Some(r) = cx.types.get(k)
    {
        return r.clone();
    }
    let Some(def) = ty::type_def(cx.db, cx.project, t) else {
        return Res::Unknown;
    };
    match &def.kind {
        TypeKind::Enumeration { .. }
        | TypeKind::Integer
        | TypeKind::Floating
        | TypeKind::Physical { .. } => Res::No,
        TypeKind::Array { element, .. } => {
            Res::Elements(Arc::new(of_subtype(cx, element, depth + 1)))
        }
        TypeKind::Record { fields } => Res::Fields(
            fields
                .iter()
                .map(|(_, f)| of_subtype(cx, f, depth + 1))
                .collect(),
        ),
        _ => Res::Unknown,
    }
}

fn of_indication(cx: &Cx<'_>, r: &ResolutionInd, base: &ty::Ty, depth: u32) -> Res {
    if depth > 64 {
        return Res::Unknown;
    }
    match r {
        ResolutionInd::Function(_) => Res::Yes,
        ResolutionInd::Unknown => Res::Unknown,
        ResolutionInd::Element(inner) => {
            let Some(TypeKind::Array { element, .. }) =
                ty::type_def(cx.db, cx.project, base).map(|d| d.kind)
            else {
                return Res::Unknown;
            };
            Res::Elements(Arc::new(of_indication(cx, inner, &element.base, depth + 1)))
        }
        ResolutionInd::Record(list) => {
            let Some(TypeKind::Record { fields }) =
                ty::type_def(cx.db, cx.project, base).map(|d| d.kind)
            else {
                return Res::Unknown;
            };
            let list: FastMap<&Name, &ResolutionInd> = list.iter().map(|(n, r)| (n, r)).collect();
            Res::Fields(
                fields
                    .iter()
                    .map(|(n, f)| match list.get(n) {
                        Some(ind) => of_indication(cx, ind, &f.base, depth + 1),
                        None => of_subtype(cx, f, depth + 1),
                    })
                    .collect(),
            )
        }
    }
}

/// The resolution a resolution indication written in an actual gives to
/// `base`; a function name that did not resolve gives none known.
fn of_written(
    cx: &Cx<'_>,
    r: &Resolution,
    res: &FastMap<ExprId, resolve::Res>,
    base: &ty::Ty,
    depth: u32,
) -> Res {
    if depth > 64 {
        return Res::Unknown;
    }
    match r {
        Resolution::Function(e) => match res.get(e) {
            Some(resolve::Res::Def(_) | resolve::Res::Overloaded(_)) => Res::Yes,
            _ => Res::Unknown,
        },
        Resolution::Element(inner) => match ty::type_def(cx.db, cx.project, base).map(|d| d.kind) {
            Some(TypeKind::Array { element, .. }) => Res::Elements(Arc::new(of_written(
                cx,
                inner,
                res,
                &element.base,
                depth + 1,
            ))),
            _ => Res::Unknown,
        },
        Resolution::Record(list) => match ty::type_def(cx.db, cx.project, base).map(|d| d.kind) {
            Some(TypeKind::Record { fields }) => {
                let list: FastMap<&Name, &Resolution> = list
                    .iter()
                    .filter_map(|(n, r)| Some((n.as_ref()?, r)))
                    .collect();
                Res::Fields(
                    fields
                        .iter()
                        .map(|(n, f)| match list.get(n) {
                            Some(ind) => of_written(cx, ind, res, &f.base, depth + 1),
                            None => of_subtype(cx, f, depth + 1),
                        })
                        .collect(),
                )
            }
            _ => Res::Unknown,
        },
        Resolution::Missing => Res::Unknown,
    }
}

/// The first of the scalars `lo..hi` of an object of subtype `sub` that
/// is not resolved, when `unresolved`; otherwise the first that is
/// resolved or whose resolution is not known.
fn first(
    res: &Res,
    sub: &Sub,
    (lo, hi): (u64, u64),
    unresolved: bool,
    depth: u32,
    met: &mut Met,
) -> Option<u64> {
    if lo >= hi {
        return None;
    }
    // Where the resolution is not known, no scalar is unresolved.
    let unknown = if unresolved { None } else { Some(lo) };
    if depth > 64 {
        return unknown;
    }
    match res {
        Res::No => unresolved.then_some(lo),
        Res::Yes | Res::Unknown => unknown,
        Res::Elements(r) => {
            let Sub::Array(a) = sub else { return unknown };
            let Some(es) = met.sizes.of(&a.element).filter(|&n| n > 0) else {
                return unknown;
            };
            let el = &a.element;
            let (head, last) = (lo / es, (hi - 1) / es);
            let off = head * es;
            if let Some(x) = whole_or_part(
                r,
                el,
                (lo - off, (hi - off).min(es)),
                unresolved,
                depth + 1,
                met,
            ) {
                return Some(off + x);
            }
            if head == last {
                return None;
            }
            // Every whole element between resolves alike.
            if head + 1 < last
                && let Some(x) = whole_or_part(r, el, (0, es), unresolved, depth + 1, met)
            {
                return Some((head + 1) * es + x);
            }
            let off = last * es;
            whole_or_part(r, el, (0, hi - off), unresolved, depth + 1, met).map(|x| off + x)
        }
        Res::Fields(rs) => {
            let Sub::Record(rec) = sub else {
                return unknown;
            };
            let mut at = 0u64;
            for ((_, f), r) in rec.fields.iter().zip(rs.iter()) {
                let Some(n) = met.sizes.of(f) else {
                    return if unresolved { None } else { Some(lo.max(at)) };
                };
                let end = at.saturating_add(n);
                let (a, b) = (lo.max(at), hi.min(end));
                if a < b
                    && let Some(x) =
                        whole_or_part(r, f, (a - at, b - at), unresolved, depth + 1, met)
                {
                    return Some(at + x);
                }
                at = end;
            }
            None
        }
    }
}

/// [`first`], which looks at each whole subtype once: an interval cuts at most
/// two of the parts at each level.
fn whole_or_part(
    res: &Res,
    sub: &Sub,
    (lo, hi): (u64, u64),
    unresolved: bool,
    depth: u32,
    met: &mut Met,
) -> Option<u64> {
    let at = match res {
        Res::Elements(r) => Arc::as_ptr(r) as usize,
        Res::Fields(rs) => rs.as_ptr() as usize,
        Res::Yes | Res::No | Res::Unknown => 0,
    };
    let whole = at != 0 && lo == 0 && met.sizes.of(sub) == Some(hi);
    let key = (at, sub.address(), unresolved);
    if whole && let Some(x) = met.whole.get(&key) {
        return *x;
    }
    let x = first(res, sub, (lo, hi), unresolved, depth, met);
    if whole {
        met.whole.insert(key, x);
    }
    x
}

/// What a search for unresolved scalars has found.
#[derive(Default)]
struct Met {
    sizes: Sizes,
    /// The result for each whole subtype and its resolution.
    whole: FastMap<(usize, usize, bool), Option<u64>>,
}

/// The first run of the scalars `lo..hi` of an object of subtype `sub`
/// that are not resolved.
fn unresolved_run(res: &Res, sub: &Sub, lo: u64, hi: u64) -> Option<(u64, u64)> {
    let mut met = Met::default();
    let a = first(res, sub, (lo, hi), true, 0, &mut met)?;
    let b = first(res, sub, (a, hi), false, 0, &mut met).unwrap_or(hi);
    Some((a, b))
}

/// The names of the parts of an object of subtype `sub` that make up its
/// scalars `lo..hi`, as suffixes of its name: empty for the whole object,
/// otherwise `(3)`, `(7 downto 4)`, `.f`, `(1).f` and so on, one per part.
pub(super) fn parts(show: &Show<'_>, sub: &Sub, lo: u64, hi: u64) -> Vec<String> {
    let mut out = Vec::new();
    part(
        show,
        sub,
        lo,
        hi,
        String::new(),
        &mut out,
        0,
        &mut Sizes::default(),
    );
    out
}

#[allow(clippy::too_many_arguments)]
fn part(
    show: &Show<'_>,
    sub: &Sub,
    lo: u64,
    hi: u64,
    prefix: String,
    out: &mut Vec<String>,
    depth: u32,
    sizes: &mut Sizes,
) {
    // The output is bounded by the parts a driver's interval can cross:
    // a name gives one interval, and so does each association.
    if out.len() >= 64 || depth > 64 {
        return;
    }
    let Some(total) = sizes.of(sub) else {
        out.push(format!("{prefix}(?)"));
        return;
    };
    // A null part names no scalar; a part past the end names those it
    // has.
    let hi = hi.min(total);
    if lo >= hi {
        return;
    }
    if lo == 0 && hi >= total {
        out.push(prefix);
        return;
    }
    match sub {
        Sub::Record(r) => {
            let mut at = 0u64;
            for (n, f) in &r.fields {
                let Some(size) = sizes.of(f) else { return };
                let end = at.saturating_add(size);
                let (a, b) = (lo.max(at), hi.min(end));
                if a < b {
                    part(
                        show,
                        f,
                        a - at,
                        b - at,
                        format!("{prefix}.{n}"),
                        out,
                        depth + 1,
                        sizes,
                    );
                }
                at = end;
            }
        }
        Sub::Array(a) => {
            let (Some(dims), Some(es)) = (a.bounds.as_ref(), sizes.of(&a.element)) else {
                out.push(format!("{prefix}(?)"));
                return;
            };
            if es == 0 {
                return;
            }
            let index = |flat: u64| -> String {
                // The index values of element `flat`, last index fastest.
                let mut rest = flat;
                let mut vals = vec![String::new(); dims.len()];
                for (d, b) in dims.iter().enumerate().rev() {
                    let len = u64::try_from(b.len()).unwrap_or(1).max(1);
                    let off = (rest % len) as i64;
                    rest /= len;
                    let v = match b.dir {
                        crate::eval::value::Dir::To => b.left + off,
                        crate::eval::value::Dir::Downto => b.left - off,
                    };
                    vals[d] = show.bound(v, a.index.get(d));
                }
                vals.join(", ")
            };
            let (first, last) = (lo / es, (hi - 1) / es);
            // Whole elements in the middle form a slice of a
            // one-dimensional array.
            let whole_lo = if lo.is_multiple_of(es) {
                first
            } else {
                first + 1
            };
            let whole_hi = if hi.is_multiple_of(es) {
                last + 1
            } else {
                last
            };
            if !lo.is_multiple_of(es) {
                let e = first;
                part(
                    show,
                    &a.element,
                    lo - e * es,
                    (hi - e * es).min(es),
                    format!("{prefix}({})", index(e)),
                    out,
                    depth + 1,
                    sizes,
                );
            }
            if whole_lo < whole_hi {
                if whole_hi - whole_lo == 1 || dims.len() != 1 {
                    for e in whole_lo..whole_hi.min(whole_lo.saturating_add(64)) {
                        out.push(format!("{prefix}({})", index(e)));
                    }
                } else {
                    out.push(format!(
                        "{prefix}({} {} {})",
                        index(whole_lo),
                        dims[0].dir.word(),
                        index(whole_hi - 1)
                    ));
                }
            }
            if !hi.is_multiple_of(es) && (last != first || lo.is_multiple_of(es)) {
                let e = last;
                part(
                    show,
                    &a.element,
                    lo.saturating_sub(e * es),
                    hi - e * es,
                    format!("{prefix}({})", index(e)),
                    out,
                    depth + 1,
                    sizes,
                );
            }
        }
        _ => out.push(format!("{prefix}(?)")),
    }
}

#[cfg(test)]
mod tests {
    use super::{Res, sweep};

    /// Equal resolutions compare equal whatever they share, and a shared
    /// part is compared once: 2 to the power of 100 scalars here.
    #[test]
    fn shared_resolutions_are_compared_once() {
        let nested = |scalar: Res| {
            (0..100).fold(scalar, |r, _| {
                Res::Fields([Res::Elements(r.clone().into()), Res::Elements(r.into())].into())
            })
        };
        assert_eq!(nested(Res::Yes), nested(Res::Yes));
        assert_ne!(nested(Res::Yes), nested(Res::No));
    }

    /// A small generator of pseudo-random numbers, so that the test needs
    /// no dependency and every run sees the same cases.
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    /// The sweep reports exactly the scalars that two sources share, the
    /// first of them first, compared with a count per scalar, over random
    /// sets of intervals each source of which is disjoint, as the sources
    /// of one process or one association element are.
    #[test]
    fn the_sweep_finds_every_shared_scalar() {
        const WIDTH: u64 = 48;
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        for _ in 0..20_000 {
            let mut sources: Vec<(u64, u64, u32)> = Vec::new();
            let by_count = 1 + rng.below(5) as u32;
            for by in 0..by_count {
                // Disjoint intervals of one source, at least one scalar
                // apart, as merging leaves them.
                let mut at = rng.below(WIDTH / 2);
                for _ in 0..rng.below(4) {
                    let lo = at;
                    let hi = lo + rng.below(10);
                    if hi > WIDTH {
                        break;
                    }
                    if lo < hi {
                        sources.push((lo, hi, by));
                    }
                    at = hi + 1 + rng.below(8);
                }
            }
            sources.sort();
            let mut count = vec![0u32; WIDTH as usize];
            for &(lo, hi, _) in &sources {
                for x in lo..hi {
                    count[x as usize] += 1;
                }
            }
            let mut found = vec![false; WIDTH as usize];
            let mut first = None;
            sweep(sources.iter().copied(), |lo, hi| {
                assert!(lo < hi, "an empty part in {sources:?}");
                first.get_or_insert(lo);
                for x in lo..hi {
                    assert!(count[x as usize] >= 2, "scalar {x} of {sources:?}");
                    found[x as usize] = true;
                }
                false
            });
            for x in 0..WIDTH as usize {
                assert_eq!(found[x], count[x] >= 2, "scalar {x} of {sources:?}");
            }
            assert_eq!(first, count.iter().position(|&n| n >= 2).map(|x| x as u64));
        }
    }
}
