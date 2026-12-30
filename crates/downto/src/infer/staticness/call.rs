//! Which index expressions and discrete ranges are static where a call can
//! elaborate what they name (LRM 1076-2008 8.1, 9.4, 14.6).
//!
//! A locally static expression is static wherever it is. Any other is static
//! only where no primary of it denotes an object or a function that a call of
//! a subprogram elaborates (LRM 9.4.3), and a subtype whose bounds have such a
//! primary is no static one. The rules of [`super`] leave two values open that
//! decide this: that of a user-defined attribute, which its specification
//! gives (LRM 9.4.2 h, 9.4.3 m), and that of a generic constant of a package
//! whose header maps it (LRM 9.4.2 c, 4.9). [`Reading::Followed`] follows
//! both. The generics of a package instance have their classes where the
//! instance is known. Where it is not, [`Reading::Shared`] tells what no
//! instance makes static. What is open after that is told as such.
use super::instance;
use super::{Reading, Stat, Static, stat_all_children};
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual as HirActual, Assoc, BodyId, BodyKey, DeclData, DeclId, DeclKind, EntryKind, Expr,
    ExprId, ListKind, Owner, RegionData,
};
use crate::index::{FileAstId, UnitKind};
use crate::resolve::{Arena, Container, DeclKey, Def, Instance, Res};
use crate::ty::{self, AliasTy, Associated, DeclTy};
use std::sync::Arc;

/// Whether an expression has a primary that a call elaborates, or a subtype
/// with one. The order is that of combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum OfCall {
    No,
    Unknown,
    Yes,
}

impl OfCall {
    /// What a part tells of the whole, where it `decides` or need not.
    fn told(self, decides: bool) -> Self {
        if decides {
            self
        } else {
            self.min(Self::Unknown)
        }
    }
}

/// What tells whether a call elaborates a declaration.
enum Formed {
    Known(OfCall),
    By(Parts),
}

/// Tells whether the indexes and ranges of names in one arena are static.
pub(crate) struct Statics<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    /// The package instance the arena is of, where that is known.
    site: Option<Arc<Instance>>,
    plain: Stat<'a>,
    /// The classifier that follows attributes and header maps, in the
    /// instance; the outer None before it is needed, the inner one where
    /// nothing is known of the instance.
    followed: Option<Option<Stat<'a>>>,
    /// Whether instances of a generic package or subprogram share the arena,
    /// and what tells that of a body.
    shared: Option<bool>,
    is_generic: fn(&dyn Db, Project, BodyId) -> bool,
    /// By declaration, whether its name is a primary that a call elaborates.
    calls: FastMap<DeclKey, OfCall>,
    /// The classifiers of the other arenas the declarations are in.
    others: FastMap<Arena, Stat<'a>>,
}

impl<'a> Statics<'a> {
    pub(crate) fn new(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        site: Option<Arc<Instance>>,
        is_generic: fn(&dyn Db, Project, BodyId) -> bool,
    ) -> Self {
        Self {
            db,
            project,
            arena,
            site,
            plain: Stat::lazy(db, project, arena),
            followed: None,
            shared: None,
            is_generic,
            calls: FastMap::default(),
            others: FastMap::default(),
        }
    }

    /// Whether instances share the arena and which one it is of is not known.
    pub(crate) fn is_shared(&mut self) -> bool {
        let (db, project, arena, of) = (self.db, self.project, self.arena, self.is_generic);
        self.site.is_none()
            && *self.shared.get_or_insert_with(|| match arena {
                Arena::Body(b @ BodyId::Subprogram(..)) => of(db, project, b),
                _ => false,
            })
    }

    /// Whether the expression `e`, or the discrete range `e`, is static; None
    /// where that is not known.
    pub(crate) fn is_static(&mut self, e: ExprId, range: bool) -> Option<bool> {
        let class = |s: &mut Stat<'_>| if range { s.range(e) } else { s.expr(e) };
        let plain = class(&mut self.plain);
        if plain == Static::Local {
            return Some(true);
        }
        let of_call = self.of_call(e);
        if of_call == OfCall::No {
            // An unknown class that no call decides is that of a name with
            // the same value for the whole of elaboration.
            return Some(match plain {
                Static::Unknown => self.follow().is_none_or(|s| class(s) != Static::None),
                c => c != Static::None,
            });
        }
        let shared = self.is_shared();
        match (class(self.follow()?), of_call) {
            // An instance can make it locally static, and need not.
            (Static::Local, _) => (!shared).then_some(true),
            (Static::None, _) | (Static::Global, OfCall::Yes) => Some(false),
            _ => None,
        }
    }

