//! Attribute names in expressions (LRM 2008 8.6, 16.2): the predefined
//! attributes of types, arrays, signals and named entities, with the
//! prefixes and parameters each allows, and user-defined attributes, whose
//! value has the type of the attribute declaration (LRM 6.7).
//!
//! The prefix of an attribute name is typed independently of the attribute
//! (LRM 8.6, 12.5 d). Its kind decides which attributes apply:
//!
//! - a type or subtype (16.2.2): `'LEFT`, `'RIGHT`, `'HIGH`, `'LOW`,
//!   `'ASCENDING`, `'IMAGE` and `'VALUE` of a scalar type; `'POS`, `'VAL`,
//!   `'SUCC`, `'PRED`, `'LEFTOF` and `'RIGHTOF` of a discrete or physical
//!   type; the array attributes (16.2.3) of an array subtype whose index
//!   ranges a constraint defines; `'BASE` of any type, only as the prefix
//!   of another attribute; `'ELEMENT` of an array subtype;
//! - an array object, or a value of an array or access-to-array type:
//!   the array attributes and `'ELEMENT`; any object: `'SUBTYPE`;
//! - a signal (16.2.4): the signal attributes;
//! - any named entity (16.2.5): `'SIMPLE_NAME`, `'PATH_NAME` and
//!   `'INSTANCE_NAME`.
//!
//! An attribute applied to a prefix it is not defined for is diagnosed
//! (DT0330), as is `'DRIVING` where LRM 16.2.4 does not make it
//! available. A prefix whose type typing does not know is typed or
//! deferred without a diagnostic, and a function call is a prefix of the
//! array attributes like any array value (LRM 8.1).
use super::code;
use super::engine::{Engine, Meaning, Set, Want};
use super::model::{DeclIssue, Decoration, Deferral, Fact, Via};
use crate::base::Name;
use crate::base::strict;
use crate::hir::{
    Actual, Assoc, DeclData, DeclId, DeclKind, Entities, EntityClass, Expr, ExprId, ExternalClass,
    ItemTree, ListKind, Mode, ObjectClass, RegionId,
};
use crate::index::UnitKind;
use crate::resolve::{Def, Res, Site};
use crate::ty::{self, AliasTy, Class, ConstraintShape, DeclTy, Lang, Subtype, Ty, TypeKind};
use std::collections::{HashMap, HashSet};

/// What the prefix of an attribute name is.
#[derive(Debug, Clone)]
enum Prefix {
    /// A type or subtype mark, or an attribute that denotes one, with
    /// whether its index ranges are defined by a constraint, when that is
    /// known: always for scalar types. `of` tells what constrains its
    /// element subtypes in turn.
    Type {
        ty: Ty,
        constrained: Option<bool>,
        of: Of,
    },
    /// A value of this type: an object or a function call.
    Value(Ty),
    /// A named entity that is not typed: a label, unit, subprogram, package
    /// or component.
    Named,
    /// A prefix whose type is not known here.
    Unknown,
    /// A name, call or attribute name that no interpretation fits, which is
    /// reported where it is typed.
    Illegal,
    /// A prefix that typing left at one of its limits: a chain of attribute
    /// prefixes nested deeper than it follows, or an expression that is, or
    /// that exceeds the budget of candidate checks.
    Limit(Deferral),
    /// An attribute prefix that is itself illegal, with the reason.
    Error(String),
}

/// The subtype a type prefix denotes, as far as its element subtypes go:
/// what `'ELEMENT` of it denotes in turn (LRM 16.2.3).
#[derive(Debug, Clone)]
enum Of {
    /// This subtype, with the constraints of the marks it names.
    Sub(Box<Subtype>),
    /// A fully constrained subtype, as the subtype of an object and
    /// `'ELEMENT` of an object are (LRM 16.2.2, 16.2.3); its element
    /// subtypes are fully constrained too (LRM 5.1).
    Full,
    /// An anonymous base type, whose composite elements are base types too
    /// (LRM 5.3.2.1).
    Base,
    /// Not known here.
    Unknown,
}

/// What an attribute name yields.
#[derive(Debug, Clone)]
pub(super) enum Yields {
    /// A value of this type, universal for `'LENGTH` and `'POS`.
    Value(Ty),
    /// A range of this index or scalar type, when known.
    Range(Option<Ty>),
    /// A subtype of this type, when known: `O'SUBTYPE` and `A'ELEMENT`
    /// (LRM 16.2.2, 16.2.3), a discrete range but no value.
    Subtype(Option<Ty>),
    Defer,
    /// A prefix that typing left at a limit: deferred as `depth` or
    /// `budget`.
    Limit(Deferral),
    /// An attribute name whose prefix is illegal and reported itself.
    IllegalPrefix,
    /// An illegal attribute name, with the message; None when an earlier
    /// stage reported it.
    Error(Option<String>),
}

#[derive(Debug, Clone)]
pub(super) struct Info {
    yields: Yields,
    /// What the first argument must be.
    argument: Option<Want>,
    /// Whether the argument is the operand of a conversion to the
    /// yielded type.
    convert: bool,
    /// Whether the prefix is a value expression to type.
    prefix_value: Option<Ty>,
}

impl Info {
    fn of(yields: Yields) -> Self {
        Self {
            yields,
            argument: None,
            convert: false,
            prefix_value: None,
        }
    }
    fn error(message: String) -> Self {
        Self::of(Yields::Error(Some(message)))
    }

    /// The type the prefix of an attribute name that is a value is typed
    /// with, when it is one itself.
    pub(super) fn typed_prefix(&self) -> Option<Ty> {
        match self.yields {
            Yields::Value(_) => self.prefix_value.clone(),
            _ => None,
        }
    }

    /// Whether the prefix is illegal and has the report.
    pub(super) fn illegal_prefix(&self) -> bool {
        matches!(self.yields, Yields::IllegalPrefix)
    }
}

/// Whether the prefix of a signal attribute denotes a signal.
enum Signal {
    /// A signal; for an interface signal, its list and mode.
    Yes(Option<(ListKind, Mode)>),
    /// Not a signal: what it is.
    No(&'static str),
    Unknown,
}

/// The attributes of LRM 16.2 that take a prefix of a type or object and
/// whose prefix rules this file applies.
fn is_signal_attribute(word: &str) -> bool {
    matches!(
        word,
        "delayed"
            | "stable"
            | "quiet"
            | "transaction"
            | "event"
            | "active"
            | "last_event"
            | "last_active"
            | "last_value"
            | "driving"
            | "driving_value"
    )
}

fn is_array_attribute(word: &str) -> bool {
    matches!(
        word,
        "left" | "right" | "high" | "low" | "range" | "reverse_range" | "length" | "ascending"
    )
}

/// The attributes that are functions of one parameter (LRM 16.2.2).
fn is_type_function(word: &str) -> bool {
    matches!(
        word,
        "image" | "value" | "pos" | "val" | "succ" | "pred" | "leftof" | "rightof"
    )
}

impl Engine<'_> {
    /// Whether a type mark's subtype has its index ranges defined by a
    /// constraint, following subtype marks: a constrained array type, a
    /// subtype with an index constraint or one an attribute denotes. An
    /// index constraint `(open)` keeps the index ranges of the subtype its
    /// mark denotes (LRM 5.3.2.2), so the walk goes on below it.
    fn constrained(&mut self, s: &Subtype) -> Option<bool> {
        let mut s = s.clone();
        for _ in 0..32 {
            if let Some(
                ConstraintShape::Array {
                    indices: Some(_), ..
                }
                | ConstraintShape::Attribute,
            ) = &s.constraint
            {
                return Some(true);
            }
            // A subtype without a mark is the base type, and the base type
            // of an array type is unbounded, even of one a constrained
            // array definition declares (LRM 5.3.2.1).
            let Some(k) = s.mark.clone() else {
                return match self.def(&s.base)?.kind {
                    TypeKind::Array { .. } => Some(false),
                    _ => Some(true),
                };
            };
            match ty::decl_type(self.db, self.project, &k) {
                DeclTy::Type(def) => {
                    return match def.kind {
                        TypeKind::Array { constrained, .. } => Some(constrained),
                        _ => Some(true),
                    };
                }
                DeclTy::Subtype(next) | DeclTy::Alias(AliasTy::Type { subtype: next, .. }) => {
                    s = next
                }
                _ => return None,
            }
        }
        None
    }

    /// The type a type mark prefix denotes, with whether it is constrained.
    fn type_prefix(&mut self, p: ExprId, t: Ty) -> Prefix {
        let of = match self.res.get(&p).cloned() {
            Some(Res::Def(Def::Decl(k))) => match ty::decl_type(self.db, self.project, &k) {
                DeclTy::Type(_) => Of::Sub(Box::new(Subtype {
                    mark: Some(k),
                    ..Subtype::of(t.clone())
                })),
                DeclTy::Subtype(s) | DeclTy::Alias(AliasTy::Type { subtype: s, .. }) => {
                    Of::Sub(Box::new(s))
                }
                _ => Of::Unknown,
            },
            _ => Of::Unknown,
        };
        let constrained = self.of_constrained(&t, &of);
        Prefix::Type {
            ty: t,
            constrained,
            of,
        }
    }

    /// Whether the index ranges of a type prefix of type `t` that denotes
    /// `of` are defined by a constraint, where that is known.
    fn of_constrained(&mut self, t: &Ty, of: &Of) -> Option<bool> {
        match of {
            Of::Sub(s) => self.constrained(s),
            Of::Full => Some(true),
            // The base type of an array type is unbounded, even of one a
            // constrained array definition declares (LRM 5.3.2.1).
            Of::Base => match self.def(t).map(|d| d.kind) {
                Some(TypeKind::Array { .. }) => Some(false),
                _ => Some(true),
            },
            Of::Unknown => None,
        }
    }

    fn prefix_of(&mut self, p: ExprId) -> Prefix {
        let named = match self.expr(p) {
            Expr::Name(_) | Expr::Selected { all: false, .. } => true,
            Expr::Attribute {
                prefix,
                designator: Some(d),
                ..
            } if matches!(d.as_str(), "base" | "subtype" | "element") => {
                return self.subtype_attribute(p, prefix, &d);
            }
            _ => false,
        };
        if named {
            match &*self.meaning(p) {
                Meaning::Type(t) => {
                    let t = t.clone();
                    return self.type_prefix(p, t);
                }
                Meaning::Object(t) => return Prefix::Value(t.clone()),
                Meaning::Unit(_) | Meaning::Other => return Prefix::Named,
                Meaning::Unknown(_) => return Prefix::Unknown,
                Meaning::Callees { .. } | Meaning::Field => {}
            }
        }
        // A range is neither a type nor an object.
        if self.attribute_value(p) && self.is_range(p) {
            return Prefix::Error(
                "the prefix of an attribute cannot be a range (LRM 8.6, 16.2)".into(),
            );
        }
        let s: Set = self.cands(p);
        match s.single() {
            Some(t) if !self.unknown(&t) => Prefix::Value(t),
            _ if s.is_empty() && named => Prefix::Named,
            _ if s.is_empty() => Prefix::Illegal,
            // Unknown because typing met a limit in it: so is the attribute.
            _ if s.any
                && let Some(d @ (Deferral::Depth | Deferral::Budget)) = self.opaque(p) =>
            {
                Prefix::Limit(d)
            }
            _ => Prefix::Unknown,
        }
    }

    /// `T'BASE`, `O'SUBTYPE` and `A'ELEMENT` as the prefix of another
    /// attribute: the subtype each denotes (LRM 16.2.2, 16.2.3).
    fn subtype_attribute(&mut self, a: ExprId, prefix: ExprId, d: &Name) -> Prefix {
        if !matches!(self.res.get(&a), Some(Res::PredefinedAttribute)) {
            return Prefix::Unknown;
        }
        // Each attribute of a chain is one level: beyond a limit of its own,
        // apart from the nesting of the expression, the chain is deferred.
        if self.prefix_depth > super::engine::MAX_PREFIX_DEPTH {
            return Prefix::Limit(Deferral::Depth);
        }
        self.prefix_depth += 1;
        let inner = self.prefix_of(prefix);
        self.prefix_depth -= 1;
        match (d.as_str(), inner) {
            (_, Prefix::Unknown) => Prefix::Unknown,
            (_, Prefix::Illegal) => Prefix::Illegal,
            (_, Prefix::Limit(d)) => Prefix::Limit(d),
            (_, Prefix::Error(m)) => Prefix::Error(m),
            ("base", Prefix::Type { ty, .. }) => {
                if self.unknown(&ty) {
                    return Prefix::Unknown;
                }
                let constrained = self.of_constrained(&ty, &Of::Base);
                Prefix::Type {
                    ty,
                    constrained,
                    of: Of::Base,
                }
            }
            ("base", _) => Prefix::Error("the prefix of 'base must be a type or subtype".into()),
            // An index or slice is one of an object or value (LRM 8.4, 8.5).
            ("subtype", _) if self.part_of_type(prefix) => Prefix::Error(
                "the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)".into(),
            ),
            ("element", _) if self.part_of_type(prefix) => Prefix::Error(
                "the prefix of 'element must be an array, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.3)".into(),
            ),
            // The subtype of an object is fully constrained.
            ("subtype", Prefix::Value(ty)) if self.object_prefix(prefix) => Prefix::Type {
                ty,
                constrained: Some(true),
                of: Of::Full,
            },
            ("subtype", Prefix::Value(_)) => Prefix::Unknown,
            ("subtype", _) => Prefix::Error("the prefix of 'subtype must be an object".into()),
            ("element", Prefix::Type { ty, of, .. }) => self.element_prefix(ty, of),
            ("element", Prefix::Value(ty)) => {
                // An access value stands for the object it designates (LRM
                // 8.1), as for the other attributes of arrays.
                let array = match self.def(&ty).map(|d| d.kind) {
                    Some(TypeKind::Access { designated }) => designated.base,
                    _ => ty,
                };
                self.element_prefix(array, Of::Full)
            }
            ("element", _) => Prefix::Error("the prefix of 'element must be an array".into()),
            _ => Prefix::Unknown,
        }
    }

