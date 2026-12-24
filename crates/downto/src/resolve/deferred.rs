//! Names of a deferred constant before its full declaration (LRM 4.8).
//!
//! Inside the package declaration that declares a deferred constant, and
//! inside its package body up to the end of the constant's full
//! declaration, a name of the constant may stand only in a default of a
//! component generic or port or of a subprogram parameter.
//! Elsewhere there it is an error (DT0222). The forms that the text
//! excludes but common practice accepts are the deviation DT0915 of the
//! strict mode table: such a name in the default of a formal generic, as
//! the prefix of an attribute name or in an attribute specification.
//!
//! The check runs once per arena over the name uses resolution recorded.
//! It does no work unless the arena or an arena around it declares a
//! deferred constant, and then only for names that denote one of those.
//! A simple name as a choice of an array aggregate is resolved by typing,
//! which asks [`choice_issue`].
use super::data::{Exprs, Items, exprs, items, unit_kind};
use super::scope::{Frame, chain, extended_unit};
use super::table::{ItemDef, table};
use super::{Arena, DeclKey, Def, Issue, NameUse, Res, ScopeId, Site};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project};
use crate::hir::{
    Choice, Constraint, DeclData, DeclKind, EntryKind, Expr, ExprId, ItemTree, ListKind, Owner,
    RegionId, Resolution,
};
use crate::index::UnitKind;
use std::sync::Arc;

/// The default expression an expression lies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Default {
    /// Of a local generic, a local port or a formal parameter: allowed.
    Allowed,
    /// Of a formal generic: the deviation DT0915 too.
    FormalGeneric,
}

