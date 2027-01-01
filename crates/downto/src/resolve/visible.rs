//! What a simple name denotes at a place (LRM 12.3 and 12.4), and what a
//! selected name denotes given its prefix (LRM 8.3).
use super::data::{Held, decl_target, items, unit_kind};
use super::imports::{
    Container, Import, ImportKind, exported, exports, imports_before_in, region_imports_query,
};
use super::scope::{Frame, chain};
use super::table::{Item, ItemDef, Table, table};
use super::through::{actual_package, component_of_actual, seen_with};
use super::{Arena, DeclKey, Def, Pos, ScopeId};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project};
use crate::hir::{BodyId, DeclId, DeclKind, ItemTree, Owner, RegionId, Src};
use crate::index::{Expect, UnitKind, UnitLookup, lookup_unit};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The declarations a simple name may denote at a place, by how they became
/// visible. Empty when nothing is visible; see `conflict` and `later`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Visible {
    /// Declarations of enclosing regions: one non-overloadable declaration,
    /// or overloadable ones of the innermost regions that declare the name.
    pub direct: Vec<Def>,
    /// Declarations made potentially visible by use clauses that are not
    /// hidden by a direct homograph.
    pub via_use: Vec<Def>,
    /// Types whose implicitly declared operations have this designator.
    pub implicit_from: Vec<Def>,
    /// The literals and units among `direct` that the alias of a type
    /// declares, each with the depth of the region of the innermost such
    /// alias: the implicit alias is declared right after it (LRM 6.6.3 c, d).
    pub aliased: Vec<(Def, u32)>,
    /// Use clauses make different declarations visible that are not all
    /// overloadable, so none of them is (LRM 12.4).
    pub conflict: bool,
    /// The declarations hiding each other when `conflict` is set.
    pub conflicting: Vec<Def>,
    /// Nothing is visible, but an enclosing region declares the name after
    /// this place or this place lies within that declaration.
    pub later: bool,
    /// A use clause that did not resolve might make the name visible.
    pub unknown: bool,
    /// Resolving the name needs its own result: a circular dependency.
    pub cycle: bool,
}

impl Visible {
    /// Every candidate, direct first, each once.
    pub fn candidates(&self) -> Vec<Def> {
        // Each list is free of repeats already.
        match (
            self.direct.is_empty(),
            self.via_use.is_empty(),
            self.implicit_from.is_empty(),
        ) {
            (_, true, true) => return self.direct.clone(),
            (true, _, true) => return self.via_use.clone(),
            (true, true, _) => return self.implicit_from.clone(),
            _ => {}
        }
        let mut out: Vec<Def> = self
            .direct
            .iter()
            .chain(&self.via_use)
            .chain(&self.implicit_from)
            .cloned()
            .collect();
        dedup(&mut out);
        out
    }
}

/// Resolve a simple name at a position of a region.
///
/// Every place of a region between two consecutive entries that can change
/// what the name denotes there sees the same declarations, so the lookup is
/// keyed by the first such place ([`canonical_pos`]): a name used at many
/// places of a long declarative part is looked up once.
pub fn resolve_name_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
    name: Name,
) -> Arc<Visible> {
    let f = canonical_frame(db, Frame { scope, pos }, &name, None);
    resolve_name_at_query(db, project, f.scope, f.pos, name)
}

/// The place whose lookup of `name` gives the same result as at `start`,
/// shared by as many places as possible. The scope chain of an interface
/// list or record continues in the enclosing region as [`chain`] does. A
/// region that cannot contribute to the lookup is left for the region
/// [`chain`] lists after it: one that declares nothing named `name`, has no
/// use clause and no alias without a signature before the place, imports
/// nothing implicitly and is not paired with a region it completes (a
/// subprogram, process, block, generate, loop or component region, or a
/// process's body). Leaving the first frame of the chain changes nothing
/// else: each later frame is entered at the same position, and the frames
/// a lookup groups by completion keep their grouping. In the region
/// reached, the position becomes the first of its run ([`canonical_pos`]).
pub(crate) fn canonical_frame(db: &dyn Db, start: Frame, name: &Name, own: Option<&Held>) -> Frame {
    use crate::hir::TypeKind;
    let mut f = start;
    let mut slot: Option<Held> = None;
    for _ in 0..256 {
        let arena = f.scope.arena;
        let held = match own {
            Some(h) if h.arena == arena => h,
            _ => Held::of(db, &mut slot, arena),
        };
        let tree = held.tree();
        let Some(region) = tree.regions.get(f.scope.region.0 as usize) else {
            return f;
        };
        match (&region.owner, region.parent) {
            (Owner::Interface(_), Some(p)) => {
                let k = super::scope::interface_ordinal(tree, f.scope.region);
                f = Frame::new(arena, p, Pos::at(k, super::scope::interface_sub(f.pos)));
                continue;
            }
            (Owner::Decl(d), Some(p))
                if matches!(tree.decl(*d).kind, DeclKind::Type(TypeKind::Record)) =>
            {
                f = Frame::new(arena, p, Pos::at(tree.decl(*d).ordinal, 0));
                continue;
            }
            (Owner::Interface(_), None) => return f,
            _ => {}
        }
        f.pos = canonical_pos(held, f.scope.region, f.pos, name);
        let next = match (&region.owner, region.parent) {
            (Owner::Decl(d), Some(p))
                if !matches!(
                    tree.decl(*d).kind,
                    DeclKind::Package { .. }
                        | DeclKind::PackageBody
                        | DeclKind::Type(TypeKind::Protected | TypeKind::ProtectedBody)
                ) =>
            {
                Frame::new(arena, p, Pos::at(tree.decl(*d).ordinal, 0))
            }
            (
                Owner::Process { .. }
                | Owner::Block { .. }
                | Owner::ForGenerate { .. }
                | Owner::Alternative { .. }
                | Owner::Loop { .. },
                Some(p),
            ) => Frame::new(arena, p, Pos::END),
            (Owner::Body, None) => match arena {
                Arena::Body(b @ BodyId::Process(_, ast)) => {
                    let scope = crate::hir::body_scope(db, b);
                    if scope.decl.is_none() {
                        return f;
                    }
                    let pa = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
                    let r = items(db, pa)
                        .tree()
                        .region_of_ast(ast)
                        .unwrap_or(scope.region);
                    Frame::new(pa, r, Pos::END)
                }
                _ => return f,
            },
            _ => return f,
        };
        if !silent(held, f, name) {
            return f;
        }
        f = next;
    }
    f
}

/// Whether the region of a place, not a unit's root, contributes nothing
/// to a lookup of `name` there: see [`canonical_frame`].
fn silent(held: &Held, f: Frame, name: &Name) -> bool {
    let t = held.table();
    let own = t.region(held.lookup(f.scope.region));
    !own.names.contains_key(name)
        && imports_before_in(t, f.scope.region, f.pos) == 0
        && own.aliases.first().is_none_or(|(p, _)| *p >= f.pos)
}

/// The first position of `scope` from which a lookup of `name` gives the
/// same result as at `pos`. A lookup depends on its place only through
/// these comparisons with entries of the place's own region: an entry of
/// the name, a use clause or an alias without a signature is visible when
/// its position is below the place; a non-overloadable entry of the name
/// is being declared when its start is at or below the place and its
/// position is not below it. Each comparison changes value at one
/// position, the entry's position plus one or its start, and the greatest
/// such position not above `pos` begins the run of places that `pos`
/// belongs to. The regions enclosing `scope` are entered at positions that
/// depend on `scope` alone, except from an interface list, whose place is
/// kept.
fn canonical_pos(held: &Held, region: RegionId, pos: Pos, name: &Name) -> Pos {
    if pos == Pos::START {
        return pos;
    }
    match held.tree().regions.get(region.0 as usize) {
        Some(r) if !matches!(r.owner, Owner::Interface(_)) => {}
        _ => return pos,
    }
    let t = held.table();
    let lookup = held.lookup(region);
    let after = |p: Pos| Pos(p.0.saturating_add(1));
    let mut start = Pos::START;
    let mut see = |p: Pos| {
        if p <= pos && p > start {
            start = p;
        }
    };
    let own = t.region(lookup);
    if let Some(list) = own.names.get(name) {
        for i in list {
            see(after(i.pos));
            see(i.start);
        }
    }
    let uses = &t.region(region).uses;
    let n = uses.partition_point(|(p, _)| *p < pos);
    if let Some((p, _)) = n.checked_sub(1).and_then(|k| uses.get(k)) {
        see(after(*p));
    }
    let n = own.aliases.partition_point(|(p, _)| *p < pos);
    if let Some((p, _)) = n.checked_sub(1).and_then(|k| own.aliases.get(k)) {
        see(after(*p));
    }
    start
}

/// Resolve a simple name at exactly the given frame, kept per frame and name.
///
/// Callers go through [`resolve_name_query`], which first moves the frame to
/// the first place that sees the same declarations ([`canonical_frame`]), so
/// that places which cannot differ share one entry. Calling this directly
/// with a frame that is not canonical gives the same answer, but is
/// computed again for every such frame.
#[salsa::tracked(returns(clone), cycle_result = resolve_name_cycle)]
pub fn resolve_name_at_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
    name: Name,
) -> Arc<Visible> {
    db.note_execution("resolve_name");
    Arc::new(lookup_at(db, project, Frame { scope, pos }, &name, None).0)
}

/// Look up a simple name at a place: the one rule every lookup from a
/// place in a configuration declaration follows. The frames of [`chain`]
/// are searched, which in the block configuration of an external block
/// are those the text gives (LRM 3.4.2, 12.2, 12.3). Only when they give
/// the name no candidate at all, for want of a declaration or as
/// homographs hide each other (12.4), are the frames that also hold the
/// blocks the enclosing block configurations configure searched
/// ([`super::scope::fallback_frames`]), the deviation DT0908. Returns
/// what is visible, the frames that gave it, for selecting from it, and
/// whether they were the fallback ones.
pub(crate) fn lookup_at(
    db: &dyn Db,
    project: Project,
    at: Frame,
    name: &Name,
    own: Option<(ScopeId, &[Import], &super::imports::OwnIndex)>,
) -> (Visible, Vec<Frame>, bool) {
    let frames = chain(db, project, at);
    let v = lookup(db, project, &frames, name, own);
    if v.candidates().is_empty()
        && let Some(fallback) = super::scope::fallback_frames(db, project, at)
    {
        let w = lookup(db, project, &fallback, name, own);
        if !w.candidates().is_empty() {
            return (w, fallback, true);
        }
    }
    (v, frames, false)
}