    /// The element subtype of an array subtype, with the element
    /// constraints the subtype gives it, or the fully constrained one of
    /// an array object, or of a subtype that is fully constrained (LRM
    /// 16.2.3, 5.1). The element of a base type is the base type of a
    /// composite element subtype, and so a base type itself, at any depth
    /// (LRM 5.3.2.1).
    fn element_prefix(&mut self, ty: Ty, of: Of) -> Prefix {
        if self.unknown(&ty) {
            return Prefix::Unknown;
        }
        match self.def(&ty).map(|d| d.kind) {
            // A generic type that denotes its actual (LRM 6.5.3), which
            // typing does not substitute there.
            Some(TypeKind::Interface) if !matches!(&ty, Ty::Decl(k) if ty::classless_generic(self.db, k)) => {
                Prefix::Unknown
            }
            Some(TypeKind::Array { element, .. }) => {
                let composite = matches!(
                    self.def(&element.base).map(|d| d.kind),
                    Some(TypeKind::Array { .. })
                );
                let ty = element.base.clone();
                let of = match of {
                    Of::Full => Of::Full,
                    Of::Base if composite => Of::Base,
                    Of::Sub(s) => {
                        let (db, project) = (self.db, self.project);
                        let e = ty::element_subtype(&s, &mut |k| ty::decl_type(db, project, k));
                        Of::Sub(Box::new(e.unwrap_or(element)))
                    }
                    Of::Base | Of::Unknown => Of::Sub(Box::new(element)),
                };
                let constrained = self.of_constrained(&ty, &of);
                Prefix::Type {
                    ty,
                    constrained,
                    of,
                }
            }
            Some(TypeKind::Interface) => Prefix::Error(format!(
                "attribute 'element needs an array prefix, and {} has no class (LRM 6.5.3)",
                self.class_of(&ty)
            )),
            Some(_) => Prefix::Error(format!(
                "the prefix of 'element must be an array, not {}",
                self.class_of(&ty)
            )),
            None => Prefix::Unknown,
        }
    }

    /// Whether the prefix `p` is written as an index or slice of a type or
    /// subtype, or as a part of one.
    fn part_of_type(&mut self, p: ExprId) -> bool {
        let mut p = p;
        loop {
            let (prefix, applied) = match self.src.expr(p) {
                Expr::Apply { prefix, .. } => (*prefix, true),
                Expr::Selected { prefix, .. } => (*prefix, false),
                _ => return false,
            };
            if !applied {
                if !matches!(&*self.meaning(p), Meaning::Field) {
                    return false;
                }
            } else if self.is_type_mark(prefix) {
                return true;
            }
            p = prefix;
        }
    }

    /// Whether `p` names a type or subtype, by an attribute or without.
    fn is_type_mark(&mut self, p: ExprId) -> bool {
        match self.src.expr(p) {
            Expr::Name(_) | Expr::Selected { .. } => {
                matches!(&*self.meaning(p), Meaning::Type(_))
            }
            Expr::Attribute {
                designator: Some(d),
                ..
            } => {
                matches!(d.as_str(), "subtype" | "element")
                    && matches!(self.res.get(&p), Some(Res::PredefinedAttribute))
            }
            _ => false,
        }
    }

    /// Whether a value prefix is a name of an object rather than a call.
    fn object_prefix(&mut self, p: ExprId) -> bool {
        let mut p = p;
        while let Expr::Apply { prefix, .. } = self.src.expr(p) {
            p = *prefix;
        }
        match self.src.expr(p) {
            Expr::Name(_) | Expr::Selected { .. } => !matches!(
                &*self.meaning(p),
                Meaning::Callees { .. } | Meaning::Unknown(_)
            ),
            Expr::External { .. } => true,
            _ => false,
        }
    }

    fn class_of(&mut self, t: &Ty) -> String {
        let name = self.ty_name(t);
        match self.class(t) {
            Some(c) => format!("{} type {name}", c.word()),
            None => format!("type {name}"),
        }
    }

    /// Whether the prefix of a signal attribute denotes a signal (LRM
    /// 16.2.4): a signal or port, a signal parameter, an implicit signal,
    /// or an element or slice of one.
    fn signal_of(&mut self, p: ExprId) -> Signal {
        // The object that `p` is an element or slice of.
        let mut p = p;
        loop {
            p = match self.src.expr(p) {
                Expr::Selected { prefix, .. } => {
                    let prefix = *prefix;
                    match &*self.meaning(p) {
                        Meaning::Field => prefix,
                        _ => break,
                    }
                }
                Expr::Apply { prefix, .. } => {
                    let prefix = *prefix;
                    match self.src.expr(prefix) {
                        Expr::Name(_) | Expr::Selected { .. } => match &*self.meaning(prefix) {
                            Meaning::Callees { .. } => return Signal::No("a function call"),
                            Meaning::Object(_) | Meaning::Field => prefix,
                            _ => return Signal::Unknown,
                        },
                        Expr::Attribute { .. } => {
                            p = prefix;
                            break;
                        }
                        _ => prefix,
                    }
                }
                _ => break,
            };
        }
        match self.expr(p) {
            Expr::Name(_) | Expr::Selected { .. } => match self.res.get(&p).cloned() {
                Some(Res::Def(Def::Decl(k))) => {
                    let file = k.arena.unit().file;
                    let base = k.uninstantiated();
                    match crate::resolve::decl_kind_query(self.db, file, base) {
                        Some(DeclKind::Signal(_) | DeclKind::Guard) => Signal::Yes(None),
                        Some(DeclKind::InterfaceObject {
                            class: ObjectClass::Signal,
                            list,
                            mode,
                            ..
                        }) => Signal::Yes(Some((list, mode))),
                        Some(DeclKind::InterfaceObject { class, .. }) => Signal::No(match class {
                            ObjectClass::Constant => "a constant",
                            ObjectClass::Variable => "a variable",
                            ObjectClass::File => "a file",
                            ObjectClass::Signal => "a signal",
                        }),
                        Some(DeclKind::Constant { .. }) => Signal::No("a constant"),
                        Some(DeclKind::Variable { .. }) => Signal::No("a variable"),
                        Some(DeclKind::File) => Signal::No("a file"),
                        Some(DeclKind::LoopParameter) => Signal::No("a loop parameter"),
                        Some(DeclKind::GenerateParameter) => Signal::No("a generate parameter"),
                        Some(DeclKind::EnumLiteral) => Signal::No("an enumeration literal"),
                        Some(DeclKind::Subprogram { .. }) => Signal::No("a function call"),
                        _ => Signal::Unknown,
                    }
                }
                Some(Res::Overloaded(_)) => Signal::No("a function call"),
                _ => Signal::Unknown,
            },
            Expr::Attribute {
                designator: Some(d),
                ..
            } => match d.as_str() {
                "delayed" | "stable" | "quiet" | "transaction"
                    if matches!(self.res.get(&p), Some(Res::PredefinedAttribute)) =>
                {
                    Signal::Yes(None)
                }
                _ => Signal::No("the value of an attribute"),
            },
            Expr::External { class, .. } => match class {
                ExternalClass::Signal => Signal::Yes(None),
                ExternalClass::Constant => Signal::No("a constant"),
                ExternalClass::Variable => Signal::No("a variable"),
            },
            Expr::Literal(_) | Expr::Physical { .. } | Expr::Aggregate(_) => {
                Signal::No("a literal")
            }
            _ => Signal::Unknown,
        }
    }

    /// Why `'DRIVING` or `'DRIVING_VALUE` cannot appear where it is being
    /// typed (LRM 16.2.4): outside processes, concurrent statements and
    /// subprograms, or in a subprogram outside any process with a prefix
    /// that is no formal parameter. Concurrent statements are not told
    /// apart from component instantiations here, so nothing is said there.
    fn driving_place(&mut self, word: &str, signal: &Signal) -> Option<String> {
        use crate::hir::BodyId;
        let mut body = match self.arena {
            crate::resolve::Arena::Unit(_) => {
                return Some(format!(
                    "attribute '{word} is available only within a process, a concurrent statement or a subprogram"
                ));
            }
            crate::resolve::Arena::Body(b) => b,
        };
        loop {
            match body {
                BodyId::Concurrent(_) | BodyId::Process(..) => return None,
                BodyId::Subprogram(..) => match crate::hir::body_scope(self.db, body).parent {
                    Some(p) => body = p,
                    None => break,
                },
            }
        }
        match signal {
            Signal::Yes(Some((ListKind::Parameter, _))) | Signal::Unknown => None,
            _ => Some(format!(
                "in a subprogram outside a process, the prefix of '{word} must be a formal parameter"
            )),
        }
    }

    /// The index subtype of dimension `n` (from 1) of an array type, or of
    /// the array an access type designates: None when `t` is no array,
    /// Some(None) when the index type is not known.
    fn index_of(&mut self, t: &Ty, n: usize) -> Option<Option<Ty>> {
        let kind = match self.def(t)?.kind {
            TypeKind::Access { designated } => self.def(&designated.base)?.kind,
            k => k,
        };
        match kind {
            TypeKind::Array { indices, .. } => Some(
                indices
                    .get(n.saturating_sub(1))
                    .and_then(|i| i.subtype.as_ref().map(|s| s.base.clone())),
            ),
            _ => None,
        }
    }

    /// The number of dimensions of an array type, or of the array an
    /// access type designates.
    fn dimensions(&mut self, t: &Ty) -> Option<usize> {
        let kind = match self.def(t)?.kind {
            TypeKind::Access { designated } => self.def(&designated.base)?.kind,
            k => k,
        };
        match kind {
            TypeKind::Array { indices, .. } => Some(indices.len()),
            _ => None,
        }
    }

    /// The index type an array attribute's dimension argument selects: the
    /// literal's dimension, or 1, or with a non-literal argument the one
    /// index type all dimensions share. `Err` when a literal dimension
    /// does not exist.
    fn dimension_index(&mut self, t: &Ty, args: &[Assoc]) -> Result<Option<Ty>, String> {
        let dims = self.dimensions(t).unwrap_or(1);
        let n = match args {
            [] => 1,
            [
                Assoc {
                    formal: None,
                    actual: Actual::Expr(x),
                },
            ] => match self.expr(*x) {
                Expr::Literal(crate::hir::Literal::Integer(n)) => {
                    match usize::try_from(n).ok().filter(|n| (1..=dims).contains(n)) {
                        Some(n) => n,
                        None => {
                            return Err(format!(
                                "dimension {n} does not exist: the prefix has {dims} dimension{}",
                                if dims == 1 { "" } else { "s" }
                            ));
                        }
                    }
                }
                _ => {
                    let all: Vec<Option<Ty>> =
                        (1..=dims).map(|i| self.index_of(t, i).flatten()).collect();
                    return Ok(match all.first() {
                        Some(first) if all.iter().all(|x| x == first) => first.clone(),
                        _ => None,
                    });
                }
            },
            _ => return Ok(None),
        };
        Ok(self.index_of(t, n).flatten())
    }

