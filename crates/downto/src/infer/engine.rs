//! The expression engine: overload resolution by context (LRM 2008 9.3,
//! 12.5).
//!
//! Typing an expression takes two passes over it:
//!
//! - bottom up, [`Engine::cands`] computes the set of types the expression
//!   can have, whatever its context. A set holds base types and wildcards
//!   for the forms whose type only the context tells: integer and real
//!   literals, string and bit string literals, aggregates, `null` and
//!   allocators. Each node's set is computed once, and the interpretations
//!   of a call, an operator or an applied name are kept with it, so nested
//!   calls never enumerate combinations of their arguments;
//! - top down, [`Engine::check`] selects one interpretation per node from
//!   the type its context requires, commits it and checks the children
//!   against the parameter types of the chosen interpretation.
//!
//! A convertible universal operand (a numeric literal, a named number, an
//! attribute or the quotient of two physical values) converts implicitly
//! to a numeric type of its class, and only where LRM 9.3.6 allows: an
//! interpretation of the innermost complete context is legal only if every
//! conversion it applies is one that no legal interpretation of the context
//! avoids. [`Engine::sum`] computes, for an expression and a type, the
//! conversions every interpretation shares and how many interpretations
//! apply no other; [`Engine::select`] takes the one interpretation that
//! does, or reports the ambiguity.
//!
//! A complete context with an operand whose type the engine does not know
//! (a protected method, a generic type of an instance, an untyped or
//! unresolved name, an attribute or association it leaves to a later slice)
//! is deferred whole: [`Engine::opaque`] decides it, once, where the context
//! starts. Nothing in it is typed or diagnosed.
use super::code;
use super::model::*;
use crate::base::Name;
use crate::db::{Db, Project};
use crate::hir::{
    Actual, Assoc, Body, Constraint, DeclData, DeclExprs, DeclKind, Expr, ExprId, ItemTree, Literal,
};
use crate::resolve::{Arena, DeclKey, Def, Defer, Pos, Res, ScopeId, Table};
use crate::ty::{
    self, AliasTy, Class, DeclTy, Lang, LangItems, Overload, Overloads, Ty, TypeDef, TypeKind,
};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

#[cfg(test)]
pub(crate) mod contagion;

/// How deeply nested an expression the engine follows before deferring.
pub(super) const MAX_DEPTH: u32 = 120;
/// How many candidate checks one arena may spend before deferring the
/// rest: a guard against pathological overload sets.
const BUDGET: u64 = 20_000_000;

/// The expressions of the arena being typed.
#[derive(Clone)]
pub(super) enum Src {
    Unit(Arc<DeclExprs>),
    Body(Arc<Body>),
}

impl Src {
    pub(super) fn expr(&self, id: ExprId) -> &Expr {
        static MISSING: Expr = Expr::Missing;
        let list = match self {
            Self::Unit(e) => &e.exprs,
            Self::Body(b) => &b.exprs,
        };
        list.get(id.0 as usize).unwrap_or(&MISSING)
    }
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Unit(e) => e.exprs.len(),
            Self::Body(b) => b.exprs.len(),
        }
    }
    pub(super) fn decl(&self, id: crate::hir::DeclId) -> &DeclData {
        static NONE: DeclData = DeclData::None;
        let list = match self {
            Self::Unit(e) => &e.decls,
            Self::Body(b) => &b.decl_data,
        };
        list.get(id.0 as usize).unwrap_or(&NONE)
    }
}

/// The types an expression can have, whatever its context.
#[derive(Debug, Clone, Default)]
pub(super) struct Set {
    /// Base types, never universal.
    pub tys: Vec<Ty>,
    /// Universal integer: an integer literal or a universal expression.
    pub uint: bool,
    pub ureal: bool,
    /// A string or bit string literal: any one-dimensional array of a
    /// character type (LRM 9.3.2).
    pub string: bool,
    /// An aggregate: any composite type (LRM 9.3.3.1).
    pub aggregate: bool,
    /// `null` or an allocator: any access type.
    pub access: bool,
    /// Unknown: matches every type and is never diagnosed.
    pub any: bool,
}

impl Set {
    fn any() -> Self {
        Self {
            any: true,
            ..Self::default()
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        !self.any
            && self.tys.is_empty()
            && !self.uint
            && !self.ureal
            && !self.string
            && !self.aggregate
            && !self.access
    }
    /// Whether exactly one type and no wildcard is in the set.
    pub(super) fn single(&self) -> Option<Ty> {
        let flags = self.uint as u8
            + self.ureal as u8
            + self.string as u8
            + self.aggregate as u8
            + self.access as u8;
        match (self.any, flags, self.tys.as_slice()) {
            (false, 0, [t]) => Some(t.clone()),
            (false, 1, []) if self.uint => Some(Ty::UniversalInteger),
            (false, 1, []) if self.ureal => Some(Ty::UniversalReal),
            _ => None,
        }
    }
}

/// The type an expression's context requires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Want {
    Ty(Ty),
    /// The expression is a complete context of its own (LRM 12.5): a case
    /// selector or a procedure call. Ambiguity is an error.
    Any,
    /// The context's type is not known here: ambiguity defers.
    Unknown,
    /// The context is deferred: a part of it that tells this expression's
    /// type was.
    Deferred(Deferral),
}

/// One parameter of a callee.
#[derive(Debug, Clone)]
pub(super) struct Param {
    pub name: Option<Name>,
    pub ty: Ty,
    pub default: bool,
}

/// A subprogram, predefined operation or enumeration literal a name can
/// denote.
#[derive(Debug, Clone)]
pub(super) struct Callee {
    /// The declaration or predefined operation; for an alias of a
    /// subprogram, the subprogram it denotes, so the alias and the
    /// subprogram are one candidate.
    pub ov: Overload,
    pub params: Vec<Param>,
    pub result: Option<Ty>,
}

/// One interpretation of a call, an operator or an applied name.
#[derive(Debug, Clone)]
pub(super) enum Interp {
    /// A call: the parameter of each association.
    Call(Rc<Callee>, Vec<usize>),
    /// An indexed name of an array, through an access value when `deref`.
    Index {
        array: Ty,
        indices: Vec<Option<Ty>>,
        element: Ty,
        deref: bool,
    },
    Slice {
        array: Ty,
        index: Option<Ty>,
        deref: bool,
    },
    /// A call without arguments whose array result is indexed.
    ResultIndex {
        callee: Rc<Callee>,
        indices: Vec<Option<Ty>>,
        element: Ty,
    },
    Conversion(Ty),
}

impl Interp {
    fn result(&self) -> Option<Ty> {
        match self {
            Self::Call(c, _) => c.result.clone(),
            Self::Index { element, .. } | Self::ResultIndex { element, .. } => {
                Some(element.clone())
            }
            Self::Slice { array, .. } => Some(array.clone()),
            Self::Conversion(t) => Some(t.clone()),
        }
    }
}

/// What a name denotes, for typing.
#[derive(Debug, Clone)]
pub(super) enum Meaning {
    /// Unresolved (None, reported by name resolution) or left to a later
    /// slice.
    Unknown(Option<Deferral>),
    Object(Ty),
    /// Overloadable candidates after hiding; `partial` when some candidate
    /// could not be typed.
    Callees {
        list: Vec<Rc<Callee>>,
        partial: bool,
    },
    Type(Ty),
    /// A physical unit of this type.
    Unit(Ty),
    /// A record element or protected method, selected from a value.
    Field,
    /// A package, label, library or other entity that is not a value.
    Other,
}

/// Interpretations of a node, and whether an operand or the callee was
/// unknown, which makes a failure not reportable.
#[derive(Debug, Clone, Default)]
pub(super) struct Interps {
    pub list: Vec<Interp>,
    pub tainted: bool,
    pub deferral: Option<Deferral>,
    /// Why an interpretation has a type this stage does not know: a
    /// parameter or result of an unknown type, or a candidate that could
    /// not be typed. The complete context is deferred.
    pub unknown: Option<Deferral>,
}

/// An implicit conversion: of a convertible universal operand to a type.
type Conv = (ExprId, Ty);

/// The interpretations of an expression as a value of one type.
#[derive(Debug, Clone)]
pub(super) struct Sum {
    /// The implicit conversions that every interpretation applies.
    conv: Rc<[Conv]>,
    /// How many interpretations apply no other conversion, up to 2.
    count: u8,
}

/// One interpretation of a node that fits the context, with the
/// conversions every interpretation through it applies, and how many of
/// those apply no other, up to 2.
struct Ranked {
    index: usize,
    conv: Vec<Conv>,
    count: u8,
}

/// Why no unique interpretation was chosen.
enum Fail {
    /// No interpretation at all.
    None,
    /// Interpretations, none of the required type.
    Mismatch,
    Ambiguous(Vec<usize>),
    /// A choice in the disputed family, which the reference tools make
    /// differently (decision 0016).
    Disputed,
}

pub(super) struct Engine<'a> {
    pub db: &'a dyn Db,
    pub project: Project,
    pub arena: Arena,
    pub src: Src,
    pub res: HashMap<ExprId, Res>,
    pub lang: Arc<LangItems>,
    pub table: Arc<Table>,
    defs: HashMap<Ty, Option<Arc<TypeDef>>>,
    /// The element types of each record type by element name.
    elements_by_name: HashMap<Ty, Rc<HashMap<Name, Ty>>>,
    sets: Vec<Option<Set>>,
    interps: HashMap<ExprId, Rc<Interps>>,
    meanings: HashMap<ExprId, Rc<Meaning>>,
    overloads: HashMap<(ScopeId, Pos, Name), Arc<Overloads>>,
    defaults: HashMap<DeclKey, Rc<Vec<bool>>>,
    /// What each type is in the rules of protected types and pure
    /// functions, decided once per type.
    pub(super) forbidden: HashMap<Ty, Option<super::protected::Forbidden>>,
    pub out: Inferred,
    /// The scope and position of the expression being typed.
    pub place: (ScopeId, Pos),
    work: u64,
    pub(super) depth: u32,
    /// Types of parameters of this arena that typing found.
    pub local: HashMap<DeclKey, Ty>,
    /// How deeply complete contexts nest: 0 outside any.
    ctx: u32,
    opaques: HashMap<ExprId, Option<Deferral>>,
    sums: HashMap<(ExprId, Ty), Option<Sum>>,
    /// Each selected name of a protected method with the object it is
    /// selected from and the protected type of that object.
    pub prot_prefixes: HashMap<ExprId, (ExprId, Ty)>,
    /// The index types of this arena's array types that typing found.
    pub idx_local: HashMap<DeclKey, Vec<(u32, Ty)>>,
    /// The bounds of discrete ranges that are INTEGER because both bounds
    /// are universal (LRM 5.3.2.2): a universal result fits them as it is.
    universal_bounds: HashSet<ExprId>,
    /// Aggregates with `others` enclosed in parentheses that a deviation
    /// already covers, so that each is reported once (decision 0033).
    pub(super) paren_others: HashSet<ExprId>,
    /// Whether the complete context being typed had a disputed
    /// interpretation.
    disputed: bool,
    /// Expressions taken as unknown, for the test of contagion.
    #[cfg(test)]
    pub poison: Vec<ExprId>,
    /// Choices taken as disputed, for the same test.
    #[cfg(test)]
    pub dispute: Vec<ExprId>,
    /// The roots of each complete context typed, for the same test.
    #[cfg(test)]
    pub contexts: Vec<Vec<ExprId>>,
}

impl<'a> Engine<'a> {
    pub(super) fn new(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        src: Src,
        res: HashMap<ExprId, Res>,
        table: Arc<Table>,
    ) -> Self {
        let n = src.len();
        Self {
            db,
            project,
            arena,
            src,
            res,
            lang: ty::lang_items(db, project),
            table,
            defs: HashMap::new(),
            forbidden: HashMap::new(),
            elements_by_name: HashMap::new(),
            sets: vec![None; n],
            interps: HashMap::new(),
            meanings: HashMap::new(),
            overloads: HashMap::new(),
            defaults: HashMap::new(),
            out: Inferred {
                facts: vec![Fact::None; n],
                ..Inferred::default()
            },
            place: (
                ScopeId {
                    arena,
                    region: ItemTree::ROOT,
                },
                Pos::END,
            ),
            work: 0,
            depth: 0,
            local: HashMap::new(),
            ctx: 0,
            opaques: HashMap::new(),
            sums: HashMap::new(),
            prot_prefixes: HashMap::new(),
            idx_local: HashMap::new(),
            universal_bounds: HashSet::new(),
            paren_others: HashSet::new(),
            disputed: false,
            #[cfg(test)]
            poison: Vec::new(),
            #[cfg(test)]
            dispute: Vec::new(),
            #[cfg(test)]
            contexts: Vec::new(),
        }
    }

    pub(super) fn expr(&self, e: ExprId) -> Expr {
        self.src.expr(e).clone()
    }

    // Types.

    pub(super) fn lang_ty(&self, item: Lang) -> Ty {
        self.lang
            .key(item)
            .map_or(Ty::Error, |k| Ty::Decl(k.clone()))
    }

    /// The definition of a type, copied. A record definition copies all
    /// its elements, so the paths that run once per element or per
    /// association read [`Self::shared_def`] instead; copies of record
    /// definitions are counted for the tests that hold them to that.
    pub(super) fn def(&mut self, t: &Ty) -> Option<TypeDef> {
        let d = self.shared_def(t)?;
        if matches!(d.kind, TypeKind::Record { .. }) {
            self.db.note_execution("record_def_copy");
        }
        Some((*d).clone())
    }

    /// The definition of a type, shared: reading the class or one element
    /// of a type with many elements copies none of them.
    pub(super) fn shared_def(&mut self, t: &Ty) -> Option<Arc<TypeDef>> {
        if let Some(d) = self.defs.get(t) {
            return d.clone();
        }
        let d = ty::type_def(self.db, self.project, t).map(|d| Arc::new(self.idx_fill(t, d)));
        self.defs.insert(t.clone(), d.clone());
        d
    }

    /// Drop the cached definition of `t`, which typing has just completed.
    pub(super) fn forget_def(&mut self, t: &Ty) {
        self.defs.remove(t);
    }

    pub(super) fn class(&mut self, t: &Ty) -> Option<Class> {
        match t {
            Ty::UniversalInteger => Some(Class::UniversalInteger),
            Ty::UniversalReal => Some(Class::UniversalReal),
            Ty::Error => None,
            Ty::Decl(_) => self.shared_def(t).map(|d| d.class()),
        }
    }

    /// A type whose class or identity this stage does not know: an error,
    /// an untyped declaration or a generic type of an instance that has no
    /// actual for it.
    pub(super) fn unknown(&mut self, t: &Ty) -> bool {
        match t {
            Ty::Error => true,
            Ty::UniversalInteger | Ty::UniversalReal => false,
            Ty::Decl(k) => match self.shared_def(t) {
                None => true,
                Some(d) => d.class() == Class::Interface && k.instance.is_some(),
            },
        }
    }