/// The message of the deviation DT0908 for the simple name `n`.
pub(crate) fn outer_block_message(n: &Name) -> String {
    format!(
        "the declarations visible here give {n} no denotation, so it denotes one that a block an enclosing block configuration configures makes visible, although that visibility does not extend into the block configuration of an external block (LRM 3.4.2, 12.2, 12.3)"
    )
}

/// The frames a lookup of `name` at a place searches, as [`lookup_at`]
/// chooses them.
pub(crate) fn name_chain(db: &dyn Db, project: Project, at: Frame, name: &Name) -> Vec<Frame> {
    if !super::scope::in_external_configuration(db, at.scope) {
        return chain(db, project, at);
    }
    lookup_at(db, project, at, name, None).1
}

fn resolve_name_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _pos: Pos,
    _name: Name,
) -> Arc<Visible> {
    db.note_execution("binding cycle");
    Arc::new(Visible {
        cycle: true,
        ..Visible::default()
    })
}
/// Resolve a simple name at a place in a configuration declaration over
/// the frames the text gives it ([`super::scope::text_chain`]), kept per
/// place, mode and name. Default bindings are decided with it (LRM 3.4.2,
/// 7.3.3), and names that it does not find where [`resolve_name_query`]
/// does are the deviation DT0908.
#[salsa::tracked(returns(clone), cycle_result = text_name_cycle)]
pub fn text_name_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
    outside: bool,
    name: Name,
) -> Arc<Visible> {
    db.note_execution("text_name");
    let frames = super::scope::text_chain(db, project, Frame { scope, pos }, outside);
    Arc::new(lookup(db, project, &frames, &name, None))
}

fn text_name_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _pos: Pos,
    _outside: bool,
    _name: Name,
) -> Arc<Visible> {
    db.note_execution("binding cycle");
    Arc::new(Visible {
        cycle: true,
        ..Visible::default()
    })
}

pub(crate) fn resolve_name(
    db: &dyn Db,
    project: Project,
    frame: Frame,
    name: &Name,
) -> Arc<Visible> {
    resolve_name_query(db, project, frame.scope, frame.pos, name.clone())
}

/// [`resolve_name`] from code that holds the arena of most of its places.
pub(crate) fn resolve_name_in(
    db: &dyn Db,
    project: Project,
    frame: Frame,
    name: &Name,
    own: &Held,
) -> Arc<Visible> {
    let f = canonical_frame(db, frame, name, Some(own));
    resolve_name_at_query(db, project, f.scope, f.pos, name.clone())
}

/// The candidates of a simple name at a place, direct first, each with how
/// it became visible: declarations of the regions around the place are
/// direct, ranked by [`super::decl_depth`], or where the alias of a type
/// declares them by the region of the alias; declarations use clauses make
/// visible are imported. The predefined operations of a type are direct when the
/// type is declared in a region around the place, or at the root of the
/// unit the place's unit extends, and imported otherwise. Empty when the
/// name is not visible or use clauses conflict.
pub fn candidates_at(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    pos: Pos,
    name: &Name,
) -> Vec<super::Candidate> {
    use super::{Candidate, Visibility};
    let v = resolve_name_query(db, project, scope, pos, name.clone());
    let aliased: FastMap<&Def, u32> = v.aliased.iter().map(|(d, x)| (d, *x)).collect();
    let direct = |d: &Def| match d {
        _ if aliased.contains_key(d) => Visibility::Direct(aliased[d]),
        Def::Decl(k) | Def::Implicit(k) => Visibility::Direct(super::decl_depth(db, k)),
        _ => Visibility::Direct(0),
    };
    let mut out: Vec<Candidate> = Vec::new();
    for d in &v.direct {
        out.push(Candidate {
            def: d.clone(),
            visibility: direct(d),
        });
    }
    for d in &v.via_use {
        out.push(Candidate {
            def: d.clone(),
            visibility: Visibility::Imported,
        });
    }
    if v.implicit_from.is_empty() {
        return out;
    }
    let frames = super::enclosing(db, scope);
    let unit = scope.arena.unit();
    for d in &v.implicit_from {
        let (Def::Decl(k) | Def::Implicit(k)) = d else {
            continue;
        };
        let enclosing = k.instance.is_none()
            && (frames
                .iter()
                .any(|(a, path)| *a == k.arena && path.starts_with(&k.region))
                || matches!(k.arena, Arena::Unit(p)
                    if k.region.is_empty() && super::extends(db, unit, p)));
        out.push(Candidate {
            def: d.clone(),
            visibility: if enclosing {
                direct(d)
            } else {
                Visibility::Imported
            },
        });
    }
    out
}

/// The names an alias of a type implicitly declares with it (LRM 6.6.3):
/// the literals of an enumeration type, the units of a physical type and
/// the predefined operations of any type, also when the alias names a
/// subtype of the type. Empty for other aliases.
#[salsa::tracked(returns(clone), cycle_result = alias_members_cycle)]
pub fn alias_members_query(
    db: &dyn Db,
    project: Project,
    alias: DeclKey,
) -> Arc<BTreeMap<Name, Vec<Def>>> {
    db.note_execution("alias_members");
    let mut out: BTreeMap<Name, Vec<Def>> = BTreeMap::new();
    let mut target = alias_target(db, project, &alias);
    // Through aliases of aliases and subtypes to the base type: an alias of
    // a subtype declares the literals, units and operations of its base
    // type too (LRM 6.6.3 c to e).
    let mut depth = 0;
    while let Some(Def::Decl(k)) = &target
        && depth < 16
    {
        let def = Def::Decl(k.clone());
        target = match decl_kind(db, &def) {
            Some(DeclKind::Alias {
                signature: false, ..
            }) => alias_target(db, project, k),
            Some(DeclKind::Subtype) if k.instance.is_none() => {
                subtype_mark_query(db, project, k.arena.unit().file, k.clone())
            }
            _ => break,
        };
        depth += 1;
    }
    if let Some(Def::Decl(k)) = target {
        for (name, def) in type_members(db, &k) {
            out.entry(name).or_default().push(def);
        }
    }
    Arc::new(out)
}

fn alias_members_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _alias: DeclKey,
) -> Arc<BTreeMap<Name, Vec<Def>>> {
    db.note_execution("binding cycle");
    Arc::default()
}

/// The literals, units and implicit operations a type declaration
/// declares with it, seen the way the type is.
pub(crate) fn type_members(db: &dyn Db, ty: &DeclKey) -> Vec<(Name, Def)> {
    let mut out = Vec::new();
    let Some((items, d)) = decl_of(db, ty) else {
        return out;
    };
    let tree = items.tree();
    let decl = tree.decl(d);
    if !matches!(decl.kind, DeclKind::Type(_)) {
        return out;
    }
    let t = table(db, ty.arena);
    for (i, x) in tree.decls.iter().enumerate() {
        if x.src == decl.src
            && matches!(
                x.kind,
                DeclKind::EnumLiteral | DeclKind::PhysicalUnit { .. }
            )
            && let (Some(name), Some(k)) = (&x.name, t.key(DeclId(i as u32)))
        {
            let mut k = k.clone();
            k.instance = ty.instance.clone();
            out.push((name.clone(), Def::Decl(k)));
        }
    }
    let unit = ty.arena.unit();
    let standard = unit.file.library(db).as_str() == "std"
        && super::data::stub(db, unit).is_some_and(|s| s.name.as_str() == "standard");
    for name in super::table::implicit_names(&decl.kind, decl.name.as_ref(), standard)
        .iter()
        .cloned()
    {
        out.push((name, Def::Implicit(ty.clone())));
    }
    out
}

pub(crate) fn alias_members(
    db: &dyn Db,
    project: Project,
    alias: &DeclKey,
) -> Arc<BTreeMap<Name, Vec<Def>>> {
    alias_members_query(db, project, alias.clone())
}

/// The definition an item of an arena's table stands for.
pub(crate) fn item_def(db: &dyn Db, arena: Arena, item: &Item) -> Option<Def> {
    item_def_in(db, &table(db, arena), arena, item)
}

/// [`item_def`] with the table of the arena at hand.
pub(crate) fn item_def_in(db: &dyn Db, t: &Table, arena: Arena, item: &Item) -> Option<Def> {
    Some(match &item.def {
        ItemDef::Decl(d) => Def::Decl(t.key(*d)?.clone()),
        ItemDef::Implicit(d) => Def::Implicit(t.key(*d)?.clone()),
        ItemDef::Library(n) => Def::Library(actual_library(db, arena, n)),
        ItemDef::Unit => Def::Unit(arena.unit()),
    })
}

/// WORK denotes the library of the file being analysed.
pub(crate) fn actual_library(db: &dyn Db, arena: Arena, name: &Name) -> Name {
    if name.as_str() == "work" {
        arena.unit().file.library(db)
    } else {
        name.clone()
    }
}

/// The declaration a key denotes, with its arena's item tree.
pub(crate) fn decl_of(db: &dyn Db, key: &DeclKey) -> Option<(super::data::Items, DeclId)> {
    let d = table(db, key.arena).find(key)?;
    Some((items(db, key.arena), d))
}

pub(crate) fn decl_kind(db: &dyn Db, def: &Def) -> Option<DeclKind> {
    match def {
        Def::Decl(k) if k.instance.is_none() => decl_kind_query(db, k.arena.unit().file, k.clone()),
        Def::Decl(k) => decl_kind_query(db, k.arena.unit().file, k.uninstantiated()),
        _ => None,
    }
}