    pub(super) fn info(&mut self, a: ExprId, args: &[Assoc]) -> Info {
        let defer = Info::of(Yields::Defer);
        let Expr::Attribute {
            prefix,
            designator: Some(d),
            ..
        } = self.expr(a)
        else {
            return defer;
        };
        match self.res.get(&a).cloned() {
            Some(Res::PredefinedAttribute) => {}
            Some(Res::Def(Def::Decl(k))) => return self.user_info(a, prefix, &k, args, defer),
            _ => return defer,
        }
        let word = d.as_str();
        // A predefined attribute that denotes a function is called with
        // positional association (LRM 16.2.1); one expression at most
        // follows any of them (LRM 8.6).
        if args.iter().any(|x| x.formal.is_some()) {
            return Info::error(format!(
                "the parameter of attribute '{word} cannot be associated by name"
            ));
        }
        // The value of 'LAST_VALUE or 'DRIVING_VALUE of a multidimensional
        // array signal may be indexed by several expressions (LRM 8.4).
        if args.len() > 1 && !matches!(word, "last_value" | "driving_value") {
            return Info::error(format!("attribute '{word} takes at most one parameter"));
        }
        if args.iter().any(|x| !matches!(x.actual, Actual::Expr(_))) {
            return defer;
        }
        let p = self.prefix_of(prefix);
        let t = match &p {
            Prefix::Unknown => return defer,
            Prefix::Illegal => return Info::of(Yields::IllegalPrefix),
            Prefix::Limit(d) => return Info::of(Yields::Limit(*d)),
            Prefix::Error(m) => return Info::error(m.clone()),
            Prefix::Type { ty, .. } | Prefix::Value(ty) => Some(ty.clone()),
            Prefix::Named => None,
        };
        // A type of unknown class: a generic type, or one typing left
        // untyped. Nothing is diagnosed; the attributes whose type follows
        // from the prefix alone are typed.
        let known = match &t {
            Some(t) => !self.unknown(t) && self.class(t).is_some_and(|c| c != Class::Interface),
            None => true,
        };
        match word {
            "simple_name" | "path_name" | "instance_name" => {
                if let Some(m) = self.overloaded_prefix(a, prefix) {
                    return Info::error(m);
                }
                return if args.is_empty() {
                    Info::of(Yields::Value(self.lang_ty(Lang::String)))
                } else {
                    defer
                };
            }
            "base" => {
                return match p {
                    Prefix::Type { .. } => Info::error(
                        "attribute 'base is allowed only as the prefix of another attribute".into(),
                    ),
                    _ => Info::error("the prefix of 'base must be a type or subtype".into()),
                };
            }
            // A subtype name: a discrete range, the type mark of a
            // conversion, or no value at all.
            "subtype" | "element" => {
                let ty = match self.subtype_attribute(a, prefix, &d) {
                    Prefix::Type { ty, .. } => Some(ty),
                    Prefix::Error(m) => return Info::error(m),
                    _ => None,
                };
                return match (args, ty) {
                    ([], ty) => Info::of(Yields::Subtype(ty)),
                    // Type conversion (LRM 9.3.6).
                    (_, Some(ty)) if !self.unknown(&ty) => Info {
                        convert: true,
                        ..Info::of(Yields::Value(ty))
                    },
                    _ => defer,
                };
            }
            _ => {}
        }
        let Some(t) = t else {
            return Info::error(format!(
                "attribute '{word} needs a prefix that is {}",
                if is_signal_attribute(word) {
                    "a signal"
                } else {
                    "a type, a subtype or an object"
                }
            ));
        };
        // A signal parameter is visible only in its subprogram, where its
        // implicit signals are not read (LRM 4.2.2.3), whatever its type.
        if matches!(word, "delayed" | "stable" | "quiet" | "transaction")
            && !matches!(p, Prefix::Type { .. })
            && let Signal::Yes(Some((ListKind::Parameter, _))) = self.signal_of(prefix)
        {
            return Info::error(format!(
                "attribute '{word} of a signal parameter cannot be read in its subprogram (LRM 4.2.2.3)"
            ));
        }
        if !known {
            return self.generic_info(word, &p, &t, args, defer);
        }
        let class = self.class(&t);
        let scalar = class.is_some_and(Class::is_scalar);
        let discrete_or_physical = class.is_some_and(|c| c.is_discrete() || c == Class::Physical);
        let what = self.class_of(&t);
        let boolean = self.lang_ty(Lang::Boolean);
        let time = self.lang_ty(Lang::Time);
        let string = self.lang_ty(Lang::String);
        let mut out = match (&p, word) {
            // LRM 16.2.2: a scalar type or subtype.
            (Prefix::Type { .. }, "left" | "right" | "high" | "low" | "ascending") if scalar => {
                if !args.is_empty() {
                    return Info::error(format!(
                        "attribute '{word} of scalar {what} takes no parameter"
                    ));
                }
                Info::of(Yields::Value(if word == "ascending" {
                    boolean
                } else {
                    t.clone()
                }))
            }
            (Prefix::Type { .. }, "range" | "reverse_range") if scalar => {
                // Name resolution reports a scalar type mark prefix.
                let reported = matches!(self.expr(prefix), Expr::Name(_) | Expr::Selected { .. });
                return Info::of(Yields::Error((!reported).then(|| {
                    format!("the prefix of '{word} must be an array, not scalar {what}")
                })));
            }
            (Prefix::Type { .. }, "image" | "value") if scalar => Info {
                yields: Yields::Value(if word == "image" {
                    string.clone()
                } else {
                    t.clone()
                }),
                argument: Some(Want::Ty(if word == "image" { t.clone() } else { string })),
                convert: false,
                prefix_value: None,
            },
            (Prefix::Type { .. }, "image" | "value") => {
                return Info::error(format!(
                    "the prefix of '{word} must be a scalar type or subtype, not {what}"
                ));
            }
            (Prefix::Type { .. }, w) if is_type_function(w) => {
                if !discrete_or_physical {
                    return Info::error(format!(
                        "the prefix of '{word} must be a discrete or physical type or subtype, not {what}"
                    ));
                }
                match w {
                    "pos" => Info {
                        yields: Yields::Value(Ty::UniversalInteger),
                        argument: Some(Want::Ty(t.clone())),
                        convert: false,
                        prefix_value: None,
                    },
                    "val" if !self.integer_argument(args) => {
                        return Info::error(format!(
                            "the parameter of '{word} must be of an integer type"
                        ));
                    }
                    "val" => Info {
                        yields: Yields::Value(t.clone()),
                        argument: Some(Want::Unknown),
                        convert: false,
                        prefix_value: None,
                    },
                    _ => Info {
                        yields: Yields::Value(t.clone()),
                        argument: Some(Want::Ty(t.clone())),
                        convert: false,
                        prefix_value: None,
                    },
                }
            }
            (Prefix::Value(_), w) if is_type_function(w) => {
                return Info::error(format!(
                    "the prefix of '{word} must be a type or subtype, not an object or value"
                ));
            }
            // LRM 16.2.3: an array object or an array subtype whose index
            // ranges a constraint defines.
            (_, w) if is_array_attribute(w) => {
                let constrained = match &p {
                    Prefix::Type { constrained, .. } => *constrained,
                    _ => Some(true),
                };
                let array = self.dimensions(&t).is_some()
                    && (matches!(p, Prefix::Value(_)) || class == Some(Class::Array));
                if !array {
                    return Info::error(match &p {
                        Prefix::Value(_) if scalar => format!(
                            "attribute '{word} needs an array prefix, not an object of scalar {what}"
                        ),
                        _ => format!("attribute '{word} needs an array prefix, not {what}"),
                    });
                }
                if constrained == Some(false) {
                    // A subtype that constrains something but leaves its
                    // index ranges open is partially constrained (LRM 5.1).
                    let (db, project) = (self.db, self.project);
                    let partly = matches!(&p, Prefix::Type { of: Of::Sub(s), .. }
                        if ty::constrains_something(s, &mut |k| ty::decl_type(db, project, k)));
                    let how = if partly {
                        "a partially constrained subtype of"
                    } else {
                        "unconstrained"
                    };
                    return Info::error(format!(
                        "the prefix of '{word} must be a constrained array subtype or an array object, not {how} {what}"
                    ));
                }
                let index = match self.dimension_index(&t, args) {
                    Ok(i) => i,
                    Err(m) => return Info::error(m),
                };
                match w {
                    "length" => Info::of(Yields::Value(Ty::UniversalInteger)),
                    "ascending" => Info::of(Yields::Value(boolean)),
                    "range" | "reverse_range" => Info::of(Yields::Range(index)),
                    _ => match index {
                        Some(i) => Info::of(Yields::Value(i)),
                        None => return defer,
                    },
                }
            }
            // LRM 16.2.4: a signal.
            (_, w) if is_signal_attribute(w) => {
                let signal = match &p {
                    Prefix::Type { .. } => Signal::No("a type"),
                    _ => self.signal_of(prefix),
                };
                if let Signal::No(what) = signal {
                    return Info::error(format!(
                        "the prefix of '{word} must denote a signal, not {what}"
                    ));
                }
                if matches!(w, "driving" | "driving_value")
                    && let Some(m) = self.driving_place(word, &signal)
                {
                    return Info::error(m);
                }
                if matches!(w, "driving" | "driving_value")
                    && let Signal::Yes(Some((list, mode))) = signal
                {
                    let bad = match list {
                        ListKind::Port => mode == Mode::In || mode == Mode::Linkage,
                        ListKind::Parameter => !matches!(mode, Mode::Out | Mode::Inout),
                        ListKind::Generic => false,
                    };
                    if bad {
                        return Info::error(format!(
                            "attribute '{word} needs a signal of mode out, inout or buffer"
                        ));
                    }
                }
                let takes_time = matches!(w, "delayed" | "stable" | "quiet");
                if !takes_time && !args.is_empty() {
                    return self.indexed_signal_attribute(w, &t, args, defer);
                }
                match w {
                    "delayed" => Info {
                        yields: Yields::Value(t.clone()),
                        argument: Some(Want::Ty(time)),
                        convert: false,
                        prefix_value: None,
                    },
                    "stable" | "quiet" => Info {
                        yields: Yields::Value(boolean),
                        argument: Some(Want::Ty(time)),
                        convert: false,
                        prefix_value: None,
                    },
                    "transaction" => Info::of(Yields::Value(self.lang_ty(Lang::Bit))),
                    "event" | "active" | "driving" => Info::of(Yields::Value(boolean)),
                    "last_event" | "last_active" => Info::of(Yields::Value(time)),
                    _ => Info::of(Yields::Value(t.clone())),
                }
            }
            _ => return defer,
        };
        if let Prefix::Value(t) = &p {
            out.prefix_value = Some(t.clone());
        }
        // Attributes that are functions take exactly one parameter (LRM
        // 16.2.2); without one they denote the function, as the actual of
        // a generic subprogram does.
        if is_type_function(word) && args.len() != 1 {
            return defer;
        }
        out
    }

    /// A signal attribute that takes no parameter, followed by one
    /// expression (LRM 16.2.4). After a function attribute that expression
    /// belongs to a call of the function (LRM 8.6, 9.3.4); 'LAST_VALUE and
    /// 'DRIVING_VALUE have no parameter, so as for any function without
    /// one it indexes the value returned (LRM 8.4), here an element of a
    /// one-dimensional array signal's value. A value of a scalar type can
    /// be neither called with a parameter nor indexed. A slice, or an
    /// element of a multidimensional value, is deferred.
    fn indexed_signal_attribute(
        &mut self,
        word: &str,
        t: &Ty,
        args: &[Assoc],
        defer: Info,
    ) -> Info {
        let result = match word {
            "last_value" | "driving_value" => t.clone(),
            "transaction" => self.lang_ty(Lang::Bit),
            "last_event" | "last_active" => self.lang_ty(Lang::Time),
            _ => self.lang_ty(Lang::Boolean),
        };
        if self.class(&result).is_some_and(Class::is_scalar) {
            let what = self.class_of(&result);
            return Info::error(format!(
                "attribute '{word} takes no parameter, and its value of {what} cannot be indexed"
            ));
        }
        if !matches!(word, "last_value" | "driving_value") {
            return defer;
        }
        let [
            Assoc {
                actual: Actual::Expr(x),
                ..
            },
        ] = args
        else {
            return defer;
        };
        if self.is_range(*x) || self.dimensions(t) != Some(1) {
            return defer;
        }
        let element = match self.def(t).map(|d| d.kind) {
            Some(TypeKind::Array { element, .. }) => element.base,
            _ => return defer,
        };
        let Some(Some(index)) = self.index_of(t, 1) else {
            return defer;
        };
        Info {
            yields: Yields::Value(element),
            argument: Some(Want::Ty(index)),
            convert: false,
            prefix_value: Some(t.clone()),
        }
    }