    /// The set of one type.
    pub(super) fn of(&mut self, t: &Ty) -> Set {
        let mut s = Set::default();
        self.add(&mut s, t);
        s
    }

    fn add(&mut self, s: &mut Set, t: &Ty) {
        match t {
            Ty::UniversalInteger => s.uint = true,
            Ty::UniversalReal => s.ureal = true,
            _ if self.unknown(t) => s.any = true,
            _ => {
                if !s.tys.contains(t) {
                    s.tys.push(t.clone());
                }
            }
        }
    }

    fn integer_like(&mut self, t: &Ty) -> bool {
        matches!(
            self.class(t),
            Some(Class::Integer | Class::UniversalInteger)
        )
    }

    fn real_like(&mut self, t: &Ty) -> bool {
        matches!(self.class(t), Some(Class::Floating | Class::UniversalReal))
    }

    /// A one-dimensional array of a character type: the type a string
    /// literal can have (LRM 9.3.2).
    pub(super) fn char_array(&mut self, t: &Ty) -> Option<Vec<Name>> {
        let Some(TypeDef {
            kind: TypeKind::Array {
                indices, element, ..
            },
            ..
        }) = self.def(t)
        else {
            return None;
        };
        if indices.len() != 1 {
            return None;
        }
        match self.def(&element.base) {
            Some(TypeDef {
                kind: TypeKind::Enumeration { literals },
                ..
            }) if literals.iter().any(|l| l.as_str().starts_with('\'')) => Some(literals),
            _ => None,
        }
    }

    fn composite(&mut self, t: &Ty) -> bool {
        matches!(self.class(t), Some(Class::Array | Class::Record))
    }

    /// Whether a value of the set can have type `t`, implicit conversion of
    /// universal operands included.
    pub(super) fn accepts(&mut self, s: &Set, t: &Ty) -> bool {
        self.work += 1;
        if s.any || self.unknown(t) {
            return true;
        }
        if s.tys.contains(t) {
            return true;
        }
        match t {
            Ty::UniversalInteger => s.uint,
            Ty::UniversalReal => s.ureal,
            _ => {
                (s.uint && self.integer_like(t))
                    || (s.ureal && self.real_like(t))
                    || (s.string && self.char_array(t).is_some())
                    || (s.aggregate && self.composite(t))
                    || (s.access && self.class(t) == Some(Class::Access))
            }
        }
    }

    /// Whether a set has universal type `u` without a conversion.
    fn universal(&mut self, s: &Set, u: &Ty) -> bool {
        !s.any
            && match u {
                Ty::UniversalInteger => s.uint || s.tys.contains(u),
                _ => s.ureal || s.tys.contains(u),
            }
    }

    /// Whether the universal result of an interpretation converts
    /// implicitly: only the division of two values of a physical type does,
    /// besides literals and attributes (LRM 9.3.6).
    fn convertible(&mut self, i: &Interp) -> bool {
        match i {
            Interp::Call(c, _) => match &c.ov {
                Overload::Implicit(t, _) => {
                    c.result == Some(Ty::UniversalInteger) && self.class(t) == Some(Class::Physical)
                }
                Overload::Decl(_) => false,
            },
            _ => false,
        }
    }

    /// Whether a value of type `own` fits the type `want` requires.
    pub(super) fn fits(&mut self, own: &Ty, want: &Want) -> bool {
        let Want::Ty(t) = want else {
            return true;
        };
        if own == t || self.unknown(own) || self.unknown(t) {
            return true;
        }
        match own {
            Ty::UniversalInteger => self.integer_like(t),
            Ty::UniversalReal => self.real_like(t),
            _ => false,
        }
    }

    pub(super) fn ty_name(&self, t: &Ty) -> String {
        match t {
            Ty::Decl(k) => self.instance_prefix(k) + k.name.as_str(),
            Ty::UniversalInteger => "universal_integer".into(),
            Ty::UniversalReal => "universal_real".into(),
            Ty::Error => "?".into(),
        }
    }

    fn set_words(&self, s: &Set) -> String {
        let mut parts: Vec<String> = s.tys.iter().map(|t| self.ty_name(t)).collect();
        for (flag, word) in [
            (s.uint, "universal_integer"),
            (s.ureal, "universal_real"),
            (s.string, "a string literal"),
            (s.aggregate, "an aggregate"),
            (s.access, "an access value"),
        ] {
            if flag {
                parts.push(word.to_owned());
            }
        }
        match parts.len() {
            0 => "no type".to_owned(),
            1 => parts.remove(0),
            n if n > 4 => format!("{} or {} other types", parts[..3].join(", "), n - 3),
            _ => {
                let last = parts.pop().unwrap_or_default();
                format!("{} or {last}", parts.join(", "))
            }
        }
    }

    // Facts and diagnostics.

    pub(super) fn set_fact(&mut self, e: ExprId, f: Fact) {
        let method = !self.prot_prefixes.is_empty() && matches!(f, Fact::Typed(_));
        if let Some(slot) = self.out.facts.get_mut(e.0 as usize) {
            *slot = f;
        }
        if method {
            self.prot_prefix(e);
        }
    }

    pub(super) fn issue_with(
        &mut self,
        code: &'static str,
        e: ExprId,
        message: String,
        related: Vec<(DeclKey, &'static str)>,
    ) {
        self.issue(code, e, message);
        if let Some(last) = self.out.issues.last_mut() {
            last.related = related;
        }
    }

    pub(super) fn issue(&mut self, code: &'static str, e: ExprId, message: String) {
        self.out.issues.push(Issue {
            related: Vec::new(),
            code,
            expr: e,
            message,
        });
        self.set_fact(e, Fact::Error);
    }

    /// Commit a type for `e` in a context requiring `want`.
    pub(super) fn typed(&mut self, e: ExprId, own: Ty, want: &Want, via: Via) -> Option<Ty> {
        let (ty, universal) = match (&own, want) {
            (Ty::UniversalInteger | Ty::UniversalReal, Want::Ty(t))
                if *t != own && !self.unknown(t) =>
            {
                (t.clone(), Some(own))
            }
            _ => (own, None),
        };
        self.set_fact(e, Fact::typed(ty.clone(), universal, via));
        Some(ty)
    }

    /// Mark `e` and every expression inside it as deferred.
    pub(super) fn defer_tree(&mut self, e: ExprId, why: Deferral) {
        let mut stack = vec![e];
        let mut guard = 0usize;
        while let Some(x) = stack.pop() {
            guard += 1;
            if guard > 1_000_000 {
                break;
            }
            if matches!(self.out.facts.get(x.0 as usize), Some(Fact::Error)) {
                continue;
            }
            match self.expr(x) {
                Expr::Missing => continue,
                Expr::Range { left, right, .. } => {
                    stack.push(left);
                    stack.push(right);
                    continue;
                }
                Expr::Subtype(_) => continue,
                ref other => children(other, &mut stack),
            }
            self.set_fact(x, Fact::Deferred(why));
        }
    }

    /// Report a type mismatch at `e`, unless the set is unknown.
    pub(super) fn mismatch(&mut self, e: ExprId, s: &Set, want: &Want) {
        let Want::Ty(t) = want else {
            return;
        };
        if s.any || s.is_empty() || self.unknown(t) {
            self.set_fact(e, Fact::Error);
            return;
        }
        let found = self.set_words(s);
        let related = self.type_sites(Some(t), &s.tys);
        let t = self.ty_name(t);
        self.issue_with(
            code::MISMATCH,
            e,
            format!("expression of type {found} where type {t} is required"),
            related,
        );
    }

    /// The declarations a type mismatch names as related sites: that of
    /// the required type, then those of the types the expression can have,
    /// each once, where the host's files declare them. The bundled
    /// libraries have no editable site to show.
    pub(super) fn type_sites(
        &self,
        required: Option<&Ty>,
        found: &[Ty],
    ) -> Vec<(DeclKey, &'static str)> {
        let declared = |ty: &Ty| match ty {
            Ty::Decl(k) => {
                let (file, _, _) = super::split(k.arena);
                let bundled = matches!(file.origin(self.db), crate::db::Origin::Bundled(_));
                (!bundled).then(|| k.clone())
            }
            _ => None,
        };
        let mut sites: Vec<(DeclKey, &'static str)> = Vec::new();
        if let Some(k) = required.and_then(declared) {
            sites.push((k, "required type declared here"));
        }
        for k in found.iter().filter_map(declared) {
            if !sites.iter().any(|(s, _)| *s == k) {
                sites.push((k, "type of the expression declared here"));
            }
        }
        sites
    }

    // Names.

    /// The overload set of `name` at the current place, after hiding by
    /// profile.
    fn overloads_here(&mut self, name: &Name) -> Arc<Overloads> {
        let key = (self.place.0, self.place.1, name.clone());
        if let Some(o) = self.overloads.get(&key) {
            return o.clone();
        }
        let o = ty::overloads_at(self.db, self.project, self.place.0, self.place.1, name);
        self.overloads.insert(key, o.clone());
        o
    }

    /// Whether each parameter of a subprogram declaration has a default.
    fn defaults(&mut self, k: &DeclKey) -> Rc<Vec<bool>> {
        if let Some(d) = self.defaults.get(k) {
            return d.clone();
        }
        let base = ty::instantiated_subprogram(self.db, self.project, k)
            .unwrap_or_else(|| k.uninstantiated());
        let (file, ast, key) = super::split(base.arena);
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let out = match table.find(&base) {
            Some(d) => {
                let read = |tree: &ItemTree| {
                    tree.parameters(d)
                        .into_iter()
                        .map(|p| {
                            matches!(
                                tree.decl(p).kind,
                                DeclKind::InterfaceObject { default: true, .. }
                            )
                        })
                        .collect::<Vec<_>>()
                };
                match base.arena {
                    Arena::Unit(u) => read(&crate::hir::item_tree(self.db, u)),
                    Arena::Body(b) => read(&crate::hir::body(self.db, b).locals),
                }
            }
            None => Vec::new(),
        };
        let out = Rc::new(out);
        self.defaults.insert(k.clone(), out.clone());
        out
    }

    /// The callee an overloadable declaration or predefined operation is.
    fn callee(&mut self, ov: &Overload) -> Option<Callee> {
        match ov {
            Overload::Decl(k) => match ty::decl_type(self.db, self.project, k) {
                DeclTy::Subprogram(p) => {
                    let defaults = self.defaults(k);
                    Some(Callee {
                        ov: ov.clone(),
                        params: p
                            .params
                            .iter()
                            .enumerate()
                            .map(|(i, x)| Param {
                                name: x.name.clone(),
                                ty: x.subtype.base.clone(),
                                default: defaults.get(i).copied().unwrap_or(false),
                            })
                            .collect(),
                        result: p.result.map(|r| r.base),
                    })
                }
                DeclTy::Literal(t) => Some(Callee {
                    ov: ov.clone(),
                    params: Vec::new(),
                    result: Some(t),
                }),
                DeclTy::Alias(AliasTy::Subprogram { target, profile }) => {
                    let defaults = match &target {
                        Overload::Decl(t) => self.defaults(t),
                        Overload::Implicit(t, i) => Rc::new(
                            ty::implicit_ops(self.db, self.project, t)
                                .get(*i as usize)
                                .map(|op| op.params.iter().map(|p| p.default).collect())
                                .unwrap_or_default(),
                        ),
                    };
                    Some(Callee {
                        ov: target,
                        params: profile
                            .params
                            .iter()
                            .enumerate()
                            .map(|(i, x)| Param {
                                name: x.name.clone(),
                                ty: x.subtype.base.clone(),
                                default: defaults.get(i).copied().unwrap_or(false),
                            })
                            .collect(),
                        result: profile.result.map(|r| r.base),
                    })
                }
                _ => None,
            },
            Overload::Implicit(t, i) => {
                let ops = ty::implicit_ops(self.db, self.project, t);
                let op = ops.get(*i as usize)?;
                Some(Callee {
                    ov: ov.clone(),
                    params: op
                        .params
                        .iter()
                        .map(|p| Param {
                            name: Some(Name::new(p.name)),
                            ty: p.ty.clone(),
                            default: p.default,
                        })
                        .collect(),
                    result: op.result.clone(),
                })
            }
        }
    }

    /// Callees from overload entries, an alias and the subprogram it
    /// denotes counting once.
    pub(super) fn callees(&mut self, list: &[Overload]) -> (Vec<Rc<Callee>>, bool) {
        let mut out: Vec<Rc<Callee>> = Vec::new();
        let mut partial = false;
        for ov in list {
            match self.callee(ov) {
                Some(c) => {
                    if !out.iter().any(|x| x.ov == c.ov) {
                        out.push(Rc::new(c));
                    }
                }
                None => partial = true,
            }
        }
        (out, partial)
    }

    /// The predefined operations of the universal types with this
    /// designator: they are always visible (LRM 9.5, 16.3).
    fn universal_ops(&mut self, name: &Name) -> Vec<Overload> {
        let mut out = Vec::new();
        for t in [Ty::UniversalInteger, Ty::UniversalReal] {
            for (i, op) in ty::implicit_ops(self.db, self.project, &t)
                .iter()
                .enumerate()
            {
                if op.name == *name {
                    out.push(Overload::Implicit(t.clone(), i as u32));
                }
            }
        }
        out
    }

    /// Expand definitions to overloads, without hiding.
    pub(super) fn expand(&mut self, defs: &[Def], name: &Name) -> (Vec<Overload>, bool) {
        let mut out = Vec::new();
        let mut other = false;
        for d in defs {
            match d {
                Def::Decl(k) => out.push(Overload::Decl(k.clone())),
                Def::Implicit(k) => {
                    let t = ty::implicit_type(self.db, self.project, k);
                    for (i, op) in ty::implicit_ops(self.db, self.project, &t)
                        .iter()
                        .enumerate()
                    {
                        if op.name == *name {
                            out.push(Overload::Implicit(t.clone(), i as u32));
                        }
                    }
                }
                _ => other = true,
            }
        }
        (out, other)
    }

    /// The candidates of an overloaded name use: what name resolution
    /// found, narrowed by hiding by profile at the place, with the
    /// body-only subprograms it took for bodies of other specifications,
    /// and with an explicit declaration hiding a predefined homograph.
    fn overloaded(&mut self, defs: &[Def], name: &Name) -> Meaning {
        let (mut list, other) = self.expand(defs, name);
        if other {
            return Meaning::Unknown(None);
        }
        self.restore_bodies(&mut list, name);
        let (list, partial) = self.callees(&list);
        let list = explicit_over_implicit(list);
        Meaning::Callees { list, partial }
    }

    /// Subprogram bodies without a specification that name resolution
    /// took for the body of a specification with the same parameter names
    /// but other parameter types: they are subprograms of their own (LRM
    /// 4.10), so they join the candidates. A body joins only where it is
    /// visible: in a region around the place, declared before it, as name
    /// resolution looks declarations up (LRM 12.2); a homograph already
    /// among the candidates hides it.
    fn restore_bodies(&mut self, list: &mut Vec<Overload>, name: &Name) {
        let mut shapes = Vec::new();
        let mut signatures = Vec::new();
        for o in list.iter() {
            let Overload::Decl(k) = o else { continue };
            let (file, ast, key) = super::split(k.arena);
            let t = crate::resolve::table_query(self.db, file, ast, key);
            if let Some(s) = t.find(k).and_then(|d| t.shapes.get(&d)) {
                shapes.push((s.function, s.params.clone()));
            }
            if let DeclTy::Subprogram(p) = ty::decl_type(self.db, self.project, k) {
                signatures.push(p.signature());
            }
        }
        if shapes.is_empty() {
            return;
        }
        let (scope, pos) = self.place;
        let frames = crate::resolve::name_chain(
            self.db,
            self.project,
            crate::resolve::Frame { scope, pos },
            name,
        );
        for f in frames {
            let (file, ast, key) = super::split(f.scope.arena);
            let t = crate::resolve::table_query(self.db, file, ast, key);
            let region = t
                .lookup
                .get(f.scope.region.0 as usize)
                .copied()
                .unwrap_or(f.scope.region);
            let bodies = t.bodies.get(name).map_or(&[][..], Vec::as_slice);
            if !bodies.is_empty() {
                self.db.note_steps("restored body candidate", bodies.len());
            }
            for d in bodies {
                let Some(s) = t.shapes.get(d) else { continue };
                if !s.body || !shapes.contains(&(s.function, s.params.clone())) {
                    continue;
                }
                match t.at.get(d.0 as usize) {
                    Some(&(r, p)) if r == region && p < f.pos => {}
                    _ => continue,
                }
                let Some(k) = t.key(*d) else { continue };
                if k.name != *name {
                    continue;
                }
                let o = Overload::Decl(k.clone());
                if list.contains(&o) {
                    continue;
                }
                if let DeclTy::Subprogram(p) = ty::decl_type(self.db, self.project, k)
                    && !signatures.contains(&p.signature())
                {
                    signatures.push(p.signature());
                    list.push(o);
                }
            }
        }
    }

    /// What the name expression `e` denotes.
    pub(super) fn meaning(&mut self, e: ExprId) -> Rc<Meaning> {
        if let Some(m) = self.meanings.get(&e) {
            return m.clone();
        }
        let name = match self.expr(e) {
            Expr::Name(n) => Some(n),
            Expr::Selected {
                suffix: Some(s), ..
            } => Some(s),
            Expr::Literal(l) => l.designator(),
            _ => None,
        };
        let m = match (self.res.get(&e).cloned(), name) {
            (Some(Res::Def(d)), Some(name)) => self.def_meaning(&d, &name),
            (Some(Res::Overloaded(defs)), Some(name)) => self.overloaded(&defs, &name),
            (Some(Res::Deferred(Defer::Field)), _) => {
                self.prot_meaning(e).unwrap_or(Meaning::Field)
            }
            (Some(Res::Deferred(Defer::External)), _) => Meaning::Unknown(Some(Deferral::External)),
            _ => Meaning::Unknown(None),
        };
        let m = match m {
            Meaning::Callees { list, partial } => match self.callable(e, list) {
                Some(list) => Meaning::Callees { list, partial },
                None => Meaning::Unknown(None),
            },
            m => m,
        };
        let m = Rc::new(m);
        self.meanings.insert(e, m.clone());
        m
    }

    fn def_meaning(&mut self, d: &Def, name: &Name) -> Meaning {
        match d {
            Def::Decl(k) => match ty::decl_type(self.db, self.project, k) {
                DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s)) => Meaning::Object(s.base),
                DeclTy::Subtype(s) | DeclTy::Alias(AliasTy::Type { subtype: s, .. }) => {
                    Meaning::Type(s.base)
                }
                DeclTy::Type(t) => Meaning::Type(t.ty),
                DeclTy::Unit(t) => Meaning::Unit(t),
                DeclTy::Literal(_)
                | DeclTy::Subprogram(_)
                | DeclTy::Alias(AliasTy::Subprogram { .. }) => {
                    self.overloaded(std::slice::from_ref(d), name)
                }
                DeclTy::Untyped(_) => match self.parameter(k) {
                    Some(t) => Meaning::Object(t),
                    None => Meaning::Unknown(Some(Deferral::Untyped)),
                },
                _ => Meaning::Other,
            },
            Def::Implicit(_) => self.overloaded(std::slice::from_ref(d), name),
            _ => Meaning::Other,
        }
    }

