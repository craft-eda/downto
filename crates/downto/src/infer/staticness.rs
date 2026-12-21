//! Static expressions (LRM 1076-2008 9.4): which expressions, ranges and
//! subtypes are locally static, globally static or not static, by the
//! rules of the language and independently of whether evaluation can
//! compute a value.
//!
//! [`arena_static`] classifies every expression and every declaration of an
//! arena: for a declaration the class of its name as a primary (a constant,
//! a generic, an alias, a literal) and the class of its subtype. It reads
//! the facts expression typing committed and name resolution, and reads
//! other arenas only through their own classification, so an edit inside a
//! body reclassifies that body alone. Where typing deferred an expression,
//! or a rule depends on something this stage does not follow (an instance's
//! actuals, a user-defined attribute's specification, an external name),
//! the class is [`Static::Unknown`], which no rule ever reports.
//!
//! Static evaluation reads [`arena_static`] to tell a locally static
//! constant from a globally static one, so the two stages agree by
//! construction; a test checks that evaluation computes no value for a
//! constant whose name this classification calls not static.
use super::engine::Src;
use super::model::{Fact, Via};
use super::stmt::{Tree, arena_tree, kind_of};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, BodyId, BodyKey, Constraint, DeclData, DeclId, DeclKind, Expr, ExprId, Index, ListKind,
    Literal, Purity, TypeDef as HirTypeDef,
};
use crate::index::FileAstId;
use crate::resolve::{Arena, DeclKey, Def, Res, Site};
use crate::ty::{self, DeclTy, Lang, Overload, Ty};
use std::collections::HashMap;
use std::sync::Arc;

/// The static class of an expression, range or subtype. The order is that
/// of combination: an expression is as static as its least static part,
/// and a part that is not static makes it not static even where another
/// part is unknown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Static {
    /// Not static (LRM 9.4).
    None,
    /// Not decided here: typing deferred it, or a rule depends on what
    /// this stage does not follow. Never the reason for a diagnostic.
    #[default]
    Unknown,
    /// Globally but not locally static (LRM 9.4.3).
    Global,
    /// Locally static (LRM 9.4.2).
    Local,
}

impl Static {
    pub fn word(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Unknown => "unknown",
            Self::Global => "global",
            Self::Local => "local",
        }
    }
}

/// The static class of a declaration: of its name as a primary, and of its
/// subtype or, for a type or subtype declaration, of the subtype it
/// declares.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct DeclStatic {
    pub value: Static,
    pub subtype: Static,
}

/// The static classes of every expression and declaration of an arena.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ArenaStatic {
    pub exprs: Vec<Static>,
    pub decls: Vec<DeclStatic>,
}

/// Classify the expressions and declarations of an arena.
pub fn arena_static(db: &dyn Db, project: Project, arena: Arena) -> Arc<ArenaStatic> {
    let (file, ast, key) = super::split(arena);
    arena_static_query(db, project, file, ast, key)
}

#[salsa::tracked(returns(clone), cycle_result = arena_static_cycle)]
pub fn arena_static_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<ArenaStatic> {
    db.note_execution("arena_static");
    let arena = super::join(file, unit_ast, key);
    let inferred = super::infer_arena(db, project, arena);
    let res = resolution(db, project, arena);
    let src = source(db, arena);
    let mut s = Stat::new(db, project, arena, &src, &inferred.facts, &res);
    let exprs = (0..src.len()).map(|i| s.expr(ExprId(i as u32))).collect();
    let decls = (0..s.tree.decls.len())
        .map(|i| s.own(DeclId(i as u32)))
        .collect();
    Arc::new(ArenaStatic { exprs, decls })
}

fn arena_static_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _file: SourceFile,
    _unit_ast: FileAstId,
    _key: Option<BodyKey>,
) -> Arc<ArenaStatic> {
    Arc::default()
}

/// The resolution of each name expression of an arena, narrowed by
/// profile, as expression typing reads it.
pub(super) fn resolution(db: &dyn Db, project: Project, arena: Arena) -> HashMap<ExprId, Res> {
    let resolved = ty::narrowed(db, project, arena);
    let mut res = HashMap::new();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == arena
        {
            res.entry(*e).or_insert_with(|| u.res.clone());
        }
    }
    res
}

pub(super) fn source(db: &dyn Db, arena: Arena) -> Src {
    match arena {
        Arena::Unit(u) => Src::Unit(hir::decl_exprs(db, u)),
        Arena::Body(b) => Src::Body(hir::body(db, b)),
    }
}