    /// The attributes of a type of unknown class: those whose type follows
    /// from the prefix alone are typed, nothing is diagnosed.
    fn generic_info(
        &mut self,
        word: &str,
        p: &Prefix,
        t: &Ty,
        args: &[Assoc],
        defer: Info,
    ) -> Info {
        // A generic type of the unit that declares it has no class, and
        // only assignment, allocation, qualification, conversion, "=" and
        // "/=" are defined for it (LRM 6.5.3): no attribute that needs a
        // scalar or array prefix applies to it or to its objects (LRM
        // 16.2.2, 16.2.3). Seen through an instance without an actual, its
        // class is unknown instead, and nothing is diagnosed; in a block or
        // a generic-mapped package or subprogram it denotes its actual
        // (LRM 6.5.3), which typing does not substitute there, so nothing
        // is diagnosed either.
        if !self.unknown(t)
            && self.class(t) == Some(Class::Interface)
            && matches!(t, Ty::Decl(k) if ty::classless_generic(self.db, k))
        {
            if matches!(p, Prefix::Value(_)) && is_type_function(word) {
                return Info::error(format!(
                    "the prefix of '{word} must be a type or subtype, not an object or value"
                ));
            }
            let needs = match (word, p) {
                ("left" | "right" | "high" | "low" | "ascending", Prefix::Type { .. }) => {
                    Some("a scalar or array")
                }
                (w, Prefix::Type { .. } | Prefix::Value(_)) if is_array_attribute(w) => {
                    Some("an array")
                }
                ("image" | "value", Prefix::Type { .. }) => Some("a scalar"),
                (w, Prefix::Type { .. }) if is_type_function(w) => Some("a discrete or physical"),
                _ => None,
            };
            if let Some(needs) = needs {
                let what = self.class_of(t);
                return Info::error(format!(
                    "attribute '{word} needs {needs} prefix, and {what} has no class (LRM 6.5.3)"
                ));
            }
        }
        let mut out = match (word, p) {
            ("image", Prefix::Type { .. }) if args.len() == 1 => Info {
                yields: Yields::Value(self.lang_ty(Lang::String)),
                argument: Some(Want::Ty(t.clone())),
                convert: false,
                prefix_value: None,
            },
            ("value", Prefix::Type { .. }) if args.len() == 1 => Info {
                yields: Yields::Value(t.clone()),
                argument: Some(Want::Ty(self.lang_ty(Lang::String))),
                convert: false,
                prefix_value: None,
            },
            ("event" | "active" | "driving", Prefix::Value(_)) if args.is_empty() => {
                Info::of(Yields::Value(self.lang_ty(Lang::Boolean)))
            }
            ("last_event" | "last_active", Prefix::Value(_)) if args.is_empty() => {
                Info::of(Yields::Value(self.lang_ty(Lang::Time)))
            }
            ("last_value" | "driving_value", Prefix::Value(_)) if args.is_empty() => {
                Info::of(Yields::Value(t.clone()))
            }
            _ => return defer,
        };
        if let Prefix::Value(t) = p {
            out.prefix_value = Some(t.clone());
        }
        out
    }

    /// Whether the parameter of `T'VAL` can be of an integer type, as it
    /// must (LRM 16.2.2). Which integer type is left to the parameter's own
    /// interpretation: the context gives it no type to convert to.
    fn integer_argument(&mut self, args: &[Assoc]) -> bool {
        let [
            Assoc {
                actual: Actual::Expr(x),
                ..
            },
        ] = args
        else {
            return true;
        };
        let s = self.cands(*x);
        if s.any || s.uint || s.is_empty() {
            return true;
        }
        s.tys.iter().any(|t| {
            matches!(
                self.class(t),
                Some(Class::Integer | Class::Interface) | None
            )
        })
    }

    /// The prefix of an attribute name means what it means alone (LRM
    /// 8.6): a name of several subprograms or enumeration literals denotes
    /// none of them unless a signature picks one.
    fn overloaded_prefix(&mut self, attr: ExprId, prefix: ExprId) -> Option<String> {
        if let Expr::Attribute {
            signature: Some(sig),
            ..
        } = self.expr(attr)
        {
            return self.signature_prefix(prefix, &sig);
        }
        self.unsigned_prefix(attr, prefix)
    }

    /// A signature after the prefix of an attribute name: the prefix
    /// denotes subprograms or enumeration literals, and the signature
    /// matches exactly one of them (LRM 8.6, 4.5.3).
    fn signature_prefix(&mut self, prefix: ExprId, sig: &crate::hir::Signature) -> Option<String> {
        let defs: Vec<Def> = match self.res.get(&prefix) {
            Some(Res::Def(def)) => vec![def.clone()],
            Some(Res::Overloaded(defs)) => defs.to_vec(),
            _ => return None,
        };
        let name = defs_name(&defs[0]);
        let mut overloadable = false;
        for def in &defs {
            let kind = match def {
                Def::Decl(k) => crate::resolve::decl_kind_query(
                    self.db,
                    k.arena.unit().file,
                    k.uninstantiated(),
                ),
                Def::Implicit(_) => return None,
                _ => None,
            };
            match kind {
                Some(
                    DeclKind::Subprogram { .. }
                    | DeclKind::InterfaceSubprogram { .. }
                    | DeclKind::EnumLiteral,
                ) => overloadable = true,
                Some(DeclKind::Alias { .. }) | None => return None,
                Some(_) => {}
            }
        }
        if !overloadable {
            let what = kind_word(self.db, &defs[0]);
            return Some(format!(
                "a signature follows {what} {name}, which is no subprogram or enumeration literal"
            ));
        }
        let want = self.signature_types(sig)?;
        let mut matched = HashSet::new();
        for def in &defs {
            match self.def_signature(def) {
                Some(p) if p == want => {
                    matched.insert(def.clone());
                }
                Some(_) => {}
                None => return None,
            }
        }
        match matched.len() {
            1 => None,
            0 => Some(format!(
                "no visible subprogram or enumeration literal {name} matches the signature"
            )),
            _ => Some(format!(
                "the signature matches more than one subprogram or enumeration literal {name}"
            )),
        }
    }

    fn unsigned_prefix(&mut self, attr: ExprId, prefix: ExprId) -> Option<String> {
        let Expr::Attribute {
            signature: None,
            designator: Some(word),
            ..
        } = self.expr(attr)
        else {
            return None;
        };
        let Some(Res::Overloaded(defs)) = self.res.get(&prefix) else {
            return None;
        };
        let distinct: HashSet<&Def> = defs.iter().collect();
        (distinct.len() > 1).then(|| {
            format!(
                "the prefix of attribute {} names {} overloaded subprograms or enumeration literals; a signature must select one",
                word.as_str(),
                distinct.len()
            )
        })
    }

    /// A user-defined attribute: its value has the attribute's type,
    /// whatever the prefix (LRM 7.2). Its prefix is not a subelement or
    /// slice of an object (LRM 8.6).
    fn user_info(
        &mut self,
        attr: ExprId,
        prefix: ExprId,
        k: &crate::resolve::DeclKey,
        args: &[Assoc],
        defer: Info,
    ) -> Info {
        let part = match self.expr(prefix) {
            Expr::Apply { prefix: p, .. } => self.object_prefix(p),
            Expr::Selected { .. } => matches!(&*self.meaning(prefix), Meaning::Field),
            _ => false,
        };
        if part {
            return Info::error(
                "the prefix of a user-defined attribute cannot be an element or slice of an object"
                    .into(),
            );
        }
        // An attribute of an alias is one of the aliased name (LRM 8.6).
        if matches!(self.expr(prefix), Expr::Name(_) | Expr::Selected { .. })
            && let Some(Res::Def(def)) = self.res.get(&prefix).cloned()
            && let AliasOf::Part = self.alias_object(&def)
        {
            return Info::error(format!(
                "alias {} denotes an element or slice of an object, which cannot be the prefix of a user-defined attribute",
                defs_name(&def)
            ));
        }
        if let Some(m) = self.overloaded_prefix(attr, prefix) {
            return Info::error(m);
        }
        match ty::decl_type(self.db, self.project, k) {
            DeclTy::Attribute(s) if args.is_empty() => Info::of(Yields::Value(s.base)),
            // No expression follows a user-defined attribute (LRM 8.6): a
            // parenthesized one indexes its value. A one-dimensional array
            // indexed by a single expression is typed; slices and other
            // forms are left to the engine's indexing.
            DeclTy::Attribute(s) => {
                let [
                    Assoc {
                        formal: None,
                        actual: Actual::Expr(x),
                    },
                ] = args
                else {
                    return defer;
                };
                if matches!(self.expr(*x), Expr::Range { .. } | Expr::Subtype(_))
                    || (matches!(self.expr(*x), Expr::Name(_) | Expr::Selected { .. })
                        && matches!(&*self.meaning(*x), Meaning::Type(_)))
                    || matches!(self.expr(*x), Expr::Attribute { designator: Some(d), .. }
                        if matches!(d.as_str(), "range" | "reverse_range"))
                {
                    return defer;
                }
                if self.unknown(&s.base) || self.dimensions(&s.base) != Some(1) {
                    return defer;
                }
                let element = match self.def(&s.base).map(|d| d.kind) {
                    Some(TypeKind::Array { element, .. }) => element.base,
                    _ => return defer,
                };
                match self.index_of(&s.base, 1).flatten() {
                    Some(i) if !self.unknown(&element) => Info {
                        argument: Some(Want::Ty(i)),
                        ..Info::of(Yields::Value(element))
                    },
                    _ => defer,
                }
            }
            _ => defer,
        }
    }

    /// Why the value of an attribute name has a type this stage does not
    /// know, if it has: an attribute it defers, or a range of an unknown
    /// type.
    pub(super) fn attr_unknown(&mut self, a: ExprId, args: &[Assoc]) -> Option<Deferral> {
        match self.info(a, args).yields {
            Yields::Value(t) | Yields::Range(Some(t)) if self.unknown(&t) => {
                Some(Deferral::Generic)
            }
            Yields::Value(_)
            | Yields::Range(Some(_))
            | Yields::Error(_)
            | Yields::IllegalPrefix => None,
            Yields::Subtype(Some(t)) if self.unknown(&t) => Some(Deferral::Generic),
            Yields::Subtype(Some(_)) => None,
            Yields::Range(None) | Yields::Subtype(None) | Yields::Defer => {
                Some(Deferral::Attribute)
            }
            Yields::Limit(d) => Some(d),
        }
    }

    /// Whether the prefix of an attribute name is a value typed with it.
    pub(super) fn attr_value_prefix(&mut self, a: ExprId, args: &[Assoc]) -> bool {
        self.info(a, args).prefix_value.is_some()
    }

    /// The types an attribute name can have.
    pub(super) fn attr_set(&mut self, a: ExprId, args: &[Assoc]) -> Set {
        for arg in args {
            if let Actual::Expr(x) = arg.actual {
                self.cands(x);
            }
        }
        match self.info(a, args).yields {
            Yields::Value(t) => self.of(&t),
            // An illegal attribute name fits nothing and taints its parent.
            Yields::Error(_) | Yields::IllegalPrefix | Yields::Subtype(_) => Set::default(),
            Yields::Range(_) | Yields::Defer | Yields::Limit(_) => Set {
                any: true,
                ..Set::default()
            },
        }
    }

    /// Type the prefix of an attribute name, if it is a value, and the
    /// expression after it.
    fn attr_parts(&mut self, a: ExprId, args: &[Assoc], info: &Info) {
        if let (
            true,
            Yields::Value(t),
            [
                Assoc {
                    actual: Actual::Expr(x),
                    ..
                },
            ],
        ) = (info.convert, &info.yields, args)
        {
            let t = t.clone();
            self.conversion(*x, &t);
            return;
        }
        if let (Some(t), Expr::Attribute { prefix, .. }) = (&info.prefix_value, self.expr(a)) {
            let t = t.clone();
            self.check(prefix, &Want::Ty(t));
        }
        self.attr_argument(args, info);
    }

    /// Type the expression after an attribute.
    fn attr_argument(&mut self, args: &[Assoc], info: &Info) {
        match (&info.argument, args) {
            (
                Some(w),
                [
                    Assoc {
                        actual: Actual::Expr(x),
                        ..
                    },
                ],
            ) => {
                let w = w.clone();
                self.check(*x, &w);
            }
            (
                None,
                [
                    Assoc {
                        actual: Actual::Expr(x),
                        ..
                    },
                ],
            ) => {
                // The dimension of an array attribute: a universal
                // integer.
                self.check(*x, &Want::Ty(Ty::UniversalInteger));
            }
            _ => {}
        }
    }

    /// The type mark of a subtype indication that is an attribute name:
    /// `'SUBTYPE` of an object or `'ELEMENT` of an array denote subtypes,
    /// while `'BASE` stands only as the prefix of another attribute (LRM
    /// 16.2.2, 16.2.3). A misuse is reported at the mark.
    pub(super) fn type_mark_attribute(&mut self, mark: ExprId) {
        let Expr::Attribute {
            prefix,
            designator: Some(d),
            signature: None,
            ..
        } = self.expr(mark)
        else {
            return;
        };
        if !matches!(self.res.get(&mark), Some(Res::PredefinedAttribute)) {
            return;
        }
        let message = match d.as_str() {
            "base" => match self.prefix_of(prefix) {
                Prefix::Type { .. } => Some(
                    "attribute 'base is allowed only as the prefix of another attribute".into(),
                ),
                Prefix::Error(m) => Some(m),
                Prefix::Illegal => {
                    self.check(prefix, &Want::Unknown);
                    None
                }
                Prefix::Unknown | Prefix::Limit(_) => None,
                _ => Some("the prefix of 'base must be a type or subtype".into()),
            },
            "subtype" | "element" => match self.subtype_attribute(mark, prefix, &d) {
                Prefix::Error(m) => Some(m),
                Prefix::Illegal => {
                    self.check(prefix, &Want::Unknown);
                    None
                }
                _ => None,
            },
            _ => None,
        };
        if let Some(m) = message {
            self.issue(code::ATTRIBUTE, mark, m);
        }
    }