    fn follow(&mut self) -> Option<&mut Stat<'a>> {
        let reading = match self.is_shared() {
            true => Reading::Shared,
            false => Reading::Followed,
        };
        let (db, project, arena, site) = (self.db, self.project, self.arena, &self.site);
        self.followed
            .get_or_insert_with(|| {
                let mut s = Stat::lazy(db, project, arena);
                s.literal = reading;
                if let Some(i) = site {
                    let i = instance::instance_static(db, project, i.container.clone());
                    if !i.is_followed() {
                        return None;
                    }
                    s.inst = Some(i);
                }
                Some(s)
            })
            .as_mut()
    }

    /// Whether `e` has a primary that a call elaborates.
    fn of_call(&mut self, e: ExprId) -> OfCall {
        parts(self.db, &self.plain, [e])
            .iter()
            .map(|(k, decides)| self.declared_by_call(k).told(*decides))
            .fold(OfCall::No, OfCall::max)
    }

    /// Whether the name of `k` is a primary that a call elaborates: of an
    /// object or a function it declares (LRM 14.6), of an alias of one, or of
    /// a subtype that is formed with one.
    fn declared_by_call(&mut self, k: &DeclKey) -> OfCall {
        if let Some(s) = self.calls.get(k) {
            return *s;
        }
        // With a stack of its own, as subtypes and aliases can form a chain
        // of any length.
        let mut seen: FastSet<DeclKey> = std::iter::once(k.clone()).collect();
        let mut todo = vec![(k.clone(), None)];
        while let Some((k, formed)) = todo.pop() {
            if let Some(formed) = formed {
                // One on a cycle, which is an error, has none yet.
                let of = |k| self.calls.get(k).copied().unwrap_or(OfCall::Unknown);
                let s = match &formed {
                    Formed::Known(s) => *s,
                    Formed::By(keys) => keys
                        .iter()
                        .map(|(k, decides)| of(k).told(*decides))
                        .fold(OfCall::No, OfCall::max),
                };
                self.calls.insert(k, s);
                continue;
            }
            let formed = self.formed(&k);
            let mut next = Vec::new();
            if let Formed::By(keys) = &formed {
                for (k, _) in keys {
                    if !self.calls.contains_key(k) && seen.insert(k.clone()) {
                        next.push((k.clone(), None));
                    }
                }
            }
            todo.push((k, Some(formed)));
            todo.extend(next);
        }
        self.calls.get(k).copied().unwrap_or(OfCall::Unknown)
    }

    /// Whether a call elaborates `k`, or what tells that.
    fn formed(&mut self, k: &DeclKey) -> Formed {
        self.db.note_steps("static name", 1);
        let [no, unknown, yes] = [OfCall::No, OfCall::Unknown, OfCall::Yes].map(Formed::Known);
        let kind = kind_of(self.db, k);
        if let Some(DeclKind::InterfaceObject {
            list: ListKind::Parameter,
            ..
        }) = kind
        {
            return yes;
        }
        if !is_dynamic(self.db, k) {
            return no;
        }
        let (db, project) = (self.db, self.project);
        let base = k.uninstantiated();
        let new = || Stat::lazy(db, project, base.arena);
        match kind {
            Some(
                DeclKind::Constant { .. }
                | DeclKind::Variable { .. }
                | DeclKind::LoopParameter
                | DeclKind::Subprogram { .. },
            ) => yes,
            // A generic of a package instance or a package with a generic map
            // that the call elaborates. One of a subprogram is its actual.
            Some(DeclKind::InterfaceObject { .. }) => {
                let s = self.others.entry(base.arena).or_insert_with(new);
                let mapped = s.table.find(&base).is_some_and(|d| s.mapped(d));
                if k.instance.is_some() || mapped {
                    yes
                } else {
                    no
                }
            }
            Some(DeclKind::Alias { .. } | DeclKind::Subtype) => {
                let s = self.others.entry(base.arena).or_insert_with(new);
                let Some(d) = s.table.find(&base) else {
                    return unknown;
                };
                match s.src.decl(d) {
                    DeclData::Subtype(x) => Formed::By(parts(db, s, [*x])),
                    DeclData::Alias { target, .. } => match ty::decl_type(db, project, k) {
                        DeclTy::Alias(AliasTy::Object(_) | AliasTy::Type { .. }) => {
                            Formed::By(parts(db, s, [*target]))
                        }
                        _ => yes,
                    },
                    _ => unknown,
                }
            }
            _ => no,
        }
    }
}

fn kind_of(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
    crate::resolve::decl_kind_query(db, k.arena.unit().file, k.uninstantiated())
}

/// Whether a call elaborates the declaration `k`, or the package instance it
/// is seen through.
fn is_dynamic(db: &dyn Db, k: &DeclKey) -> bool {
    let mut at = Some(k);
    while let Some(k) = at {
        if super::dynamic(db, k.arena) {
            return true;
        }
        at = k.instance.as_ref().and_then(|i| match &i.container {
            Container::Decl(k) => Some(k),
            Container::Unit(_) => None,
        });
    }
    false
}