#[derive(Clone, Copy)]
enum Slot {
    Todo,
    Busy,
    Done(DeclStatic),
}

/// The predefined attributes that read a signal's history or drivers:
/// never static (LRM 9.4.2 g, 9.4.3 l).
const SIGNAL_ATTRIBUTES: &[&str] = &[
    "event",
    "active",
    "last_event",
    "last_active",
    "last_value",
    "driving",
    "driving_value",
    "stable",
    "quiet",
    "delayed",
    "transaction",
];

/// The IEEE packages whose operations count as implicitly defined ones for
/// local staticness (LRM 9.4.2 e).
const STATIC_PACKAGES: &[&str] = &[
    "std_logic_1164",
    "numeric_bit",
    "numeric_std",
    "numeric_bit_unsigned",
    "numeric_std_unsigned",
];

/// The classifier of one arena, on the facts of its expression typing.
pub(super) struct Stat<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    src: &'a Src,
    facts: &'a [Fact],
    res: &'a HashMap<ExprId, Res>,
    tree: Tree,
    table: Arc<crate::resolve::Table>,
    time: Option<Ty>,
    exprs: Vec<Option<Static>>,
    decls: Vec<Slot>,
    /// Whether the arena is elaborated dynamically: a subprogram body,
    /// whose declarations are elaborated at each call (LRM 14.6).
    dynamic: bool,
    depth: u32,
}

impl<'a> Stat<'a> {
    pub(super) fn new(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        src: &'a Src,
        facts: &'a [Fact],
        res: &'a HashMap<ExprId, Res>,
    ) -> Self {
        let tree = arena_tree(db, arena);
        let n = tree.decls.len();
        let (file, ast, key) = super::split(arena);
        let lang = ty::lang_items(db, project);
        Self {
            db,
            project,
            arena,
            src,
            facts,
            res,
            tree,
            table: crate::resolve::table_query(db, file, ast, key),
            time: lang.key(Lang::Time).map(|k| Ty::Decl(k.clone())),
            exprs: vec![None; src.len()],
            decls: vec![Slot::Todo; n],
            dynamic: dynamic(db, arena),
            depth: 0,
        }
    }

    fn fact(&self, e: ExprId) -> &Fact {
        static NONE: Fact = Fact::None;
        self.facts.get(e.0 as usize).unwrap_or(&NONE)
    }

    /// The static class of expression `e` of this arena.
    pub(super) fn expr(&mut self, e: ExprId) -> Static {
        if let Some(Some(s)) = self.exprs.get(e.0 as usize) {
            return *s;
        }
        if self.depth > 200 {
            return Static::Unknown;
        }
        self.depth += 1;
        let s = self.compute(e);
        self.depth -= 1;
        if let Some(slot) = self.exprs.get_mut(e.0 as usize) {
            *slot = Some(s);
        }
        s
    }

    fn all(&mut self, list: impl IntoIterator<Item = ExprId>, start: Static) -> Static {
        let mut s = start;
        for x in list {
            s = s.min(self.expr(x));
            if s == Static::None {
                break;
            }
        }
        s
    }