    /// Report an illegal attribute name at `a` and type its value prefix
    /// and arguments without a required type, for their own errors.
    pub(super) fn attr_error(
        &mut self,
        e: ExprId,
        a: ExprId,
        args: &[Assoc],
        message: Option<String>,
    ) {
        match message {
            Some(m) => self.issue(code::ATTRIBUTE, a, m),
            None => self.set_fact(a, Fact::Error),
        }
        self.set_fact(e, Fact::Error);
        for arg in args {
            if let Actual::Expr(x) = arg.actual {
                self.check(x, &Want::Unknown);
            }
        }
    }

    fn attr_name(&self, a: ExprId) -> Name {
        match self.expr(a) {
            Expr::Attribute {
                designator: Some(d),
                ..
            } => d,
            _ => Name::new(""),
        }
    }

    /// Type an attribute name with a value once its prefix is: `e` and `a`
    /// as [`Self::attr_check`] has them.
    pub(super) fn close_attribute(
        &mut self,
        e: ExprId,
        a: ExprId,
        args: &[Assoc],
        info: &Info,
        want: &Want,
    ) -> Option<Ty> {
        self.attr_argument(args, info);
        self.attr_value(e, a, info, want)
    }

    fn attr_value(&mut self, e: ExprId, a: ExprId, info: &Info, want: &Want) -> Option<Ty> {
        let Yields::Value(t) = info.yields.clone() else {
            return None;
        };
        let name = self.attr_name(a);
        if self.fits(&t, want) {
            self.typed(e, t, want, Via::Attribute(name))
        } else {
            let s = self.of(&t);
            self.mismatch(e, &s, want);
            None
        }
    }

    /// Type an attribute name in a value position. `e` is the expression
    /// that gets the fact: the attribute name `a`, or the applied name
    /// around it; `info` is what `a` yields.
    pub(super) fn attr_check(
        &mut self,
        e: ExprId,
        a: ExprId,
        args: &[Assoc],
        info: &Info,
        want: &Want,
    ) -> Option<Ty> {
        match info.yields.clone() {
            Yields::Value(_) => {
                self.attr_parts(a, args, info);
                self.attr_value(e, a, info, want)
            }
            Yields::Range(_) => {
                self.attr_range(e, a, args);
                None
            }
            Yields::Subtype(_) => {
                let word = self.attr_name(a);
                let m = format!(
                    "attribute '{} denotes a subtype, not a value",
                    word.as_str()
                );
                self.attr_error(e, a, args, Some(m));
                None
            }
            Yields::Defer => {
                self.defer_tree(e, Deferral::Attribute);
                None
            }
            Yields::Limit(d) => {
                self.defer_tree(e, d);
                None
            }
            Yields::Error(m) => {
                self.attr_error(e, a, args, m);
                None
            }
            Yields::IllegalPrefix => {
                self.illegal_prefix(e, a, args);
                None
            }
        }
    }

    /// Type the attribute name `a` of an illegal prefix, which reports it.
    fn illegal_prefix(&mut self, e: ExprId, a: ExprId, args: &[Assoc]) {
        if let Expr::Attribute { prefix, .. } = *self.src.expr(a) {
            self.check(prefix, &Want::Unknown);
        }
        self.attr_error(e, a, args, None);
    }

    /// Type a range attribute; its type, when known.
    pub(super) fn attr_range(&mut self, e: ExprId, a: ExprId, args: &[Assoc]) -> Option<Ty> {
        let info = self.info(a, args);
        match info.yields.clone() {
            Yields::Range(t) => {
                self.attr_parts(a, args, &info);
                match &t {
                    Some(t) => {
                        let name = self.attr_name(a);
                        self.set_fact(e, Fact::typed(t.clone(), None, Via::Attribute(name)));
                    }
                    None => self.set_fact(e, Fact::Deferred(Deferral::Attribute)),
                }
                t
            }
            // A discrete subtype as a discrete range (LRM 5.3.2.1).
            Yields::Subtype(Some(t)) if self.class(&t).is_some_and(|c| c.is_discrete()) => {
                let name = self.attr_name(a);
                self.set_fact(e, Fact::typed(t.clone(), None, Via::Attribute(name)));
                Some(t)
            }
            Yields::Error(m) => {
                self.attr_error(e, a, args, m);
                None
            }
            Yields::IllegalPrefix => {
                self.illegal_prefix(e, a, args);
                None
            }
            Yields::Limit(d) => {
                self.defer_tree(e, d);
                None
            }
            _ => {
                self.defer_tree(e, Deferral::Attribute);
                None
            }
        }
    }
}

/// The entity class a declaration's named entity belongs to (LRM 7.2),
/// where its kind tells: aliases, whose class is that of what they denote,
/// and the PSL classes are not known here.
fn class_of_kind(kind: &DeclKind) -> Option<EntityClass> {
    use crate::hir::TypeKind as T;
    Some(match kind {
        DeclKind::Signal(_) | DeclKind::Guard => EntityClass::Signal,
        DeclKind::Constant { .. } => EntityClass::Constant,
        DeclKind::Variable { .. } => EntityClass::Variable,
        DeclKind::File => EntityClass::File,
        DeclKind::InterfaceObject { class, .. } => match class {
            ObjectClass::Constant => EntityClass::Constant,
            ObjectClass::Signal => EntityClass::Signal,
            ObjectClass::Variable => EntityClass::Variable,
            ObjectClass::File => EntityClass::File,
        },
        DeclKind::Subprogram { function, .. } | DeclKind::InterfaceSubprogram { function, .. } => {
            if *function {
                EntityClass::Function
            } else {
                EntityClass::Procedure
            }
        }
        DeclKind::Package { .. } | DeclKind::PackageInstance => EntityClass::Package,
        DeclKind::Component => EntityClass::Component,
        DeclKind::Label(_) => EntityClass::Label,
        DeclKind::EnumLiteral => EntityClass::Literal,
        DeclKind::PhysicalUnit { .. } => EntityClass::Units,
        DeclKind::Group => EntityClass::Group,
        // An integer, floating, physical or constrained array type
        // definition declares an anonymous type and a named subtype (LRM
        // 5.2.3.1, 5.2.4.1, 5.2.5.1, 5.3.2.1).
        DeclKind::Type(T::Range | T::Physical | T::Array { constrained: true }) => {
            EntityClass::Subtype
        }
        DeclKind::Type(_) | DeclKind::InterfaceType => EntityClass::Type,
        DeclKind::Subtype => EntityClass::Subtype,
        _ => return None,
    })
}

fn class_word(c: EntityClass) -> &'static str {
    match c {
        EntityClass::Entity => "entity",
        EntityClass::Architecture => "architecture",
        EntityClass::Configuration => "configuration",
        EntityClass::Procedure => "procedure",
        EntityClass::Function => "function",
        EntityClass::Package => "package",
        EntityClass::Type => "type",
        EntityClass::Subtype => "subtype",
        EntityClass::Constant => "constant",
        EntityClass::Signal => "signal",
        EntityClass::Variable => "variable",
        EntityClass::Component => "component",
        EntityClass::Label => "label",
        EntityClass::Literal => "literal",
        EntityClass::Units => "units",
        EntityClass::Group => "group",
        EntityClass::File => "file",
        EntityClass::Property => "property",
        EntityClass::Sequence => "sequence",
    }
}

/// What the attribute specifications of one declarative part have
/// decorated so far (LRM 7.2).
#[derive(Default)]
struct Decorations {
    /// Each attribute and named entity decorated, by the attribute's
    /// declaration.
    named: HashSet<(Def, Entity)>,
    /// Each attribute and class named explicitly.
    classes: HashSet<(Def, EntityClass)>,
    /// Each attribute and class an `others` or `all` specification
    /// closed.
    closed: HashMap<(Def, EntityClass), &'static str>,
    /// The classes some `others` or `all` specification closed, for the
    /// declarations that follow it.
    closed_classes: HashSet<EntityClass>,
}

/// The named entities that `others` and `all` can decorate, by declarative
/// part and class.
type Members = HashMap<(RegionId, EntityClass), Vec<(DeclId, Def)>>;

/// The declarations of an arena, for its attribute specifications.
struct Parts<'t> {
    tree: &'t ItemTree,
    /// Subprogram bodies that complete a declaration: a body without
    /// one is the declaration of its subprogram (LRM 4.3).
    completing: HashSet<crate::resolve::DeclKey>,
    /// Made for the first specification with `others` or `all`.
    members: Option<Members>,
}

impl Parts<'_> {
    /// Whether `d` with the key `k` is a subprogram body that completes a
    /// declaration.
    fn completes(&self, d: DeclId, k: Option<&crate::resolve::DeclKey>) -> bool {
        let body = matches!(
            self.tree.decl(d).kind,
            DeclKind::Subprogram {
                form: crate::hir::SubprogramForm::Body,
                ..
            }
        );
        body && k.is_none_or(|k| self.completing.contains(k))
    }
}