    /// The type of a loop or generate parameter that only expression
    /// typing tells.
    fn parameter(&mut self, k: &DeclKey) -> Option<Ty> {
        if let Some(t) = self.local.get(k) {
            return Some(t.clone());
        }
        if k.arena == self.arena || k.instance.is_some() {
            return None;
        }
        let inferred = super::infer_arena(self.db, self.project, k.arena);
        let (file, ast, key) = super::split(k.arena);
        let d = crate::resolve::table_query(self.db, file, ast, key).find(k)?;
        inferred
            .parameters
            .iter()
            .find(|(x, _)| *x == d)
            .map(|(_, t)| t.clone())
    }

    /// The type a type mark expression denotes.
    pub(super) fn mark(&mut self, e: ExprId) -> Option<Ty> {
        match self.expr(e) {
            Expr::Name(_) | Expr::Selected { .. } => match &*self.meaning(e) {
                Meaning::Type(t) if !self.unknown(t) => Some(t.clone()),
                _ => None,
            },
            Expr::Subtype(si) => self.mark(si.mark),
            _ => None,
        }
    }

    // Bottom up.

    /// The types `e` can have.
    pub(super) fn cands(&mut self, e: ExprId) -> Set {
        if let Some(Some(s)) = self.sets.get(e.0 as usize) {
            return s.clone();
        }
        let s = if self.depth > MAX_DEPTH || self.work > BUDGET {
            // Too deep or too costly: unknown, and deferred if committed.
            let why = if self.depth > MAX_DEPTH {
                Deferral::Depth
            } else {
                Deferral::Budget
            };
            self.interps.insert(
                e,
                Rc::new(Interps {
                    deferral: Some(why),
                    ..Interps::default()
                }),
            );
            Set::any()
        } else {
            self.depth += 1;
            let s = self.compute(e);
            self.depth -= 1;
            s
        };
        if let Some(slot) = self.sets.get_mut(e.0 as usize) {
            *slot = Some(s.clone());
        }
        s
    }

    fn compute(&mut self, e: ExprId) -> Set {
        match self.expr(e) {
            Expr::Missing | Expr::Range { .. } | Expr::Subtype(_) => Set::any(),
            Expr::Literal(l) => match l {
                Literal::Integer(_) => Set {
                    uint: true,
                    ..Set::default()
                },
                Literal::Real(_) => Set {
                    ureal: true,
                    ..Set::default()
                },
                Literal::Char(_) => self.name_set(e),
                Literal::String(_) | Literal::BitString(_) => Set {
                    string: true,
                    ..Set::default()
                },
                Literal::Null => Set {
                    access: true,
                    ..Set::default()
                },
                Literal::Error => Set::any(),
            },
            Expr::Physical { unit, .. } => match &*self.meaning(unit) {
                Meaning::Unit(t) => {
                    let t = t.clone();
                    self.of(&t)
                }
                _ => Set::any(),
            },
            Expr::Name(_) => self.name_set(e),
            Expr::Selected { prefix, all, .. } => {
                if all {
                    let p = self.cands(prefix);
                    self.designated(&p)
                } else {
                    match &*self.meaning(e) {
                        Meaning::Field => self.field_set(e, prefix),
                        _ => self.name_set(e),
                    }
                }
            }
            Expr::Attribute { .. } => self.attr_set(e, &[]),
            Expr::Apply { prefix, args } => self.apply_set(e, prefix, &args),
            Expr::External { subtype, .. } => match self.mark(subtype) {
                Some(t) => self.of(&t),
                None => Set::any(),
            },
            Expr::Qualified { mark, .. } => match self.mark(mark) {
                Some(t) => self.of(&t),
                None => Set::any(),
            },
            Expr::Allocator(_) => Set {
                access: true,
                ..Set::default()
            },
            Expr::Aggregate(_) => Set {
                aggregate: true,
                ..Set::default()
            },
            Expr::Paren(x) => self.cands(x),
            Expr::Unary { op, operand } => {
                let name = Name::new(&format!("\"{}\"", op.symbol()));
                self.operator_set(e, &name, &[operand])
            }
            Expr::Binary { op, lhs, rhs } => {
                let name = Name::new(&format!("\"{}\"", op.symbol()));
                self.operator_set(e, &name, &[lhs, rhs])
            }
        }
    }

    fn results(&mut self, i: &Interps) -> Set {
        let mut s = Set::default();
        for x in &i.list {
            if let Some(t) = x.result() {
                if universal_ty(&t) && !self.convertible(x) {
                    // The result of a universal operator keeps its
                    // universal type: it does not convert.
                    if !s.tys.contains(&t) {
                        s.tys.push(t.clone());
                    }
                } else {
                    self.add(&mut s, &t);
                }
            }
        }
        if i.tainted || i.deferral.is_some() || i.unknown.is_some() {
            s.any = true;
        }
        s
    }

    fn name_set(&mut self, e: ExprId) -> Set {
        match &*self.meaning(e) {
            Meaning::Object(t) | Meaning::Unit(t) => {
                let t = t.clone();
                self.of(&t)
            }
            Meaning::Callees { list, partial } => {
                let list = list.clone();
                let mut i = Interps {
                    tainted: *partial,
                    unknown: partial.then_some(Deferral::Untyped),
                    ..Interps::default()
                };
                for c in list {
                    if c.result.is_some() && c.params.iter().all(|p| p.default) {
                        if c.result.as_ref().is_some_and(|r| self.unknown(r)) {
                            i.unknown = Some(Deferral::Generic);
                        }
                        i.list.push(Interp::Call(c, Vec::new()));
                    }
                }
                let s = self.results(&i);
                self.interps.insert(e, Rc::new(i));
                s
            }
            _ => Set::any(),
        }
    }

    /// The designated types of the access types of a set.
    fn designated(&mut self, p: &Set) -> Set {
        if p.any {
            return Set::any();
        }
        let mut s = Set::default();
        for t in p.tys.clone() {
            if let Some(TypeDef {
                kind: TypeKind::Access { designated },
                ..
            }) = self.def(&t)
            {
                self.add(&mut s, &designated.base);
            }
        }
        s
    }

    /// The record types of a prefix set that have element `name`, through
    /// access values too, with the element's type.
    fn elements(&mut self, p: &Set, name: &Name) -> Vec<(Ty, bool, Ty)> {
        let mut out = Vec::new();
        for t in p.tys.clone() {
            let (record, deref) = match self.shared_def(&t).as_deref() {
                Some(TypeDef {
                    kind: TypeKind::Access { designated },
                    ..
                }) => (designated.base.clone(), true),
                _ => (t.clone(), false),
            };
            if let Some(s) = self.element_type(&record, name) {
                out.push((t.clone(), deref, s));
            }
        }
        out
    }

    /// The type of element `name` of a record type, through an index built
    /// once per type.
    pub(super) fn element_type(&mut self, record: &Ty, name: &Name) -> Option<Ty> {
        if let Some(index) = self.elements_by_name.get(record) {
            return index.get(name).cloned();
        }
        let index: HashMap<Name, Ty> = match self.shared_def(record).as_deref() {
            Some(TypeDef {
                kind: TypeKind::Record { fields },
                ..
            }) => fields
                .iter()
                .rev()
                .map(|(n, s)| (n.clone(), s.base.clone()))
                .collect(),
            _ => HashMap::new(),
        };
        let found = index.get(name).cloned();
        self.elements_by_name.insert(record.clone(), Rc::new(index));
        found
    }

    /// Whether a prefix set holds a protected type, whose selected names
    /// are method calls.
    fn protected(&mut self, p: &Set) -> bool {
        p.tys
            .clone()
            .iter()
            .any(|t| self.class(t) == Some(Class::Protected))
    }

    fn field_set(&mut self, e: ExprId, prefix: ExprId) -> Set {
        let Expr::Selected {
            suffix: Some(name), ..
        } = self.expr(e)
        else {
            return Set::any();
        };
        let p = self.cands(prefix);
        if p.any || self.protected(&p) {
            return Set::any();
        }
        let mut s = Set::default();
        for (_, _, t) in self.elements(&p, &name) {
            self.add(&mut s, &t);
        }
        s
    }

    /// Whether an argument of an applied name is a discrete range, which
    /// makes the name a slice.
    pub(super) fn is_range(&mut self, e: ExprId) -> bool {
        match self.expr(e) {
            Expr::Range { .. } | Expr::Subtype(_) => true,
            Expr::Attribute {
                designator: Some(d),
                ..
            } => matches!(d.as_str(), "range" | "reverse_range"),
            Expr::Apply { prefix, .. } => matches!(
                self.expr(prefix),
                Expr::Attribute { designator: Some(d), .. }
                    if matches!(d.as_str(), "range" | "reverse_range")
            ),
            Expr::Name(_) | Expr::Selected { .. } => {
                matches!(&*self.meaning(e), Meaning::Type(_))
            }
            _ => false,
        }
    }

    /// The positional actual expressions of an association list, or None
    /// when one is named, open or missing.
    fn positional(args: &[Assoc]) -> Option<Vec<ExprId>> {
        args.iter()
            .map(|a| match (&a.formal, &a.actual) {
                (None, Actual::Expr(x)) => Some(*x),
                _ => None,
            })
            .collect()
    }

    /// Index and slice interpretations of a value of array type `t`, or
    /// of an access type designating one.
    fn index_interps(&mut self, t: &Ty, args: &[Assoc], out: &mut Interps, deref: bool) {
        let Some(def) = self.def(t) else {
            out.tainted = true;
            out.unknown = Some(Deferral::Untyped);
            return;
        };
        match def.kind {
            TypeKind::Array {
                indices, element, ..
            } => {
                let Some(list) = Self::positional(args) else {
                    return;
                };
                let indices: Vec<Option<Ty>> = indices
                    .iter()
                    .map(|i| i.subtype.as_ref().map(|s| s.base.clone()))
                    .collect();
                if list.len() == 1 && indices.len() == 1 && self.is_range(list[0]) {
                    if indices[0].as_ref().is_none_or(|i| self.unknown(i)) {
                        out.unknown = Some(Deferral::Untyped);
                    }
                    out.list.push(Interp::Slice {
                        array: t.clone(),
                        index: indices[0].clone(),
                        deref,
                    });
                    return;
                }
                if list.len() != indices.len() {
                    return;
                }
                for (x, i) in list.iter().zip(&indices) {
                    let s = self.cands(*x);
                    if s.any || s.is_empty() {
                        out.tainted = true;
                    }
                    if let Some(i) = i
                        && !self.accepts(&s, i)
                    {
                        return;
                    }
                }
                let mut types: Vec<Option<Ty>> = indices.clone();
                types.push(Some(element.base.clone()));
                if types
                    .iter()
                    .any(|i| i.as_ref().is_none_or(|i| self.unknown(i)))
                {
                    out.unknown = Some(Deferral::Untyped);
                }
                out.list.push(Interp::Index {
                    array: t.clone(),
                    indices,
                    element: element.base,
                    deref,
                });
            }
            TypeKind::Access { designated } if !deref => {
                self.index_interps(&designated.base, args, out, true)
            }
            _ => {}
        }
    }