    fn compute(&mut self, e: ExprId) -> Static {
        if matches!(self.fact(e), Fact::Deferred(_) | Fact::Error) {
            return Static::Unknown;
        }
        let via = match self.fact(e) {
            Fact::Typed(t) => Some(t.via.clone()),
            _ => None,
        };
        match self.src.expr(e).clone() {
            Expr::Missing | Expr::Literal(Literal::Error) => Static::Unknown,
            // A literal other than of type TIME (LRM 9.4.2 a, 9.4.3 a).
            Expr::Literal(Literal::Char(_)) => match via {
                Some(Via::Overload(ov)) => self.call(&ov),
                _ => Static::Unknown,
            },
            Expr::Literal(_) => Static::Local,
            Expr::Physical { .. } => self.physical(e),
            Expr::Name(_) => self.name(e, via),
            Expr::Selected { prefix, all, .. } => {
                if all {
                    // The object an access value designates.
                    return Static::None;
                }
                match via {
                    // A selected name of a record element (LRM 9.4.2 p,
                    // 9.4.3 s).
                    Some(Via::Element(_)) => self.expr(prefix),
                    _ => self.name(e, via),
                }
            }
            Expr::Attribute { .. } => self.attribute(e, &[]),
            Expr::Apply { prefix, args } => {
                if let Expr::Attribute { .. } = self.src.expr(prefix) {
                    let params: Vec<ExprId> =
                        args.iter().filter_map(|a| actual(&a.actual)).collect();
                    let s = self.attribute(prefix, &params);
                    // 'VALUE of TIME, whose result is of type TIME, is not
                    // locally static (LRM 9.4.2 g).
                    if let Expr::Attribute {
                        designator: Some(n),
                        ..
                    } = self.src.expr(prefix)
                        && n.as_str() == "value"
                        && let Fact::Typed(t) = self.fact(e)
                        && Some(&t.ty) == self.time.as_ref()
                    {
                        return s.min(Static::Global);
                    }
                    return s;
                }
                let params: Vec<ExprId> = args.iter().filter_map(|a| actual(&a.actual)).collect();
                match via {
                    Some(Via::Overload(ov)) => {
                        if self.method(prefix) {
                            return Static::None;
                        }
                        let s = self.call(&ov);
                        self.all(params, s)
                    }
                    // An indexed name or slice of a static primary (LRM
                    // 9.4.2 n, o; 9.4.3 s).
                    Some(Via::Index | Via::Slice) => {
                        let s = self.expr(prefix);
                        self.all(params, s)
                    }
                    // A type conversion (LRM 9.4.2 j, 9.4.3 o).
                    Some(Via::Conversion) => {
                        let s = self.mark(prefix);
                        self.all(params, s)
                    }
                    _ => Static::Unknown,
                }
            }
            Expr::External { .. } => Static::Unknown,
            // A qualified expression (LRM 9.4.2 i, 9.4.3 n).
            Expr::Qualified { mark, operand } => {
                let s = self.mark(mark);
                self.all([operand], s)
            }
            // An allocator is at best globally static (LRM 9.4.3 p, q).
            Expr::Allocator(x) => {
                let s = match self.src.expr(x) {
                    Expr::Qualified { .. } => self.expr(x),
                    _ => self.subtype(x),
                };
                s.min(Static::Global)
            }
            // Aggregates (LRM 9.4.2 l, m; 9.4.3 g, h).
            Expr::Aggregate(list) => {
                let mut parts = Vec::new();
                for a in &list {
                    parts.push(a.value);
                    for c in a.choices.iter().flatten() {
                        if let crate::hir::Choice::Expr(x) = c
                            && !matches!(self.fact(*x), Fact::None)
                        {
                            parts.push(*x);
                        }
                    }
                }
                self.all(parts, Static::Local)
            }
            Expr::Paren(x) => self.expr(x),
            Expr::Unary { operand, .. } => self.operator(via, &[operand]),
            Expr::Binary { lhs, rhs, .. } => self.operator(via, &[lhs, rhs]),
            // A range of the second form (LRM 9.4.2, 9.4.3).
            Expr::Range { left, right, .. } => self.all([left, right], Static::Local),
            Expr::Subtype(_) => self.subtype(e),
        }
    }

    /// A physical literal: of type TIME globally static, of another type
    /// locally static (LRM 9.4.2 a, 9.4.3 a).
    fn physical(&self, e: ExprId) -> Static {
        match self.fact(e) {
            Fact::Typed(t) if Some(&t.ty) == self.time.as_ref() => Static::Global,
            Fact::Typed(_) => Static::Local,
            _ => Static::Unknown,
        }
    }

    fn operator(&mut self, via: Option<Via>, operands: &[ExprId]) -> Static {
        match via {
            Some(Via::Overload(ov)) => {
                let s = self.call(&ov);
                self.all(operands.iter().copied(), s)
            }
            _ => Static::Unknown,
        }
    }

    /// Whether the applied name `prefix` is a method of a protected type,
    /// whose call reads the object it is selected from.
    fn method(&self, prefix: ExprId) -> bool {
        matches!(
            self.res.get(&prefix),
            Some(Res::Deferred(crate::resolve::Defer::Field))
        )
    }

