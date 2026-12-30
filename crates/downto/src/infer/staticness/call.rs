//! Which index expressions and discrete ranges are static where a call can
//! elaborate what they name (LRM 1076-2008 8.1, 9.4, 14.6).
//!
//! The answer is static, not static or not known, and the last is what is left
//! when neither of the others is shown:
//!
//! - A locally static expression is static wherever it is (LRM 9.4.2).
//! - Any other is not static only where the text says so of a part of it that
//!   [`Statics::evidence`] finds, each kind of which has its clause there.
//! - It is static where each part of it is one that the walk knows and the text
//!   says nothing against (LRM 9.4.3).
//!
//! In an expression that no call elaborates, the rules of [`super`] decide.
//!
//! These leave two values open that decide whether an expression is locally
//! static: that of a user-defined attribute, which its specification gives (LRM
//! 9.4.2 h), and that of a generic constant of a package whose header maps it
//! (LRM 9.4.2 c, 4.9). [`Reading::Followed`] follows both. The generics of a
//! package instance have their classes where the instance is known. Where it is
//! not, [`Reading::Shared`] tells what no instance makes locally static.
use super::super::model::{Fact, Via};
use super::instance;
use super::{Reading, Stat, Static, stat_all_children};
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual as HirActual, Assoc, BodyId, BodyKey, DeclData, DeclId, DeclKind, EntryKind, Expr,
    ExprId, ListKind, Literal, Owner, Purity, RegionData,
};
use crate::index::{FileAstId, UnitKind};
use crate::resolve::{Arena, Container, DeclKey, Def, Instance, Res};
use crate::ty::{self, AliasTy, Associated, DeclTy, Overload, Ty};
use std::sync::Arc;

/// What the text says of an expression that is not locally static. The order
/// is that of combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Evidence {
    /// Each part is one that the text allows in a static expression.
    Static,
    Unknown,
    /// A part is one that it does not allow.
    NotStatic,
}

/// Whether an expression or subtype is locally static.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Local {
    Yes,
    Unknown,
    No,
}

/// What a declaration tells of the expressions that name it.
enum Formed {
    Known(Evidence),
    /// That of the expression that forms it, at most the second one.
    By(Parts, Evidence),
}

/// The parts of an expression: what is known of them at once, and the
/// declarations that tell the rest, each with whether it `decides` or can at
/// most leave the whole unknown.
struct Parts {
    known: Evidence,
    named: Vec<(DeclKey, bool)>,
}

impl Parts {
    fn told(evidence: Evidence, decides: bool) -> Evidence {
        match decides {
            true => evidence,
            false => evidence.min(Evidence::Unknown),
        }
    }

    fn note(&mut self, evidence: Evidence, decides: bool) {
        self.known = self.known.max(Self::told(evidence, decides));
    }

    /// The evidence of the whole, where `of` gives that of a declaration.
    fn whole(&self, mut of: impl FnMut(&DeclKey) -> Evidence) -> Evidence {
        let named = self.named.iter().map(|(k, d)| Self::told(of(k), *d));
        named.fold(self.known, Evidence::max)
    }
}