    /// The parameter of each association of a call, if the associations
    /// fit the callee's parameters (LRM 4.2.2.1, 6.5.7.1).
    fn associate(&mut self, c: &Callee, args: &[Assoc]) -> Result<Option<Vec<usize>>, Deferral> {
        let mut used = vec![false; c.params.len()];
        let mut map = Vec::with_capacity(args.len());
        let mut next = 0;
        for a in args {
            let p = match &a.formal {
                None => {
                    let p = next;
                    next += 1;
                    p
                }
                Some(f) => match self.expr(*f) {
                    Expr::Name(n) => {
                        match c.params.iter().position(|p| p.name.as_ref() == Some(&n)) {
                            Some(p) => p,
                            None => return Ok(None),
                        }
                    }
                    _ => return Err(Deferral::Formal),
                },
            };
            if p >= c.params.len() || used[p] {
                return Ok(None);
            }
            used[p] = true;
            map.push(p);
        }
        if used.iter().zip(&c.params).any(|(u, p)| !u && !p.default) {
            return Ok(None);
        }
        Ok(Some(map))
    }

    /// Whether the actuals of a call fit the parameters it maps them to.
    fn arguments_fit(
        &mut self,
        c: &Callee,
        args: &[Assoc],
        map: &[usize],
        tainted: &mut bool,
    ) -> bool {
        for (a, &p) in args.iter().zip(map) {
            let x = match a.actual {
                Actual::Expr(x) | Actual::Inertial(x) => x,
                _ => continue,
            };
            let s = self.cands(x);
            if s.any {
                *tainted = true;
            }
            let t = c.params[p].ty.clone();
            if self.unknown(&t) {
                *tainted = true;
            }
            if !self.accepts(&s, &t) {
                return false;
            }
        }
        true
    }

    /// The call interpretations of `callees` with these associations.
    fn calls(&mut self, callees: &[Rc<Callee>], args: &[Assoc], function: bool, out: &mut Interps) {
        self.taint_by(args, out);
        for c in callees {
            if c.result.is_some() != function {
                continue;
            }
            match self.associate(c, args) {
                Err(d) => {
                    out.deferral = Some(d);
                    return;
                }
                Ok(None) => {}
                Ok(Some(map)) => {
                    let mut tainted = false;
                    if self.arguments_fit(c, args, &map, &mut tainted) {
                        let types: Vec<Ty> = map
                            .iter()
                            .map(|&p| c.params[p].ty.clone())
                            .chain(c.result.clone())
                            .collect();
                        if types.iter().any(|t| self.unknown(t)) {
                            out.unknown = Some(Deferral::Generic);
                        }
                        out.list.push(Interp::Call(c.clone(), map));
                    }
                    out.tainted |= tainted;
                }
            }
        }
    }

    /// An actual that is unknown, or has no interpretation at all and so
    /// is reported by itself, keeps the interpretations of its parent from
    /// being diagnosed.
    fn taint_by(&mut self, args: &[Assoc], out: &mut Interps) {
        for a in args {
            if let Actual::Expr(x) | Actual::Inertial(x) = a.actual
                && !self.is_range(x)
            {
                let s = self.cands(x);
                if s.any || s.is_empty() {
                    out.tainted = true;
                }
            }
        }
    }

    fn apply_set(&mut self, e: ExprId, prefix: ExprId, args: &[Assoc]) -> Set {
        // No associations: the parser lost them and reported why.
        let mut out = Interps {
            tainted: args.is_empty(),
            ..Interps::default()
        };
        match self.expr(prefix) {
            Expr::Attribute { .. } => return self.attr_set(prefix, args),
            Expr::Name(_) | Expr::Selected { all: false, .. } => {
                let m = self.meaning(prefix);
                match &*m {
                    Meaning::Callees { list, partial } => {
                        out.tainted = *partial;
                        if *partial {
                            out.unknown = Some(Deferral::Untyped);
                        }
                        self.calls(list, args, true, &mut out);
                        // A call without arguments whose array result is
                        // indexed.
                        for c in list {
                            if c.result.is_some() && c.params.iter().all(|p| p.default) {
                                let mut x = Interps::default();
                                if let Some(r) = c.result.clone() {
                                    self.index_interps(&r, args, &mut x, false);
                                }
                                for i in x.list {
                                    if let Interp::Index {
                                        indices, element, ..
                                    } = i
                                    {
                                        out.list.push(Interp::ResultIndex {
                                            callee: c.clone(),
                                            indices,
                                            element,
                                        });
                                    }
                                }
                                out.tainted |= x.tainted;
                            }
                        }
                    }
                    Meaning::Object(t) => {
                        let t = t.clone();
                        self.index_interps(&t, args, &mut out, false);
                    }
                    Meaning::Type(t) => {
                        if self.unknown(&t.clone()) {
                            out.unknown = Some(Deferral::Generic);
                        }
                        if let [
                            Assoc {
                                formal: None,
                                actual: Actual::Expr(x),
                            },
                        ] = args
                        {
                            self.cands(*x);
                            out.list.push(Interp::Conversion(t.clone()));
                        }
                    }
                    Meaning::Field => {
                        let p = self.cands(prefix);
                        if p.any || self.protected(&p) {
                            out.deferral = Some(Deferral::Protected);
                        } else {
                            for t in p.tys.clone() {
                                self.index_interps(&t, args, &mut out, false);
                            }
                        }
                    }
                    Meaning::Unknown(d) => {
                        out.deferral = Some(d.unwrap_or(Deferral::Untyped));
                    }
                    Meaning::Unit(_) | Meaning::Other => {
                        out.tainted = true;
                        out.unknown = Some(Deferral::Context);
                    }
                }
            }
            _ => {
                let p = self.cands(prefix);
                if p.any {
                    out.tainted = true;
                }
                for t in p.tys.clone() {
                    self.index_interps(&t, args, &mut out, false);
                }
            }
        }
        if args.is_empty() {
            out.unknown = Some(Deferral::Context);
        }
        let s = self.results(&out);
        self.interps.insert(e, Rc::new(out));
        s
    }

    /// Operator callees at the current place with this arity.
    fn operator_callees(&mut self, name: &Name, arity: usize) -> (Vec<Rc<Callee>>, bool) {
        let set = self.overloads_here(name);
        let mut list: Vec<Overload> = set.visible.iter().map(|x| x.overload.clone()).collect();
        list.extend(self.universal_ops(name));
        let (callees, partial) = self.callees(&list);
        let callees = explicit_over_implicit(callees)
            .into_iter()
            .filter(|c| c.params.len() == arity && c.result.is_some())
            .collect();
        (callees, partial)
    }

    fn operator_set(&mut self, e: ExprId, name: &Name, operands: &[ExprId]) -> Set {
        let (callees, partial) = self.operator_callees(name, operands.len());
        let args: Vec<Assoc> = operands
            .iter()
            .map(|x| Assoc {
                formal: None,
                actual: Actual::Expr(*x),
            })
            .collect();
        let mut out = Interps {
            tainted: partial,
            ..Interps::default()
        };
        if partial {
            out.unknown = Some(Deferral::Untyped);
        }
        self.calls(&callees, &args, true, &mut out);
        let s = self.results(&out);
        self.interps.insert(e, Rc::new(out));
        s
    }

    // Complete contexts.

    /// Type the innermost complete context whose expressions are `roots`
    /// with `f`, unless an operand anywhere in it has a type this stage
    /// does not know: then every expression of it is deferred, and none is
    /// typed or diagnosed (LRM 12.5). Inside a context, `f` just runs.
    fn complete<R>(&mut self, roots: &[ExprId], f: impl FnOnce(&mut Self) -> R) -> Option<R> {
        if self.ctx > 0 {
            return Some(f(self));
        }
        let mut why = None;
        for &r in roots {
            self.cands(r);
            why = why.or(self.opaque(r));
        }
        #[cfg(test)]
        self.contexts.push(roots.to_vec());
        if let Some(d) = why {
            for &r in roots {
                self.defer_tree(r, d);
            }
            return None;
        }
        self.ctx += 1;
        let issues = self.out.issues.len();
        self.disputed = false;
        let out = f(self);
        self.ctx -= 1;
        // A disputed interpretation is unknown like any other: the whole
        // context is deferred, and nothing in it typed or diagnosed.
        if std::mem::take(&mut self.disputed) {
            self.out.issues.truncate(issues);
            for &r in roots {
                self.forget(r);
                self.defer_tree(r, Deferral::Disputed);
            }
            return None;
        }
        Some(out)
    }

    /// An interpretation the reference tools choose differently: the
    /// complete context around `e` is deferred.
    fn dispute(&mut self, e: ExprId) {
        self.defer_tree(e, Deferral::Disputed);
        self.disputed = true;
    }

    /// Clear the facts of `e` and everything inside it.
    pub(super) fn forget(&mut self, e: ExprId) {
        let mut stack = vec![e];
        while let Some(x) = stack.pop() {
            self.set_fact(x, Fact::None);
            match self.expr(x) {
                Expr::Range { left, right, .. } => stack.extend([left, right]),
                Expr::Subtype(_) | Expr::Missing => {}
                ref other => children(other, &mut stack),
            }
        }
    }

    /// Why `e` or an operand inside it has a type this stage does not
    /// know, if one has.
    pub(super) fn opaque(&mut self, e: ExprId) -> Option<Deferral> {
        if let Some(d) = self.opaques.get(&e) {
            return *d;
        }
        let d = if self.depth > MAX_DEPTH {
            Some(Deferral::Depth)
        } else {
            self.depth += 1;
            let mut d = self.own_unknown(e);
            if d.is_none() {
                for x in self.operands(e) {
                    d = self.opaque(x);
                    if d.is_some() {
                        break;
                    }
                }
            }
            self.depth -= 1;
            d
        };
        self.opaques.insert(e, d);
        d
    }

    /// The reason to defer for a type this stage does not know.
    fn why(&mut self, t: &Ty) -> Deferral {
        match self.def(t) {
            Some(_) => Deferral::Generic,
            None => Deferral::Untyped,
        }
    }

    /// Why `e` itself, without its operands, has a type this stage does
    /// not know, if it has.
    fn own_unknown(&mut self, e: ExprId) -> Option<Deferral> {
        #[cfg(test)]
        if self.poison.contains(&e) {
            return Some(Deferral::Context);
        }
        if let Some(i) = self.interps.get(&e)
            && let Some(d) = i.deferral.or(i.unknown)
        {
            return Some(d);
        }
        match self.expr(e) {
            Expr::Missing | Expr::Literal(Literal::Error) => Some(Deferral::Context),
            Expr::Literal(Literal::Char(_)) | Expr::Name(_) => self.meaning_unknown(e),
            Expr::Selected { all: false, .. } => match &*self.meaning(e) {
                Meaning::Field => {
                    let s = self.cands(e);
                    s.any.then_some(Deferral::Protected)
                }
                _ => self.meaning_unknown(e),
            },
            Expr::Physical { unit, .. } => match &*self.meaning(unit) {
                Meaning::Unit(t) => {
                    let t = t.clone();
                    self.unknown(&t).then(|| self.why(&t))
                }
                _ => Some(Deferral::Context),
            },
            Expr::Attribute { .. } => self.attr_unknown(e, &[]),
            Expr::Apply { prefix, args } => {
                if let Expr::Attribute { .. } = self.expr(prefix) {
                    return self.attr_unknown(prefix, &args);
                }
                // A discrete range of a slice.
                for a in &args {
                    if let Actual::Expr(x) = a.actual
                        && self.is_range(x)
                        && let Some(d) = self.range_unknown(x)
                    {
                        return Some(d);
                    }
                }
                None
            }
            Expr::External { subtype, .. } => {
                self.mark(subtype).is_none().then_some(Deferral::External)
            }
            Expr::Qualified { mark, .. } => self.mark(mark).is_none().then_some(Deferral::Context),
            _ => None,
        }
    }

    fn meaning_unknown(&mut self, e: ExprId) -> Option<Deferral> {
        match &*self.meaning(e) {
            Meaning::Object(t) | Meaning::Unit(t) => {
                let t = t.clone();
                self.unknown(&t).then(|| self.why(&t))
            }
            Meaning::Callees { .. } | Meaning::Field => None,
            Meaning::Unknown(d) => Some(d.unwrap_or(Deferral::Context)),
            // A type, package or label in a value position: name
            // resolution reported it.
            Meaning::Type(_) | Meaning::Other => Some(Deferral::Context),
        }
    }

    /// Why a discrete range has a type this stage does not know.
    fn range_unknown(&mut self, x: ExprId) -> Option<Deferral> {
        match self.expr(x) {
            Expr::Range { left, right, .. } => self.opaque(left).or_else(|| self.opaque(right)),
            Expr::Attribute { .. } => self.attr_unknown(x, &[]),
            Expr::Apply { prefix, args } => self.attr_unknown(prefix, &args),
            _ => None,
        }
    }

    /// The operands of `e` that are typed in its context: the actuals,
    /// operands, indices and value prefixes whose interpretation the
    /// interpretation of `e` depends on.
    fn operands(&mut self, e: ExprId) -> Vec<ExprId> {
        let mut out = Vec::new();
        match self.expr(e) {
            Expr::Selected {
                prefix, all: true, ..
            } => {
                // A type mark is not an operand: `.all` of it is an error.
                if self.acc_mark_prefix(prefix).is_none() {
                    out.push(prefix);
                }
            }
            Expr::Selected {
                prefix, all: false, ..
            } => {
                if matches!(&*self.meaning(e), Meaning::Field) {
                    out.push(prefix);
                }
            }
            Expr::Attribute { prefix, .. } => {
                if self.attr_value_prefix(e, &[]) {
                    out.push(prefix);
                }
            }
            Expr::Apply { prefix, args } => {
                match self.expr(prefix) {
                    Expr::Attribute { prefix: p, .. } => {
                        if self.attr_value_prefix(prefix, &args) {
                            out.push(p);
                        }
                    }
                    Expr::Name(_) => {}
                    Expr::Selected { all: false, .. } => {
                        if matches!(&*self.meaning(prefix), Meaning::Field) {
                            out.push(prefix);
                        }
                    }
                    _ => out.push(prefix),
                }
                for a in &args {
                    if let Actual::Expr(x) | Actual::Inertial(x) = a.actual
                        && !self.is_range(x)
                    {
                        out.push(x);
                    }
                }
            }
            Expr::Qualified { operand, .. } => out.push(operand),
            Expr::Allocator(x) => {
                if matches!(self.expr(x), Expr::Qualified { .. }) {
                    out.push(x);
                }
            }
            Expr::Paren(x) | Expr::Unary { operand: x, .. } => out.push(x),
            Expr::Binary { lhs, rhs, .. }
            | Expr::Range {
                left: lhs,
                right: rhs,
                ..
            } => {
                out.push(lhs);
                out.push(rhs);
            }
            _ => {}
        }
        out
    }