    /// A call of a function or an operator, or an enumeration literal: an
    /// implicitly defined operation or one of the IEEE packages of LRM
    /// 9.4.2 e is locally static, a pure function globally static (LRM
    /// 9.4.3 i), an impure function not static.
    fn call(&mut self, ov: &Overload) -> Static {
        let k = match ov {
            Overload::Implicit(..) => return Static::Local,
            Overload::Decl(k) => k,
        };
        match kind_of(self.db, k) {
            Some(DeclKind::EnumLiteral) => Static::Local,
            Some(DeclKind::PhysicalUnit { .. }) => match ty::decl_type(self.db, self.project, k) {
                DeclTy::Unit(t) if Some(&t) == self.time.as_ref() => Static::Global,
                DeclTy::Unit(_) => Static::Local,
                _ => Static::Unknown,
            },
            Some(DeclKind::Subprogram {
                function: true,
                purity,
                ..
            }) => {
                if static_package(self.db, k) {
                    Static::Local
                } else if purity == Some(Purity::Impure) {
                    Static::None
                } else if dynamic(self.db, k.arena) || k.instance.is_some() {
                    // Declared in a subprogram, so elaborated dynamically
                    // (LRM 9.4.3, 14.6), or through an instance.
                    Static::Unknown
                } else {
                    Static::Global
                }
            }
            _ => Static::Unknown,
        }
    }

    /// A name: of an object, literal, unit or parameterless function call.
    fn name(&mut self, e: ExprId, via: Option<Via>) -> Static {
        if let Some(Via::Overload(ov)) = &via {
            if let Expr::Selected { .. } = self.src.expr(e)
                && self.method(e)
            {
                return Static::None;
            }
            return self.call(ov);
        }
        // A type mark as a discrete range: the range of its subtype (LRM
        // 9.4.2, 9.4.3).
        if let Some(Via::Range) = via {
            return self.mark(e);
        }
        match self.res.get(&e) {
            Some(Res::Def(Def::Decl(k))) => {
                let k = k.clone();
                self.decl(&k).value
            }
            _ => Static::Unknown,
        }
    }

    /// The static class of the subtype a type mark denotes.
    fn mark(&mut self, e: ExprId) -> Static {
        match self.res.get(&e) {
            Some(Res::Def(Def::Decl(k))) => {
                let k = k.clone();
                self.decl(&k).subtype
            }
            _ => Static::Unknown,
        }
    }

    /// A subtype indication, a type mark or a discrete range written as a
    /// subtype (LRM 9.4.2, 9.4.3).
    pub(super) fn subtype(&mut self, e: ExprId) -> Static {
        match self.src.expr(e).clone() {
            Expr::Name(_) | Expr::Selected { .. } => self.mark(e),
            Expr::Subtype(si) => {
                let s = self.mark(si.mark);
                match &si.constraint {
                    Some(c) => self.constraint(c, s),
                    None => s,
                }
            }
            Expr::Range { .. } => self.expr(e),
            Expr::Attribute { .. } => self.range_attribute(e),
            _ => Static::Unknown,
        }
    }

    fn constraint(&mut self, c: &Constraint, start: Static) -> Static {
        match c {
            Constraint::Range(r) => {
                let r = self.range(*r);
                start.min(r)
            }
            Constraint::Array { index, element } => {
                let mut s = start;
                for r in index.iter().flatten() {
                    s = s.min(self.range(*r));
                }
                match element {
                    Some(c) => self.constraint(c, s),
                    None => s,
                }
            }
            Constraint::Record(list) => {
                let mut s = start;
                for c in list.iter().filter_map(|(_, c)| c.as_ref()) {
                    s = self.constraint(c, s);
                }
                s
            }
        }
    }

    /// A range or discrete range: of the second form by its bounds, of the
    /// first form or a subtype by its prefix or subtype (LRM 9.4.2, 9.4.3).
    pub(super) fn range(&mut self, e: ExprId) -> Static {
        match self.src.expr(e) {
            Expr::Range { .. } => self.expr(e),
            Expr::Attribute { .. } => self.range_attribute(e),
            Expr::Apply { prefix, .. }
                if matches!(self.src.expr(*prefix), Expr::Attribute { .. }) =>
            {
                self.expr(e)
            }
            _ => self.subtype(e),
        }
    }

    /// `'RANGE` or `'REVERSE_RANGE` of a prefix, as a range.
    fn range_attribute(&mut self, e: ExprId) -> Static {
        self.attribute(e, &[])
    }