/// The kind of the declaration a key denotes. A query of its own, so that
/// a unit naming a declaration of another unit depends on that
/// declaration's kind alone, not on the other unit's whole table.
#[salsa::tracked(returns(clone))]
pub fn decl_kind_query(
    db: &dyn Db,
    _file: crate::db::SourceFile,
    key: DeclKey,
) -> Option<DeclKind> {
    db.note_execution("decl_kind");
    let (items, d) = decl_of(db, &key)?;
    Some(items.tree().decl(d).kind.clone())
}

pub(crate) fn is_overloadable(db: &dyn Db, def: &Def) -> bool {
    match def {
        Def::Implicit(_) => true,
        Def::Decl(_) => decl_kind(db, def).is_some_and(|k| super::table::overloadable(&k)),
        _ => false,
    }
}

/// The candidates a use clause import contributes for `name`.
fn import_candidates(
    db: &dyn Db,
    project: Project,
    import: &Import,
    name: &Name,
    out: &mut Vec<Def>,
) {
    match &import.kind {
        ImportKind::All(c) => out.extend(exported(db, project, c, name).iter().cloned()),
        ImportKind::Item(c, item) => {
            if item == name {
                out.extend(exported(db, project, c, name).iter().cloned());
            }
            let extras = super::imports::exported_query(
                db,
                project,
                c.clone(),
                Some(item.clone()),
                name.clone(),
            );
            out.extend(extras.iter().cloned());
        }
        ImportKind::Unit(source, unit) => {
            if unit == name {
                out.push(Def::Unit(*source));
            }
        }
        ImportKind::LibraryAll(lib) => {
            if let UnitLookup::Found(_, source) = lookup_unit(
                db,
                project,
                lib.clone(),
                Expect::Primary,
                name.clone(),
                None,
            ) {
                out.push(Def::Unit(source));
            }
        }
        ImportKind::Library(_) | ImportKind::Unknown(_) => {}
    }
}

/// Drop subprogram bodies whose specification is also a candidate: a body
/// completes its declaration rather than overloading it. One whose parameters
/// or result have other types is a subprogram of its own, also where its
/// parameter names are those of a specification (LRM 4.2, 4.5.1, 4.10).
pub(crate) fn drop_completions(db: &dyn Db, project: Project, defs: &mut Vec<Def>) {
    if defs.len() < 2 {
        return;
    }
    let tables: Vec<Option<(Arc<Table>, DeclId)>> = defs
        .iter()
        .map(|d| match d {
            Def::Decl(k) => {
                let t = table(db, k.arena);
                let id = t.find(k)?;
                Some((t, id))
            }
            _ => None,
        })
        .collect();
    let shapes: Vec<Option<&super::table::Shape>> = tables
        .iter()
        .map(|t| t.as_ref().and_then(|(t, d)| t.shapes.get(d)))
        .collect();
    let bodies = shapes.iter().flatten().filter(|s| s.body).count();
    if bodies == 0 {
        return;
    }
    db.note_steps("body candidate", bodies);
    // The specifications by kind and parameter names.
    type Specs<'s> = FastMap<(bool, &'s [Option<Name>]), Group<'s>>;
    let mut specs: Specs = FastMap::default();
    for (d, s) in defs.iter().zip(&shapes) {
        if let (Def::Decl(k), Some(s)) = (d, s)
            && !s.body
        {
            let group = specs.entry((s.function, s.params.as_slice())).or_default();
            group.all.push(k);
            group.written.entry(&k.which.profile).or_default().push(k);
        }
    }
    let keep: Vec<bool> = defs
        .iter()
        .zip(&shapes)
        .map(|(d, s)| match (d, s) {
            (Def::Decl(k), Some(s)) if s.body => specs
                .get_mut(&(s.function, s.params.as_slice()))
                .is_none_or(|g| !g.completed_by(db, project, k)),
            _ => true,
        })
        .collect();
    let mut i = 0;
    defs.retain(|_| {
        i += 1;
        keep[i - 1]
    });
}

/// The specifications of one kind and with one list of parameter names among
/// the candidates of a name.
#[derive(Default)]
struct Group<'s> {
    all: Vec<&'s DeclKey>,
    /// By the final names of their type marks.
    written: FastMap<&'s str, Vec<&'s DeclKey>>,
    /// The base types of each, once a body is compared with them, and those
    /// whose marks do not all resolve.
    bases: Option<(FastSet<Vec<Base>>, Vec<&'s DeclKey>)>,
}

/// With more subprograms than this of one designator whose type marks end in
/// the same names, their base types are found once each and compared, instead
/// of each declaration with each body.
pub(super) const FEW: usize = 4;

impl Group<'_> {
    /// Whether `body` completes one of them: its specification conforms to
    /// that one (LRM 4.10), or its type marks are written otherwise but denote
    /// the same base types, an error that name resolution reports.
    fn completed_by(&mut self, db: &dyn Db, project: Project, body: &DeclKey) -> bool {
        let written = self.written.get(&*body.which.profile);
        let written = written.map_or(&[][..], Vec::as_slice);
        let any_alike = |l: &[&DeclKey]| l.iter().any(|s| alike(db, project, body, s));
        if written.len() <= FEW && any_alike(written) {
            return true;
        }
        let all = &self.all;
        let (bases, unknown) = self.bases.get_or_insert_with(|| {
            db.note_steps("completion bases", all.len());
            let (mut bases, mut unknown) = (FastSet::default(), Vec::new());
            for s in all {
                match decl_bases(db, project, s) {
                    Some(b) => drop(bases.insert(b)),
                    None => unknown.push(*s),
                }
            }
            (bases, unknown)
        });
        if bases.is_empty() && written.len() <= FEW {
            return false;
        }
        match decl_bases(db, project, body) {
            Some(b) if bases.contains(&b) => true,
            _ if written.len() <= FEW => false,
            Some(_) => unknown
                .iter()
                .any(|s| s.which.profile == body.which.profile && alike(db, project, body, s)),
            None => any_alike(written),
        }
    }
}

/// Whether the subprograms `body` and `spec`, whose type marks end in the
/// same names, have parameters and results of the same types, as far as name
/// resolution tells.
pub(super) fn alike(db: &dyn Db, project: Project, body: &DeclKey, spec: &DeclKey) -> bool {
    db.note_steps("completion compared", 1);
    let (Some((bi, b)), Some((si, s))) = (decl_of(db, body), decl_of(db, spec)) else {
        return true;
    };
    let (bt, st) = (bi.tree(), si.tree());
    let marks = |t: &ItemTree, d: DeclId| {
        let mut out = t.parameters(d);
        out.push(d);
        out
    };
    let (tb, ts) = (table(db, body.arena), table(db, spec.arena));
    let (gb, gs) = (own_generics(bt, b), own_generics(st, s));
    let place = |t: &Table, d: DeclId| {
        t.at.get(d.0 as usize)
            .copied()
            .unwrap_or((ItemTree::ROOT, Pos::END))
    };
    let ((rb, pb), (rs, ps)) = (place(&tb, b), place(&ts, s));
    let same_region = body.arena == spec.arena && rb == rs;
    // Whether `name` denotes at the body what it denotes at the
    // specification: no declaration between the two hides it.
    let steady = |name: &Name| {
        // A generic of the subprogram hides what is declared around it, and
        // the generic at its place in the other list is the same one.
        match (position(bt, &gb, name), position(st, &gs, name)) {
            (None, None) => {}
            (x, y) => return x == y,
        }
        let within = |t: &Table, r: RegionId, from: Pos, to: Pos| {
            let mut items = t.region(r).names.get(name).into_iter().flatten();
            items.any(|i| i.pos > from && i.pos < to)
        };
        if same_region {
            !within(&tb, rb, ps, pb)
        } else {
            rb == ItemTree::ROOT
                && rs == ItemTree::ROOT
                && !within(&tb, rb, Pos::START, pb)
                && !within(&ts, rs, ps, Pos::END)
        }
    };
    marks(bt, b).into_iter().zip(marks(st, s)).all(|(x, y)| {
        let (mx, my) = (&bt.decl(x).mark, &st.decl(y).mark);
        let paths = [mx, my].map(|m| m.as_ref().and_then(|m| m.path.as_ref()));
        match paths.into() {
            (Some(p), Some(q)) => {
                let first = match p.first() {
                    Some(crate::hir::Seg::Name(n)) => Some(n),
                    _ => None,
                };
                (p == q && first.is_some_and(steady))
                    || match (
                        mark_base(db, project, body.arena, &tb, &gb, mx, x),
                        mark_base(db, project, spec.arena, &ts, &gs, my, y),
                    ) {
                        (Some(a), Some(b)) => a == b,
                        _ => true,
                    }
            }
            // An attribute name, which only typing reads: the two
            // specifications conform only as written.
            (None, None) if mx.is_some() && my.is_some() => super::walk::conforming(db, body, spec),
            (None, None) => mx.is_some() == my.is_some(),
            _ => false,
        }
    })
}

/// The generics that the subprogram `d` declares, in order.
fn own_generics(tree: &ItemTree, d: DeclId) -> Vec<DeclId> {
    tree.interface_decls(d, crate::hir::ListKind::Generic)
}

/// The place of the generic named `name` in `generics`.
fn position(tree: &ItemTree, generics: &[DeclId], name: &Name) -> Option<usize> {
    let named = |g: &DeclId| tree.decl(*g).name.as_ref() == Some(name);
    generics.iter().position(named)
}

/// A base type as the declaration and the body of one subprogram both have
/// it. Each has a generic list of its own, which declares the same generics
/// (LRM 4.10), so a generic is its place in the list.
#[derive(PartialEq, Eq, Hash)]
pub(super) struct Base {
    /// The type, seen through no generic of the subprogram; None for a
    /// generic type of the subprogram.
    def: Option<Def>,
    /// The generic it is, or the generic package it is seen through.
    generic: Option<usize>,
}