    // Choosing an interpretation (LRM 9.3.6, 12.5).
    //
    // An implicit conversion of a convertible universal operand is applied
    // only if the innermost complete context determines a unique target
    // type for it and no legal interpretation of the context avoids it. An
    // interpretation is legal, then, only if every conversion it applies is
    // applied by every interpretation of the context: its conversions are
    // the least set. Operands are disjoint subtrees, so the conversions all
    // interpretations through one interpretation of a node apply are those
    // its operands' interpretations all apply, and an interpretation of the
    // node applies no other exactly when its operands' do.

    /// The interpretations of `e` as a value of type `t`: the conversions
    /// all of them apply, and how many apply no other; None when there is
    /// no interpretation.
    pub(super) fn sum(&mut self, e: ExprId, t: &Ty) -> Option<Sum> {
        let key = (e, t.clone());
        if let Some(s) = self.sums.get(&key) {
            return s.clone();
        }
        self.work += 1;
        let s = if self.depth > MAX_DEPTH || self.work > BUDGET {
            // Not reached for a context that was not deferred: its depth
            // is bounded, and the budget defers the rest of the arena.
            Some(Sum {
                conv: Rc::from([]),
                count: 1,
            })
        } else {
            self.depth += 1;
            let s = self.sum_of(e, t);
            self.depth -= 1;
            s
        };
        self.sums.insert(key, s.clone());
        s
    }

    fn sum_of(&mut self, e: ExprId, t: &Ty) -> Option<Sum> {
        match self.expr(e) {
            Expr::Paren(x) => return self.sum(x, t),
            Expr::Selected {
                prefix, all: true, ..
            } => {
                // The access types designating `t`.
                let p = self.cands(prefix);
                let mut access = Vec::new();
                for a in p.tys.clone() {
                    if let Some(TypeDef {
                        kind: TypeKind::Access { designated },
                        ..
                    }) = self.def(&a)
                        && designated.base == *t
                    {
                        access.push(a);
                    }
                }
                return self.alternatives(prefix, &access);
            }
            Expr::Selected {
                prefix,
                all: false,
                suffix: Some(name),
            } if matches!(&*self.meaning(e), Meaning::Field) => {
                // The record types with an element `name` of type `t`.
                let p = self.cands(prefix);
                let records: Vec<Ty> = self
                    .elements(&p, &name)
                    .into_iter()
                    .filter(|(_, _, x)| x == t)
                    .map(|(r, _, _)| r)
                    .collect();
                return self.alternatives(prefix, &records);
            }
            _ => {}
        }
        if let Some(i) = self.interps.get(&e).cloned() {
            let args = self.node_args(e);
            let ranked = self.rank(e, &i.list, &args, &Want::Ty(t.clone()));
            return total(&ranked);
        }
        // A value with no interpretation to choose.
        let s = self.cands(e);
        self.leaf_sum(e, &s, t)
    }

    /// The interpretations of `x` as a value of one of `types`.
    fn alternatives(&mut self, x: ExprId, types: &[Ty]) -> Option<Sum> {
        let mut ranked = Vec::new();
        for (index, t) in types.iter().enumerate() {
            if let Some(s) = self.sum(x, t) {
                ranked.push(Ranked {
                    index,
                    conv: s.conv.to_vec(),
                    count: s.count,
                });
            }
        }
        total(&ranked)
    }

    /// A value of the set as a value of type `t`: a convertible universal
    /// value converts to a numeric type of its class.
    fn leaf_sum(&mut self, e: ExprId, s: &Set, t: &Ty) -> Option<Sum> {
        let one = |conv: Vec<Conv>| {
            Some(Sum {
                conv: conv.into(),
                count: 1,
            })
        };
        if s.any || self.unknown(t) || s.tys.contains(t) {
            return one(Vec::new());
        }
        match t {
            Ty::UniversalInteger => return if s.uint { one(Vec::new()) } else { None },
            Ty::UniversalReal => return if s.ureal { one(Vec::new()) } else { None },
            _ => {}
        }
        if (s.uint && self.integer_like(t)) || (s.ureal && self.real_like(t)) {
            return one(vec![(e, t.clone())]);
        }
        if self.accepts(s, t) {
            return one(Vec::new());
        }
        None
    }

    /// The associations of a call, or the operands of an operator.
    fn node_args(&mut self, e: ExprId) -> Vec<Assoc> {
        let positional = |x: ExprId| Assoc {
            formal: None,
            actual: Actual::Expr(x),
        };
        match self.expr(e) {
            Expr::Apply { args, .. } => args,
            Expr::Unary { operand, .. } => vec![positional(operand)],
            Expr::Binary { lhs, rhs, .. } => vec![positional(lhs), positional(rhs)],
            _ => Vec::new(),
        }
    }

    /// Whether the result `r` of interpretation `i` fits `want`. The result
    /// of a universal operator converts to nothing (LRM 9.3.6).
    fn result_fits(&mut self, i: &Interp, r: &Ty, want: &Want) -> bool {
        if universal_ty(r) && !self.convertible(i) {
            match want {
                Want::Ty(t) => r == t || self.unknown(t),
                _ => true,
            }
        } else {
            self.fits(r, want)
        }
    }