    /// A predefined attribute with its parameters (LRM 9.4.2 f to h, 9.4.3
    /// j to m).
    fn attribute(&mut self, a: ExprId, params: &[ExprId]) -> Static {
        let Expr::Attribute {
            prefix, designator, ..
        } = self.src.expr(a).clone()
        else {
            return Static::Unknown;
        };
        if !matches!(self.res.get(&a), Some(Res::PredefinedAttribute)) {
            // A user-defined attribute: its specification's value decides
            // (LRM 9.4.2 h, 9.4.3 m), which is not followed here.
            return Static::Unknown;
        }
        let Some(name) = designator else {
            return Static::Unknown;
        };
        let word = name.as_str();
        if SIGNAL_ATTRIBUTES.contains(&word) {
            return Static::None;
        }
        if matches!(word, "simple_name" | "instance_name" | "path_name") {
            return Static::Global;
        }
        let prefix_static = self.prefix(prefix);
        self.all(params.iter().copied(), prefix_static)
    }

    /// The prefix of a predefined attribute: a type mark by its subtype, an
    /// object name by the subtype of the object (LRM 9.4.2 f, g; 9.4.3 k).
    fn prefix(&mut self, p: ExprId) -> Static {
        let k = match (self.src.expr(p), self.res.get(&p)) {
            (Expr::Name(_) | Expr::Selected { .. }, Some(Res::Def(Def::Decl(k)))) => k.clone(),
            _ => return Static::Unknown,
        };
        match kind_of(self.db, &k) {
            Some(
                DeclKind::Type(_)
                | DeclKind::Subtype
                | DeclKind::Constant { .. }
                | DeclKind::Signal(_)
                | DeclKind::Variable { .. }
                | DeclKind::InterfaceObject { .. }
                | DeclKind::Alias { .. },
            ) => self.decl(&k).subtype,
            _ => Static::Unknown,
        }
    }

    /// The class of declaration `k`, of this arena or another.
    fn decl(&mut self, k: &DeclKey) -> DeclStatic {
        // A generic of an instance has the class of its actual (LRM 9.4.2
        // c), which is not followed here.
        if k.instance.is_some() {
            return DeclStatic::default();
        }
        if k.arena == self.arena {
            return match self.table.find(k) {
                Some(d) => self.own(d),
                None => DeclStatic::default(),
            };
        }
        let (file, ast, key) = super::split(k.arena);
        let Some(d) = crate::resolve::table_query(self.db, file, ast, key).find(k) else {
            return DeclStatic::default();
        };
        arena_static(self.db, self.project, k.arena)
            .decls
            .get(d.0 as usize)
            .copied()
            .unwrap_or_default()
    }

    /// The class of declaration `d` of this arena.
    pub(super) fn own(&mut self, d: DeclId) -> DeclStatic {
        let i = d.0 as usize;
        match self.decls.get(i) {
            Some(Slot::Done(s)) => return *s,
            Some(Slot::Busy) | None => return DeclStatic::default(),
            Some(Slot::Todo) => self.decls[i] = Slot::Busy,
        }
        let s = self.compute_decl(d);
        self.decls[i] = Slot::Done(s);
        s
    }