/// Tells whether the indexes and ranges of names in one arena are static.
pub(crate) struct Statics<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    /// The package instance the arena is of, where that is known.
    site: Option<Arc<Instance>>,
    plain: Stat<'a>,
    /// Whether instances of a generic package or subprogram share the arena,
    /// and what tells that of a body.
    shared: Option<bool>,
    is_generic: fn(&dyn Db, Project, BodyId) -> bool,
    /// What each declaration tells of the expressions that name it.
    told: FastMap<DeclKey, Evidence>,
    /// The classifiers that follow attributes and header maps, by arena and
    /// the package instance it is seen in. None where nothing is known of that.
    followed: FastMap<(Arena, Option<Container>), Option<Stat<'a>>>,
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
            shared: None,
            is_generic,
            told: FastMap::default(),
            followed: FastMap::default(),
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
        if !self.plain.dynamic {
            return Some(plain != Static::None);
        }
        let shared = self.is_shared();
        let at = (self.arena, None);
        let followed = self.follow(&at).map(class);
        let local = is_local(followed, shared);
        if local == Local::Yes {
            return Some(true);
        }
        match self.evidence(e) {
            Evidence::NotStatic => (local == Local::No).then_some(false),
            Evidence::Unknown => None,
            // Nothing in it is of the call, so its class decides, where that
            // is the same with what typing leaves open.
            Evidence::Static => match (followed?, plain) {
                (Static::None, Static::None) => Some(false),
                (Static::None, _) | (Static::Unknown, Static::None) => None,
                _ => Some(true),
            },
        }
    }

    /// The classifier of an arena, seen in the package instance that `at` gives
    /// or else in that of this arena.
    fn follow(&mut self, at: &(Arena, Option<Container>)) -> Option<&mut Stat<'a>> {
        if !self.followed.contains_key(at) {
            let mut s = Stat::lazy(self.db, self.project, at.0);
            s.literal = match self.is_shared() {
                true => Reading::Shared,
                false => Reading::Followed,
            };
            let site = self.site.as_ref().map(|i| i.container.clone());
            let mut known = true;
            if let Some(c) = at.1.clone().or(site) {
                let i = instance::instance_static(self.db, self.project, c);
                known = i.is_followed();
                s.inst = Some(i);
            }
            self.followed.insert(at.clone(), known.then_some(s));
        }
        self.followed.get_mut(at)?.as_mut()
    }

    /// What the text says of `e`, an expression or discrete range of this arena
    /// that is not locally static.
    fn evidence(&mut self, e: ExprId) -> Evidence {
        let parts = self.parts(&(self.arena, None), e);
        for (k, _) in &parts.named {
            self.tell(k);
        }
        parts.whole(|k| self.told.get(k).copied().unwrap_or(Evidence::Unknown))
    }

    /// Fill `told` for `k` and what forms it, with a stack of its own, as
    /// subtypes and aliases can form a chain of any length.
    fn tell(&mut self, k: &DeclKey) {
        let mut seen: FastSet<DeclKey> = std::iter::once(k.clone()).collect();
        let mut todo = vec![(k.clone(), None)];
        while let Some((k, formed)) = todo.pop() {
            if let Some(formed) = formed {
                // One on a cycle, which is an error, has none yet.
                let of = |k: &DeclKey| self.told.get(k).copied().unwrap_or(Evidence::Unknown);
                let s = match &formed {
                    Formed::Known(s) => *s,
                    Formed::By(parts, most) => parts.whole(of).min(*most),
                };
                self.told.insert(k, s);
                continue;
            }
            if self.told.contains_key(&k) {
                continue;
            }
            let formed = self.formed(&k);
            let mut next = Vec::new();
            if let Formed::By(parts, _) = &formed {
                for (k, _) in &parts.named {
                    if !self.told.contains_key(k) && seen.insert(k.clone()) {
                        next.push((k.clone(), None));
                    }
                }
            }
            todo.push((k, Some(formed)));
            todo.extend(next);
        }
    }

    /// What the declaration `k` tells of an expression that names it.
    fn formed(&mut self, k: &DeclKey) -> Formed {
        self.db.note_steps("static name", 1);
        use Evidence::{NotStatic, Unknown};
        let known = Formed::Known;
        let Some(kind) = kind_of(self.db, k) else {
            return known(Unknown);
        };
        // An impure function is none of the primaries of LRM 9.4.3 i.
        if let DeclKind::Subprogram {
            purity: Some(Purity::Impure),
            ..
        } = kind
        {
            return known(NotStatic);
        }
        // Its actual can be a pure one.
        if let DeclKind::InterfaceSubprogram { impure: true, .. } = kind {
            return known(Unknown);
        }
        let parameter = matches!(
            kind,
            DeclKind::InterfaceObject {
                list: ListKind::Parameter,
                ..
            }
        );
        // What no call elaborates is static or not by its class, which the
        // rules of typing give.
        if !parameter && !is_dynamic(self.db, k) {
            return known(Evidence::Static);
        }
        let base = k.uninstantiated();
        let at = (base.arena, k.instance.as_ref().map(|i| i.container.clone()));
        match kind {
            // A primary that denotes an object or a function that a call
            // elaborates is not globally static (LRM 9.4.3): the execution of a
            // call elaborates its parameters and the declarative part of its
            // body, and that of a loop its parameter (LRM 14.6 a, b).
            DeclKind::Constant { .. }
            | DeclKind::Variable { .. }
            | DeclKind::File
            | DeclKind::LoopParameter
            | DeclKind::Subprogram { function: true, .. }
            | DeclKind::InterfaceObject {
                list: ListKind::Parameter,
                ..
            } => known(NotStatic),
            // So is a generic of a package that a declarative part of the call
            // has, by a header with a generic map or by an instance (LRM 4.9).
            // One of a subprogram is its actual, which is not followed.
            DeclKind::InterfaceObject { .. } => {
                let mapped = self.follow(&at).is_some_and(|s| {
                    let d = s.table.find(&base);
                    d.is_some_and(|d| s.mapped(d))
                });
                known(match k.instance.is_some() || mapped {
                    true => NotStatic,
                    false => Unknown,
                })
            }
            DeclKind::EnumLiteral | DeclKind::PhysicalUnit { .. } => known(Evidence::Static),
            // An alias of an object is what it names (LRM 9.4.3 f). A subtype
            // is as static as its constraint (LRM 9.4.3), but where that is
            // locally static, the text does not say whether it is globally
            // static too with a primary that a call elaborates.
            DeclKind::Alias { .. } | DeclKind::Subtype => {
                let most = match self.is_local_type(k) {
                    Local::No => NotStatic,
                    _ => Unknown,
                };
                let data = self.follow(&at).and_then(|s| {
                    let d = s.table.find(&base)?;
                    Some(s.src.decl(d).clone())
                });
                match data {
                    Some(DeclData::Subtype(x)) => Formed::By(self.parts(&at, x), most),
                    Some(DeclData::Alias { target, .. }) => {
                        match ty::decl_type(self.db, self.project, k) {
                            DeclTy::Alias(AliasTy::Object(_)) => {
                                Formed::By(self.parts(&at, target), NotStatic)
                            }
                            DeclTy::Alias(AliasTy::Type { .. }) => {
                                Formed::By(self.parts(&at, target), most)
                            }
                            _ => known(Unknown),
                        }
                    }
                    _ => known(Unknown),
                }
            }
            DeclKind::Type(_) if self.is_local_type(k) == Local::Yes => known(Evidence::Static),
            _ => known(Unknown),
        }
    }

    /// Whether the type or subtype `k` is locally static, seen from here.
    fn is_local_type(&mut self, k: &DeclKey) -> Local {
        let shared = self.is_shared();
        let class = self.follow(&(self.arena, None)).map(|s| s.decl(k).subtype);
        is_local(class, shared)
    }

    /// The parts of `root`, an expression, discrete range or subtype indication
    /// of the arena that `at` gives.
    fn parts(&mut self, at: &(Arena, Option<Container>), root: ExprId) -> Parts {
        let shared = self.is_shared();
        let db = self.db;
        let mut out = Parts {
            known: Evidence::Static,
            named: Vec::new(),
        };
        let Some(s) = self.follow(at) else {
            out.known = Evidence::Unknown;
            return out;
        };
        let mut todo = vec![(root, true)];
        while let Some((e, mut decides)) = todo.pop() {
            db.note_steps("static name", 1);
            let expr = s.src.expr(e).clone();
            // Whether typing tells what a name or an operator denotes is asked
            // of those alone.
            let via = match &expr {
                Expr::Name(_)
                | Expr::Selected { .. }
                | Expr::Apply { .. }
                | Expr::Unary { .. }
                | Expr::Binary { .. } => match s.fact(e) {
                    Fact::Typed(t) => Some(t.via.clone()),
                    _ => None,
                },
                _ => None,
            };
            // A locally static primary is a globally static one unless it
            // denotes an object or a function that a call elaborates (LRM 9.4.3
            // b), which these do not.
            let primary = match &expr {
                Expr::Paren(_) | Expr::Qualified { .. } | Expr::Aggregate(_) => true,
                Expr::Attribute { .. } => true,
                Expr::Apply { prefix, .. } => {
                    matches!(s.src.expr(*prefix), Expr::Attribute { .. })
                        || match &via {
                            Some(Via::Conversion) => true,
                            Some(Via::Overload(Overload::Decl(k))) => !is_dynamic(db, k),
                            Some(Via::Overload(Overload::Implicit(ty, _))) => !is_of_a_call(db, ty),
                            _ => false,
                        }
                }
                _ => false,
            };
            if primary {
                match is_local(Some(s.expr(e)), shared) {
                    Local::Yes => continue,
                    Local::Unknown => decides = false,
                    Local::No => {}
                }
            }
            match expr {
                // LRM 9.4.2 a, 9.4.3 a.
                Expr::Literal(Literal::Error) => out.note(Evidence::Unknown, decides),
                Expr::Literal(_) | Expr::Physical { .. } => {}
                Expr::Paren(x) => todo.push((x, decides)),
                // An operator has to denote a pure function, wherever that is
                // declared. It is no primary, so the rest is of its operands
                // (LRM 9.4.3).
                Expr::Unary { operand, .. } => {
                    out.note(operator(db, via), decides);
                    todo.push((operand, decides));
                }
                Expr::Binary { lhs, rhs, .. } => {
                    out.note(operator(db, via), decides);
                    todo.extend([(lhs, decides), (rhs, decides)]);
                }
                // An access value designates a variable, which is none of the
                // primaries of LRM 9.4.3.
                Expr::Selected { all: true, .. } => out.note(Evidence::NotStatic, decides),
                Expr::Name(_) | Expr::Selected { .. } => match via {
                    Some(Via::Overload(Overload::Implicit(..))) => {}
                    Some(Via::Overload(Overload::Decl(k))) => out.named.push((k, decides)),
                    // An element is one of the object (LRM 9.4.3 s).
                    Some(Via::Element(_)) => {
                        if let Expr::Selected { prefix, .. } = expr {
                            todo.push((prefix, decides));
                        }
                    }
                    _ => match s.res_decl(e) {
                        Some(k) => out.named.push((k, decides)),
                        None => out.note(Evidence::Unknown, decides),
                    },
                },
                Expr::Apply { prefix, args } => {
                    match via {
                        // LRM 9.4.3 i. That of a type is declared with it.
                        Some(Via::Overload(Overload::Implicit(ty, _))) => {
                            if is_of_a_call(db, &ty) {
                                out.note(Evidence::Unknown, decides);
                            }
                        }
                        Some(Via::Overload(Overload::Decl(k))) => out.named.push((k, decides)),
                        // LRM 9.4.3 l, o, s.
                        Some(Via::Conversion | Via::Index | Via::Slice) => {
                            todo.push((prefix, decides));
                        }
                        _ if primary => todo.push((prefix, decides)),
                        _ => out.note(Evidence::Unknown, decides),
                    }
                    for a in &args {
                        match super::actual(&a.actual) {
                            Some(x) => todo.push((x, decides)),
                            None => out.note(Evidence::Unknown, decides),
                        }
                    }
                }
                // LRM 9.4.3 n.
                Expr::Qualified { mark, operand } => {
                    // The parentheses are those of the qualified expression.
                    let operand = match s.src.expr(operand) {
                        Expr::Paren(x) => *x,
                        _ => operand,
                    };
                    todo.extend([(mark, decides), (operand, decides)]);
                }
                // LRM 9.4.3 g, h. The choices that typing leaves alone are the
                // names of record elements.
                Expr::Aggregate(list) => {
                    for a in &list {
                        todo.push((a.value, decides));
                        for c in a.choices.iter().flatten() {
                            if let hir::Choice::Expr(x) = c
                                && !matches!(s.fact(*x), Fact::None)
                            {
                                todo.push((*x, decides));
                            }
                        }
                    }
                }
                Expr::Range { left, right, .. } => {
                    todo.extend([(left, decides), (right, decides)]);
                }
                Expr::Subtype(si) => {
                    todo.push((si.mark, decides));
                    let mut bounds = Vec::new();
                    if let Some(c) = &si.constraint {
                        super::constraint_exprs(c, &mut bounds);
                    }
                    todo.extend(bounds.into_iter().map(|x| (x, decides)));
                }
                Expr::Attribute { prefix, .. } => {
                    s.attribute_parts(e, prefix, decides, &mut todo, &mut out);
                }
                Expr::External { .. } | Expr::Allocator(_) | Expr::Missing => {
                    out.note(Evidence::Unknown, decides);
                }
            }
        }
        out
    }
}