/// The base type that the type mark `mark` of the declaration `at` of `arena`
/// denotes, following subtypes and aliases, in a subprogram that declares
/// `generics`. None where it does not resolve to one declaration.
fn mark_base(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    t: &Table,
    generics: &[DeclId],
    mark: &Option<crate::hir::Mark>,
    at: DeclId,
) -> Option<Base> {
    let path: Vec<Name> = mark
        .as_ref()?
        .path
        .as_ref()?
        .iter()
        .map(|s| match s {
            crate::hir::Seg::Name(n) => Some(n.clone()),
            crate::hir::Seg::All => None,
        })
        .collect::<Option<_>>()?;
    let (region, pos) = t.at.get(at.0 as usize).copied()?;
    let def = resolve_path(db, project, Frame::new(arena, region, pos), &path)?;
    let mut def = base_of(db, project, def);
    let place = |k: &DeclKey| generics.iter().position(|g| t.key(*g) == Some(k));
    let mut generic = None;
    if let Def::Decl(k) = &mut def {
        if let Some(i) = place(k) {
            return Some(Base {
                def: None,
                generic: Some(i),
            });
        }
        if let Some(i) = &k.instance
            && let Container::Decl(package) = &i.container
            && let Some(i) = place(package)
        {
            generic = Some(i);
            k.instance = None;
        }
    }
    Some(Base {
        def: Some(def),
        generic,
    })
}

/// [`mark_bases`] of the subprogram `k`.
fn decl_bases(db: &dyn Db, project: Project, k: &DeclKey) -> Option<Vec<Base>> {
    mark_bases(db, project, k.arena, table(db, k.arena).find(k)?)
}

/// The base types the parameter and result type marks of subprogram `d` of
/// `arena` denote; None when one does not resolve.
pub(super) fn mark_bases(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    d: DeclId,
) -> Option<Vec<Base>> {
    let it = items(db, arena);
    let tree = it.tree();
    let t = table(db, arena);
    let generics = own_generics(tree, d);
    let mut marked = tree.parameters(d);
    if tree.decl(d).mark.is_some() {
        marked.push(d);
    }
    let bases = marked
        .into_iter()
        .map(|p| mark_base(db, project, arena, &t, &generics, &tree.decl(p).mark, p));
    bases.collect()
}

/// Whether `next` is the declaration whose region `frame` completes or
/// extends, as [`chain`] lists it right after it: a package body's package,
/// a protected type body's declaration or an architecture's entity. The
/// subprogram bodies of `frame` complete specifications of `next`.
fn completes_next(frame: (&Frame, &Held), next: (&Frame, &Held)) -> bool {
    use crate::hir::TypeKind as T;
    // 1 and 2: a unit extending another; 3 and 4: a nested package body
    // and its package; 5 and 6: a protected type body and its declaration.
    let owner = |(f, held): (&Frame, &Held)| {
        let tree = held.tree();
        match tree
            .regions
            .get(f.scope.region.0 as usize)
            .map(|r| &r.owner)
        {
            Some(Owner::Unit(UnitKind::PackageBody | UnitKind::Architecture)) => 1,
            Some(Owner::Unit(UnitKind::Package | UnitKind::Entity)) => 2,
            Some(Owner::Decl(d)) => match tree.decl(*d).kind {
                DeclKind::PackageBody => 3,
                DeclKind::Package { .. } => 4,
                DeclKind::Type(T::ProtectedBody) => 5,
                DeclKind::Type(T::Protected) => 6,
                _ => 0,
            },
            _ => 0,
        }
    };
    match owner(frame) {
        1 => owner(next) == 2,
        o @ (3 | 5) => next.0.pos == Pos::END && owner(next) == o + 1,
        _ => false,
    }
}

/// Visible items of one frame's region named `name`.
fn frame_items<'h>(held: &'h Held, frame: &Frame, name: &Name) -> impl Iterator<Item = &'h Item> {
    let t = held.table();
    let pos = frame.pos;
    t.region(held.lookup(frame.scope.region))
        .names
        .get(name)
        .into_iter()
        .flatten()
        .filter(move |i| i.pos < pos)
}

/// The members named `name` of the type aliases of a frame's region that
/// precede the frame's position.
fn frame_alias_members(
    db: &dyn Db,
    project: Project,
    held: &Held,
    frame: &Frame,
    name: &Name,
) -> Vec<(Pos, Def)> {
    let t = held.table();
    let lookup = held.lookup(frame.scope.region);
    let aliases = &t.region(lookup).aliases;
    let before = aliases.partition_point(|(pos, _)| *pos < frame.pos);
    let chunk = before / ALIAS_CHUNK;
    let scope = ScopeId {
        arena: frame.scope.arena,
        region: lookup,
    };
    let mut out: Vec<(Pos, Def)> = if chunk == 0 {
        Vec::new()
    } else {
        alias_index_query(db, project, scope, chunk as u32)
            .get(name)
            .cloned()
            .unwrap_or_default()
    };
    for &(pos, d) in &aliases[chunk * ALIAS_CHUNK..before] {
        db.note_execution("alias scan");
        let Some(key) = t.key(d) else { continue };
        if let Some(defs) = alias_members(db, project, key).get(name) {
            out.extend(defs.iter().map(|def| (pos, def.clone())));
        }
    }
    out
}

/// Aliases per chunk of the alias index of a region.
const ALIAS_CHUNK: usize = 64;

/// What the first `chunks * ALIAS_CHUNK` aliases without a signature of a
/// region implicitly alias, by name, built on the index of the chunks
/// before: a name looked up after many aliases visits at most one chunk of
/// them, so a region of aliases resolves in time linear in their number.
#[salsa::tracked(returns(clone), cycle_result = alias_index_cycle)]
pub fn alias_index_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    chunks: u32,
) -> Arc<BTreeMap<Name, Vec<(Pos, Def)>>> {
    db.note_execution("alias_index");
    let mut out = if chunks > 1 {
        alias_index_query(db, project, scope, chunks - 1)
    } else {
        Arc::default()
    };
    let t = table(db, scope.arena);
    let aliases = &t.region(scope.region).aliases;
    let start = (chunks as usize - 1) * ALIAS_CHUNK;
    let end = (chunks as usize * ALIAS_CHUNK).min(aliases.len());
    for &(pos, d) in aliases.get(start..end).unwrap_or_default() {
        db.note_execution("alias scan");
        let Some(key) = t.key(d) else { continue };
        let members = alias_members(db, project, key);
        if members.is_empty() {
            continue;
        }
        let map = Arc::make_mut(&mut out);
        for (name, defs) in members.iter() {
            map.entry(name.clone())
                .or_default()
                .extend(defs.iter().map(|def| (pos, def.clone())));
        }
    }
    out
}

fn alias_index_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _chunks: u32,
) -> Arc<BTreeMap<Name, Vec<(Pos, Def)>>> {
    db.note_execution("binding cycle");
    Arc::default()
}

/// Whether a declaration of `name` in the frame's region has begun but not
/// ended at the frame's position. A unit's own name begins its scope after
/// the context clause (LRM 12.2), so no place there is within its
/// declaration.
fn declaring(held: &Held, frame: &Frame, name: &Name) -> bool {
    let t = held.table();
    t.region(held.lookup(frame.scope.region))
        .names
        .get(name)
        .is_some_and(|items| {
            items
                .iter()
                .filter(|i| !i.overloadable && !matches!(i.def, ItemDef::Unit))
                .any(|i| i.start <= frame.pos && i.pos >= frame.pos)
        })
}

/// The deferred constant of its package that a full constant declaration
/// of a library package body completes: a deferred constant and its full
/// declaration declare one constant (LRM 4.8), whose identity is the
/// deferred declaration that users of the package see. `held` gives the
/// arena of each frame.
fn deferred_of(
    db: &dyn Db,
    frames: &[Frame],
    held: &[&Held],
    at: usize,
    name: &Name,
) -> Option<Def> {
    let frame = &frames[at];
    let Arena::Unit(u) = frame.scope.arena else {
        return None;
    };
    if frame.scope.region != ItemTree::ROOT || unit_kind(db, u) != Some(UnitKind::PackageBody) {
        return None;
    }
    let full = frame_items(held[at], frame, name).any(|i| match i.def {
        ItemDef::Decl(d) => matches!(
            held[at].tree().decl(d).kind,
            DeclKind::Constant { deferred: false }
        ),
        _ => false,
    });
    if !full {
        return None;
    }
    let k = frames.iter().position(|f| {
        f.scope.region == ItemTree::ROOT
            && matches!(f.scope.arena, Arena::Unit(p) if p != u && unit_kind(db, p) == Some(UnitKind::Package))
    })?;
    let (package, it) = (&frames[k], held[k]);
    frame_items(it, package, name).find_map(|i| match i.def {
        ItemDef::Decl(d)
            if matches!(
                it.tree().decl(d).kind,
                DeclKind::Constant { deferred: true }
            ) =>
        {
            item_def_in(db, it.table(), package.scope.arena, i)
        }
        _ => None,
    })
}