    /// The operands of `e` that interpretation `i` types, with their types.
    fn parts(&mut self, e: ExprId, i: &Interp, args: &[Assoc]) -> Vec<(ExprId, Ty)> {
        let mut out = Vec::new();
        let indices = |out: &mut Vec<(ExprId, Ty)>, indices: &[Option<Ty>]| {
            for (a, t) in args.iter().zip(indices) {
                if let (Actual::Expr(x), Some(t)) = (&a.actual, t) {
                    out.push((*x, t.clone()));
                }
            }
        };
        match i {
            Interp::Call(c, map) => {
                for (a, &p) in args.iter().zip(map) {
                    if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                        out.push((x, c.params[p].ty.clone()));
                    }
                }
            }
            Interp::Index {
                array,
                indices: list,
                deref,
                ..
            } => {
                self.prefix_part(e, array, *deref, &mut out);
                indices(&mut out, list);
            }
            Interp::ResultIndex { indices: list, .. } => indices(&mut out, list),
            Interp::Slice { array, deref, .. } => self.prefix_part(e, array, *deref, &mut out),
            Interp::Conversion(_) => {}
        }
        out
    }

    /// The prefix of an indexed name or slice `e` when it is a value with
    /// interpretations of its own, with the type it has.
    fn prefix_part(&mut self, e: ExprId, array: &Ty, deref: bool, out: &mut Vec<(ExprId, Ty)>) {
        let Expr::Apply { prefix, .. } = self.expr(e) else {
            return;
        };
        let named = match self.expr(prefix) {
            Expr::Name(_) => true,
            Expr::Selected { all: false, .. } => !matches!(&*self.meaning(prefix), Meaning::Field),
            _ => false,
        };
        if !named && let Some(t) = self.prefix_ty(prefix, array, deref) {
            out.push((prefix, t));
        }
    }

    /// The interpretations of `list` that fit `want`, with the conversions
    /// all interpretations through each apply, and how many apply no
    /// other.
    fn rank(&mut self, e: ExprId, list: &[Interp], args: &[Assoc], want: &Want) -> Vec<Ranked> {
        let mut out = Vec::new();
        'next: for (index, i) in list.iter().enumerate() {
            let mut conv: Vec<Conv> = Vec::new();
            if let Some(r) = i.result() {
                // A universal bound of a range whose bounds are both
                // universal: the range converts as a whole, and the bound
                // keeps its type (LRM 5.3.2.2).
                let bound = r == Ty::UniversalInteger && self.universal_bounds.contains(&e);
                if !bound && !self.result_fits(i, &r, want) {
                    continue;
                }
                // A convertible universal result converts to the type the
                // context requires.
                if !bound
                    && let Want::Ty(t) = want
                    && r != *t
                    && universal_ty(&r)
                    && !self.unknown(t)
                {
                    conv.push((e, t.clone()));
                }
            }
            let mut count: u8 = 1;
            for (x, t) in self.parts(e, i, args) {
                match self.sum(x, &t) {
                    Some(s) => {
                        conv.extend(s.conv.iter().cloned());
                        count = count.saturating_mul(s.count).min(2);
                    }
                    None => continue 'next,
                }
            }
            out.push(Ranked { index, conv, count });
        }
        out
    }

    /// Choose the interpretation of `e` that fits `want`: the one legal
    /// interpretation, whose conversions are those every interpretation
    /// applies.
    fn select(
        &mut self,
        e: ExprId,
        list: &[Interp],
        args: &[Assoc],
        want: &Want,
    ) -> Result<usize, Fail> {
        #[cfg(test)]
        if self.dispute.contains(&e) {
            return Err(Fail::Disputed);
        }
        let ranked = self.rank(e, list, args, want);
        if ranked.is_empty() {
            let fit: Vec<usize> = (0..list.len())
                .filter(|&i| match list[i].result() {
                    Some(r) => self.result_fits(&list[i], &r, want),
                    None => true,
                })
                .collect();
            return match fit.as_slice() {
                _ if list.is_empty() => Err(Fail::None),
                [] => Err(Fail::Mismatch),
                // Its operands report why they do not fit.
                [one] => Ok(*one),
                _ => Err(Fail::None),
            };
        }
        let least = total(&ranked).map_or(0, |s| s.conv.len());
        let legal: Vec<&Ranked> = ranked.iter().filter(|r| r.conv.len() == least).collect();
        let counted: Vec<usize> = legal
            .iter()
            .filter(|r| r.count > 0)
            .map(|r| r.index)
            .collect();
        // The disputed family (decision 0016): where the reference tools
        // choose differently, typing commits to nothing. More than one
        // interpretation fits, no single one applies only the conversions
        // every interpretation applies unless it is a call of a declared
        // subprogram, and the expression applies a declared operator to an
        // operand that is or contains a convertible universal operand, or
        // has an attribute value.
        // A case selector has no type to convert to: the tools choose among
        // its interpretations differently whatever they convert.
        let settled = *want != Want::Any
            && matches!(legal.as_slice(), [r] if r.count == 1
            && !matches!(&list[r.index], Interp::Call(c, _) if matches!(c.ov, Overload::Decl(_))));
        if ranked.len() > 1 && !settled && self.family(e) {
            return Err(Fail::Disputed);
        }
        match (legal.as_slice(), counted.as_slice()) {
            // One legal interpretation here; an operand reports any
            // ambiguity of its own.
            (_, [one]) | ([Ranked { index: one, .. }], []) => Ok(*one),
            ([], _) => Err(Fail::Ambiguous(ranked.iter().map(|r| r.index).collect())),
            (_, []) => Err(Fail::Ambiguous(legal.iter().map(|r| r.index).collect())),
            (_, many) => Err(Fail::Ambiguous(many.to_vec())),
        }
    }

    /// Whether `e` is in the disputed family: it applies a declared binary
    /// operator to an operand that is or contains a numeric literal, or it
    /// has an attribute value of a universal type.
    fn family(&mut self, e: ExprId) -> bool {
        let mut stack = vec![e];
        while let Some(x) = stack.pop() {
            let node = self.expr(x);
            if self.attribute_value(x) {
                let s = self.cands(x);
                if s.uint || s.ureal {
                    return true;
                }
            }
            if let Expr::Binary { lhs, rhs, .. } = node {
                let declared = self.interps.get(&x).is_some_and(|i| {
                    i.list.iter().any(
                        |i| matches!(i, Interp::Call(c, _) if matches!(c.ov, Overload::Decl(_))),
                    )
                });
                if declared && (self.has_literal(lhs) || self.has_literal(rhs)) {
                    return true;
                }
            }
            children(&node, &mut stack);
        }
        false
    }

    /// Whether `e` is or contains a numeric literal.
    fn has_literal(&self, e: ExprId) -> bool {
        let mut stack = vec![e];
        while let Some(x) = stack.pop() {
            let node = self.expr(x);
            if let Expr::Literal(Literal::Integer(_) | Literal::Real(_)) = node {
                return true;
            }
            children(&node, &mut stack);
        }
        false
    }

    /// Whether `x` is the value of an attribute.
    fn attribute_value(&self, x: ExprId) -> bool {
        match self.expr(x) {
            Expr::Attribute { .. } => true,
            Expr::Apply { prefix, .. } => matches!(self.expr(prefix), Expr::Attribute { .. }),
            _ => false,
        }
    }

    pub(super) fn describe(&mut self, ov: &Overload) -> String {
        match ov {
            Overload::Decl(k) => {
                let profile = match ty::decl_type(self.db, self.project, k) {
                    DeclTy::Subprogram(p) => Some(p.signature()),
                    DeclTy::Literal(t) => Some(ty::Signature {
                        params: Vec::new(),
                        result: Some(t),
                    }),
                    _ => None,
                };
                let text = crate::resolve::describe(self.db, &Def::Decl(k.clone()), &k.name);
                let mut out = text
                    .rsplit_once('@')
                    .map_or(text.clone(), |(p, _)| p.to_owned());
                if let Some(p) = profile {
                    out.push_str(&self.signature_words(&p));
                }
                out
            }
            Overload::Implicit(t, i) => {
                let ops = ty::implicit_ops(self.db, self.project, t);
                match ops.get(*i as usize) {
                    Some(op) => {
                        let sig = op.signature();
                        format!("predefined {}{}", op.name, self.signature_words(&sig))
                    }
                    None => "predefined operation".into(),
                }
            }
        }
    }

    fn signature_words(&self, s: &ty::Signature) -> String {
        let params: Vec<String> = s.params.iter().map(|t| self.ty_name(t)).collect();
        let mut out = format!(" [{}", params.join(", "));
        if let Some(r) = &s.result {
            if !params.is_empty() {
                out.push(' ');
            }
            out.push_str("return ");
            out.push_str(&self.ty_name(r));
        }
        out.push(']');
        out
    }

    /// The words for the actuals of a call.
    fn actual_words(&mut self, args: &[Assoc]) -> String {
        let words: Vec<String> = args
            .iter()
            .filter_map(|a| match a.actual {
                Actual::Expr(x) | Actual::Inertial(x) => {
                    let s = self.cands(x);
                    Some(self.set_words(&s))
                }
                _ => None,
            })
            .collect();
        if words.is_empty() {
            "no arguments".to_owned()
        } else {
            words.join(", ")
        }
    }

    /// Report why no interpretation was chosen. Returns whether `e` and
    /// everything in it was deferred instead.
    fn failed(
        &mut self,
        e: ExprId,
        fail: Fail,
        list: &[Interp],
        args: &[Assoc],
        what: &str,
        want: &Want,
    ) -> bool {
        match fail {
            Fail::None => {
                let actuals = self.actual_words(args);
                self.issue(
                    code::NO_OVERLOAD,
                    e,
                    format!("no visible {what} accepts {actuals}"),
                );
            }
            Fail::Mismatch => {
                let mut s = Set::default();
                for i in list {
                    if let Some(t) = i.result() {
                        self.add(&mut s, &t);
                    }
                }
                self.mismatch(e, &s, want);
            }
            Fail::Disputed => {
                self.dispute(e);
                return true;
            }
            Fail::Ambiguous(which) => {
                // A call with arguments against the indexed result of a call
                // without: NVC 1.23.1 takes the call, GHDL 6.1.0 reports the
                // ambiguity; left undecided (decision 0016).
                let call = which.iter().any(|&i| matches!(list[i], Interp::Call(..)));
                let indexed = which
                    .iter()
                    .any(|&i| matches!(list[i], Interp::ResultIndex { .. }));
                if call && indexed {
                    self.dispute(e);
                    return true;
                }
                if *want == Want::Unknown {
                    self.set_fact(e, Fact::Deferred(Deferral::Context));
                    return false;
                }
                let mut names: Vec<String> = Vec::new();
                for &i in which.iter().take(4) {
                    let word = match &list[i] {
                        Interp::Call(c, _) | Interp::ResultIndex { callee: c, .. } => {
                            let ov = c.ov.clone();
                            self.describe(&ov)
                        }
                        Interp::Index { .. } => "an indexed name".into(),
                        Interp::Slice { .. } => "a slice".into(),
                        Interp::Conversion(t) => format!("a conversion to {}", self.ty_name(t)),
                    };
                    names.push(word);
                }
                let more = if which.len() > 4 {
                    format!(" and {} more", which.len() - 4)
                } else {
                    String::new()
                };
                self.issue(
                    code::AMBIGUOUS,
                    e,
                    format!(
                        "ambiguous {what}: {} interpretations fit: {}{more}",
                        which.len(),
                        names.join("; ")
                    ),
                );
            }
        }
        false
    }

    /// Type `e` in a context requiring `want`. Returns its type in that
    /// context, or None when it is unknown or wrong.
    pub(super) fn check(&mut self, e: ExprId, want: &Want) -> Option<Ty> {
        if self.ctx == 0 {
            if let Want::Deferred(d) = want {
                self.defer_tree(e, *d);
                return None;
            }
            return self.complete(&[e], |s| s.check(e, want)).flatten();
        }
        if self.depth > MAX_DEPTH {
            self.defer_tree(e, Deferral::Depth);
            return None;
        }
        if self.work > BUDGET {
            self.defer_tree(e, Deferral::Budget);
            return None;
        }
        self.depth += 1;
        let r = self.check_inner(e, want);
        self.depth -= 1;
        r
    }

    fn check_inner(&mut self, e: ExprId, want: &Want) -> Option<Ty> {
        match self.expr(e) {
            Expr::Missing => {
                self.set_fact(e, Fact::Error);
                None
            }
            Expr::Literal(l) => self.literal(e, &l, want),
            Expr::Physical { unit, .. } => match &*self.meaning(unit) {
                Meaning::Unit(t) => {
                    let t = t.clone();
                    self.leaf(e, t, want)
                }
                _ => {
                    self.set_fact(e, Fact::Error);
                    None
                }
            },
            Expr::Name(_) => self.name(e, want),
            Expr::Selected {
                prefix,
                all,
                suffix,
            } => {
                if all {
                    self.dereference(e, prefix, want)
                } else if matches!(&*self.meaning(e), Meaning::Field) {
                    self.element(e, prefix, suffix, want)
                } else {
                    self.name(e, want)
                }
            }
            Expr::Attribute { .. } => self.attr_check(e, e, &[], want),
            Expr::Apply { prefix, args } => self.apply(e, prefix, &args, want),
            Expr::External { subtype, path, .. } => match self.mark(subtype) {
                Some(t) => {
                    // The index of a generate statement's pathname element
                    // is a complete context of its own (LRM 8.7, 12.5).
                    for i in path.segments.iter().filter_map(|s| s.index) {
                        self.check(i, &Want::Unknown);
                    }
                    // The constraint of the subtype indication, which
                    // elaboration evaluates to view the object (LRM 8.7).
                    if let Expr::Subtype(si) = self.expr(subtype)
                        && let Some(c) = &si.constraint
                    {
                        self.constraint(c, Some(t.clone()));
                    }
                    self.keep_external_facts(e);
                    self.leaf(e, t, want)
                }
                None => {
                    self.set_fact(e, Fact::Deferred(Deferral::External));
                    None
                }
            },
            Expr::Qualified { mark, operand } => {
                let Some(t) = self.mark(mark) else {
                    self.check(operand, &Want::Unknown);
                    self.set_fact(e, Fact::Error);
                    return None;
                };
                self.qualified_operand(operand);
                self.check(operand, &Want::Ty(t.clone()));
                self.qualified_aggregate(mark, operand);
                if self.fits(&t, want) {
                    self.typed(e, t, want, Via::Qualified)
                } else {
                    let s = self.of(&t);
                    self.mismatch(e, &s, want);
                    None
                }
            }
            Expr::Allocator(x) => self.allocator(e, x, want),
            Expr::Aggregate(list) => self.aggregate(e, &list, want),
            Expr::Paren(x) => {
                let r = self.check(x, want);
                self.paren_others_check(x);
                let f = self
                    .out
                    .facts
                    .get(x.0 as usize)
                    .cloned()
                    .unwrap_or_default();
                let f = match f {
                    Fact::Typed(t) => Fact::typed(t.ty, t.universal, Via::Value),
                    other => other,
                };
                self.set_fact(e, f);
                r
            }
            Expr::Unary { op, operand } => {
                let what = format!("operator \"{}\"", op.symbol());
                self.call(e, &[operand], &what, want)
            }
            Expr::Binary { op, lhs, rhs } => {
                let what = format!("operator \"{}\"", op.symbol());
                self.call(e, &[lhs, rhs], &what, want)
            }
            Expr::Range { .. } | Expr::Subtype(_) => {
                self.range(e, None);
                None
            }
        }
    }

    /// A value of a single known type.
    fn leaf(&mut self, e: ExprId, t: Ty, want: &Want) -> Option<Ty> {
        if self.fits(&t, want) {
            self.typed(e, t, want, Via::Value)
        } else {
            let s = self.of(&t);
            self.mismatch(e, &s, want);
            None
        }
    }

    fn literal(&mut self, e: ExprId, l: &Literal, want: &Want) -> Option<Ty> {
        match l {
            Literal::Integer(_) => self.leaf(e, Ty::UniversalInteger, want),
            Literal::Real(_) => self.leaf(e, Ty::UniversalReal, want),
            Literal::Char(_) => self.name(e, want),
            Literal::String(text) | Literal::BitString(text) => self.string(e, text, want),
            Literal::Null => match want {
                Want::Ty(t) => {
                    let t = t.clone();
                    if self.unknown(&t) || self.class(&t) == Some(Class::Access) {
                        self.typed(e, t, want, Via::Value)
                    } else {
                        let s = self.cands(e);
                        self.mismatch(e, &s, want);
                        None
                    }
                }
                _ => {
                    self.set_fact(e, Fact::Deferred(Deferral::Context));
                    None
                }
            },
            Literal::Error => {
                self.set_fact(e, Fact::Error);
                None
            }
        }
    }

    /// A string or bit string literal: a one-dimensional array of a
    /// character type whose element type has every character as a literal
    /// (LRM 9.3.2, 15.8).
    fn string(&mut self, e: ExprId, text: &str, want: &Want) -> Option<Ty> {
        let Want::Ty(t) = want else {
            self.set_fact(e, Fact::Deferred(Deferral::Context));
            return None;
        };
        let t = t.clone();
        if self.unknown(&t) {
            return self.typed(e, t, want, Via::Value);
        }
        let Some(literals) = self.char_array(&t) else {
            let s = self.cands(e);
            self.mismatch(e, &s, want);
            return None;
        };
        let base = match self.def(&t) {
            Some(TypeDef {
                kind: TypeKind::Array { element, .. },
                ..
            }) => Some(element.base),
            _ => None,
        };
        let element = base.as_ref().map(|b| self.ty_name(b)).unwrap_or_default();
        let mut seen: Vec<char> = Vec::new();
        for c in text.chars() {
            if seen.contains(&c) {
                continue;
            }
            seen.push(c);
            let n = Name::character(&format!("'{c}'"));
            if !literals.contains(&n) {
                self.issue(
                    code::LITERAL,
                    e,
                    format!(
                        "'{c}' is not a literal of {element}, the element type of {}",
                        { self.ty_name(&t) }
                    ),
                );
                return None;
            }
            // Each character must be visible as a literal of the element
            // type at the place (LRM 9.3.2). GHDL 6.1.0 rejects any that is
            // not; NVC 1.23.1 only one that is visible as a literal of two
            // other types, as '0' is of BIT and CHARACTER, which it
            // reports ambiguous. Only that is diagnosed (decision 0016).
            if let Some(b) = &base {
                let (element_visible, others) = self.literal_visibility(&n, b);
                if !element_visible && others >= 2 {
                    self.issue(
                        code::LITERAL,
                        e,
                        format!("'{c}' of {element} is not visible here"),
                    );
                    return None;
                }
            }
        }
        self.typed(e, t, want, Via::Value)
    }

    /// Whether the character literal `n` of type `t` is visible at the
    /// place, and of how many other types a literal `n` is visible.
    pub(super) fn literal_visibility(&mut self, n: &Name, t: &Ty) -> (bool, usize) {
        let (scope, pos) = self.place;
        let mut mine = false;
        let mut others: Vec<Ty> = Vec::new();
        for c in crate::resolve::candidates_at(self.db, self.project, scope, pos, n).iter() {
            if let Def::Decl(k) = &c.def
                && let DeclTy::Literal(l) = ty::decl_type(self.db, self.project, k)
            {
                if l == *t {
                    mine = true;
                } else if !others.contains(&l) {
                    others.push(l);
                }
            }
        }
        (mine, others.len())
    }

    /// A simple or expanded name, or a character literal.
    fn name(&mut self, e: ExprId, want: &Want) -> Option<Ty> {
        let m = self.meaning(e);
        match &*m {
            Meaning::Object(t) | Meaning::Unit(t) => {
                let t = t.clone();
                self.leaf(e, t, want)
            }
            Meaning::Callees { .. } => {
                self.cands(e);
                let i = self.interps.get(&e).cloned().unwrap_or_default();
                if let Some(d) = i.deferral {
                    self.set_fact(e, Fact::Deferred(d));
                    return None;
                }
                match self.select(e, &i.list, &[], want) {
                    Ok(k) => {
                        let Interp::Call(c, _) = &i.list[k] else {
                            return None;
                        };
                        let r = c.result.clone().unwrap_or(Ty::Error);
                        let ov = c.ov.clone();
                        self.typed(e, r, want, Via::Overload(ov))
                    }
                    Err(_) if i.tainted => {
                        self.set_fact(e, Fact::Deferred(Deferral::Context));
                        None
                    }
                    Err(Fail::Mismatch) if matches!(self.expr(e), Expr::Literal(_)) => {
                        let Want::Ty(t) = want else { return None };
                        let lit = match self.expr(e) {
                            Expr::Literal(l) => l.designator().map(|n| n.to_string()),
                            _ => None,
                        }
                        .unwrap_or_default();
                        let t = self.ty_name(t);
                        self.issue(
                            code::LITERAL,
                            e,
                            format!("{lit} is not a literal of type {t}"),
                        );
                        None
                    }
                    Err(Fail::None) => {
                        let what = match self.expr(e) {
                            Expr::Name(n) => format!("function {n}"),
                            Expr::Selected {
                                suffix: Some(n), ..
                            } => format!("function {n}"),
                            _ => "literal".into(),
                        };
                        let _ = self.failed(e, Fail::None, &i.list, &[], &what, want);
                        None
                    }
                    Err(f) => {
                        let what = match self.expr(e) {
                            Expr::Name(n)
                            | Expr::Selected {
                                suffix: Some(n), ..
                            } => format!("name {n}"),
                            _ => "literal".into(),
                        };
                        let _ = self.failed(e, f, &i.list, &[], &what, want);
                        None
                    }
                }
            }
            Meaning::Unknown(Some(d)) => {
                self.set_fact(e, Fact::Deferred(*d));
                None
            }
            Meaning::Field => {
                if let Expr::Selected { prefix, suffix, .. } = self.expr(e) {
                    self.element(e, prefix, suffix, want)
                } else {
                    None
                }
            }
            // Types, packages and labels in a value position, and names
            // that did not resolve, were reported by name resolution.
            Meaning::Unknown(None) | Meaning::Type(_) | Meaning::Other => {
                self.set_fact(e, Fact::Error);
                None
            }
        }
    }

    /// `prefix.all`.
    fn dereference(&mut self, e: ExprId, prefix: ExprId, want: &Want) -> Option<Ty> {
        if let Some(name) = self.acc_mark_prefix(prefix) {
            self.issue(
                code::DEREFERENCE,
                e,
                format!("{name} is a type, not an object of an access type: .all selects the object an access value designates (LRM 8.3)"),
            );
            return None;
        }
        let p = self.cands(prefix);
        let mut found: Vec<(Ty, Ty)> = Vec::new();
        for t in p.tys.clone() {
            if let Some(TypeDef {
                kind: TypeKind::Access { designated },
                ..
            }) = self.def(&t)
            {
                found.push((t, designated.base));
            }
        }
        let none = found.is_empty();
        let fitting: Vec<(Ty, Ty)> = found
            .into_iter()
            .filter(|(_, d)| self.fits(&d.clone(), want))
            .collect();
        match fitting.as_slice() {
            [(a, d)] => {
                let (a, d) = (a.clone(), d.clone());
                self.check(prefix, &Want::Ty(a));
                self.typed(e, d, want, Via::Dereference)
            }
            _ => {
                self.check(prefix, &Want::Unknown);
                if p.any {
                    self.set_fact(e, Fact::Deferred(Deferral::Context));
                } else if none && !p.tys.is_empty() {
                    let types = self.set_words(&p);
                    self.issue(
                        code::DEREFERENCE,
                        e,
                        format!(
                            "{types} is not an access type: .all selects the object an access value designates (LRM 8.3)"
                        ),
                    );
                } else {
                    let s = self.cands(e);
                    self.mismatch(e, &s, want);
                }
                None
            }
        }
    }

    /// A record element selected from a value (LRM 8.3).
    fn element(
        &mut self,
        e: ExprId,
        prefix: ExprId,
        suffix: Option<Name>,
        want: &Want,
    ) -> Option<Ty> {
        let Some(name) = suffix else {
            self.set_fact(e, Fact::Error);
            return None;
        };
        let p = self.cands(prefix);
        if p.any || self.protected(&p) {
            let d = if p.any {
                Deferral::Context
            } else {
                Deferral::Protected
            };
            self.check(prefix, &Want::Unknown);
            self.defer_tree(e, d);
            if p.any {
                // The prefix keeps what its own check found.
                self.set_fact(e, Fact::Deferred(d));
            }
            return None;
        }
        let found = self.elements(&p, &name);
        let fitting: Vec<(Ty, bool, Ty)> = found
            .iter()
            .filter(|(_, _, t)| self.fits(&t.clone(), want))
            .cloned()
            .collect();
        match fitting.as_slice() {
            [(record, deref, t)] => {
                let (record, deref, t) = (record.clone(), *deref, t.clone());
                self.check(prefix, &Want::Ty(record));
                let _ = deref;
                self.typed(e, t, want, Via::Element(name))
            }
            [] if found.is_empty() => {
                self.check(prefix, &Want::Unknown);
                if p.tys.is_empty() {
                    self.set_fact(e, Fact::Error);
                    return None;
                }
                let types = self.set_words(&p);
                self.issue(
                    code::NO_ELEMENT,
                    e,
                    format!("{types} has no element named {name}"),
                );
                None
            }
            [] => {
                self.check(prefix, &Want::Unknown);
                let mut s = Set::default();
                for (_, _, t) in &found {
                    self.add(&mut s, t);
                }
                self.mismatch(e, &s, want);
                None
            }
            _ => {
                self.check(prefix, &Want::Unknown);
                self.set_fact(e, Fact::Deferred(Deferral::Context));
                None
            }
        }
    }

    fn allocator(&mut self, e: ExprId, x: ExprId, want: &Want) -> Option<Ty> {
        let designated = match self.expr(x) {
            Expr::Qualified { mark, .. } => {
                let t = self.mark(mark);
                self.check(x, &t.clone().map_or(Want::Unknown, Want::Ty));
                t
            }
            Expr::Subtype(_) => {
                self.range(x, None);
                self.allocated_subtype(x);
                self.mark(x)
            }
            _ => {
                self.allocated_subtype(x);
                self.mark(x)
            }
        };
        let Want::Ty(a) = want else {
            self.set_fact(e, Fact::Deferred(Deferral::Context));
            return None;
        };
        let a = a.clone();
        if self.unknown(&a) {
            return self.typed(e, a, want, Via::Value);
        }
        match self.def(&a) {
            Some(TypeDef {
                kind: TypeKind::Access { designated: d },
                ..
            }) if designated
                .as_ref()
                .is_none_or(|t| *t == d.base || self.unknown(t)) =>
            {
                self.typed(e, a, want, Via::Value)
            }
            _ => {
                let s = self.cands(e);
                self.mismatch(e, &s, want);
                None
            }
        }
    }

    /// An operator: a call of the operator function with its operands.
    fn call(&mut self, e: ExprId, operands: &[ExprId], what: &str, want: &Want) -> Option<Ty> {
        self.cands(e);
        let args: Vec<Assoc> = operands
            .iter()
            .map(|x| Assoc {
                formal: None,
                actual: Actual::Expr(*x),
            })
            .collect();
        self.commit_call(e, &args, what, want)
    }

    /// Choose among the interpretations of `e` and type its arguments.
    fn commit_call(&mut self, e: ExprId, args: &[Assoc], what: &str, want: &Want) -> Option<Ty> {
        let i = self.interps.get(&e).cloned().unwrap_or_default();
        if let Some(d) = i.deferral {
            self.unknown_args(args);
            self.defer_tree(e, d);
            return None;
        }
        match self.select(e, &i.list, args, want) {
            Ok(k) => self.commit(e, &i.list[k], args, want),
            Err(f) => {
                let whole = if i.tainted {
                    self.set_fact(e, Fact::Deferred(Deferral::Context));
                    false
                } else {
                    self.failed(e, f, &i.list, args, what, want)
                };
                if !whole {
                    self.unknown_args(args);
                }
                None
            }
        }
    }

    fn unknown_args(&mut self, args: &[Assoc]) {
        for a in args {
            if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                if self.is_range(x) {
                    self.range(x, None);
                } else {
                    self.check(x, &Want::Unknown);
                }
            }
        }
    }

    /// Commit interpretation `i` of `e`.
    fn commit(&mut self, e: ExprId, i: &Interp, args: &[Assoc], want: &Want) -> Option<Ty> {
        match i {
            Interp::Call(c, map) => {
                for (a, &p) in args.iter().zip(map) {
                    self.parameter_form(e, a, &c.params[p]);
                    if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                        let t = c.params[p].ty.clone();
                        let w = if self.unknown(&t) {
                            Want::Unknown
                        } else {
                            Want::Ty(t)
                        };
                        self.check(x, &w);
                        self.actual_aggregate(&c.ov, p, a.formal, x);
                    }
                }
                let r = c.result.clone().unwrap_or(Ty::Error);
                self.typed(e, r, want, Via::Overload(c.ov.clone()))
            }
            Interp::ResultIndex {
                callee,
                indices,
                element,
            } => {
                self.indices(args, indices);
                let _ = callee;
                self.typed(e, element.clone(), want, Via::Index)
            }
            Interp::Index {
                array,
                indices,
                element,
                deref,
            } => {
                self.prefix(e, array, *deref);
                self.indices(args, indices);
                self.typed(e, element.clone(), want, Via::Index)
            }
            Interp::Slice {
                array,
                index,
                deref,
            } => {
                self.prefix(e, array, *deref);
                for a in args {
                    if let Actual::Expr(x) = a.actual {
                        self.range(x, index.clone());
                    }
                }
                self.typed(e, array.clone(), want, Via::Slice)
            }
            Interp::Conversion(t) => {
                if let [
                    Assoc {
                        actual: Actual::Expr(x),
                        ..
                    },
                ] = args
                {
                    self.conversion(*x, t);
                }
                let t = t.clone();
                if self.fits(&t, want) {
                    self.typed(e, t, want, Via::Conversion)
                } else {
                    let s = self.of(&t);
                    self.mismatch(e, &s, want);
                    None
                }
            }
        }
    }

    /// The form of the association `a` of parameter `p` in the call `e`:
    /// `inertial` belongs to port maps only (LRM 6.5.7.1), and `open`
    /// specifies no actual, so it fits only a parameter with a default
    /// (LRM 9.3.4, 10.7).
    fn parameter_form(&mut self, e: ExprId, a: &Assoc, p: &Param) {
        match a.actual {
            Actual::Inertial(x) => self.issue(
                code::ASSOCIATION_FORM,
                x,
                "inertial may appear only in a port map (LRM 6.5.7.1)".into(),
            ),
            Actual::Open if !p.default => {
                let what = match &p.name {
                    Some(n) => format!("parameter {n}"),
                    None => "the parameter".into(),
                };
                self.issue(
                    code::ASSOCIATION_FORM,
                    a.formal.unwrap_or(e),
                    format!(
                        "{what} has no default, so its actual cannot be open (LRM 9.3.4, 10.7)"
                    ),
                );
            }
            _ => {}
        }
    }

    /// Commit the prefix of an indexed name or slice to the array type.
    fn prefix(&mut self, e: ExprId, array: &Ty, deref: bool) {
        let Expr::Apply { prefix, .. } = self.expr(e) else {
            return;
        };
        match self.prefix_ty(prefix, array, deref) {
            Some(t) => {
                self.check(prefix, &Want::Ty(t));
            }
            None => {
                self.check(prefix, &Want::Unknown);
            }
        }
    }

    /// The type of the prefix of an indexed name or slice of `array`: the
    /// array type, or the access type designating it.
    fn prefix_ty(&mut self, prefix: ExprId, array: &Ty, deref: bool) -> Option<Ty> {
        if !deref {
            return Some(array.clone());
        }
        let p = self.cands(prefix);
        let mut found = None;
        for t in p.tys.clone() {
            if let Some(TypeDef {
                kind: TypeKind::Access { designated },
                ..
            }) = self.def(&t)
                && designated.base == *array
            {
                found = Some(t);
            }
        }
        found
    }

    fn indices(&mut self, args: &[Assoc], indices: &[Option<Ty>]) {
        for (a, i) in args.iter().zip(indices) {
            if let Actual::Expr(x) = a.actual {
                let w = i.clone().map_or(Want::Unknown, Want::Ty);
                self.check(x, &w);
            }
        }
    }

    /// The operand of a type conversion to `t`: typed on its own, then its
    /// type must be closely related to `t` (LRM 9.3.6).
    pub(super) fn conversion(&mut self, x: ExprId, t: &Ty) {
        let s = self.cands(x);
        if s.any {
            self.check(x, &Want::Unknown);
            return;
        }
        let mut options: Vec<Ty> = Vec::new();
        for u in s.tys.clone() {
            if self.related(&u, t) {
                options.push(u);
            }
        }
        if s.uint && self.related(&Ty::UniversalInteger, t) {
            options.push(Ty::UniversalInteger);
        }
        if s.ureal && self.related(&Ty::UniversalReal, t) {
            options.push(Ty::UniversalReal);
        }
        match options.as_slice() {
            [u] => {
                let u = u.clone();
                self.check(x, &Want::Ty(u));
            }
            [] if !s.string && !s.aggregate && !s.access && !s.is_empty() => {
                self.check(x, &Want::Unknown);
                let from = self.set_words(&s);
                let to = self.ty_name(t);
                self.issue(
                    code::CONVERSION,
                    x,
                    format!(
                        "an expression of type {from} cannot be converted to {to}: the types are not closely related"
                    ),
                );
            }
            _ => {
                self.check(x, &Want::Unknown);
            }
        }
    }

    /// Whether two types are closely related (LRM 9.3.6): equal, both
    /// abstract numeric, or arrays of the same dimensionality whose element
    /// types are closely related. Index types are not compared: NVC 1.23.1
    /// requires them to be closely related and GHDL 6.1.0 does not.
    pub(super) fn related(&mut self, a: &Ty, b: &Ty) -> bool {
        if a == b || self.unknown(a) || self.unknown(b) {
            return true;
        }
        let numeric = |c: Option<Class>| {
            matches!(
                c,
                Some(
                    Class::Integer
                        | Class::Floating
                        | Class::UniversalInteger
                        | Class::UniversalReal
                )
            )
        };
        let (ca, cb) = (self.class(a), self.class(b));
        if numeric(ca) && numeric(cb) {
            return true;
        }
        match (self.def(a), self.def(b)) {
            (
                Some(TypeDef {
                    kind:
                        TypeKind::Array {
                            indices: ia,
                            element: ea,
                            ..
                        },
                    ..
                }),
                Some(TypeDef {
                    kind:
                        TypeKind::Array {
                            indices: ib,
                            element: eb,
                            ..
                        },
                    ..
                }),
            ) => ia.len() == ib.len() && self.related(&ea.base, &eb.base),
            _ => false,
        }
    }

    /// An applied name: a call, an indexed name, a slice or a conversion.
    fn apply(&mut self, e: ExprId, prefix: ExprId, args: &[Assoc], want: &Want) -> Option<Ty> {
        if let Expr::Attribute { .. } = self.expr(prefix) {
            return self.attr_check(e, prefix, args, want);
        }
        self.cands(e);
        let what = match self.expr(prefix) {
            Expr::Name(n)
            | Expr::Selected {
                suffix: Some(n), ..
            } => match &*self.meaning(prefix) {
                Meaning::Callees { .. } => format!("function {n}"),
                _ => format!("name {n}"),
            },
            _ => "indexed name".into(),
        };
        let r = self.commit_call(e, args, &what, want);
        // The prefix of an applied name that does not index or slice it.
        if let Some(Fact::Typed(t)) = self.out.facts.get(e.0 as usize)
            && matches!(t.via, Via::Overload(_) | Via::Conversion)
            && !matches!(self.expr(prefix), Expr::Name(_) | Expr::Selected { .. })
        {
            self.check(prefix, &Want::Unknown);
        }
        r
    }

    /// A procedure call statement (LRM 10.7).
    pub(super) fn procedure_call(&mut self, e: ExprId) {
        if self.ctx == 0 {
            self.complete(&[e], |s| s.procedure_call(e));
            return;
        }
        let (prefix, args) = match self.expr(e) {
            Expr::Apply { prefix, args } => (prefix, args),
            Expr::Name(_) | Expr::Selected { .. } => (e, Vec::new()),
            _ => return,
        };
        let m = self.meaning(prefix);
        let Meaning::Callees { list, partial } = &*m else {
            match &*m {
                Meaning::Field => self.defer_tree(e, Deferral::Protected),
                Meaning::Unknown(Some(d)) => self.defer_tree(e, *d),
                _ => {
                    self.unknown_args(&args);
                    self.set_fact(e, Fact::Error);
                }
            }
            return;
        };
        let mut out = Interps {
            tainted: *partial,
            ..Interps::default()
        };
        self.calls(list, &args, false, &mut out);
        let name = match self.expr(prefix) {
            Expr::Name(n)
            | Expr::Selected {
                suffix: Some(n), ..
            } => n.to_string(),
            _ => String::new(),
        };
        if let Some(d) = out.deferral.or(out.unknown) {
            self.defer_tree(e, d);
            return;
        }
        match self.select(e, &out.list, &args, &Want::Any) {
            Ok(k) => {
                let i = out.list[k].clone();
                self.commit(e, &i, &args, &Want::Any);
            }
            Err(f) => {
                let whole = if out.tainted {
                    self.set_fact(e, Fact::Deferred(Deferral::Context));
                    false
                } else {
                    self.failed(
                        e,
                        f,
                        &out.list,
                        &args,
                        &format!("procedure {name}"),
                        &Want::Any,
                    )
                };
                if !whole {
                    self.unknown_args(&args);
                }
            }
        }
    }

    /// A condition: BOOLEAN, or converted by the condition operator `??`
    /// when it cannot be BOOLEAN (LRM 9.2.9).
    pub(super) fn condition(&mut self, e: ExprId) {
        if self.ctx == 0 {
            self.complete(&[e], |s| s.condition(e));
            return;
        }
        let boolean = self.lang_ty(Lang::Boolean);
        let s = self.cands(e);
        if s.is_empty() || s.any || self.accepts(&s, &boolean) {
            self.check(e, &Want::Ty(boolean));
            return;
        }
        let name = Name::new("\"??\"");
        let (callees, _) = self.operator_callees(&name, 1);
        let mut fit: Vec<Rc<Callee>> = Vec::new();
        for c in callees {
            if self.accepts(&s, &c.params[0].ty) {
                fit.push(c);
            }
        }
        match fit.as_slice() {
            [c] => {
                let t = c.params[0].ty.clone();
                self.out.conditions.push((e, c.ov.clone()));
                self.check(e, &Want::Ty(t));
            }
            [] => {
                let found = self.set_words(&s);
                let related = self.type_sites(None, &s.tys);
                self.issue_with(
                    code::MISMATCH,
                    e,
                    format!(
                        "a condition of type {found} is neither BOOLEAN nor has a condition operator"
                    ),
                    related,
                );
            }
            _ => {
                self.check(e, &Want::Unknown);
            }
        }
    }

    /// A discrete range, a range constraint or a range attribute: its
    /// type, from `want` or, for a range on its own, from its bounds (LRM
    /// 5.3.2.2: universal bounds of a discrete range are INTEGER).
    pub(super) fn range(&mut self, e: ExprId, want: Option<Ty>) -> Option<Ty> {
        // A type mark as a discrete range: the range of its subtype.
        if matches!(self.expr(e), Expr::Name(_) | Expr::Selected { .. })
            && matches!(&*self.meaning(e), Meaning::Type(_))
        {
            let t = self.mark(e).filter(|t| !self.unknown(t));
            return match t {
                Some(t) if want.as_ref().is_none_or(|w| *w == t) => {
                    self.set_fact(e, Fact::typed(t.clone(), None, Via::Range));
                    Some(t)
                }
                _ => {
                    self.defer_tree(e, Deferral::Context);
                    None
                }
            };
        }
        // A subtype indication's ranges are contexts of their own.
        if self.ctx == 0 && !matches!(self.expr(e), Expr::Subtype(_)) {
            return self.complete(&[e], |s| s.range(e, want)).flatten();
        }
        match self.expr(e) {
            Expr::Range { left, right, .. } => {
                let open = want.is_none();
                let universal = open && self.universal_range(left, right);
                let t = match want {
                    Some(t) => Some(t),
                    None => self.bounds(left, right),
                };
                match t {
                    Some(t) => {
                        if universal {
                            self.universal_bounds.extend([left, right]);
                        }
                        self.check(left, &Want::Ty(t.clone()));
                        self.check(right, &Want::Ty(t.clone()));
                        self.set_fact(e, Fact::typed(t.clone(), None, Via::Range));
                        Some(t)
                    }
                    None => {
                        if open {
                            self.idx_ambiguous(e, left, right);
                        }
                        self.check(left, &Want::Unknown);
                        self.check(right, &Want::Unknown);
                        None
                    }
                }
            }
            Expr::Attribute { .. } => self.attr_range(e, e, &[]),
            Expr::Apply { prefix, args } if matches!(self.expr(prefix), Expr::Attribute { .. }) => {
                self.attr_range(e, prefix, &args)
            }
            Expr::Subtype(si) => {
                let t = self.mark(si.mark);
                if let Some(c) = &si.constraint {
                    self.constraint(c, t.clone());
                }
                t
            }
            Expr::Name(_) | Expr::Selected { .. }
                if matches!(&*self.meaning(e), Meaning::Type(_)) =>
            {
                self.mark(e)
            }
            _ => self.check(e, &want.map_or(Want::Unknown, Want::Ty)),
        }
    }

    /// The type a choice `x` of the selector `sel` of type `t` is typed
    /// with, or None when the reference tools disagree on it (decision
    /// 0016). A universal selector that has interpretations of other
    /// integer types too, as `2 ** 2` has, is ambiguous to GHDL 6.1.0, and
    /// NVC 1.23.1 accepts only universal choices of it: a choice is typed
    /// as universal. A selector without such interpretations, as `4` or
    /// `v'length`, takes an INTEGER choice in both tools, and a choice of
    /// another integer type only in GHDL.
    pub(super) fn universal_choice(&mut self, x: ExprId, t: &Ty, sel: ExprId) -> Option<Ty> {
        if !universal_ty(t) {
            return Some(t.clone());
        }
        let s = self.cands(sel);
        if s.tys.clone().iter().any(|ty| self.integer_like(ty)) {
            return Some(t.clone());
        }
        let parts = match self.expr(x) {
            Expr::Range { left, right, .. } => vec![left, right],
            _ if self.is_range(x) => return Some(t.clone()),
            _ => vec![x],
        };
        let integer = self.lang_ty(Lang::Integer);
        let mut want = t.clone();
        for p in parts {
            let s = self.cands(p);
            if s.any || self.universal(&s, t) {
                continue;
            }
            let numeric = s
                .tys
                .clone()
                .iter()
                .any(|ty| self.integer_like(ty) || self.real_like(ty));
            if !numeric {
                continue;
            }
            if !s.tys.contains(&integer) {
                return None;
            }
            want = integer.clone();
        }
        Some(want)
    }

    /// Whether `e` is a range whose bounds can both be universal_integer.
    pub(super) fn universal_discrete(&mut self, e: ExprId) -> bool {
        match self.expr(e) {
            Expr::Range { left, right, .. } => self.universal_range(left, right),
            _ => false,
        }
    }

    /// Whether both bounds of a range can be of type universal_integer.
    fn universal_range(&mut self, left: ExprId, right: ExprId) -> bool {
        let (l, r) = (self.cands(left), self.cands(right));
        let u = Ty::UniversalInteger;
        self.universal(&l, &u) && self.universal(&r, &u)
    }

    /// The type of a range from its bounds alone.
    fn bounds(&mut self, left: ExprId, right: ExprId) -> Option<Ty> {
        let (l, r) = (self.cands(left), self.cands(right));
        if l.any || r.any {
            return None;
        }
        // Both bounds universal without a conversion (LRM 5.3.2.2).
        if self.universal_range(left, right) {
            let t = self.lang_ty(Lang::Integer);
            return (!self.unknown(&t)).then_some(t);
        }
        let mut options: Vec<Ty> = Vec::new();
        for t in l.tys.iter().chain(&r.tys).cloned().collect::<Vec<_>>() {
            if !options.contains(&t) && self.accepts(&l, &t) && self.accepts(&r, &t) {
                options.push(t);
            }
        }
        match options.as_slice() {
            [t] => Some(t.clone()),
            _ => None,
        }
    }

    /// The bounds of a range type definition: of any integer or floating
    /// type, universal when both are.
    pub(super) fn type_range(&mut self, e: ExprId) {
        if self.ctx == 0 {
            self.complete(&[e], |s| s.type_range(e));
            return;
        }
        if let Expr::Range { left, right, .. } = self.expr(e) {
            let (l, r) = (self.cands(left), self.cands(right));
            let (ui, ur) = (Ty::UniversalInteger, Ty::UniversalReal);
            let t = if self.universal(&l, &ui) && self.universal(&r, &ui) {
                Some(Ty::UniversalInteger)
            } else if self.universal(&l, &ur) && self.universal(&r, &ur) {
                Some(Ty::UniversalReal)
            } else {
                self.bounds(left, right)
            };
            match t {
                Some(t) => {
                    self.range(e, Some(t));
                }
                None => {
                    self.check(left, &Want::Unknown);
                    self.check(right, &Want::Unknown);
                }
            }
        } else {
            self.range(e, None);
        }
    }

    /// The expressions of a constraint on type `t`.
    pub(super) fn constraint(&mut self, c: &Constraint, t: Option<Ty>) {
        let def = t.as_ref().and_then(|t| self.def(t));
        // An index or record constraint on an access type constrains the
        // designated type.
        let def = match def {
            Some(TypeDef {
                kind: TypeKind::Access { designated },
                ..
            }) => self.def(&designated.base),
            other => other,
        };
        match c {
            Constraint::Range(r) => {
                let scalar = def.as_ref().is_some_and(|d| d.class().is_scalar());
                let want = if scalar { t } else { None };
                self.constrained_range(*r, want);
            }
            Constraint::Array { index, element } => {
                let (indices, el) = match def {
                    Some(TypeDef {
                        kind:
                            TypeKind::Array {
                                indices, element, ..
                            },
                        ..
                    }) => (indices, Some(element.base)),
                    _ => (Vec::new(), None),
                };
                for (n, &x) in index.iter().flatten().enumerate() {
                    let want = indices
                        .get(n)
                        .and_then(|i| i.subtype.as_ref())
                        .map(|s| s.base.clone());
                    self.constrained_range(x, want);
                }
                if let Some(el_c) = element {
                    self.constraint(el_c, el);
                }
            }
            Constraint::Record(list) => {
                let fields = match def {
                    Some(TypeDef {
                        kind: TypeKind::Record { fields },
                        ..
                    }) => fields,
                    _ => Vec::new(),
                };
                for (n, c) in list {
                    if let Some(c) = c {
                        let t = fields
                            .iter()
                            .find(|(f, _)| Some(f) == n.as_ref())
                            .map(|(_, s)| s.base.clone());
                        self.constraint(c, t);
                    }
                }
            }
        }
    }

    /// A range in a constraint on a type `want`. Bounds that do not fit
    /// the type make the whole constraint wrong, which the type stage
    /// reports once: they are typed on their own.
    fn constrained_range(&mut self, r: ExprId, want: Option<Ty>) {
        if let (Some(t), Expr::Range { left, right, .. }) = (&want, self.expr(r)) {
            let (l, rs) = (self.cands(left), self.cands(right));
            if !self.accepts(&l, t) || !self.accepts(&rs, t) {
                self.range(r, None);
                return;
            }
        }
        self.range(r, want);
    }

    /// A subtype indication's constraint expressions.
    pub(super) fn subtype(&mut self, e: ExprId) {
        let mark = match self.expr(e) {
            Expr::Subtype(si) => si.mark,
            _ => e,
        };
        self.type_mark_attribute(mark);
        if let Expr::Subtype(si) = self.expr(e)
            && let Some(c) = &si.constraint
        {
            let t = self.mark(si.mark);
            self.constraint(c, t);
        }
    }
}

