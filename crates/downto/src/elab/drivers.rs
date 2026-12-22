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
use crate::base::Name;
use crate::db::{Db, Project};
use crate::eval::{Severity, Sub, scalars};
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey};
use crate::ty::{self, DeclTy, ResolutionInd, Subtype, TypeKind};

/// How the subtype a generic type denotes is resolved (LRM 6.5.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeRes {
    /// As the type or subtype its actual names.
    Mark(DeclKey),
    /// By the resolution function of its actual subtype indication.
    Resolved,
    /// Not known: never an error.
    Unknown,
}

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
    decl_at: Vec<Option<(Arena, hir_expr::ExprId)>>,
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
    pub types: FastMap<DeclKey, TypeRes>,
}

mod hir_expr {
    pub(super) use crate::hir::ExprId;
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
        at: Option<(Arena, hir_expr::ExprId)>,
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
    ///
    /// The sources of one process are merged into disjoint intervals, and
    /// each association element is a source of its own, so two sources
    /// that share a scalar are never of the same `by`: comparing each
    /// source with the one before it that reaches farthest finds the first
    /// shared scalar.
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
        // The source that reaches farthest so far.
        let mut far: Option<usize> = None;
        for (i, s) in sources.iter().enumerate() {
            if let Some(f) = far
                && sources[f].hi > s.lo
                && sources[f].by != s.by
            {
                let lo = s.lo;
                let hi = s.hi.min(sources[f].hi);
                let res = resolution
                    .get_or_insert_with(|| resolution_of(db, project, &self.types, &r.key));
                if let Some(res) = res
                    && resolved(res, &sub, lo, hi) == Some(false)
                {
                    return Some(self.report(show, root, &sub, &sources, (lo, hi)));
                }
            }
            if far.is_none_or(|f| s.hi > sources[f].hi) {
                far = Some(i);
            }
        }
        None
    }

    /// The report of the scalars `lo..hi` of a root that is not resolved,
    /// with every source of any of them: the first few named and noted,
    /// and how many there are.
    fn report(
        &self,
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
        let mut notes = of.iter().take(NAMED).map(|s| s.at);
        let (arena, loc) = match self.decl_at.get(root as usize).copied().flatten() {
            Some((arena, e)) => (arena, crate::eval::Loc::Expr(e)),
            None => notes.next().unwrap_or(of[0].at),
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
            related: notes.next(),
            more: notes.collect(),
        }
    }
}

/// Where a signal's subtype resolves its scalars (LRM 6.4.2.3).
#[derive(Debug, Clone)]
enum Res {
    /// Resolved here and below.
    Yes,
    /// A scalar that is not resolved.
    No,
    /// An array whose elements resolve as this.
    Elements(Box<Res>),
    /// A record whose fields resolve as these, in order.
    Fields(Vec<Res>),
    /// Not known here, as for a generic type: never an error.
    Unknown,
}

fn resolution_of(
    db: &dyn Db,
    project: Project,
    types: &FastMap<DeclKey, TypeRes>,
    key: &DeclKey,
) -> Option<Res> {
    let s = match ty::decl_type(db, project, key) {
        DeclTy::Object(s) => s,
        DeclTy::Alias(ty::AliasTy::Object(s)) => s,
        _ => return None,
    };
    Some(of_subtype(&Cx { db, project, types }, &s, 0))
}

/// What the resolution of a subtype is read with.
struct Cx<'a> {
    db: &'a dyn Db,
    project: Project,
    types: &'a FastMap<DeclKey, TypeRes>,
}

fn of_subtype(cx: &Cx<'_>, s: &Subtype, depth: u32) -> Res {
    if depth > 64 {
        return Res::Unknown;
    }
    if let Some(r) = &s.resolution {
        return of_indication(cx, r, &s.base, depth + 1);
    }
    if let Some(m) = &s.mark {
        match ty::decl_type(cx.db, cx.project, m) {
            DeclTy::Subtype(ms) => return of_subtype(cx, &ms, depth + 1),
            // A generic type of the instance is resolved as its actual
            // (LRM 6.5.3).
            _ if cx.types.contains_key(m) => return of_generic(cx, m, depth + 1),
            _ => {}
        }
    }
    of_type(cx, &s.base, depth + 1)
}

/// The resolution of the subtype that the generic type `k` denotes.
fn of_generic(cx: &Cx<'_>, k: &DeclKey, depth: u32) -> Res {
    if depth > 64 {
        return Res::Unknown;
    }
    match cx.types.get(k) {
        Some(TypeRes::Resolved) => Res::Yes,
        Some(TypeRes::Mark(m)) => match ty::decl_type(cx.db, cx.project, m) {
            DeclTy::Subtype(s) => of_subtype(cx, &s, depth + 1),
            DeclTy::Type(d) => of_type(cx, &d.ty, depth + 1),
            _ => Res::Unknown,
        },
        _ => Res::Unknown,
    }
}