/// The issues of the name uses `uses` of `arena` that denote a deferred
/// constant where LRM 4.8 does not allow it. `kind` gives the kind of the
/// declaration a definition denotes.
pub(super) fn deferred_issues(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    held: &Items,
    exprs: &Exprs,
    uses: &[NameUse],
    kind: impl Fn(&Def) -> Option<DeclKind>,
) -> Vec<Issue> {
    let homes = Homes::of(db, project, arena, held);
    if homes.is_empty() {
        return Vec::new();
    }
    let t = table(db, arena);
    let tree = held.tree();
    let mut found: Vec<(&Site, Option<ExprId>, &DeclKey, Frame, &Name)> = Vec::new();
    for u in uses {
        let Res::Def(def @ Def::Decl(k)) = &u.res else {
            continue;
        };
        // A key of an instance denotes a declaration of the instance, which
        // no place of the uninstantiated package's own text names.
        if k.instance.is_some() || !homes.may_hold(k) {
            continue;
        }
        // An entity designator of an attribute specification names the
        // constant at the place of the specification (LRM 7.2).
        let (e, at) = match (&u.site, u.at) {
            (Site::Expr(a, e), Some(at)) if *a == arena => (Some(*e), at),
            (Site::Item(a, d, _), _)
                if *a == arena && matches!(tree.decl(*d).kind, DeclKind::AttributeSpec { .. }) =>
            {
                match t.at.get(d.0 as usize) {
                    Some(&(r, p)) => (None, Frame::new(arena, r, p)),
                    None => continue,
                }
            }
            _ => continue,
        };
        if matches!(kind(def), Some(DeclKind::Constant { deferred: true })) {
            found.push((&u.site, e, k, at, &u.name));
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    let places = Places::new(tree, exprs);
    let mut out = Vec::new();
    for (site, e, k, at, name) in found {
        if let Some((code, message)) = judge(db, project, &places, e, k, at, name) {
            out.push(Issue {
                code,
                site: site.clone(),
                message,
                related: vec![(Site::Decl(k.clone()), "deferred here".to_owned())],
            });
        }
    }
    out
}

/// The code and message for a simple name `x` of `arena` at `place`, a
/// choice of an array aggregate that typing resolved to the declaration
/// `k`, if that is a deferred constant named where LRM 4.8 does not allow
/// it.
pub(crate) fn choice_issue(
    db: &dyn Db,
    project: Project,
    x: ExprId,
    k: &DeclKey,
    place: (ScopeId, super::Pos),
    name: &Name,
) -> Option<(&'static str, String)> {
    let arena = place.0.arena;
    if k.instance.is_some() {
        return None;
    }
    let held = items(db, arena);
    if !Homes::of(db, project, arena, &held).may_hold(k)
        || !matches!(
            super::visible::decl_kind(db, &Def::Decl(k.clone())),
            Some(DeclKind::Constant { deferred: true })
        )
    {
        return None;
    }
    let exprs = exprs(db, arena);
    let places = Places::new(held.tree(), &exprs);
    let at = Frame {
        scope: place.0,
        pos: place.1,
    };
    judge(db, project, &places, Some(x), k, at, name)
}

/// The arenas whose deferred constants a place in `arena` may name before
/// their full declarations, with the names of those constants: the arena,
/// the arenas around it in its design unit and, for a package body, its
/// package, those of them that declare a deferred constant.
struct Homes(Vec<(Arena, Arc<[Name]>)>);

impl Homes {
    fn of(db: &dyn Db, project: Project, arena: Arena, held: &Items) -> Self {
        let u = arena.unit();
        let mut out: Vec<(Arena, Arc<[Name]>)> = Vec::new();
        let mut push = |a: Arena, names: Arc<[Name]>| {
            if !names.is_empty() {
                out.push((a, names));
            }
        };
        match arena {
            Arena::Unit(_) => push(arena, deferred_names(held.tree())),
            Arena::Body(b) => {
                push(arena, deferred_names(held.tree()));
                // The bodies around a nested subprogram body.
                let mut parent = crate::hir::body_scope(db, b).parent;
                while let Some(p) = parent {
                    push(
                        Arena::Body(p),
                        deferred_names_query(db, u.file, Arena::Body(p)),
                    );
                    parent = crate::hir::body_scope(db, p).parent;
                }
                out.extend(
                    unit_deferred_query(db, project, u.file, u.ast)
                        .iter()
                        .cloned(),
                );
                return Self(out);
            }
        }
        // A unit's own names are read above; its package's, if it is a
        // package body, from the query.
        out.extend(
            unit_deferred_query(db, project, u.file, u.ast)
                .iter()
                .filter(|(a, _)| *a != arena)
                .cloned(),
        );
        Self(out)
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether `k` may denote one of those constants: it is declared in
    /// one of the arenas and has the name of one of its constants.
    fn may_hold(&self, k: &DeclKey) -> bool {
        self.0
            .iter()
            .any(|(a, names)| *a == k.arena && names.contains(&k.name))
    }
}

/// The defaults of interface objects of an arena, with what they allow,
/// and the prefixes of its attribute names.
struct Places {
    defaults: FastMap<ExprId, Default>,
    prefixes: FastSet<ExprId>,
}

impl Places {
    fn new(tree: &ItemTree, exprs: &Exprs) -> Self {
        let mut defaults: FastMap<ExprId, Default> = FastMap::default();
        for region in &tree.regions {
            let Owner::Interface(list) = region.owner else {
                continue;
            };
            let allowed = match region.parent.map(|p| &tree.region(p).owner) {
                Some(Owner::Decl(o)) => match tree.decl(*o).kind {
                    DeclKind::Component => Default::Allowed,
                    _ if list == ListKind::Parameter => Default::Allowed,
                    _ => Default::FormalGeneric,
                },
                _ if list == ListKind::Parameter => Default::Allowed,
                _ => Default::FormalGeneric,
            };
            for e in &region.entries {
                if let EntryKind::Decl(d) = e.kind
                    && matches!(tree.decl(d).kind, DeclKind::InterfaceObject { .. })
                    && let DeclData::Object { init: Some(x), .. } = exprs.decl(d)
                {
                    for y in descendants(exprs, *x) {
                        defaults.insert(y, allowed);
                    }
                }
            }
        }
        let mut prefixes: FastSet<ExprId> = FastSet::default();
        for x in all_exprs(exprs) {
            if let Expr::Attribute { prefix, .. } = exprs.expr(x) {
                prefixes.insert(*prefix);
            }
        }
        Self { defaults, prefixes }
    }
}

/// The code and message for a name of the deferred constant `k` at `at`,
/// the expression `e` or, without one, an entity designator of an
/// attribute specification, if LRM 4.8 does not allow it there.
fn judge(
    db: &dyn Db,
    project: Project,
    places: &Places,
    e: Option<ExprId>,
    k: &DeclKey,
    at: Frame,
    name: &Name,
) -> Option<(&'static str, String)> {
    let default = e.and_then(|e| places.defaults.get(&e).copied());
    if default == Some(Default::Allowed) || !restricted(db, project, k, at) {
        return None;
    }
    Some(if default == Some(Default::FormalGeneric) {
        (
            crate::base::strict::DEFERRED_EARLY_ACCEPTED,
            format!(
                "deferred constant {name} is named in the default of a formal generic \
                 before its full declaration; LRM 4.8 admits there only the defaults of \
                 component generics and ports and of subprogram parameters"
            ),
        )
    } else if e.is_none() {
        (
            crate::base::strict::DEFERRED_EARLY_ACCEPTED,
            format!(
                "deferred constant {name} is named by an attribute specification before \
                 its full declaration, which LRM 4.8 does not admit"
            ),
        )
    } else if e.is_some_and(|e| places.prefixes.contains(&e)) {
        (
            crate::base::strict::DEFERRED_EARLY_ACCEPTED,
            format!(
                "deferred constant {name} is the prefix of an attribute name before its \
                 full declaration, which LRM 4.8 does not admit"
            ),
        )
    } else {
        (
            super::code::DEFERRED_EARLY,
            format!(
                "deferred constant {name} is named before the end of its full \
                 declaration, other than in a default of a component generic or port or \
                 of a subprogram parameter (LRM 4.8)"
            ),
        )
    })
}

/// Whether a place lies in the package declaration that declares the
/// deferred constant `k`, or in its package body before the end of the
/// constant's full declaration.
///
/// The scope chain of a place in the package body reaches the package
/// right after the body, so the frame before the package's tells where
/// the place is: in the body, at that frame's position, or else in the
/// package declaration. Only that body holds the full declaration; a
/// constant of the same name in a region inside it, a nested package or a
/// subprogram, is another constant. A place in a package body without a
/// full declaration is not restricted: the missing completion is reported
/// already (DT0220), and its uses would repeat that.
fn restricted(db: &dyn Db, project: Project, k: &DeclKey, at: Frame) -> bool {
    let t = table(db, k.arena);
    let Some(d) = t.find(k) else { return false };
    let Some(&(holder, _)) = t.at.get(d.0 as usize) else {
        return false;
    };
    // Only a package declaration declares deferred constants (LRM 4.7,
    // 6.4.2.2); a constant without a value elsewhere is another error.
    let held = items(db, k.arena);
    if !is_region(held.tree(), holder, UnitKind::Package) {
        return false;
    }
    let mut inside: Option<Frame> = None;
    for f in chain(db, project, at) {
        let ft = table(db, f.scope.arena);
        let region = lookup(&ft, f.scope.region);
        if f.scope.arena == k.arena && region == holder {
            let Some(inner) = inside else {
                return true;
            };
            let it = table(db, inner.scope.arena);
            let region = lookup(&it, inner.scope.region);
            let ii = items(db, inner.scope.arena);
            let tree = ii.tree();
            if !is_region(tree, region, UnitKind::PackageBody) {
                return true;
            }
            let mut fulls = it
                .region(region)
                .names
                .get(&k.name)
                .into_iter()
                .flatten()
                .filter(|i| {
                    matches!(i.def, ItemDef::Decl(x)
                        if matches!(tree.decl(x).kind, DeclKind::Constant { deferred: false }))
                })
                .peekable();
            return fulls.peek().is_some() && !fulls.any(|i| i.pos < inner.pos);
        }
        inside = Some(f);
    }
    false
}

/// The region whose table holds the entries of `region`.
fn lookup(t: &super::Table, region: RegionId) -> RegionId {
    t.lookup.get(region.0 as usize).copied().unwrap_or(region)
}

/// Whether `region` is the region of a package declaration (`Package`)
/// or of a package body (`PackageBody`), as a library unit or nested.
fn is_region(tree: &ItemTree, region: RegionId, kind: UnitKind) -> bool {
    match tree.regions.get(region.0 as usize).map(|r| &r.owner) {
        Some(Owner::Unit(u)) => *u == kind,
        Some(Owner::Decl(x)) => match kind {
            UnitKind::Package => matches!(tree.decl(*x).kind, DeclKind::Package { .. }),
            UnitKind::PackageBody => matches!(tree.decl(*x).kind, DeclKind::PackageBody),
            _ => false,
        },
        _ => false,
    }
}

/// Every expression of an arena.
fn all_exprs(exprs: &Exprs) -> impl Iterator<Item = ExprId> + '_ {
    let n = match exprs {
        Exprs::Unit(e) => e.exprs.len(),
        Exprs::Body(b) => b.exprs.len(),
    };
    (0..n as u32).map(ExprId)
}

/// An expression and every expression inside it, subtype indications
/// included.
fn descendants(exprs: &Exprs, root: ExprId) -> Vec<ExprId> {
    let mut out = Vec::new();
    let mut todo = vec![root];
    while let Some(x) = todo.pop() {
        out.push(x);
        match exprs.expr(x) {
            Expr::Subtype(si) => {
                todo.push(si.mark);
                let mut rs: Vec<&Resolution> = si.resolution.iter().collect();
                while let Some(r) = rs.pop() {
                    match r {
                        Resolution::Function(f) => todo.push(*f),
                        Resolution::Element(r) => rs.push(r),
                        Resolution::Record(list) => rs.extend(list.iter().map(|(_, r)| r)),
                        Resolution::Missing => {}
                    }
                }
                let mut cs: Vec<&Constraint> = si.constraint.iter().collect();
                while let Some(c) = cs.pop() {
                    match c {
                        Constraint::Range(r) => todo.push(*r),
                        Constraint::Array { index, element } => {
                            todo.extend(index.iter().flatten().copied());
                            cs.extend(element.as_deref());
                        }
                        Constraint::Record(list) => {
                            cs.extend(list.iter().filter_map(|(_, c)| c.as_ref()));
                        }
                    }
                }
            }
            Expr::Qualified { mark, operand } => {
                todo.push(*mark);
                todo.push(*operand);
            }
            Expr::Aggregate(list) => {
                for el in list {
                    todo.push(el.value);
                    for c in el.choices.iter().flatten() {
                        if let Choice::Expr(c) = c {
                            todo.push(*c);
                        }
                    }
                }
            }
            e => crate::hir::expr_children(e, &mut todo),
        }
    }
    out
}

/// The names of the deferred constants an item tree declares.
fn deferred_names(tree: &ItemTree) -> Arc<[Name]> {
    tree.decls
        .iter()
        .filter(|d| matches!(d.kind, DeclKind::Constant { deferred: true }))
        .filter_map(|d| d.name.clone())
        .collect()
}

/// The names of the deferred constants an arena declares. A query of its
/// own, so that the check of another arena depends on these alone, not on
/// every declaration of the arena.
#[salsa::tracked(returns(clone))]
pub fn deferred_names_query(
    db: &dyn Db,
    _file: crate::db::SourceFile,
    arena: Arena,
) -> Arc<[Name]> {
    db.note_execution("deferred_names");
    deferred_names(items(db, arena).tree())
}

/// The deferred constants of a design unit, by the names they have, and,
/// for a package body, those of its package, each with the arena that
/// declares them. A query of its own, so that the check of each body of
/// the unit reads one result, which changes only with these names.
#[salsa::tracked(returns(clone))]
pub fn unit_deferred_query(
    db: &dyn Db,
    project: Project,
    file: crate::db::SourceFile,
    ast: crate::index::FileAstId,
) -> Arc<[(Arena, Arc<[Name]>)]> {
    db.note_execution("unit_deferred");
    let u = crate::index::UnitSource { file, ast };
    let mut out = Vec::new();
    let own = deferred_names_query(db, file, Arena::Unit(u));
    if !own.is_empty() {
        out.push((Arena::Unit(u), own));
    }
    if unit_kind(db, u) == Some(UnitKind::PackageBody)
        && let Some(p) = extended_unit(db, project, u, UnitKind::PackageBody)
    {
        let names = deferred_names_query(db, p.file, Arena::Unit(p));
        if !names.is_empty() {
            out.push((Arena::Unit(p), names));
        }
    }
    Arc::from(out)
}