/// The core lookup over a chain of frames. `own` supplies the imports of
/// one region while its use clauses are being resolved.
pub(crate) fn lookup(
    db: &dyn Db,
    project: Project,
    frames: &[Frame],
    name: &Name,
    own: Option<(ScopeId, &[Import], &super::imports::OwnIndex)>,
) -> Visible {
    let mut v = Visible::default();
    let mut stopped = false;
    let mut imported: Vec<Arc<Imported>> = Vec::new();
    // The completion group of each direct overload: a frame and the
    // declaration it completes, which `chain` lists right after it.
    let mut groups: Vec<usize> = Vec::new();
    let mut group = 0;
    // Each arena of the chain, fetched once for all its frames.
    let mut arenas: Vec<Held> = Vec::new();
    let slots: Vec<usize> = frames
        .iter()
        .map(
            |f| match arenas.iter().position(|h| h.arena == f.scope.arena) {
                Some(k) => k,
                None => {
                    arenas.push(Held::new(db, f.scope.arena));
                    arenas.len() - 1
                }
            },
        )
        .collect();
    let held_of: Vec<&Held> = slots.iter().map(|&k| &arenas[k]).collect();
    for (i, frame) in frames.iter().enumerate() {
        let here = held_of[i];
        if i > 0 && !completes_next((&frames[i - 1], held_of[i - 1]), (frame, here)) {
            group += 1;
        }
        // Inside the declaration of a non-overloadable homograph of this
        // region: the name is hidden but not yet visible.
        if declaring(here, frame, name) {
            v.later = true;
            return v;
        }
        let items: Vec<&Item> = frame_items(here, frame, name).collect();
        let held;
        let scanned = match own {
            Some((s, list, seen)) if s == frame.scope => {
                // Candidates only when no declaration of the region stops
                // the search here; otherwise the index of library clauses
                // and failed clauses answers without a scan.
                let local = !items.iter().all(|i| i.overloadable);
                held = Arc::new(if local {
                    let before = |p: &Pos| *p < frame.pos;
                    Imported {
                        libraries: seen
                            .libraries
                            .get(name)
                            .into_iter()
                            .flatten()
                            .filter(|p| before(p))
                            .map(|p| (*p, Def::Library(name.clone())))
                            .collect(),
                        unknown: seen.unknown_all.as_ref().is_some_and(before)
                            || seen.unknown_items.get(name).is_some_and(before),
                        ..Imported::default()
                    }
                } else {
                    scan_imports(db, project, list, frame.pos, name, true)
                });
                &held
            }
            _ => {
                let n = imports_before_in(here.table(), frame.scope.region, frame.pos);
                // Only the root region of a unit imports without a use
                // clause of its own: STANDARD and the context clause.
                held = if n == 0
                    && !(frame.scope.region == ItemTree::ROOT
                        && matches!(frame.scope.arena, Arena::Unit(_)))
                {
                    Arc::default()
                } else {
                    imported_query(db, project, frame.scope, n, name.clone())
                };
                &held
            }
        };
        let mut plain: Vec<(Pos, Def)> = Vec::new();
        let mut overloads: Vec<Def> = Vec::new();
        let mut implicit: Vec<Def> = Vec::new();
        let mut unit: Option<(Pos, Def)> = None;
        for item in items {
            let Some(def) = item_def_in(db, here.table(), frame.scope.arena, item) else {
                continue;
            };
            match (&item.def, item.overloadable) {
                (ItemDef::Implicit(_), _) => implicit.push(def),
                (ItemDef::Unit, _) => unit = Some((item.pos, def)),
                (_, true) => overloads.push(def),
                (_, false) => plain.push((item.pos, def)),
            }
        }
        // The unit's own name is not a declaration of its declarative
        // region, so any declaration of the region, overloadable or not,
        // hides it as a declaration of an inner region would (LRM 12.3).
        if overloads.is_empty() {
            plain.extend(unit);
        }
        let members = frame_alias_members(db, project, here, frame, name);
        if !members.is_empty() {
            let mut seen: FastSet<&Def> = v.direct.iter().collect();
            let region = here.lookup(frame.scope.region);
            let depth = super::scope::region_depth(db, frame.scope.arena, region);
            v.aliased.extend(
                (members.iter())
                    .filter(|(_, d)| matches!(d, Def::Decl(_)) && seen.insert(d))
                    .map(|(_, d)| (d.clone(), depth)),
            );
        }
        for (pos, def) in members {
            match &def {
                Def::Implicit(_) => implicit.push(def),
                _ if is_overloadable(db, &def) => overloads.push(def),
                _ => plain.push((pos, def)),
            }
        }
        plain.extend(scanned.libraries.iter().cloned());
        v.unknown |= scanned.unknown;
        if !plain.is_empty() {
            // Implicit operations are a superset by type class, so they
            // never hide: a non-overloadable declaration stays a candidate
            // beside them, and typing keeps whichever applies.
            if v.direct.is_empty() {
                // The latest declaration: a full type completes an
                // incomplete one; a declaration hides the unit's own name.
                plain.sort_by_key(|(p, _)| *p);
                let def = plain
                    .pop()
                    .map(|(_, d)| d)
                    .unwrap_or(Def::Library(name.clone()));
                v.direct
                    .push(deferred_of(db, frames, &held_of, i, name).unwrap_or(def));
            }
            stopped = true;
            break;
        }
        groups.extend(std::iter::repeat_n(group, overloads.len()));
        v.direct.extend(overloads);
        v.implicit_from.extend(implicit);
        if !scanned.over.is_empty() || !scanned.plain.is_empty() {
            imported.push(scanned.clone());
        }
    }
    if !stopped {
        let (over, plain) = match imported.as_slice() {
            [] => (Vec::new(), Vec::new()),
            [one] => (one.over.clone(), one.plain.clone()),
            many => {
                let mut over: Vec<Def> = many.iter().flat_map(|i| i.over.iter().cloned()).collect();
                let mut plain: Vec<Def> =
                    many.iter().flat_map(|i| i.plain.iter().cloned()).collect();
                dedup(&mut over);
                dedup(&mut plain);
                drop_completions(db, project, &mut over);
                (over, plain)
            }
        };
        // Only explicit declarations hide imports: implicit operations are
        // a superset that never hides (see above).
        let have_direct = !v.direct.is_empty();
        // Declarations the use clauses make potentially visible that are
        // not all overloadable are none of them made directly visible (LRM
        // 12.4 c), even where a direct homograph keeps the non-overloadable
        // ones from being so (LRM 12.4 a).
        let mixed = have_direct && !plain.is_empty();
        for d in over {
            match d {
                Def::Implicit(_) => v.implicit_from.push(d),
                _ if mixed => {}
                _ => v.via_use.push(d),
            }
        }
        if !have_direct && !plain.is_empty() {
            if plain.len() == 1 && v.via_use.is_empty() {
                v.via_use = plain;
            } else {
                v.conflict = true;
                v.conflicting = plain;
                v.conflicting.append(&mut v.via_use);
            }
        }
    }
    // A body completes a specification of its own region, or of the
    // declaration its region completes: a use clause never makes a body
    // visible, and a nested body of the same shape as a specification
    // around it is another subprogram.
    if groups.len() == v.direct.len() && groups.first() != groups.last() {
        let mut by_group: BTreeMap<usize, Vec<Def>> = BTreeMap::new();
        for (d, g) in v.direct.drain(..).zip(&groups) {
            by_group.entry(*g).or_default().push(d);
        }
        for (_, mut defs) in by_group {
            dedup(&mut defs);
            drop_completions(db, project, &mut defs);
            v.direct.extend(defs);
        }
        dedup(&mut v.direct);
    } else {
        dedup(&mut v.direct);
        drop_completions(db, project, &mut v.direct);
    }
    dedup(&mut v.via_use);
    dedup(&mut v.implicit_from);
    if v.direct.is_empty() && v.via_use.is_empty() && v.implicit_from.is_empty() && !v.conflict {
        v.later = frames.iter().any(|f| {
            let t = table(db, f.scope.arena);
            let lookup = t
                .lookup
                .get(f.scope.region.0 as usize)
                .copied()
                .unwrap_or(f.scope.region);
            t.region(lookup)
                .names
                .get(name)
                .is_some_and(|items| items.iter().any(|i| i.pos >= f.pos))
        });
    }
    v
}

/// What the use clauses of one region before a place make visible for a
/// name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Imported {
    /// Library names made directly visible by referenced context
    /// declarations.
    libraries: Vec<(Pos, Def)>,
    /// A use clause that did not resolve might make the name visible.
    unknown: bool,
    /// Overloadable declarations, each once, without bodies whose
    /// specification is also visible.
    over: Vec<Def>,
    /// Other declarations, each once.
    plain: Vec<Def>,
}

impl Imported {
    /// The declarations that are not overloadable which the use clauses
    /// make potentially visible, each once.
    pub(crate) fn plain(&self) -> &[Def] {
        &self.plain
    }
}

/// The candidates for `name` from the first `upto` use clauses of a
/// region, shared by every place after them.
#[salsa::tracked(returns(clone), cycle_result = imported_cycle)]
pub fn imported_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    upto: u32,
    name: Name,
) -> Arc<Imported> {
    db.note_execution("imported");
    let imports = region_imports_query(db, project, scope, upto);
    let providers = providers_query(db, project, scope, upto, name.clone());
    Arc::new(scan_imports(
        db,
        project,
        providers.iter().map(|&i| &imports.imports[i as usize]),
        Pos::END,
        &name,
        true,
    ))
}

/// For each name, the use clauses among the first `upto` of a region that
/// can make it visible, so that looking a name up visits those alone
/// rather than every clause: a region using many packages resolves each
/// name in time independent of their number.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Providers {
    /// Indices of the clauses that can make each name visible, in order.
    by_name: FastMap<Name, Vec<u32>>,
    /// Clauses that can make any name visible: `use lib.all` and clauses
    /// that did not resolve.
    any: Vec<u32>,
}

#[salsa::tracked(returns(clone), cycle_result = providers_index_cycle)]
pub fn providers_index_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    upto: u32,
) -> Arc<Providers> {
    db.note_execution("providers index");
    let imports = region_imports_query(db, project, scope, upto);
    let mut out = Providers::default();
    for (i, import) in imports.imports.iter().enumerate() {
        let i = u32::try_from(i).unwrap_or(u32::MAX);
        let mut add = |n: &Name| {
            let list = out.by_name.entry(n.clone()).or_default();
            if list.last() != Some(&i) {
                list.push(i);
            }
        };
        match &import.kind {
            ImportKind::All(c) => {
                for n in exports(db, project, c.clone()).names.keys() {
                    add(n);
                }
            }
            ImportKind::Item(c, item) => {
                add(item);
                if let Some(extras) = exports(db, project, c.clone()).extras.get(item) {
                    for n in extras.keys() {
                        add(n);
                    }
                }
            }
            ImportKind::Unit(_, n) | ImportKind::Library(n) | ImportKind::Unknown(Some(n)) => {
                add(n)
            }
            ImportKind::LibraryAll(_) | ImportKind::Unknown(None) => out.any.push(i),
        }
    }
    Arc::new(out)
}

fn providers_index_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _upto: u32,
) -> Arc<Providers> {
    db.note_execution("binding cycle");
    Arc::default()
}