    fn compute_decl(&mut self, d: DeclId) -> DeclStatic {
        let decl = self.tree.decl(d).clone();
        let data = self.src.decl(d).clone();
        let object_subtype = |s: &mut Self| match &data {
            DeclData::Object { subtype, .. } | DeclData::File { subtype, .. } => {
                s.subtype(*subtype)
            }
            _ => Static::Unknown,
        };
        let unknown = Static::Unknown;
        match &decl.kind {
            // A constant explicitly declared (LRM 9.4.2 b, 9.4.3 e): locally
            // static with a locally static subtype and initial value,
            // otherwise globally static with a globally static subtype. A
            // deferred constant is at best globally static. A constant of
            // a subprogram is elaborated dynamically (LRM 14.6).
            DeclKind::Constant { deferred } => {
                let sub = object_subtype(self);
                let init = match &data {
                    DeclData::Object { init: Some(x), .. } if !deferred => self.expr(*x),
                    _ => Static::None,
                };
                let value = if sub == Static::Local && init == Static::Local {
                    Static::Local
                } else if sub >= Static::Global {
                    // An initial value of unknown class leaves open whether
                    // the constant is locally static.
                    if self.dynamic || init == Static::Unknown {
                        unknown
                    } else {
                        Static::Global
                    }
                } else {
                    sub
                };
                DeclStatic {
                    value,
                    subtype: sub,
                }
            }
            DeclKind::InterfaceObject { list, class, .. } => {
                let sub = object_subtype(self);
                let value =
                    if *list == ListKind::Generic && *class == crate::hir::ObjectClass::Constant {
                        // A generic constant (LRM 9.4.3 c).
                        if self.dynamic {
                            unknown
                        } else {
                            sub.min(Static::Global)
                        }
                    } else {
                        Static::None
                    };
                DeclStatic {
                    value,
                    subtype: sub,
                }
            }
            DeclKind::Signal(_) | DeclKind::Variable { .. } | DeclKind::File => DeclStatic {
                value: Static::None,
                subtype: object_subtype(self),
            },
            DeclKind::Guard | DeclKind::LoopParameter => DeclStatic {
                value: Static::None,
                subtype: unknown,
            },
            // A generate parameter (LRM 9.4.3 d).
            DeclKind::GenerateParameter => DeclStatic {
                value: Static::Global,
                subtype: unknown,
            },
            DeclKind::EnumLiteral => DeclStatic {
                value: Static::Local,
                subtype: Static::Local,
            },
            DeclKind::PhysicalUnit { .. } => {
                let key = self.table.key(d).cloned();
                let value = match key.map(|k| ty::decl_type(self.db, self.project, &k)) {
                    Some(DeclTy::Unit(t)) if Some(&t) == self.time.as_ref() => Static::Global,
                    Some(DeclTy::Unit(_)) => Static::Local,
                    _ => unknown,
                };
                DeclStatic {
                    value,
                    subtype: Static::Local,
                }
            }
            // An alias of an object: its aliased name, seen through its
            // subtype (LRM 9.4.2 d, 9.4.3 f).
            DeclKind::Alias { .. } => match &data {
                DeclData::Alias {
                    subtype, target, ..
                } => {
                    let object = self.table.key(d).is_some_and(|k| {
                        matches!(
                            ty::decl_type(self.db, self.project, k),
                            DeclTy::Alias(ty::AliasTy::Object(_))
                        )
                    });
                    if !object {
                        return DeclStatic::default();
                    }
                    let seen = match subtype {
                        Some(s) => self.subtype(*s),
                        None => Static::Local,
                    };
                    let target_value = self.expr(*target);
                    DeclStatic {
                        value: target_value.min(seen),
                        subtype: seen,
                    }
                }
                _ => DeclStatic::default(),
            },
            DeclKind::Subtype => DeclStatic {
                value: unknown,
                subtype: match &data {
                    DeclData::Subtype(e) => self.subtype(*e),
                    _ => unknown,
                },
            },
            DeclKind::Type(_) => DeclStatic {
                value: unknown,
                subtype: match &data {
                    DeclData::Type(def) => self.type_def(&decl, def),
                    _ => unknown,
                },
            },
            _ => DeclStatic::default(),
        }
    }

    /// The class of the subtype a type declaration declares: a scalar
    /// type by its range, an array type by its index ranges and element
    /// subtype, a record type by its element subtypes; access and file
    /// types are static subtypes (LRM 9.4.2, 9.4.3).
    fn type_def(&mut self, decl: &hir::Decl, def: &HirTypeDef) -> Static {
        match def {
            HirTypeDef::Enumeration => Static::Local,
            HirTypeDef::Range(e) | HirTypeDef::Physical(e) => self.range(*e),
            HirTypeDef::Array { indices, element } => {
                let mut s = self.subtype(*element);
                for i in indices {
                    let r = match i {
                        Index::Unbounded(m) => self.mark(*m),
                        Index::Constrained(r) => self.range(*r),
                    };
                    s = s.min(r);
                }
                s
            }
            HirTypeDef::Record => {
                let Some(r) = decl.region else {
                    return Static::Unknown;
                };
                let fields: Vec<DeclId> = self
                    .tree
                    .region(r)
                    .entries
                    .iter()
                    .filter_map(|x| match x.kind {
                        hir::EntryKind::Decl(f) => Some(f),
                        _ => None,
                    })
                    .collect();
                let mut s = Static::Local;
                for f in fields {
                    if let DeclData::Object { subtype, .. } = self.src.decl(f).clone() {
                        s = s.min(self.subtype(subtype));
                    }
                }
                s
            }
            HirTypeDef::Access(_) | HirTypeDef::File(_) => Static::Local,
            HirTypeDef::Protected => Static::None,
            _ => Static::Unknown,
        }
    }