impl Engine<'_> {
    fn decl_issue(&mut self, code: &'static str, decl: DeclId, message: String) {
        self.out.decl_issues.push(DeclIssue {
            code,
            decl,
            message,
        });
    }

    /// The rules of attribute specifications (LRM 7.2), group template and
    /// group declarations (LRM 6.9, 6.10) and nonobject aliases (LRM 6.6)
    /// over the declarations of the arena, in one pass in declaration
    /// order.
    pub(super) fn declaration_rules(&mut self, tree: &ItemTree) {
        let mut items: HashMap<(DeclId, u32), Res> = HashMap::new();
        let mut specs: HashMap<DeclId, Def> = HashMap::new();
        let mut keys: HashMap<crate::resolve::DeclKey, DeclId> = HashMap::new();
        let mut declared = Parts {
            tree,
            completing: HashSet::new(),
            members: None,
        };
        let interesting = tree.decls.iter().any(|d| {
            matches!(
                d.kind,
                DeclKind::AttributeSpec { .. } | DeclKind::Group | DeclKind::GroupTemplate { .. }
            )
        });
        if interesting {
            for (i, d) in tree.decls.iter().enumerate() {
                if matches!(d.kind, DeclKind::AttributeSpec { .. })
                    && let Some(k) = self.table.key(DeclId(i as u32))
                {
                    keys.insert(k.clone(), DeclId(i as u32));
                }
            }
            let resolved = ty::narrowed(self.db, self.project, self.arena);
            let bodies = resolved.specs.iter().map(|(body, _)| body.clone());
            declared.completing.extend(bodies);
            for u in &resolved.uses {
                match &u.site {
                    Site::Item(a, d, i) if *a == self.arena => {
                        items.insert((*d, *i), u.res.clone());
                    }
                    Site::Decl(k) => {
                        if let (Some(d), Res::Def(def)) = (keys.get(k), &u.res) {
                            specs.insert(*d, def.clone());
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut parts: HashMap<RegionId, Decorations> = HashMap::new();
        for (i, decl) in tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            let region = self.table.at.get(i).map_or(ItemTree::ROOT, |&(r, _)| r);
            match &decl.kind {
                DeclKind::AttributeSpec { class, entities } => {
                    let Some(attribute) = specs.get(&d).cloned() else {
                        continue;
                    };
                    let part = parts.entry(region).or_default();
                    let mut part = std::mem::take(part);
                    let decorated = self.attribute_spec(
                        d,
                        &attribute,
                        *class,
                        entities,
                        &items,
                        &mut part,
                        &mut declared,
                    );
                    parts.insert(region, part);
                    if let (Def::Decl(attribute), false) = (attribute, decorated.is_empty()) {
                        self.out.decorations.push(Decoration {
                            spec: d,
                            attribute,
                            entities: decorated,
                        });
                    }
                }
                DeclKind::GroupTemplate { entries } => {
                    // A box follows only the last entry (LRM 6.9).
                    if entries.iter().rev().skip(1).any(|(_, b)| *b) {
                        self.decl_issue(
                            code::GROUP,
                            d,
                            "only the last entity class entry of a group template can have a box"
                                .into(),
                        );
                    }
                }
                DeclKind::Group => self.group(d),
                DeclKind::Alias { subtype, .. } => {
                    let name = decl.name.clone().unwrap_or(Name::new(""));
                    self.alias(d, &name, *subtype);
                }
                kind => {
                    // A named entity of a class that an `others` or `all`
                    // specification closed, declared after it (LRM 7.2).
                    if decl.sub == 0
                        && let Some(c) = class_of_kind(kind)
                        && !matches!(kind, DeclKind::Label(_))
                        && !declared.completes(d, self.table.key(d))
                        && parts
                            .get(&region)
                            .is_some_and(|p| p.closed_classes.contains(&c))
                    {
                        let name = decl.name.clone().unwrap_or(Name::new(""));
                        self.decl_issue(
                            code::SPECIFICATION,
                            d,
                            format!(
                                "{} {name} is declared after an attribute specification for all or others of class {}",
                                class_word(c),
                                class_word(c)
                            ),
                        );
                    }
                }
            }
        }
    }

    /// The named entities of each class that each declarative part declares:
    /// all but interface objects, which `others` and `all` do not reach (LRM
    /// 7.2). A declaration and what completes it are one of them.
    fn members(&self, declared: &Parts<'_>) -> Members {
        use crate::hir::TypeKind as T;
        let mut out = Members::new();
        for (i, decl) in declared.tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            let (Some(&(region, _)), Some(k)) = (self.table.at.get(i), self.table.key(d)) else {
                continue;
            };
            let other = matches!(
                decl.kind,
                DeclKind::InterfaceObject { .. }
                    | DeclKind::InterfaceType
                    | DeclKind::InterfaceSubprogram { .. }
                    | DeclKind::Type(T::Incomplete | T::ProtectedBody)
            );
            if other || declared.completes(d, Some(k)) {
                continue;
            }
            if let Some(c) = class_of_kind(&decl.kind) {
                let list = out.entry((region, c)).or_default();
                list.push((d, Def::Decl(k.clone())));
            }
        }
        out
    }

    /// The profile of an overloadable named entity, for a signature to
    /// match: a subprogram, an alias of one, or an enumeration literal,
    /// whose profile is that of a function without parameters (LRM 4.5.3).
    fn def_signature(&mut self, def: &Def) -> Option<ty::Signature> {
        let Def::Decl(k) = def else { return None };
        match ty::decl_type(self.db, self.project, k) {
            DeclTy::Subprogram(p) => Some(p.signature()),
            DeclTy::Alias(AliasTy::Subprogram { profile, .. }) => Some(profile.signature()),
            DeclTy::Literal(t) => Some(ty::Signature {
                params: Vec::new(),
                result: Some(t),
            }),
            _ => None,
        }
    }

    /// The base types a signature's type marks denote; None when one is not
    /// known. A generic type of an interface package is a type of its own, no
    /// other declared or generic type (LRM 6.5.3).
    fn signature_types(&mut self, s: &crate::hir::Signature) -> Option<ty::Signature> {
        // Every mark, for its errors, before the first that is not known.
        let params: Vec<Option<Ty>> = s.params.iter().map(|&p| self.signature_mark(p)).collect();
        let result = s.result.map(|r| self.signature_mark(r));
        let params = params.into_iter().collect::<Option<Vec<Ty>>>()?;
        let result = match result {
            Some(r) => Some(r?),
            None => None,
        };
        let mut types = params.iter().chain(&result);
        if types.any(|t| self.def(t).is_none()) {
            return None;
        }
        Some(ty::Signature { params, result })
    }

    /// Report the attributes that are no type marks in the signature of an
    /// alias or subprogram instantiation (LRM 4.5.3). The type stage reads
    /// what it denotes, and name resolution reports the names in it.
    pub(super) fn signature_attributes(&mut self, s: &crate::hir::Signature) {
        for &e in s.params.iter().chain(&s.result) {
            if matches!(self.src.expr(e), Expr::Attribute { .. }) {
                self.signature_mark(e);
            }
        }
    }

    /// The base type the type mark `e` of a signature denotes, a generic type
    /// of an interface package included. None where it is not known, or no
    /// type or subtype, which is reported.
    fn signature_mark(&mut self, e: ExprId) -> Option<Ty> {
        let Expr::Attribute {
            prefix,
            designator: Some(d),
            ..
        } = self.expr(e)
        else {
            return match &*self.meaning(e) {
                // In a header that also has a generic map, a generic type
                // denotes its actual (LRM 4.7, 6.5.3).
                Meaning::Type(Ty::Decl(k)) if k.instance.is_none() => {
                    let actual = ty::mapped_actual(self.db, self.project, k);
                    Some(actual.map_or_else(|| Ty::Decl(k.clone()), |s| s.base))
                }
                Meaning::Type(t) => Some(t.clone()),
                _ => None,
            };
        };
        if matches!(d.as_str(), "base" | "subtype" | "element") {
            self.type_mark_attribute(e);
            return match self.subtype_attribute(e, prefix, &d) {
                Prefix::Type { ty, .. } => Some(ty),
                // Of the result of a call, whose type is known.
                Prefix::Unknown if d.as_str() == "subtype" => match self.prefix_of(prefix) {
                    Prefix::Value(ty) => Some(ty),
                    _ => None,
                },
                _ => None,
            };
        }
        if matches!(
            self.res.get(&e),
            Some(Res::PredefinedAttribute | Res::Def(_))
        ) {
            let m = format!(
                "attribute '{d} denotes no type or subtype, so it is no type mark (LRM 6.3)"
            );
            self.issue(code::ATTRIBUTE, e, m);
        }
        None
    }

    /// Check the attribute specification `d` against LRM 7.2, and give the
    /// named entities it decorates.
    #[allow(clippy::too_many_arguments)]
    fn attribute_spec(
        &mut self,
        d: DeclId,
        attribute: &Def,
        class: Option<EntityClass>,
        entities: &Entities,
        items: &HashMap<(DeclId, u32), Res>,
        part: &mut Decorations,
        declared: &mut Parts<'_>,
    ) -> Vec<Def> {
        let mut out = Vec::new();
        let Some(class) = class else { return out };
        let attr_name = match attribute {
            Def::Decl(k) => k.name.clone(),
            _ => Name::new(""),
        };
        let list = match entities {
            Entities::List(list) => list,
            Entities::Others | Entities::All => {
                let word = if matches!(entities, Entities::Others) {
                    "others"
                } else {
                    "all"
                };
                let key = (attribute.clone(), class);
                if let Some(prev) = part.closed.get(&key) {
                    self.decl_issue(
                        code::SPECIFICATION,
                        d,
                        format!(
                            "attribute {attr_name} of class {} is already specified for {prev}: that specification must be the last one",
                            class_word(class)
                        ),
                    );
                    return out;
                } else if word == "all" && part.classes.contains(&key) {
                    // `all` decorates the entities named before too.
                    self.decl_issue(
                        code::SPECIFICATION,
                        d,
                        format!(
                            "attribute {attr_name} is specified for all named entities of class {} after a specification that names one of them",
                            class_word(class)
                        ),
                    );
                }
                part.closed.insert(key, word);
                part.closed_classes.insert(class);
                if declared.members.is_none() {
                    declared.members = Some(self.members(declared));
                }
                let region = self.table.at.get(d.0 as usize).map(|&(r, _)| r);
                let members = (declared.members.as_ref()).zip(region);
                let members = members.and_then(|(m, region)| m.get(&(region, class)));
                for (m, def) in members.into_iter().flatten() {
                    // Labels are declared at the start of the declarative
                    // part (LRM 10.1, 11.1).
                    let before = *m < d || class == EntityClass::Label;
                    let entity = Entity::Def(def.clone());
                    if before && !part.named.contains(&(attribute.clone(), entity)) {
                        out.push(def.clone());
                    }
                }
                return out;
            }
        };
        let signatures: Vec<Option<crate::hir::Signature>> = match self.src.decl(d) {
            DeclData::AttributeSpec { signatures, .. } => signatures.clone(),
            _ => Vec::new(),
        };
        // How many entities the designators before each one gave.
        let mut before = Vec::with_capacity(list.len());
        for (i, (designator, _)) in list.iter().enumerate() {
            before.push(out.len());
            let Some(designator) = designator else {
                continue;
            };
            let mut defs: Vec<Def> = match items.get(&(d, i as u32)) {
                Some(Res::Def(def)) => vec![def.clone()],
                Some(Res::Overloaded(defs)) => defs.to_vec(),
                _ => continue,
            };
            // Of the entities of an overloaded name, those of another class
            // are not meant (LRM 7.2). The class of an alias is that of what
            // it denotes. A body that completes a declaration is no entity
            // of its own.
            defs.retain(|def| {
                let body = matches!(def, Def::Decl(k) if declared.completing.contains(k));
                !body && self.def_class(def).is_none_or(|c| c == class)
            });
            if defs.is_empty() {
                continue;
            }
            if let Some(prev) = part.closed.get(&(attribute.clone(), class)) {
                self.decl_issue(
                    code::SPECIFICATION,
                    d,
                    format!(
                        "attribute {attr_name} of class {} follows a specification for {prev} of that class, which must be the last one",
                        class_word(class)
                    ),
                );
                continue;
            }
            // The entity designator decorates the named entity in the
            // declarative part of its declaration only (LRM 7.2).
            let own = self.arena.unit();
            let mut interface = false;
            let foreign = defs.iter().find(|def| match def {
                Def::Decl(k) => k.arena.unit() != own,
                Def::Unit(u) => *u != own,
                _ => false,
            });
            if let Some(f) = foreign {
                let what = format!("{} {designator}", kind_word(self.db, f));
                if self.spec_entity_interface(d, f) {
                    // A port or generic of the entity decorated in the
                    // declarative part of its architecture, another design
                    // unit: a deviation (decision 0033). The specification
                    // decorates the interface object as if it stood in the
                    // entity.
                    self.decl_issue(
                        strict::PORT_SPEC_IN_ARCHITECTURE,
                        d,
                        format!(
                            "attribute {attr_name} of {what} is specified in the architecture; it must be specified in the declarative part of the entity, the design unit that declares it (LRM 7.1, 7.2)"
                        ),
                    );
                    interface = true;
                    if self.entity_specifies(f, &attr_name, class) {
                        self.decl_issue(
                            code::SPECIFICATION,
                            d,
                            format!(
                                "{what} already has a value of attribute {attr_name} from a specification in the entity (LRM 7.2)"
                            ),
                        );
                        continue;
                    }
                } else {
                    self.decl_issue(
                        code::SPECIFICATION,
                        d,
                        format!(
                            "attribute {attr_name} of {what} must be specified in the declarative part that declares it"
                        ),
                    );
                    continue;
                }
            }
            let mut decorated = defs.clone();
            if let Some(Some(sig)) = signatures.get(i) {
                let Some(want) = self.signature_types(sig) else {
                    continue;
                };
                let mut matched = Vec::new();
                let mut unknown = false;
                for def in &defs {
                    match self.def_signature(def) {
                        Some(p) if p == want => matched.push(def.clone()),
                        Some(_) => {}
                        None => unknown = true,
                    }
                }
                if matched.is_empty() && (unknown || self.implicit_match(designator, &want)) {
                    continue;
                }
                match matched.len() {
                    1 => decorated = matched,
                    0 => {
                        self.decl_issue(
                            code::SPECIFICATION,
                            d,
                            format!(
                                "no subprogram or enumeration literal {designator} of this declarative part matches the signature"
                            ),
                        );
                        continue;
                    }
                    _ => {
                        self.decl_issue(
                            code::SPECIFICATION,
                            d,
                            format!(
                                "the signature matches more than one subprogram or enumeration literal {designator}"
                            ),
                        );
                        continue;
                    }
                }
            }
            // `others` and `all` of this declarative part do not cover a
            // port or generic of the entity (LRM 7.2).
            if !interface {
                part.classes.insert((attribute.clone(), class));
            }
            // A specification through an object alias decorates the
            // object, and the alias denotes all of it (LRM 7.2).
            let mut objects = Vec::new();
            let mut aliased = false;
            // The entities declared elsewhere that aliases denote.
            let mut elsewhere: Vec<Entity> = Vec::new();
            for def in decorated {
                match self.alias_object(&def) {
                    AliasOf::Part => {
                        self.decl_issue(
                            code::SPECIFICATION,
                            d,
                            format!(
                                "alias {designator} denotes an element or slice of an object; an attribute specification must name an entire object"
                            ),
                        );
                    }
                    // The named entity is the object, so the specification
                    // stands where the object is declared (LRM 7.2).
                    AliasOf::Whole(o) if self.declared_elsewhere(d, &o) => {
                        elsewhere.push(Entity::Def(o));
                    }
                    AliasOf::Whole(o) => objects.push(Entity::Def(o)),
                    // An alias of a type, subprogram or other named entity
                    // denotes that entity (LRM 6.6.1), so a specification
                    // through it is the one the entity can have (LRM 7.2).
                    AliasOf::Nonobject => {
                        let entity = self.aliased_entity(&def);
                        let foreign = match &entity {
                            Entity::Def(o) => self.declared_elsewhere(d, o),
                            // Declared with its type (LRM 5.1).
                            Entity::Operation(Ty::Decl(t), _) => {
                                self.declared_elsewhere(d, &Def::Decl(t.clone()))
                            }
                            Entity::Operation(..) => false,
                        };
                        if foreign {
                            elsewhere.push(entity);
                        } else {
                            aliased = true;
                            objects.push(entity);
                        }
                    }
                    AliasOf::NotAlias | AliasOf::Unknown => objects.push(Entity::Def(def)),
                }
            }
            // An overloaded designator without a signature decorates the
            // entities it denotes that this declarative part declares, and
            // no others (LRM 7.2), so one of them is enough.
            if objects.is_empty()
                && let Some(entity) = elsewhere.first()
            {
                let what = match entity {
                    Entity::Def(Def::Unit(u)) => {
                        let id = crate::resolve::unit_id(self.db, *u);
                        let name = id.map(|i| i.secondary.unwrap_or(i.primary));
                        format!(
                            "{} {}",
                            kind_word(self.db, &Def::Unit(*u)),
                            name.as_ref().map_or("?", |n| n.as_str())
                        )
                    }
                    Entity::Def(o) => format!("{} {}", kind_word(self.db, o), defs_name(o)),
                    Entity::Operation(..) => "a predefined operation".to_owned(),
                };
                self.decl_issue(
                    code::SPECIFICATION,
                    d,
                    format!(
                        "attribute {attr_name} of {what}, which alias {designator} denotes, must be specified in the declarative part that declares it"
                    ),
                );
            }
            // An overloaded designator can denote one entity both by its
            // own name and by an alias of the same name.
            if aliased {
                let mut here = HashSet::new();
                objects.retain(|e| here.insert(e.clone()));
            }
            for entity in objects {
                if !part.named.insert((attribute.clone(), entity.clone())) {
                    let what = match &entity {
                        Entity::Def(def) => format!("{} {designator}", kind_word(self.db, def)),
                        Entity::Operation(..) => format!("predefined operation {designator}"),
                    };
                    self.decl_issue(
                        code::SPECIFICATION,
                        d,
                        format!("{what} already has a value of attribute {attr_name}"),
                    );
                } else if let Entity::Def(def) = entity {
                    // An alias can denote an entity of another class.
                    if self.def_class(&def).is_none_or(|c| c == class) {
                        out.push(def);
                    }
                }
            }
        }
        if let Def::Decl(attribute) = attribute {
            let after = before.iter().skip(1).copied().chain([out.len()]);
            for ((designator, _), (from, to)) in list.iter().zip(before.iter().zip(after)) {
                if let (Some(n), true) = (designator, *from == to) {
                    let left_out = (attribute.clone(), class, n.clone());
                    self.out.undecorated.push(left_out);
                }
            }
        }
        out
    }

    /// Whether the entity that declares the port or generic `f` also gives
    /// it attribute `attr` of `class`: by a specification naming it or by
    /// one for `others` or `all` of the class in the entity's declarative
    /// part. A named entity has at most one value of an attribute (LRM 7.2).
    fn entity_specifies(&self, f: &Def, attr: &Name, class: EntityClass) -> bool {
        let Def::Decl(k) = f else { return false };
        let tree = crate::hir::item_tree(self.db, k.arena.unit());
        tree.region(ItemTree::ROOT).entries.iter().any(|e| {
            let crate::hir::EntryKind::Decl(s) = e.kind else {
                return false;
            };
            let sd = tree.decl(s);
            let DeclKind::AttributeSpec {
                class: Some(c),
                entities,
            } = &sd.kind
            else {
                return false;
            };
            sd.name.as_ref() == Some(attr)
                && *c == class
                && match entities {
                    Entities::Others | Entities::All => true,
                    Entities::List(list) => list.iter().any(|(n, _)| n.as_ref() == Some(&k.name)),
                }
        })
    }

    /// Whether the attribute specification `d` stands immediately in the
    /// declarative part of an architecture and `f` is a port or generic of
    /// the architecture's entity: LRM 7.2 places such a specification in
    /// the entity, a separate design unit (LRM 7.1, 13.1).
    fn spec_entity_interface(&self, d: DeclId, f: &Def) -> bool {
        use crate::resolve::{Arena, unit_id};
        let Def::Decl(k) = f else { return false };
        let Arena::Unit(own) = self.arena else {
            return false;
        };
        let Arena::Unit(owner) = k.arena else {
            return false;
        };
        let kind = |u| unit_id(self.db, u).map(|id| id.kind);
        let root = self
            .table
            .at
            .get(d.0 as usize)
            .is_some_and(|&(r, _)| r == ItemTree::ROOT);
        root && k.instance.is_none()
            && kind(own) == Some(UnitKind::Architecture)
            && kind(owner) == Some(UnitKind::Entity)
            && matches!(
                super::stmt::kind_of(self.db, k),
                Some(DeclKind::InterfaceObject {
                    list: ListKind::Generic | ListKind::Port,
                    ..
                })
            )
    }

    /// Whether the named entity `o` is declared outside the declarative part of
    /// the attribute specification `d`: in another design unit, or in
    /// another declarative part of this one, nested ones included; an
    /// interface object belongs to the declarative part of its owner (LRM
    /// 7.1, 7.2).
    fn declared_elsewhere(&self, d: DeclId, o: &Def) -> bool {
        let k = match o {
            Def::Decl(k) => k,
            // An entity, architecture, configuration or package holds the
            // specifications of its own attributes.
            Def::Unit(u) => return *u != self.arena.unit(),
            _ => return false,
        };
        if k.arena.unit() != self.arena.unit() {
            return true;
        }
        if k.instance.is_some() {
            return false;
        }
        let Some(&(here, pos)) = self.table.at.get(d.0 as usize) else {
            return false;
        };
        let (file, ast, key) = super::split(k.arena);
        let t = crate::resolve::table_query(self.db, file, ast, key);
        let Some(id) = t.find(k) else {
            return false;
        };
        // The name table places an interface object in the declarative
        // region of its owner: a design unit, block or subprogram.
        let Some(&(region, _)) = t.at.get(id.0 as usize) else {
            return false;
        };
        let from = crate::resolve::Frame::new(self.arena, here, pos);
        !crate::resolve::same_part(self.db, self.project, from, k.arena, region)
    }

    /// Whether a predefined operation of a type the signature mentions has
    /// the designator and the signature's profile: name resolution does not
    /// list implicit operations among the entities of a declarative part,
    /// so such a signature is not diagnosed.
    fn implicit_match(&mut self, designator: &Name, want: &ty::Signature) -> bool {
        let types: Vec<Ty> = want.params.iter().chain(&want.result).cloned().collect();
        for t in types {
            for op in ty::implicit_ops(self.db, self.project, &t).iter() {
                if op.name == *designator && op.signature() == *want {
                    return true;
                }
            }
        }
        false
    }

    /// The entity class of what a group constituent denotes, when known.
    fn def_class(&mut self, def: &Def) -> Option<EntityClass> {
        match def {
            Def::Unit(u) => Some(match crate::resolve::unit_id(self.db, *u)?.kind {
                UnitKind::Entity => EntityClass::Entity,
                UnitKind::Architecture => EntityClass::Architecture,
                UnitKind::Configuration => EntityClass::Configuration,
                UnitKind::Package | UnitKind::PackageInstance => EntityClass::Package,
                _ => return None,
            }),
            Def::Decl(k) => {
                let kind = crate::resolve::decl_kind_query(
                    self.db,
                    k.arena.unit().file,
                    k.uninstantiated(),
                )?;
                class_of_kind(&kind)
            }
            _ => None,
        }
    }

    /// A group declaration: each constituent is of the class of its entry
    /// in the template (LRM 6.10), is no attribute name, and has no
    /// function call as its prefix.
    fn group(&mut self, d: DeclId) {
        let DeclData::Group {
            template,
            constituents,
        } = self.src.decl(d).clone()
        else {
            return;
        };
        let entries = match self.res.get(&template) {
            Some(Res::Def(Def::Decl(k))) => {
                match crate::resolve::decl_kind_query(
                    self.db,
                    k.arena.unit().file,
                    k.uninstantiated(),
                ) {
                    Some(DeclKind::GroupTemplate { entries }) => entries,
                    _ => return,
                }
            }
            _ => return,
        };
        let boxed = entries.last().is_some_and(|(_, b)| *b);
        let fixed = if boxed {
            entries.len() - 1
        } else {
            entries.len()
        };
        if constituents.len() < fixed || (!boxed && constituents.len() > entries.len()) {
            self.decl_issue(
                code::GROUP,
                d,
                format!(
                    "the group has {} constituent{}, but its template takes {}{}",
                    constituents.len(),
                    if constituents.len() == 1 { "" } else { "s" },
                    if boxed { "at least " } else { "" },
                    fixed
                ),
            );
            return;
        }
        for (i, c) in constituents.iter().enumerate() {
            let entry = entries.get(i).or(entries.last()).and_then(|(c, _)| *c);
            match self.expr(*c) {
                Expr::Attribute { .. } => {
                    self.decl_issue(
                        code::GROUP,
                        d,
                        format!("group constituent {} is an attribute name", i + 1),
                    );
                    continue;
                }
                Expr::Selected { prefix, .. }
                    if matches!(self.expr(prefix), Expr::Apply { .. }) =>
                {
                    self.decl_issue(
                        code::GROUP,
                        d,
                        format!(
                            "the prefix of group constituent {} is a function call",
                            i + 1
                        ),
                    );
                    continue;
                }
                _ => {}
            }
            let defs: Vec<Def> = match self.res.get(c) {
                Some(Res::Def(def)) => vec![def.clone()],
                Some(Res::Overloaded(defs)) => defs.to_vec(),
                _ => continue,
            };
            let Some(want) = entry else { continue };
            let classes: Vec<Option<EntityClass>> =
                defs.iter().map(|x| self.def_class(x)).collect();
            if classes.iter().any(Option::is_none) || classes.contains(&Some(want)) {
                continue;
            }
            let what = format!("{} {}", kind_word(self.db, &defs[0]), defs_name(&defs[0]));
            self.decl_issue(
                code::GROUP,
                d,
                format!(
                    "group constituent {} denotes {what}, but its template takes a named entity of class {}",
                    i + 1,
                    class_word(want)
                ),
            );
        }
    }
}

fn defs_name(def: &Def) -> Name {
    match def {
        Def::Decl(k) | Def::Implicit(k) | Def::Alternative(k, _) => k.name.clone(),
        Def::Library(n) => n.clone(),
        Def::Unit(_) => Name::new(""),
    }
}

impl Engine<'_> {
    /// The rules of LRM 6.6.1 and 6.6.2 b that the type stage does not
    /// apply: no alias of a label, loop parameter or generate parameter; a
    /// character literal designator denotes an enumeration literal and an
    /// operator symbol a function; no subtype indication with an external
    /// name.
    fn alias(&mut self, d: DeclId, name: &Name, subtype: bool) {
        let DeclData::Alias { target, .. } = self.src.decl(d).clone() else {
            return;
        };
        if subtype && matches!(self.expr(target), Expr::External { .. }) {
            self.decl_issue(
                code::ALIAS,
                d,
                "an alias of an external name takes no subtype indication".into(),
            );
            return;
        }
        // An object alias, or one the type stage could not type, as an
        // alias of a dereference without a subtype indication.
        if matches!(
            self.decl_ty_of(d),
            Some(DeclTy::Alias(AliasTy::Object(_)) | DeclTy::Untyped(ty::Untyped::AliasTarget))
        ) {
            self.alias_static_name(target);
        }
        let defs: Vec<Def> = match self.res.get(&target) {
            Some(Res::Def(def)) => vec![def.clone()],
            Some(Res::Overloaded(defs)) => defs.to_vec(),
            _ => return,
        };
        let kinds: Vec<Option<DeclKind>> = defs
            .iter()
            .map(|def| match def {
                Def::Decl(k) => crate::resolve::decl_kind_query(
                    self.db,
                    k.arena.unit().file,
                    k.uninstantiated(),
                ),
                _ => None,
            })
            .collect();
        for kind in kinds.iter().flatten() {
            let what = match kind {
                DeclKind::Label(_) => "a label",
                DeclKind::LoopParameter => "a loop parameter",
                DeclKind::GenerateParameter => "a generate parameter",
                _ => continue,
            };
            self.decl_issue(code::ALIAS, d, format!("an alias cannot denote {what}"));
            return;
        }
        let text = name.as_str();
        let (must, fits): (&str, Verdict) = if text.starts_with('\'') {
            ("an enumeration literal", |_, k| match k {
                Some(DeclKind::EnumLiteral) => Some(true),
                Some(DeclKind::Alias { .. }) | None => None,
                Some(_) => Some(false),
            })
        } else if text.starts_with('"') {
            ("a function", |def, k| match (def, k) {
                (Def::Implicit(_), _) => Some(true),
                (
                    _,
                    Some(
                        DeclKind::Subprogram { function, .. }
                        | DeclKind::InterfaceSubprogram { function, .. },
                    ),
                ) => Some(*function),
                (_, Some(DeclKind::Alias { .. }) | None) => None,
                _ => Some(false),
            })
        } else {
            return;
        };
        let verdicts: Vec<Option<bool>> =
            defs.iter().zip(&kinds).map(|(x, k)| fits(x, k)).collect();
        if !verdicts.is_empty() && verdicts.iter().all(|v| *v == Some(false)) {
            let what = kind_word(self.db, &defs[0]);
            self.decl_issue(
                code::ALIAS,
                d,
                format!("alias {name} must denote {must}, not a {what}"),
            );
            return;
        }
        // The function an operator symbol denotes meets LRM 4.5.2: one
        // parameter for a unary operator, two for a binary one. A method of
        // a protected type, named through its object, has one fewer.
        let method = matches!(self.expr(target), Expr::Selected { prefix, .. }
            if matches!(&*self.meaning(prefix), Meaning::Object(_)));
        if !text.starts_with('"') || method {
            return;
        }
        let [def] = defs.as_slice() else { return };
        let Some(profile) = self.def_signature(def) else {
            return;
        };
        let op = text.trim_matches('"').to_ascii_lowercase();
        let arities: &[usize] = match op.as_str() {
            "not" | "abs" | "??" => &[1],
            "+" | "-" | "and" | "or" | "xor" | "nand" | "nor" | "xnor" => &[1, 2],
            "=" | "/=" | "<" | "<=" | ">" | ">=" | "?=" | "?/=" | "?<" | "?<=" | "?>" | "?>="
            | "sll" | "srl" | "sla" | "sra" | "rol" | "ror" | "&" | "*" | "/" | "mod" | "rem"
            | "**" => &[2],
            // Not an operator: an earlier stage reports it.
            _ => return,
        };
        let n = profile.params.len();
        if !arities.contains(&n) {
            let takes = match arities {
                [1] => "one parameter",
                [2] => "two parameters",
                _ => "one or two parameters",
            };
            self.decl_issue(
                code::ALIAS,
                d,
                format!(
                    "alias {name} denotes a function of {n} parameter{}, but operator {name} takes {takes}",
                    if n == 1 { "" } else { "s" }
                ),
            );
        }
    }
}

impl Engine<'_> {
    /// The type of declaration `d` of this arena.
    fn decl_ty_of(&self, d: DeclId) -> Option<DeclTy> {
        self.table
            .key(d)
            .map(|k| ty::decl_type(self.db, self.project, k))
    }

    /// The class of the type of the object or value name `e` denotes: as
    /// typed, or for a name that typing left alone, as the name of an
    /// object of the arena's declarations, its declared type.
    fn typed_class(&mut self, e: ExprId) -> Option<Class> {
        let t = match self.fact(e).clone() {
            Fact::Typed(t) => t.ty,
            Fact::None if matches!(self.expr(e), Expr::Name(_) | Expr::Selected { .. }) => {
                let Some(Res::Def(Def::Decl(k))) = self.res.get(&e).cloned() else {
                    return None;
                };
                match ty::decl_type(self.db, self.project, &k) {
                    DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s)) => s.base,
                    _ => return None,
                }
            }
            _ => return None,
        };
        self.def(&t).map(|d| d.class())
    }

    /// Report the name `e` of an alias declaration without changing its
    /// typing, so that the alias is classified as before and its uses
    /// report nothing new.
    fn alias_issue(&mut self, code: &'static str, e: ExprId, message: String) {
        self.out.issues.push(super::model::Issue {
            related: Vec::new(),
            code,
            expr: e,
            message,
        });
    }

    /// The name of an object alias must be a static name (LRM 6.6.2 c),
    /// and a name is not one where it, or a prefix it takes an element or a
    /// slice of, denotes an object of an access type, as a dereference does,
    /// or where an index expression or a discrete range is not static (LRM
    /// 8.1). Read literally, a simple or selected name that denotes an
    /// object of an access or protected type is not static either: that is
    /// the deviation DT0914.
    fn alias_static_name(&mut self, target: ExprId) {
        const MUST: &str = "the name of an object alias must be a static name";
        let mut e = target;
        for _ in 0..256 {
            if matches!(self.fact(e), Fact::Error) {
                return;
            }
            match self.expr(e) {
                Expr::Selected { all: true, .. } => {
                    self.alias_issue(
                        code::ALIAS,
                        target,
                        format!("{MUST}, and a dereference is not one (LRM 6.6.2 c, 8.1)"),
                    );
                    return;
                }
                // An element or a slice, or, where typing left the alias
                // alone, a name of that form.
                Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. }
                    if match self.fact(e) {
                        Fact::Typed(t) => {
                            matches!(t.via, Via::Index | Via::Slice | Via::Element(_))
                        }
                        f => matches!(f, Fact::None),
                    } =>
                {
                    if self.typed_class(prefix) == Some(Class::Access) {
                        self.alias_issue(
                            code::ALIAS,
                            target,
                            format!(
                                "{MUST}, and this one names part of the object an access value designates, as its prefix is of an access type (LRM 6.6.2 c, 8.1)"
                            ),
                        );
                        return;
                    }
                    e = prefix;
                }
                _ => break,
            }
        }
        if let Some(why) = self.not_static(target) {
            self.alias_issue(
                code::ALIAS,
                target,
                format!("{MUST}, and this one is not, as {why} (LRM 6.6.2 c, 8.1)"),
            );
            return;
        }
        if !matches!(
            self.expr(target),
            Expr::Name(_) | Expr::Selected { all: false, .. }
        ) {
            return;
        }
        let what = match self.typed_class(target) {
            Some(Class::Access) => "an access type",
            Some(Class::Protected) => "a protected type",
            _ => return,
        };
        self.deviation(
            strict::ALIAS_NONSTATIC_OBJECT,
            target,
            format!(
                "this alias names an object of {what}, which downto accepts; read literally, LRM 8.1 makes such a name not static, and LRM 6.6.2 c requires the name of an object alias to be static"
            ),
        );
    }
}