/// What a list of expressions tells of whether it has a primary that a call
/// elaborates: the declarations that it names, each with whether what is told
/// of that one decides. An attribute of an object belongs to the call that
/// elaborates the object. An attribute of a subtype denotes no object. The
/// value of a user-defined one is that of its specification, and the
/// indexes in the prefix of an attribute need not decide its value.
type Parts = Vec<(DeclKey, bool)>;

fn parts(db: &dyn Db, s: &Stat<'_>, list: impl IntoIterator<Item = ExprId>) -> Parts {
    let mut out = Vec::new();
    let mut todo: Vec<(ExprId, bool)> = list.into_iter().map(|e| (e, true)).collect();
    let mut inner = Vec::new();
    while let Some((e, decides)) = todo.pop() {
        db.note_steps("static name", 1);
        if let Expr::Attribute { prefix, .. } = s.src.expr(e) {
            let mut root = *prefix;
            while let Some(x) = s.whole(root).or_else(|| match s.src.expr(root) {
                Expr::Attribute { prefix, .. } => Some(*prefix),
                _ => None,
            }) {
                stat_all_children(&s.src, root, &mut inner);
                todo.extend(inner.drain(..).filter(|c| *c != x).map(|c| (c, false)));
                root = x;
            }
            match s.res_decl(root) {
                Some(k) if is_type(s, &k) => {}
                Some(k) => {
                    let predefined = matches!(s.res(e), Some(Res::PredefinedAttribute));
                    out.push((k, decides && predefined));
                }
                None => todo.push((root, false)),
            }
            continue;
        }
        if let Some(k) = s.res_decl(e) {
            out.push((k, decides));
        }
        stat_all_children(&s.src, e, &mut inner);
        todo.extend(inner.drain(..).map(|c| (c, decides)));
    }
    out
}

/// Whether `k` is a type or subtype, or an alias of one.
fn is_type(s: &Stat<'_>, k: &DeclKey) -> bool {
    match kind_of(s.db, k) {
        Some(DeclKind::Type(_) | DeclKind::Subtype | DeclKind::InterfaceType) => true,
        Some(DeclKind::Alias { .. }) => matches!(
            ty::decl_type(s.db, s.project, k),
            DeclTy::Alias(AliasTy::Type { .. })
        ),
        _ => false,
    }
}

/// The attribute specifications of an arena, by attribute and named entity.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Specified(FastMap<(DeclKey, Def), DeclId>);

#[salsa::tracked(returns(clone))]
pub fn specified_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<Specified> {
    let typed = crate::infer::infer_arena(db, project, crate::infer::join(file, unit_ast, key));
    let mut out = Specified::default();
    for d in &typed.decorations {
        db.note_steps("static attribute", d.entities.len());
        for e in &d.entities {
            let key = (d.attribute.uninstantiated(), e.clone());
            out.0.entry(key).or_insert(d.spec);
        }
    }
    Arc::new(out)
}

/// The class of the expression that gives the value of the user-defined
/// attribute `attribute` of the declaration `of` (LRM 9.4.2 h, 9.4.3 m).
#[salsa::tracked(returns(copy), cycle_result = value_cycle)]
pub fn attribute_value_query(
    db: &dyn Db,
    project: Project,
    attribute: DeclKey,
    of: Def,
    reading: Reading,
) -> Static {
    // The specification is in the declarative part of what it names, which
    // for a declaration of an instance is that of the package (LRM 7.2, 4.9).
    let (arena, def, inst) = match of {
        Def::Decl(k) if k.instance.is_some() => match instance::scope(db, project, &k) {
            Ok((k, i)) => (k.arena, Def::Decl(k), Some(i)),
            Err(_) => return Static::Unknown,
        },
        Def::Decl(k) => (k.arena, Def::Decl(k), None),
        Def::Unit(u) => (Arena::Unit(u), Def::Unit(u), None),
        _ => return Static::Unknown,
    };
    let (file, ast, key) = crate::infer::split(arena);
    let specs = specified_query(db, project, file, ast, key);
    let Some(d) = specs.0.get(&(attribute, def)) else {
        return Static::Unknown;
    };
    super::nested(|| {
        let mut s = Stat::lazy(db, project, arena);
        s.literal = reading;
        s.inst = inst;
        match *s.src.decl(*d) {
            DeclData::AttributeSpec { value, .. } => s.expr(value),
            _ => Static::Unknown,
        }
    })
    .unwrap_or(Static::Unknown)
}

fn value_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _attribute: DeclKey,
    _of: Def,
    _reading: Reading,
) -> Static {
    Static::Unknown
}