    /// A short description of why `e` is not as static as `want`: the
    /// first primary along it that is less static, as `"limit is a
    /// variable"`.
    pub(super) fn why(&mut self, e: ExprId, want: Static) -> Option<String> {
        let mut at = e;
        for _ in 0..200 {
            let next = children(self.src, at)
                .into_iter()
                .find(|&c| self.expr(c) < want && self.expr(c) != Static::Unknown);
            match next {
                Some(c) => at = c,
                None => break,
            }
        }
        self.describe(at)
    }

    fn describe(&mut self, e: ExprId) -> Option<String> {
        let name = match self.src.expr(e) {
            Expr::Name(n) => n.clone(),
            Expr::Selected {
                suffix: Some(n), ..
            } => n.clone(),
            Expr::Apply { prefix, .. } => match self.src.expr(*prefix) {
                Expr::Name(n)
                | Expr::Selected {
                    suffix: Some(n), ..
                } => {
                    let n = n.clone();
                    return Some(match self.fact(e) {
                        Fact::Typed(t) if matches!(t.via, Via::Overload(_)) => {
                            format!("{n} is not a predefined or static IEEE function")
                        }
                        _ => format!("{n} is not static"),
                    });
                }
                _ => return None,
            },
            Expr::Physical { .. } => {
                return Some("a literal of type TIME is only globally static".into());
            }
            _ => return None,
        };
        if let Fact::Typed(t) = self.fact(e)
            && let Via::Overload(Overload::Decl(_)) = t.via
        {
            return Some(match self.expr(e) {
                Static::None => format!("{name} is an impure function"),
                _ => format!("{name} is not a predefined or static IEEE function"),
            });
        }
        let Some(Res::Def(Def::Decl(k))) = self.res.get(&e).cloned() else {
            return None;
        };
        let what = match kind_of(self.db, &k)? {
            DeclKind::Constant { deferred: true } => "a deferred constant",
            DeclKind::Constant { .. } => "a constant that is not locally static",
            DeclKind::Signal(_) => "a signal",
            DeclKind::Variable { .. } => "a variable",
            DeclKind::File => "a file",
            DeclKind::LoopParameter => "a loop parameter",
            DeclKind::GenerateParameter => "a generate parameter",
            DeclKind::Guard => "the signal GUARD",
            DeclKind::InterfaceObject { list, .. } => match list {
                ListKind::Generic => "a generic",
                ListKind::Port => "a port",
                _ => "a parameter",
            },
            DeclKind::Alias { .. } => "an alias of a name that is not static",
            DeclKind::PhysicalUnit { .. } => "a unit of type TIME, only globally static",
            _ => return None,
        };
        Some(format!("{name} is {what}"))
    }
}

/// The value expression of an actual.
fn actual(a: &crate::hir::Actual) -> Option<ExprId> {
    match a {
        crate::hir::Actual::Expr(x) | crate::hir::Actual::Inertial(x) => Some(*x),
        _ => None,
    }
}

/// The operands and parts of an expression whose class combines into its
/// own.
fn children(src: &Src, e: ExprId) -> Vec<ExprId> {
    match src.expr(e) {
        Expr::Selected { prefix, .. } | Expr::Attribute { prefix, .. } => vec![*prefix],
        Expr::Apply { prefix, args } => {
            let mut v = vec![*prefix];
            v.extend(args.iter().filter_map(|a| actual(&a.actual)));
            v
        }
        Expr::Qualified { operand, .. } => vec![*operand],
        Expr::Allocator(x) | Expr::Paren(x) => vec![*x],
        Expr::Aggregate(list) => {
            let mut v = Vec::new();
            for a in list {
                for c in a.choices.iter().flatten() {
                    if let crate::hir::Choice::Expr(x) = c {
                        v.push(*x);
                    }
                }
                v.push(a.value);
            }
            v
        }
        Expr::Unary { operand, .. } => vec![*operand],
        Expr::Binary { lhs, rhs, .. } => vec![*lhs, *rhs],
        Expr::Range { left, right, .. } => vec![*left, *right],
        _ => Vec::new(),
    }
}

/// Whether an arena is elaborated dynamically, at each call of a
/// subprogram (LRM 14.6): a subprogram body or a body nested in one.
fn dynamic(db: &dyn Db, arena: Arena) -> bool {
    let mut a = arena;
    for _ in 0..64 {
        match a {
            Arena::Body(BodyId::Subprogram(..)) => return true,
            Arena::Body(_) => match crate::resolve::body_parent(db, a) {
                Some((p, _)) => a = p,
                None => return false,
            },
            Arena::Unit(_) => return false,
        }
    }
    false
}