/// The clauses that can make `name` visible, in order: a name's lookups
/// depend on its own providers alone, so a declaration added to a used
/// package re-runs only the lookups of its name.
#[salsa::tracked(returns(clone), cycle_result = providers_cycle)]
pub fn providers_query(
    db: &dyn Db,
    project: Project,
    scope: ScopeId,
    upto: u32,
    name: Name,
) -> Arc<[u32]> {
    db.note_execution("providers");
    let index = providers_index_query(db, project, scope, upto);
    let mut out: Vec<u32> = index
        .by_name
        .get(&name)
        .into_iter()
        .flatten()
        .copied()
        .collect();
    out.extend(index.any.iter().copied());
    out.sort_unstable();
    out.dedup();
    Arc::from(out)
}

fn providers_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _upto: u32,
    _name: Name,
) -> Arc<[u32]> {
    db.note_execution("binding cycle");
    Arc::from([])
}

fn imported_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _scope: ScopeId,
    _upto: u32,
    _name: Name,
) -> Arc<Imported> {
    db.note_execution("binding cycle");
    Arc::default()
}

fn scan_imports<'i>(
    db: &dyn Db,
    project: Project,
    imports: impl IntoIterator<Item = &'i Import>,
    before: Pos,
    name: &Name,
    candidates: bool,
) -> Imported {
    let mut out = Imported::default();
    let mut defs = Vec::new();
    for import in imports.into_iter().filter(|i| i.pos < before) {
        match &import.kind {
            ImportKind::Library(lib) if lib == name => {
                out.libraries.push((import.pos, Def::Library(lib.clone())));
            }
            ImportKind::Unknown(None) => out.unknown = true,
            ImportKind::Unknown(Some(item)) if item == name => out.unknown = true,
            _ if candidates => import_candidates(db, project, import, name, &mut defs),
            _ => {}
        }
    }
    dedup(&mut defs);
    let (mut over, plain): (Vec<Def>, Vec<Def>) =
        defs.into_iter().partition(|d| is_overloadable(db, d));
    drop_completions(db, project, &mut over);
    out.over = over;
    out.plain = plain;
    out
}

/// Keep the first of equal definitions, in order.
pub(crate) fn dedup(defs: &mut Vec<Def>) {
    if defs.len() < 2 {
        return;
    }
    let mut seen: FastSet<Def> = FastSet::with_capacity_and_hasher(defs.len(), Default::default());
    defs.retain(|d| seen.insert(d.clone()));
}

/// What selecting a suffix from a prefix gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Selected {
    Defs(Vec<Def>),
    /// The prefix is an object or a call: the suffix is typed later.
    Deferred,
    /// The container does not declare the suffix.
    Missing(String),
    /// Nothing can be selected from the prefix.
    NotSelectable(String),
    /// A unit of a library the host declared external, or an earlier
    /// failure: no diagnostic.
    Silent,
}

/// Describe a definition for diagnostics.
pub(crate) fn what(db: &dyn Db, def: &Def) -> String {
    match def {
        Def::Library(l) => format!("library {l}"),
        Def::Unit(u) => match super::data::unit_id(db, *u) {
            Some(id) => format!("{} {id}", id.kind.word()),
            None => "design unit".to_owned(),
        },
        Def::Decl(k) => format!("{} {}", super::report::kind_word(db, def), k.name),
        Def::Implicit(k) => format!("implicit operation of {}", k.name),
        Def::Alternative(_, l) => format!("alternative {l}"),
    }
}

/// Whether a set of definitions is a container of named declarations.
pub(crate) fn container_of(db: &dyn Db, project: Project, def: &Def) -> Option<Container> {
    container_depth(db, project, def, 0)
}

fn container_depth(db: &dyn Db, project: Project, def: &Def, depth: u32) -> Option<Container> {
    if depth > 16 {
        return None;
    }
    match def {
        Def::Unit(u) => matches!(
            unit_kind(db, *u),
            Some(UnitKind::Package | UnitKind::PackageInstance)
        )
        .then_some(Container::Unit(*u)),
        Def::Decl(k) => match decl_kind(db, def)? {
            DeclKind::Package { .. } | DeclKind::PackageInstance => {
                Some(Container::Decl(k.clone()))
            }
            DeclKind::InterfacePackage { .. } => {
                Some(actual_package(db, project, k).unwrap_or_else(|| Container::Decl(k.clone())))
            }
            DeclKind::Alias {
                signature: false, ..
            } => {
                let target = seen_with(db, project, alias_target(db, project, k)?, k);
                container_depth(db, project, &target, depth + 1)
            }
            _ => None,
        },
        _ => None,
    }
}

/// The single definition an alias without signature denotes, when its
/// target is a name path.
pub(crate) fn alias_target(db: &dyn Db, project: Project, key: &DeclKey) -> Option<Def> {
    let (_, d) = decl_of(db, key)?;
    let path = decl_target(db, key.arena, d)?;
    let t = table(db, key.arena);
    let (region, pos) = t.at.get(d.0 as usize).copied()?;
    resolve_path(db, project, Frame::new(key.arena, region, pos), &path)
}

/// What a name that must denote a component denotes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Denoted {
    Component(DeclKey),
    /// Something else, reported where the name is.
    Other,
    /// An alias in error, which is reported where it is declared: its name
    /// does not resolve, or denotes subprograms and it has no signature.
    Unknown,
}

/// The component declaration that `def` denotes: itself, or through a
/// nonobject alias, of an alias or not (LRM 6.6.1, 6.6.3). An alias seen
/// through a package instance whose component the uninstantiated package
/// declares denotes the component of that instance (LRM 4.9).
pub(crate) fn denoted_component(db: &dyn Db, project: Project, def: &Def) -> Denoted {
    // No bound on the length of the chain; a cycle, reported where the
    // aliases are, stops it.
    let mut seen: FastSet<DeclKey> = FastSet::default();
    let mut at = def.clone();
    loop {
        let Def::Decl(k) = &at else {
            return Denoted::Other;
        };
        let next = match decl_kind(db, &at) {
            Some(DeclKind::Component) => {
                return Denoted::Component(component_of_actual(db, project, k.clone()));
            }
            Some(DeclKind::Alias {
                signature: false, ..
            }) => {
                if !seen.insert(k.clone()) {
                    return Denoted::Unknown;
                }
                match alias_target(db, project, k) {
                    Some(t) if !needs_signature(db, &t) => seen_with(db, project, t, k),
                    _ if alias_reported(db, project, k) => return Denoted::Unknown,
                    _ => return Denoted::Other,
                }
            }
            _ => return Denoted::Other,
        };
        at = next;
    }
}

/// The component declaration `def` denotes, through aliases or not.
pub(crate) fn component_of(db: &dyn Db, project: Project, def: &Def) -> Option<DeclKey> {
    match denoted_component(db, project, def) {
        Denoted::Component(k) => Some(k),
        _ => None,
    }
}

/// Whether an alias of `def` needs a signature: of a subprogram, a
/// predefined operation or an enumeration literal (LRM 6.6.3 b).
pub(super) fn needs_signature(db: &dyn Db, def: &Def) -> bool {
    matches!(def, Def::Implicit(_))
        || matches!(
            decl_kind(db, def),
            Some(
                DeclKind::Subprogram { .. }
                    | DeclKind::InterfaceSubprogram { .. }
                    | DeclKind::EnumLiteral
            )
        )
}

/// Whether the alias `key`, which has no signature, is in error where it is
/// declared: its name does not resolve, as opposed to one that denotes part
/// of an object, or denotes only what needs a signature.
pub(super) fn alias_reported(db: &dyn Db, project: Project, key: &DeclKey) -> bool {
    let Some((_, d)) = decl_of(db, key) else {
        return true;
    };
    let Some(path) = decl_target(db, key.arena, d) else {
        return false;
    };
    let Some((region, pos)) = table(db, key.arena).at.get(d.0 as usize).copied() else {
        return true;
    };
    let f = Frame::new(key.arena, region, pos);
    let Some((first, rest)) = path.split_first() else {
        return true;
    };
    let v = resolve_name(db, project, f, first);
    let mut defs = v.candidates();
    if v.conflict || defs.is_empty() {
        return true;
    }
    let frames = name_chain(db, project, f, first);
    for seg in rest {
        match select(db, project, &frames, &defs, seg) {
            Selected::Defs(d) => defs = d,
            Selected::Deferred => return false,
            _ => return true,
        }
    }
    defs.iter().all(|d| needs_signature(db, d))
}