/// What the operator that typing resolved to `via` tells.
fn operator(db: &dyn Db, via: Option<Via>) -> Evidence {
    match via {
        Some(Via::Overload(Overload::Implicit(..))) => Evidence::Static,
        Some(Via::Overload(Overload::Decl(k))) => match kind_of(db, &k) {
            Some(DeclKind::Subprogram { purity, .. }) => match purity {
                Some(Purity::Impure) => Evidence::NotStatic,
                _ => Evidence::Static,
            },
            // The actual of a pure one is pure (LRM 6.5.4).
            Some(DeclKind::InterfaceSubprogram { impure: false, .. }) => Evidence::Static,
            _ => Evidence::Unknown,
        },
        _ => Evidence::Unknown,
    }
}

/// Whether a call elaborates the declaration of the type `ty`.
fn is_of_a_call(db: &dyn Db, ty: &Ty) -> bool {
    matches!(ty, Ty::Decl(k) if is_dynamic(db, k))
}

/// Whether an expression or subtype of class `class` is locally static, where
/// `shared` tells whether that is the class an instance can give it.
fn is_local(class: Option<Static>, shared: bool) -> Local {
    match class {
        Some(Static::Local) if !shared => Local::Yes,
        Some(Static::Local | Static::Unknown) | None => Local::Unknown,
        Some(Static::None | Static::Global) => Local::No,
    }
}