/// Whether `k` is declared in one of the IEEE packages whose operations
/// LRM 9.4.2 e names.
fn static_package(db: &dyn Db, k: &DeclKey) -> bool {
    let Arena::Unit(u) = k.arena else {
        return false;
    };
    let Some(id) = crate::resolve::unit_id(db, u) else {
        return false;
    };
    id.library.as_str() == "ieee"
        && id.secondary.is_none()
        && STATIC_PACKAGES.contains(&id.primary.as_str())
        && k.region.is_empty()
}

impl Static {
    /// The class `required` names in a message.
    pub(super) fn required(self) -> &'static str {
        match self {
            Self::Local => "locally static",
            _ => "static",
        }
    }
}

/// The report of `downto static`: the report of expression typing with
/// each unit's lines replaced by the static class of every typed
/// expression, `START..END TEXT : CLASS`, and of every constant, generic
/// and object alias, `constant NAME : CLASS`, in source order.
pub fn report(db: &dyn Db, project: Project) -> super::ExprsReport {
    use crate::db::Origin;
    use crate::index::{UnitSource, file_units};
    use std::cmp::Reverse;
    let mut out = super::report(db, project, false, &[]);
    let mut lines_of: HashMap<(crate::index::UnitId, Arc<str>), Vec<String>> = HashMap::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        let text = file.text(db);
        for s in &file_units(db, file).units {
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = crate::resolve::unit_id(db, unit) else {
                continue;
            };
            let mut lines: Vec<(usize, Reverse<usize>, String)> = Vec::new();
            for arena in super::arenas(db, unit) {
                let classes = arena_static(db, project, arena);
                let inferred = super::infer_arena(db, project, arena);
                let map = match arena {
                    Arena::Unit(u) => hir::decl_exprs_with_source_map(db, u).1,
                    Arena::Body(b) => hir::body_with_source_map(db, b).1,
                };
                for (i, f) in inferred.facts.iter().enumerate() {
                    if !matches!(f, Fact::Typed(_)) {
                        continue;
                    }
                    let Some((start, end, _)) = map.expr_node(ExprId(i as u32)) else {
                        continue;
                    };
                    let class = classes.exprs.get(i).copied().unwrap_or_default();
                    let src = words(text.get(start..end).unwrap_or(""));
                    lines.push((
                        start,
                        Reverse(end),
                        format!("{start}..{end} {src} : {}", class.word()),
                    ));
                }
                let tree = arena_tree(db, arena);
                let (file, ast, key) = super::split(arena);
                let table = crate::resolve::table_query(db, file, ast, key);
                for (i, decl) in tree.decls.iter().enumerate() {
                    let what = match decl.kind {
                        DeclKind::Constant { .. } => "constant",
                        DeclKind::InterfaceObject {
                            list: ListKind::Generic,
                            ..
                        } => "generic",
                        DeclKind::Alias { .. } => "alias",
                        DeclKind::Subtype => "subtype",
                        DeclKind::Type(_) => "type",
                        _ => continue,
                    };
                    let Some(k) = table.key(DeclId(i as u32)) else {
                        continue;
                    };
                    let Some(span) = crate::resolve::decl_span(db, k) else {
                        continue;
                    };
                    let c = classes.decls.get(i).copied().unwrap_or_default();
                    let class = if matches!(what, "type" | "subtype") {
                        format!("subtype {}", c.subtype.word())
                    } else {
                        format!("{} subtype {}", c.value.word(), c.subtype.word())
                    };
                    lines.push((
                        span.range.start,
                        Reverse(span.range.end),
                        format!("{what} {} : {class}", k.name),
                    ));
                }
            }
            lines.sort();
            lines_of
                .entry((id, file.path(db)))
                .or_default()
                .extend(lines.into_iter().map(|(_, _, l)| l));
        }
    }
    for u in &mut out.units {
        u.lines = lines_of
            .remove(&(u.id.clone(), u.path.clone()))
            .unwrap_or_default();
    }
    out
}

/// Source text on one line, comments dropped.
fn words(raw: &str) -> String {
    let mut out = String::new();
    for line in raw.lines() {
        let line = match line.find("--") {
            Some(i) if !line[..i].contains('"') => &line[..i],
            _ => line,
        };
        for word in line.split_whitespace() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(word);
        }
    }
    out
}