/// Whether a definition, with its declaration kind when known, is what an
/// alias designator must denote; None when that is not known.
type Verdict = fn(&Def, &Option<DeclKind>) -> Option<bool>;

/// The kind of declaration a definition is, as name resolution describes
/// it: `signal`, `port`, `function`, ...
fn kind_word(db: &dyn crate::db::Db, def: &Def) -> String {
    let text = crate::resolve::describe(db, def, &defs_name(def));
    match text.rsplit_once('@') {
        Some((_, kind)) => kind.to_owned(),
        None => text,
    }
}

/// A named entity that attribute specifications decorate.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Entity {
    Def(Def),
    /// A predefined operation, which only an alias names here.
    Operation(Ty, u32),
}

/// What an alias of an object denotes, following aliases of aliases.
enum AliasOf {
    /// Not an alias.
    NotAlias,
    /// An alias of a named entity other than an object.
    Nonobject,
    /// The entire object this definition declares.
    Whole(Def),
    /// An element or slice of an object.
    Part,
    /// Not known here.
    Unknown,
}

/// How an alias's name denotes its object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Target {
    Name(Def),
    Part,
    Unknown,
}

/// How the name of each object alias of an arena denotes its object, by
/// declaration: computed once per arena, so following aliases declared in
/// another arena costs one lookup per alias.
#[salsa::tracked(returns(clone))]
pub(crate) fn alias_targets_query(
    db: &dyn crate::db::Db,
    project: crate::db::Project,
    file: crate::db::SourceFile,
    unit_ast: crate::index::FileAstId,
    key: Option<crate::hir::BodyKey>,
) -> std::sync::Arc<Vec<(DeclId, Target)>> {
    use super::engine::Src;
    db.note_execution("alias_targets");
    let arena = super::join(file, unit_ast, key);
    let src = match arena {
        crate::resolve::Arena::Unit(u) => Src::Unit(crate::hir::decl_exprs(db, u)),
        crate::resolve::Arena::Body(b) => Src::Body(crate::hir::body(db, b)),
    };
    let decls = match &src {
        Src::Unit(e) => e.decls.len(),
        Src::Body(b) => b.decl_data.len(),
    };
    let targets: Vec<(DeclId, ExprId)> = (0..decls)
        .filter_map(|i| match src.decl(DeclId(i as u32)) {
            DeclData::Alias { target, .. } => Some((DeclId(i as u32), *target)),
            _ => None,
        })
        .collect();
    if targets.is_empty() {
        return std::sync::Arc::new(Vec::new());
    }
    let res = super::resolution(db, project, arena);
    std::sync::Arc::new(
        targets
            .into_iter()
            .map(|(d, e)| (d, alias_target(db, project, &src, &res, e)))
            .collect(),
    )
}