pub(super) fn kind_of(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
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
    /// Add to `todo` and `out` what tells whether the attribute `a` with the
    /// prefix `prefix` is static, which is not known to be locally static.
    fn attribute_parts(
        &mut self,
        a: ExprId,
        prefix: ExprId,
        decides: bool,
        todo: &mut Vec<(ExprId, bool)>,
        out: &mut Parts,
    ) {
        let predefined = matches!(self.res(a), Some(Res::PredefinedAttribute));
        if let Expr::Attribute {
            designator: Some(d),
            ..
        } = self.src.expr(a)
            && predefined
            && super::SIGNAL_ATTRIBUTES.contains(&d.as_str())
        {
            // LRM 9.4.3 k and l leave these out, and one that is a signal is
            // none of the primaries.
            return out.note(Evidence::NotStatic, decides);
        }
        // The object or subtype at the root of the prefix. The indexes on the
        // way to it need not decide the value.
        let mut root = prefix;
        while let Some(x) = self.whole(root).or_else(|| match self.src.expr(root) {
            Expr::Attribute { prefix, .. } => Some(*prefix),
            _ => None,
        }) {
            let mut inner = Vec::new();
            stat_all_children(&self.src, root, &mut inner);
            todo.extend(inner.into_iter().filter(|c| *c != x).map(|c| (c, false)));
            root = x;
        }
        let Some(k) = self.res_decl(root) else {
            return todo.push((root, false));
        };
        if !predefined {
            // It is as static as the expression of its specification (LRM 9.4.3
            // m), which is of the call where the named entity is.
            if is_dynamic(self.db, &k) || self.expr(a) == Static::None {
                out.note(Evidence::Unknown, decides);
            }
        } else if !is_type(self, &k) {
            // The value is of the call that elaborates the object (LRM 14.6),
            // so a name with it is of that call too. An attribute of a subtype
            // denotes no object (LRM 9.4.3 k).
            out.named.push((k, decides));
        }
    }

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