impl Stat<'_> {
    /// Whether `d` is a generic of a package or subprogram without a generic
    /// map in its header, which instances share.
    pub(super) fn is_shared(&self, d: DeclId) -> bool {
        let list = self.tree.region(self.tree.region_of_decl(d));
        let owner = list.parent.map(|p| &self.tree.region(p).owner);
        let of_unit = match owner {
            Some(Owner::Unit(k)) => *k == UnitKind::Package,
            Some(Owner::Decl(o)) => matches!(
                self.tree.decl(*o).kind,
                DeclKind::Package { .. } | DeclKind::Subprogram { .. }
            ),
            _ => false,
        };
        of_unit && !self.mapped(d)
    }

    /// The class of the user-defined attribute `a` with the prefix `prefix`.
    pub(super) fn attribute_value(&mut self, a: ExprId, prefix: ExprId) -> Static {
        let (Some(Res::Def(Def::Decl(attribute))), Some(Res::Def(of))) =
            (self.res(a), self.res(prefix))
        else {
            return Static::Unknown;
        };
        let (attribute, mut of) = (attribute.uninstantiated(), of.clone());
        if let Def::Decl(k) = &mut of
            && k.instance.is_none()
            && let Some(l) = self.inst.as_ref().and_then(|i| i.lift(k))
        {
            *k = l;
        }
        attribute_value_query(self.db, self.project, attribute, of, self.literal)
    }

    /// The class of the actual that the header of its package or subprogram
    /// gives the generic constant `d`, whose subtype has the class `have`: a
    /// locally static one makes it locally static (LRM 9.4.2 c), and it is a
    /// generic constant otherwise (LRM 9.4.3 c).
    pub(super) fn mapped_value(&mut self, d: DeclId, have: Static) -> Static {
        let actual = self.header_actual(d);
        if have != Static::Local {
            return have.min(Static::Global);
        }
        match actual {
            None => Static::Unknown,
            Some(None) => Static::Global,
            Some(Some(x)) => self.header_class(x),
        }
    }

    /// The class of the actual `x` in the generic map of a header, whose
    /// expressions typing leaves open. One with an operator is as static as its
    /// operands unless these are locally static, as the operator need not be.
    fn header_class(&mut self, x: ExprId) -> Static {
        let operands = match *self.src.expr(x) {
            Expr::Paren(x) => return self.header_class(x),
            Expr::Name(_) | Expr::Selected { .. } => {
                let k = self.res_decl(x);
                return k.map_or(Static::Unknown, |k| self.decl(&k).value);
            }
            Expr::Unary { operand, .. } => [operand, operand],
            Expr::Binary { lhs, rhs, .. } => [lhs, rhs],
            _ => return self.expr(x),
        };
        match operands.map(|x| self.header_class(x)).into_iter().min() {
            Some(Static::Local) | None => Static::Unknown,
            Some(s) => s,
        }
    }

    /// The actual of the generic `d` in the generic map of the header that
    /// declares it, the inner None where it has none; the outer None where
    /// that is not known, as for one with an actual for each element.
    fn header_actual(&self, d: DeclId) -> Option<Option<ExprId>> {
        let list = self.tree.region_of_decl(d);
        let map = self.header_map(list).or_else(|| {
            let around = self.tree.region(list).parent?;
            self.header_map(around)
        })?;
        let i = self
            .tree
            .region(list)
            .entries
            .iter()
            .filter(|e| matches!(e.kind, EntryKind::Decl(_)))
            .position(|e| e.kind == EntryKind::Decl(d))?;
        let named = |f| ty::named_formal(|e| self.src.expr(e), |e| self.res(e), f);
        if ty::unknown_formal(named, &map) {
            return None;
        }
        match ty::association(named, &map, i, self.table.key(d)?) {
            Associated::Whole(HirActual::Expr(x)) => Some(Some(*x)),
            Associated::Whole(HirActual::Open) | Associated::Default => Some(None),
            Associated::Whole(_) | Associated::Parts => None,
        }
    }

    /// The generic map aspect of the header that owns `region`.
    fn header_map(&self, region: hir::RegionId) -> Option<Vec<Assoc>> {
        if !self.tree.has_generic_map(region) {
            return None;
        }
        if let super::Src::Unit(e) = &self.src
            && let Some(RegionData::GenericMap(map)) = e.regions.get(region.0 as usize)
        {
            return Some(map.clone());
        }
        let owner = self
            .tree
            .decls
            .iter()
            .position(|d| d.region == Some(region))?;
        match self.src.decl(DeclId(owner as u32)) {
            DeclData::Package { generic_map, .. } | DeclData::Subprogram { generic_map, .. } => {
                generic_map.clone()
            }
            _ => None,
        }
    }
}