/// The expressions of constraint `c` that are not within one another.
pub(crate) fn constraint_exprs(c: &crate::hir::Constraint, out: &mut Vec<ExprId>) {
    match c {
        crate::hir::Constraint::Range(r) => out.push(*r),
        crate::hir::Constraint::Array { index, element } => {
            out.extend(index.iter().flatten().copied());
            if let Some(el) = element {
                constraint_exprs(el, out);
            }
        }
        crate::hir::Constraint::Record(fields) => {
            for c in fields.iter().filter_map(|(_, c)| c.as_ref()) {
                constraint_exprs(c, out);
            }
        }
    }
}

impl Engine<'_> {
    /// Move the typing of the indices and the constraint of external name
    /// `e` to [`Inferred::external_facts`].
    fn keep_external_facts(&mut self, e: ExprId) {
        let Expr::External { subtype, path, .. } = self.expr(e) else {
            return;
        };
        let mut todo: Vec<ExprId> = path.segments.iter().filter_map(|s| s.index).collect();
        if let Expr::Subtype(si) = self.expr(subtype)
            && let Some(c) = &si.constraint
        {
            constraint_exprs(c, &mut todo);
        }
        while let Some(x) = todo.pop() {
            let x_expr = self.expr(x);
            if let Expr::Subtype(si) = &x_expr
                && let Some(c) = &si.constraint
            {
                constraint_exprs(c, &mut todo);
            }
            children(&x_expr, &mut todo);
            let Some(slot) = self.out.facts.get_mut(x.0 as usize) else {
                continue;
            };
            let f = std::mem::replace(slot, Fact::None);
            if matches!(f, Fact::None) {
                continue;
            }
            let v = &mut self.out.external_facts;
            match v.binary_search_by_key(&x, |y| y.0) {
                Ok(i) => v[i].1 = f,
                Err(i) => v.insert(i, (x, f)),
            }
        }
    }
}