/// How the name `e` of an alias denotes its object: as a name of a
/// declaration, or as an element or slice of an object.
fn alias_target(
    db: &dyn crate::db::Db,
    project: crate::db::Project,
    src: &super::engine::Src,
    res: &crate::base::FastMap<ExprId, Res>,
    e: ExprId,
) -> Target {
    match src.expr(e) {
        Expr::Name(_) | Expr::Selected { .. } => match res.get(&e) {
            Some(Res::Def(d)) => Target::Name(d.clone()),
            Some(Res::Deferred(crate::resolve::Defer::Field)) => Target::Part,
            _ => Target::Unknown,
        },
        Expr::Apply { prefix, .. } => match alias_target(db, project, src, res, *prefix) {
            Target::Name(Def::Decl(k))
                if matches!(
                    ty::decl_type(db, project, &k),
                    DeclTy::Object(_) | DeclTy::Alias(AliasTy::Object(_))
                ) =>
            {
                Target::Part
            }
            Target::Part => Target::Part,
            _ => Target::Unknown,
        },
        _ => Target::Unknown,
    }
}

impl Engine<'_> {
    /// What `def` denotes when it is an object alias (LRM 6.6.2): the
    /// object, or an element or slice of one.
    fn alias_object(&mut self, def: &Def) -> AliasOf {
        let mut def = def.clone();
        let mut alias = false;
        for _ in 0..16 {
            let Def::Decl(k) = &def else { break };
            let kind =
                crate::resolve::decl_kind_query(self.db, k.arena.unit().file, k.uninstantiated());
            if !matches!(kind, Some(DeclKind::Alias { .. })) {
                break;
            }
            if !matches!(
                ty::decl_type(self.db, self.project, k),
                DeclTy::Alias(AliasTy::Object(_))
            ) {
                return if alias {
                    AliasOf::Unknown
                } else {
                    AliasOf::Nonobject
                };
            }
            alias = true;
            match self.alias_name(k) {
                Target::Name(d) => def = d,
                Target::Part => return AliasOf::Part,
                Target::Unknown => return AliasOf::Unknown,
            }
        }
        if alias {
            AliasOf::Whole(def)
        } else {
            AliasOf::NotAlias
        }
    }

    /// What the name of the alias `k` denotes.
    fn alias_name(&self, k: &crate::resolve::DeclKey) -> Target {
        if k.arena == self.arena {
            return match self.table.find(k).map(|id| self.src.decl(id)) {
                Some(DeclData::Alias { target, .. }) => {
                    alias_target(self.db, self.project, &self.src, &self.res, *target)
                }
                _ => Target::Unknown,
            };
        }
        let (file, ast, key) = super::split(k.arena);
        let Some(id) = crate::resolve::table_query(self.db, file, ast, key).find(k) else {
            return Target::Unknown;
        };
        let targets = alias_targets_query(self.db, self.project, file, ast, key);
        match targets.binary_search_by_key(&id, |(d, _)| *d) {
            Ok(i) => targets[i].1.clone(),
            Err(_) => Target::Unknown,
        }
    }

    /// The named entity that the nonobject alias `def` denotes, following
    /// aliases of aliases (LRM 6.6.1, 6.6.3): an alias of a subprogram or
    /// literal denotes the one its signature selects. The alias itself
    /// where that is not known.
    fn aliased_entity(&self, def: &Def) -> Entity {
        let mut at = def.clone();
        // No bound on the length of the chain; a cycle stops it.
        let mut seen = HashSet::new();
        while let Def::Decl(k) = &at
            && seen.insert(k.clone())
            && matches!(
                crate::resolve::decl_kind_query(self.db, k.arena.unit().file, k.uninstantiated()),
                Some(DeclKind::Alias { .. })
            )
        {
            let next = match ty::decl_type(self.db, self.project, k) {
                DeclTy::Alias(AliasTy::Subprogram { target, .. }) => match target {
                    ty::Overload::Decl(t) => Def::Decl(t),
                    ty::Overload::Implicit(t, op) => return Entity::Operation(t, op),
                },
                _ => match self.alias_name(k) {
                    Target::Name(d) => d,
                    _ => return Entity::Def(def.clone()),
                },
            };
            at = next;
        }
        Entity::Def(at)
    }
}