/// Resolve a name path such as `lib.pkg` at a place to a single definition.
pub(crate) fn resolve_path(
    db: &dyn Db,
    project: Project,
    frame: Frame,
    path: &[Name],
) -> Option<Def> {
    match resolve_overloads(db, project, frame, path)?.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

/// All that a name path denotes at a place, more than one declaration where
/// it is overloaded. None where a prefix or the name is in error.
pub(super) fn resolve_overloads(
    db: &dyn Db,
    project: Project,
    frame: Frame,
    path: &[Name],
) -> Option<Vec<Def>> {
    let (first, rest) = path.split_first()?;
    let v = resolve_name(db, project, frame, first);
    let mut defs = v.candidates();
    if v.conflict {
        return None;
    }
    let mut frames: Option<Vec<Frame>> = None;
    for seg in rest {
        let fr = frames.get_or_insert_with(|| name_chain(db, project, frame, first));
        match select(db, project, fr, &defs, seg) {
            Selected::Defs(d) => defs = d,
            _ => return None,
        }
    }
    Some(defs)
}

/// The subprogram body among those around a place that completes the
/// subprogram declaration `spec` of the kind `kind`: one declared in the same
/// region, or in the region that this one completes (LRM 4.2, 4.3), with
/// parameters and a result of the same types. None where `spec` is a body, and
/// where the place is within the specification of the body: every declaration
/// with its designator is hidden there (LRM 12.3), and comparing its type marks
/// would resolve the name at the place again.
fn body_around(
    db: &dyn Db,
    project: Project,
    frames: &[Frame],
    spec: &DeclKey,
    kind: &DeclKind,
) -> Option<DeclKey> {
    use crate::hir::SubprogramForm as F;
    let DeclKind::Subprogram {
        form: F::Declaration,
        function,
        ..
    } = kind
    else {
        return None;
    };
    if spec.instance.is_some() {
        return None;
    }
    let home = Held::new(db, spec.arena);
    let declared = home.table().find(spec)?;
    let region = home.lookup(home.table().at.get(declared.0 as usize)?.0);
    let declares = |f: &Frame| f.scope.arena == spec.arena && home.lookup(f.scope.region) == region;
    frames.iter().enumerate().find_map(|(i, f)| {
        let held = Held::new(db, f.scope.arena);
        let tree = held.tree();
        let Owner::Decl(d) = tree.regions.get(f.scope.region.0 as usize)?.owner else {
            return None;
        };
        let decl = tree.decl(d);
        let same = matches!(&decl.kind, DeclKind::Subprogram { form: F::Body, function: g, .. } if g == function)
            && decl.name.as_ref() == Some(&spec.name);
        if !same {
            return None;
        }
        // A place past the specification has the region of the body's own
        // declarations around it.
        let within = |p: &Frame| matches!((p.scope.arena, decl.src), (Arena::Body(BodyId::Subprogram(_, a)), Src::Ast(ast)) if a == ast);
        if !frames[..i].iter().any(within) {
            return None;
        }
        // The region that declares the body, and the one it completes.
        let around = frames.get(i + 1)?;
        let completed = frames.get(i + 2).filter(|p| {
            completes_next(
                (around, &Held::new(db, around.scope.arena)),
                (p, &Held::new(db, p.scope.arena)),
            )
        });
        if !(declares(around) || completed.is_some_and(declares)) {
            return None;
        }
        let shape = held.table().shapes.get(&d)?;
        let expected = home.table().shapes.get(&declared)?;
        if shape.params != expected.params {
            return None;
        }
        let body = held.table().key(d)?.clone();
        alike(db, project, &body, spec).then_some(body)
    })
}

/// Whether the subprogram `inner` hides the subprogram `outer` at a place:
/// both are declared in regions around it, `inner` in one within that of
/// `outer`, and have the same parameter and result type profile (LRM 12.3).
fn hides(db: &dyn Db, project: Project, frames: &[Frame], inner: &Def, outer: &Def) -> bool {
    let (Def::Decl(a), Def::Decl(b)) = (inner, outer) else {
        return false;
    };
    let function = |def: &Def| match decl_kind(db, def) {
        Some(DeclKind::Subprogram { function, .. }) => Some(function),
        _ => None,
    };
    let depth = |k: &DeclKey| {
        let held = Held::new(db, k.arena);
        let d = held.table().find(k).filter(|_| k.instance.is_none())?;
        let region = held.lookup(held.table().at.get(d.0 as usize)?.0);
        let declares =
            |f: &Frame| f.scope.arena == k.arena && held.lookup(f.scope.region) == region;
        frames.iter().position(declares)
    };
    function(inner).is_some()
        && function(inner) == function(outer)
        && matches!((depth(a), depth(b)), (Some(i), Some(o)) if i < o)
        && matches!((decl_bases(db, project, a), decl_bases(db, project, b)),
            (Some(x), Some(y)) if x == y)
}

/// The frames of `frames` that belong to the construct `def` names: an
/// enclosing entity, architecture, subprogram, process, block, generate or
/// loop. A place in a context clause is in the root region of a unit but
/// outside the unit itself (LRM 12.1, 13.1), which does not enclose it.
pub(crate) fn enclosed_frames(
    db: &dyn Db,
    project: Project,
    frames: &[Frame],
    def: &Def,
) -> Vec<Frame> {
    match def {
        Def::Unit(u) => frames
            .iter()
            .filter(|f| {
                f.scope.arena == Arena::Unit(*u)
                    && f.scope.region == ItemTree::ROOT
                    && f.pos > table(db, f.scope.arena).context_end
            })
            .copied()
            .collect(),
        Def::Decl(k) => {
            let Some((items, d)) = decl_of(db, k) else {
                return Vec::new();
            };
            let decl = items.tree().decl(d).clone();
            // A subprogram declaration and its body are one region (LRM 12.1
            // c); the regions around a place in it are those of the body.
            if let Some(body) = body_around(db, project, frames, k, &decl.kind) {
                return enclosed_frames(db, project, frames, &Def::Decl(body));
            }
            frames
                .iter()
                .filter(|f| {
                    let tree_f = super::data::items(db, f.scope.arena);
                    let region = tree_f.tree().regions.get(f.scope.region.0 as usize);
                    let Some(region) = region else { return false };
                    // The region the declaration opens.
                    if f.scope.arena == k.arena && decl.region == Some(f.scope.region) {
                        return true;
                    }
                    match (&decl.kind, decl.src, &region.owner, f.scope.arena) {
                        (_, Src::Ast(ast), Owner::Body, Arena::Body(b)) => matches!(
                            b, BodyId::Process(_, a) | BodyId::Subprogram(_, a) if a == ast
                        ),
                        (
                            DeclKind::Label(_),
                            Src::Ast(ast),
                            Owner::Process { ast: a }
                            | Owner::Block { ast: a }
                            | Owner::ForGenerate { ast: a },
                            _,
                        ) => *a == ast && f.scope.arena == k.arena,
                        (DeclKind::Label(_), Src::Ast(ast), Owner::Alternative { .. }, _) => {
                            f.scope.arena == k.arena
                                && tree_f
                                    .tree()
                                    .alternative(f.scope.region)
                                    .is_some_and(|a| a.statement == ast)
                        }
                        (DeclKind::Label(_), Src::Stmt(s), Owner::Loop { stmt }, _) => {
                            *stmt == s && f.scope.arena == k.arena
                        }
                        _ => false,
                    }
                })
                .copied()
                .collect()
        }
        _ => Vec::new(),
    }
}

/// The regions an expanded name whose prefix denotes the design unit `def`
/// selects from at a place: those of the unit around the place, and for an
/// entity, at a place in one of its architectures, that of the architecture
/// too (LRM 8.3, 12.3). The two are one declarative region (LRM 12.1).
fn unit_frames(db: &dyn Db, project: Project, frames: &[Frame], def: &Def) -> Vec<Frame> {
    let mut regions = enclosed_frames(db, project, frames, def);
    if !regions.is_empty()
        && let Def::Unit(u) = def
        && unit_kind(db, *u) == Some(UnitKind::Entity)
        && let Some(place) = frames.first().map(|f| f.scope.arena.unit())
        && unit_kind(db, place) == Some(UnitKind::Architecture)
    {
        regions.extend(enclosed_frames(db, project, frames, &Def::Unit(place)));
    }
    regions
}

/// Look a suffix up among the declarations immediately within the regions
/// of an enclosing construct (an expanded name).
fn within(db: &dyn Db, project: Project, regions: &[Frame], suffix: &Name) -> Vec<Def> {
    let mut over = Vec::new();
    let mut plain: Vec<(Pos, Def)> = Vec::new();
    let mut slot: Option<Held> = None;
    for f in regions {
        let held = Held::of(db, &mut slot, f.scope.arena);
        for item in frame_items(held, f, suffix) {
            if matches!(item.def, ItemDef::Library(_) | ItemDef::Unit) {
                continue;
            }
            let Some(def) = item_def_in(db, held.table(), f.scope.arena, item) else {
                continue;
            };
            if item.overloadable {
                over.push(def);
            } else {
                plain.push((item.pos, def));
            }
        }
        if !plain.is_empty() {
            break;
        }
    }
    if !plain.is_empty() && over.is_empty() {
        plain.sort_by_key(|(p, _)| *p);
        return plain.pop().map(|(_, d)| vec![d]).unwrap_or_default();
    }
    let mut defs: Vec<Def> = over;
    defs.extend(plain.into_iter().map(|(_, d)| d));
    dedup(&mut defs);
    drop_completions(db, project, &mut defs);
    defs
}

/// An expanded name whose prefix denotes a package that encloses the place:
/// the declarations of `suffix` immediately within the package and visible
/// there (LRM 12.3), with what its type aliases before the place implicitly
/// alias. None when the package does not enclose the place.
///
/// Inside a package its own declarations are selected by place, never
/// through what the package exports: those exports depend on resolving the
/// package's own aliases, and reading them while resolving the package
/// would make its resolution depend on itself.
fn own_package(
    db: &dyn Db,
    project: Project,
    frames: &[Frame],
    def: &Def,
    suffix: &Name,
) -> Option<Vec<Def>> {
    let regions = enclosed_frames(db, project, frames, def);
    if regions.is_empty() {
        return None;
    }
    let mut defs = within(db, project, &regions, suffix);
    let mut slot: Option<Held> = None;
    for f in &regions {
        let held = Held::of(db, &mut slot, f.scope.arena);
        for (_, d) in frame_alias_members(db, project, held, f, suffix) {
            if !defs.contains(&d) {
                defs.push(d);
            }
        }
    }
    Some(defs)
}

/// Select `suffix` from a prefix denoting `prefix` at a place inside
/// `frames`.
pub(crate) fn select(
    db: &dyn Db,
    project: Project,
    frames: &[Frame],
    prefix: &[Def],
    suffix: &Name,
) -> Selected {
    select_depth(db, project, frames, prefix, suffix, 0)
}

fn select_depth(
    db: &dyn Db,
    project: Project,
    frames: &[Frame],
    prefix: &[Def],
    suffix: &Name,
    depth: u32,
) -> Selected {
    if depth > 16 {
        return Selected::Silent;
    }
    let found = |defs: Vec<Def>, what: String| {
        if defs.is_empty() {
            Selected::Missing(what)
        } else {
            Selected::Defs(defs)
        }
    };
    match prefix {
        [] => Selected::Silent,
        [def] => match def {
            Def::Library(lib) => match lookup_unit(
                db,
                project,
                lib.clone(),
                Expect::Primary,
                suffix.clone(),
                None,
            ) {
                UnitLookup::Found(_, source) => Selected::Defs(vec![Def::Unit(source)]),
                UnitLookup::Missing if project.options(db).external_libraries.contains(lib) => {
                    Selected::Silent
                }
                UnitLookup::WrongKind(UnitKind::Context) => {
                    Selected::NotSelectable(format!("{lib}.{suffix} is a context declaration"))
                }
                UnitLookup::Ambiguous(_) => Selected::Missing(format!(
                    "library {lib}, which has more than one unit of that name"
                )),
                _ => Selected::Missing(format!("library {lib}")),
            },
            Def::Unit(u) => match unit_kind(db, *u) {
                Some(UnitKind::Package | UnitKind::PackageInstance) => {
                    if unit_kind(db, *u) == Some(UnitKind::Package)
                        && let Some(own) = own_package(db, project, frames, def, suffix)
                    {
                        return found(own, what(db, def));
                    }
                    // The name of an instance is visible in its own generic
                    // map, but its declarations stand in the uninstantiated
                    // package and not in the instantiation (LRM 4.9), so
                    // none of them can be selected there (LRM 12.3).
                    if frames
                        .first()
                        .is_some_and(|f| f.scope.arena == Arena::Unit(*u))
                    {
                        return Selected::Missing(what(db, def));
                    }
                    // A package on a naming cycle with this unit: the cycle
                    // is reported once (DT0211) and nothing is selected.
                    if let Some(f) = frames.first()
                        && super::cycles::mutual(db, project, f.scope.arena.unit(), *u)
                    {
                        return Selected::Silent;
                    }
                    let c = Container::Unit(*u);
                    let e = exported(db, project, &c, suffix);
                    if e.is_empty() && exports(db, project, c).broken {
                        return Selected::Silent;
                    }
                    found(e.to_vec(), what(db, def))
                }
                Some(UnitKind::Entity | UnitKind::Architecture | UnitKind::Configuration) => {
                    let regions = unit_frames(db, project, frames, def);
                    if regions.is_empty() {
                        Selected::NotSelectable(format!(
                            "{} does not enclose this place",
                            what(db, def)
                        ))
                    } else {
                        found(within(db, project, &regions, suffix), what(db, def))
                    }
                }
                _ => Selected::NotSelectable(format!("{} cannot be selected from", what(db, def))),
            },
            Def::Implicit(_) => Selected::Deferred,
            Def::Alternative(..) => {
                Selected::NotSelectable(format!("{} cannot be selected from", what(db, def)))
            }
            Def::Decl(k) => {
                let Some(kind) = decl_kind(db, def) else {
                    return Selected::Silent;
                };
                match kind {
                    DeclKind::Package { .. }
                    | DeclKind::PackageInstance
                    | DeclKind::InterfacePackage { .. } => {
                        if matches!(kind, DeclKind::Package { .. })
                            && let Some(own) = own_package(db, project, frames, def, suffix)
                        {
                            return found(own, what(db, def));
                        }
                        let c = container_of(db, project, def)
                            .unwrap_or_else(|| Container::Decl(k.clone()));
                        let e = exported(db, project, &c, suffix);
                        if e.is_empty() && exports(db, project, c).broken {
                            return Selected::Silent;
                        }
                        found(e.to_vec(), what(db, def))
                    }
                    DeclKind::Label(_) => {
                        let regions = enclosed_frames(db, project, frames, def);
                        if regions.is_empty() {
                            Selected::NotSelectable(format!(
                                "label {} does not enclose this place",
                                k.name
                            ))
                        } else {
                            found(
                                within(db, project, &regions, suffix),
                                format!("label {}", k.name),
                            )
                        }
                    }
                    DeclKind::Subprogram { .. } | DeclKind::InterfaceSubprogram { .. } => {
                        let regions = enclosed_frames(db, project, frames, def);
                        if regions.is_empty() {
                            Selected::Deferred
                        } else {
                            found(within(db, project, &regions, suffix), what(db, def))
                        }
                    }
                    DeclKind::Alias {
                        signature: false, ..
                    } => match alias_target(db, project, k) {
                        Some(target) => {
                            let target = seen_with(db, project, target, k);
                            select_depth(db, project, frames, &[target], suffix, depth + 1)
                        }
                        None => Selected::Deferred,
                    },
                    DeclKind::Type(_)
                    | DeclKind::Subtype
                    | DeclKind::InterfaceType
                    | DeclKind::Component
                    | DeclKind::Attribute
                    | DeclKind::GroupTemplate { .. }
                    | DeclKind::Group => Selected::NotSelectable(format!(
                        "{} cannot be selected from",
                        what(db, def)
                    )),
                    _ => Selected::Deferred,
                }
            }
        },
        many => {
            for (i, def) in many.iter().enumerate() {
                if matches!(
                    decl_kind(db, def),
                    Some(DeclKind::Subprogram { .. } | DeclKind::InterfaceSubprogram { .. })
                ) && !many[..i]
                    .iter()
                    .any(|inner| hides(db, project, frames, inner, def))
                {
                    let regions = enclosed_frames(db, project, frames, def);
                    if !regions.is_empty() {
                        return found(within(db, project, &regions, suffix), what(db, def));
                    }
                }
            }
            Selected::Deferred
        }
    }
}

/// The type mark of a subtype declaration, resolved where it is written.
/// A query of its own, so that a name using the subtype in another unit
/// depends on the mark alone.
#[salsa::tracked(returns(clone), cycle_result = subtype_mark_cycle)]
pub fn subtype_mark_query(
    db: &dyn Db,
    project: Project,
    _file: crate::db::SourceFile,
    key: DeclKey,
) -> Option<Def> {
    db.note_execution("subtype_mark");
    let (it, d) = decl_of(db, &key)?;
    if !matches!(it.tree().decl(d).kind, DeclKind::Subtype) {
        return None;
    }
    let exprs = super::data::exprs(db, key.arena);
    let crate::hir::DeclData::Subtype(e) = exprs.decl(d) else {
        return None;
    };
    let path = match exprs.expr(*e) {
        crate::hir::Expr::Subtype(si) => super::data::name_path(&exprs, si.mark),
        _ => super::data::name_path(&exprs, *e),
    }?;
    let (region, pos) = table(db, key.arena)
        .at
        .get(d.0 as usize)
        .copied()
        .unwrap_or((ItemTree::ROOT, Pos::END));
    resolve_path(db, project, Frame::new(key.arena, region, pos), &path)
}

/// Whether a type or subtype declaration denotes a scalar type: an
/// enumeration, integer, floating or physical type, or a subtype of one.
pub(crate) fn is_scalar_type(db: &dyn Db, project: Project, def: &Def) -> bool {
    let mut def = def.clone();
    for _ in 0..16 {
        let Def::Decl(k) = &def else { return false };
        if k.instance.is_some() {
            return false;
        }
        match decl_kind(db, &def) {
            Some(DeclKind::Type(
                crate::hir::TypeKind::Enumeration
                | crate::hir::TypeKind::Range
                | crate::hir::TypeKind::Physical,
            )) => return true,
            Some(DeclKind::Subtype) => {
                match subtype_mark_query(db, project, k.arena.unit().file, k.clone()) {
                    Some(next) => def = next,
                    None => return false,
                }
            }
            _ => return false,
        }
    }
    false
}

/// The type a type mark denotes: a subtype's base type, found by following
/// subtype marks and aliases without a signature.
pub(crate) fn base_of(db: &dyn Db, project: Project, mut def: Def) -> Def {
    for _ in 0..16 {
        let Def::Decl(k) = &def else { break };
        if k.instance.is_some() {
            break;
        }
        let next = match decl_kind(db, &def) {
            Some(DeclKind::Subtype) => {
                subtype_mark_query(db, project, k.arena.unit().file, k.clone())
            }
            Some(DeclKind::Alias {
                signature: false, ..
            }) => alias_target(db, project, k),
            _ => None,
        };
        match next {
            Some(n) => def = n,
            None => break,
        }
    }
    def
}

/// The type declaration whose type is the base type of `def`, through
/// instances of packages too. None where name resolution does not tell and
/// typing decides: where a mark on the way is an attribute, and for a generic
/// type that can denote an actual (LRM 6.5.3).
pub(super) fn base_declaration(db: &dyn Db, project: Project, mut def: Def) -> Option<DeclKey> {
    let mut seen: FastSet<DeclKey> = FastSet::default();
    loop {
        let Def::Decl(k) = def else { return None };
        if !seen.insert(k.clone()) {
            return None;
        }
        let next = match decl_kind(db, &Def::Decl(k.clone()))? {
            DeclKind::Type(crate::hir::TypeKind::Incomplete) => return None,
            DeclKind::Type(_) => return Some(k),
            DeclKind::InterfaceType if k.instance.is_none() => {
                let (it, d) = decl_of(db, &k)?;
                let owner = it.tree().region(it.tree().region_of_decl(d)).parent?;
                let mapped = it.tree().has_generic_map(owner)
                    || matches!(it.tree().region(owner).owner, Owner::Block { .. });
                return (!mapped).then_some(k);
            }
            DeclKind::Subtype => subtype_mark_query(db, project, k.arena.unit().file, k.clone())?,
            DeclKind::Alias {
                signature: false, ..
            } => alias_target(db, project, &k)?,
            _ => return None,
        };
        def = seen_with(db, project, next, &k);
    }
}

/// Whether the type declarations `a` and `b` can be one: two names of one
/// declaration can differ where a package on the way is an interface package,
/// which denotes its actual (LRM 6.5.5).
pub(super) fn may_be_one(db: &dyn Db, a: &DeclKey, b: &DeclKey) -> bool {
    let through_interface = |k: &DeclKey| {
        let mut at = k.instance.as_ref();
        while let Some(i) = at {
            let Container::Decl(c) = &i.container else {
                return false;
            };
            if matches!(
                decl_kind(db, &Def::Decl(c.clone())),
                Some(DeclKind::InterfacePackage { .. })
            ) {
                return true;
            }
            at = c.instance.as_ref();
        }
        false
    };
    a == b
        || a.uninstantiated() == b.uninstantiated()
            && (through_interface(a) || through_interface(b))
}

fn subtype_mark_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _file: crate::db::SourceFile,
    _key: DeclKey,
) -> Option<Def> {
    db.note_execution("binding cycle");
    None
}