/// The direct children of an expression, in reverse source order.
pub(crate) fn children(e: &Expr, out: &mut Vec<ExprId>) {
    match e {
        Expr::Missing | Expr::Literal(_) | Expr::Name(_) | Expr::Subtype(_) => {}
        Expr::Physical { unit, .. } => out.push(*unit),
        Expr::Selected { prefix, .. } | Expr::Attribute { prefix, .. } => out.push(*prefix),
        Expr::Apply { prefix, args } => {
            for a in args.iter().rev() {
                if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                    out.push(x);
                }
            }
            out.push(*prefix);
        }
        Expr::External { .. } => {}
        Expr::Qualified { operand, .. } => out.push(*operand),
        Expr::Allocator(x) | Expr::Paren(x) => out.push(*x),
        Expr::Aggregate(list) => {
            for el in list.iter().rev() {
                out.push(el.value);
                for c in el.choices.iter().flatten() {
                    if let crate::hir::Choice::Expr(x) = c {
                        out.push(*x);
                    }
                }
            }
        }
        Expr::Unary { operand, .. } => out.push(*operand),
        Expr::Binary { lhs, rhs, .. } => {
            out.push(*rhs);
            out.push(*lhs);
        }
        Expr::Range { left, right, .. } => {
            out.push(*right);
            out.push(*left);
        }
    }
}

/// Of two callees with the same parameter and result types, an explicit
/// declaration hides a predefined operation (LRM 12.3, 12.4 b), wherever
/// hiding by place did not already apply.
fn explicit_over_implicit(list: Vec<Rc<Callee>>) -> Vec<Rc<Callee>> {
    let sig = |c: &Callee| {
        (
            c.params.iter().map(|p| p.ty.clone()).collect::<Vec<_>>(),
            c.result.clone(),
        )
    };
    let explicit: Vec<_> = list
        .iter()
        .filter(|c| matches!(c.ov, Overload::Decl(_)))
        .map(|c| sig(c))
        .collect();
    list.into_iter()
        .filter(|c| match c.ov {
            Overload::Decl(_) => true,
            Overload::Implicit(..) => !explicit.contains(&sig(c)),
        })
        .collect()
}

/// The interpretations of a node: the conversions all of `ranked` apply,
/// and how many apply no other.
fn total(ranked: &[Ranked]) -> Option<Sum> {
    let first = ranked.first()?;
    let conv: Vec<Conv> = first
        .conv
        .iter()
        .filter(|c| ranked.iter().all(|r| r.conv.contains(c)))
        .cloned()
        .collect();
    let count = ranked
        .iter()
        .filter(|r| r.conv.len() == conv.len())
        .fold(0u8, |a, r| a.saturating_add(r.count).min(2));
    Some(Sum {
        conv: conv.into(),
        count,
    })
}

fn universal_ty(t: &Ty) -> bool {
    matches!(t, Ty::UniversalInteger | Ty::UniversalReal)
}