fn of_type(cx: &Cx<'_>, t: &ty::Ty, depth: u32) -> Res {
    if depth > 64 {
        return Res::Unknown;
    }
    if let ty::Ty::Decl(k) = t
        && cx.types.contains_key(k)
    {
        return of_generic(cx, k, depth + 1);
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
            Res::Elements(Box::new(of_subtype(cx, element, depth + 1)))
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
        ResolutionInd::Element(inner) => {
            let Some(TypeKind::Array { element, .. }) =
                ty::type_def(cx.db, cx.project, base).map(|d| d.kind)
            else {
                return Res::Unknown;
            };
            Res::Elements(Box::new(of_indication(cx, inner, &element.base, depth + 1)))
        }
        ResolutionInd::Record(list) => {
            let Some(TypeKind::Record { fields }) =
                ty::type_def(cx.db, cx.project, base).map(|d| d.kind)
            else {
                return Res::Unknown;
            };
            Res::Fields(
                fields
                    .iter()
                    .map(|(n, f)| match list.iter().find(|(m, _)| m == n) {
                        Some((_, ind)) => of_indication(cx, ind, &f.base, depth + 1),
                        None => of_subtype(cx, f, depth + 1),
                    })
                    .collect(),
            )
        }
    }
}

/// Whether every scalar `lo..hi` of an object of subtype `sub` is
/// resolved; None when that is not known.
fn resolved(res: &Res, sub: &Sub, lo: u64, hi: u64) -> Option<bool> {
    match res {
        Res::Yes => Some(true),
        Res::No => Some(false),
        Res::Unknown => None,
        Res::Elements(r) => {
            let Sub::Array(a) = sub else { return None };
            let es = scalars(&a.element)?;
            if es == 0 || lo >= hi {
                return Some(true);
            }
            if hi - lo >= es {
                return resolved(r, &a.element, 0, es);
            }
            let (first, last) = (lo / es, (hi - 1) / es);
            if first == last {
                resolved(r, &a.element, lo - first * es, hi - first * es)
            } else {
                Some(
                    resolved(r, &a.element, lo - first * es, es)?
                        && resolved(r, &a.element, 0, hi - last * es)?,
                )
            }
        }
        Res::Fields(rs) => {
            let Sub::Record(rec) = sub else { return None };
            let mut at = 0u64;
            let mut all = true;
            for ((_, f), r) in rec.fields.iter().zip(rs) {
                let n = scalars(f)?;
                let (a, b) = (lo.max(at), hi.min(at + n));
                if a < b {
                    all &= resolved(r, f, a - at, b - at)?;
                }
                at += n;
            }
            Some(all)
        }
    }
}

/// The names of the parts of an object of subtype `sub` that make up its
/// scalars `lo..hi`, as suffixes of its name: empty for the whole object,
/// otherwise `(3)`, `(7 downto 4)`, `.f`, `(1).f` and so on, one per part.
pub(super) fn parts(show: &Show<'_>, sub: &Sub, lo: u64, hi: u64) -> Vec<String> {
    let mut out = Vec::new();
    part(show, sub, lo, hi, String::new(), &mut out, 0);
    out
}

fn part(
    show: &Show<'_>,
    sub: &Sub,
    lo: u64,
    hi: u64,
    prefix: String,
    out: &mut Vec<String>,
    depth: u32,
) {
    // The output is bounded by the parts a driver's interval can cross:
    // a name gives one interval, and so does each association.
    if out.len() >= 64 || depth > 64 {
        return;
    }
    let Some(total) = scalars(sub) else {
        out.push(format!("{prefix}(?)"));
        return;
    };
    if lo == 0 && hi >= total {
        out.push(prefix);
        return;
    }
    match sub {
        Sub::Record(r) => {
            let mut at = 0u64;
            for (n, f) in &r.fields {
                let Some(size) = scalars(f) else { return };
                let (a, b) = (lo.max(at), hi.min(at + size));
                if a < b {
                    part(
                        show,
                        f,
                        a - at,
                        b - at,
                        format!("{prefix}.{n}"),
                        out,
                        depth + 1,
                    );
                }
                at += size;
            }
        }
        Sub::Array(a) => {
            let (Some(dims), Some(es)) = (a.bounds.as_ref(), scalars(&a.element)) else {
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
                );
            }
            if whole_lo < whole_hi {
                if whole_hi - whole_lo == 1 || dims.len() != 1 {
                    for e in whole_lo..whole_hi.min(whole_lo + 64) {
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
                );
            }
        }
        _ => out.push(format!("{prefix}(?)")),
    }
}
