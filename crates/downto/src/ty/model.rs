//! The values of the type layer: types, subtypes, the types of
//! declarations and the profiles of subprograms and implicit operations.
//!
//! Every value here is free of byte offsets and of expression ids, so a
//! result that other units read stays equal when an initial value or a
//! body of the declaring unit changes.
use crate::base::Name;
use crate::hir::{Mode, ObjectClass};
use crate::resolve::DeclKey;
use std::sync::Arc;

/// A type, identified by the declaration that declares it and the package
/// instance it is seen through ([`DeclKey::instance`]): two instances of one
/// generic package declare distinct types even with equal actuals, and two
/// declarations with equal definitions declare distinct types.
///
/// An integer, floating, physical or constrained array type definition
/// declares an anonymous base type and names its first subtype (LRM 5.2.3,
/// 5.3.2); the declaration identifies that anonymous base type, and the
/// first subtype's constraint is part of [`TypeDef`]. An incomplete type
/// and its full declaration denote one type, identified by the full
/// declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ty {
    Decl(DeclKey),
    UniversalInteger,
    UniversalReal,
    /// A predefined type the project does not declare, such as BOOLEAN
    /// without STD.STANDARD, or a type that could not be determined.
    Error,
}

/// The class of a type (LRM 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    Enumeration,
    Integer,
    Floating,
    Physical,
    Array,
    Record,
    Access,
    File,
    Protected,
    /// An incomplete type without a completion.
    Incomplete,
    /// A generic type of an uninstantiated unit (LRM 6.5.3).
    Interface,
    UniversalInteger,
    UniversalReal,
}

impl Class {
    pub fn is_scalar(self) -> bool {
        matches!(
            self,
            Self::Enumeration
                | Self::Integer
                | Self::Floating
                | Self::Physical
                | Self::UniversalInteger
                | Self::UniversalReal
        )
    }
    pub fn is_discrete(self) -> bool {
        matches!(
            self,
            Self::Enumeration | Self::Integer | Self::UniversalInteger
        )
    }
    pub fn is_numeric(self) -> bool {
        matches!(
            self,
            Self::Integer
                | Self::Floating
                | Self::Physical
                | Self::UniversalInteger
                | Self::UniversalReal
        )
    }
    pub fn word(self) -> &'static str {
        match self {
            Self::Enumeration => "enumeration",
            Self::Integer => "integer",
            Self::Floating => "floating",
            Self::Physical => "physical",
            Self::Array => "array",
            Self::Record => "record",
            Self::Access => "access",
            Self::File => "file",
            Self::Protected => "protected",
            Self::Incomplete => "incomplete",
            Self::Interface => "generic",
            Self::UniversalInteger => "universal_integer",
            Self::UniversalReal => "universal_real",
        }
    }

    /// The class word with its indefinite article: "an integer", "a record".
    pub fn a_word(self) -> String {
        let w = self.word();
        let article = if w.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        format!("{article} {w}")
    }
}

/// The constraint of a subtype indication, by shape. Its expressions stay
/// in the declaration's expressions and are neither typed nor evaluated
/// here; [`ConstraintShape::Range`] marks where a range constraint was
/// written.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConstraintShape {
    Range,
    /// An index constraint with this many ranges, or `(open)` when None,
    /// and the constraint of the element subtype.
    Array {
        indices: Option<u32>,
        element: Option<Box<ConstraintShape>>,
    },
    /// Record element constraints by element name.
    Record(Vec<(Name, ConstraintShape)>),
    /// The constraint of a subtype an attribute denotes, such as
    /// `X'SUBTYPE` or `A'ELEMENT`: whatever constrains the prefix, which
    /// may be the bounds of an object's value.
    Attribute,
}

/// A resolution indication (LRM 6.3): a resolution function, or one for
/// the elements of an array or the elements of a record.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResolutionInd {
    Function(DeclKey),
    Element(Box<ResolutionInd>),
    Record(Vec<(Name, ResolutionInd)>),
    /// An indication with an error already reported: how it resolves is
    /// not known, so no rule that needs a resolved or an unresolved
    /// subtype applies.
    Unknown,
}

/// A subtype: a base type with the named subtype its mark denotes, a
/// resolution indication and an unevaluated constraint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subtype {
    pub base: Ty,
    /// The type or subtype declaration the type mark denotes, through
    /// aliases. None for a subtype without a mark, such as the index
    /// subtype of `array (0 to 3) of bit`.
    pub mark: Option<DeclKey>,
    pub resolution: Option<ResolutionInd>,
    pub constraint: Option<ConstraintShape>,
}

impl Subtype {
    pub fn of(base: Ty) -> Self {
        Self {
            base,
            mark: None,
            resolution: None,
            constraint: None,
        }
    }
}

/// The index subtypes of an array type: for an unbounded array the type
/// marks of `t range <>`, for a constrained one the discrete ranges.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Index {
    /// None when the type of a discrete range needs expression typing.
    pub subtype: Option<Subtype>,
    pub unbounded: bool,
}

/// The definition of a declared type. Its lists of literals, units and
/// elements are shared, so a copy costs the same however long they are.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeKind {
    /// The literals in order, and whether every literal is a character
    /// literal.
    Enumeration {
        literals: Arc<[Name]>,
    },
    Integer,
    Floating,
    Physical {
        units: Arc<[Name]>,
    },
    Array {
        indices: Vec<Index>,
        element: Subtype,
        /// A constrained array definition: its first subtype is
        /// constrained.
        constrained: bool,
    },
    Record {
        fields: Arc<[(Name, Subtype)]>,
    },
    Access {
        designated: Subtype,
    },
    File {
        of: Subtype,
        /// The element type mark denotes an unconstrained or partially
        /// constrained array type, so READ returns the length (LRM 5.5.2).
        unbounded: bool,
    },
    Protected,
    /// `type t;`, which with its full declaration declares one type.
    Incomplete {
        /// A full declaration follows in the same region.
        completed: bool,
    },
    Interface,
}

/// A declared type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeDef {
    pub ty: Ty,
    pub kind: TypeKind,
    /// The predefined declaration this is, if any.
    pub lang: Option<super::Lang>,
}

impl TypeDef {
    pub fn class(&self) -> Class {
        self.kind.class()
    }

    /// Whether an enumeration type is a character type with character
    /// literals only.
    pub fn character_literals_only(&self) -> bool {
        matches!(&self.kind, TypeKind::Enumeration { literals }
            if !literals.is_empty() && literals.iter().all(|l| l.as_str().starts_with('\'')))
    }
}

impl TypeKind {
    pub fn class(&self) -> Class {
        match self {
            TypeKind::Enumeration { .. } => Class::Enumeration,
            TypeKind::Integer => Class::Integer,
            TypeKind::Floating => Class::Floating,
            TypeKind::Physical { .. } => Class::Physical,
            TypeKind::Array { .. } => Class::Array,
            TypeKind::Record { .. } => Class::Record,
            TypeKind::Access { .. } => Class::Access,
            TypeKind::File { .. } => Class::File,
            TypeKind::Protected => Class::Protected,
            TypeKind::Incomplete { .. } => Class::Incomplete,
            TypeKind::Interface => Class::Interface,
        }
    }
}

/// One parameter of a subprogram profile.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Param {
    pub name: Option<Name>,
    pub class: ObjectClass,
    pub mode: Mode,
    pub subtype: Subtype,
}

/// The parameter and result types of a subprogram (LRM 4.5.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Profile {
    pub function: bool,
    pub params: Vec<Param>,
    pub result: Option<Subtype>,
}

impl Profile {
    /// The base types of the parameters and of the result: what decides
    /// whether two subprograms are homographs.
    pub fn signature(&self) -> Signature {
        Signature {
            params: self.params.iter().map(|p| p.subtype.base.clone()).collect(),
            result: self.result.as_ref().map(|r| r.base.clone()),
        }
    }
}

/// A parameter and result type profile by base types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Signature {
    pub params: Vec<Ty>,
    pub result: Option<Ty>,
}

/// What an alias denotes (LRM 6.6).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AliasTy {
    /// An object alias, with its subtype.
    Object(Subtype),
    /// An alias of a type or subtype: it denotes that subtype.
    Type { subtype: Subtype, of_subtype: bool },
    /// An alias of a subprogram, enumeration literal or predefined
    /// operation selected by its signature.
    Subprogram { target: Overload, profile: Profile },
    /// An alias of another named entity, such as a package or a label.
    Other,
}

/// One overloadable declaration: an explicit declaration, or the
/// predefined operation number `op` of a type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Overload {
    Decl(DeclKey),
    Implicit(Ty, u32),
}

/// Why a declaration has no type here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Untyped {
    /// A name it depends on did not resolve; resolution reported it.
    Unresolved,
    /// A type mark denotes something other than a type or subtype; the
    /// diagnostic has been reported.
    NotAType,
    /// A type mark is an attribute name or other expression that needs
    /// expression typing.
    Expression,
    /// An object alias of a name that needs expression typing.
    AliasTarget,
    /// The bounds of a range type definition do not tell an integer type
    /// from a floating type without expression typing.
    Bounds,
    /// A subprogram instance whose uninstantiated subprogram has a generic
    /// type without an actual.
    Generic,
    /// The declaration depends on itself through other units.
    Cycle,
    /// The syntax of the declaration is incomplete.
    Missing,
    /// A subtype indication with a constraint that does not fit, reported
    /// (DT0309): it denotes no known subtype.
    Constraint,
}

impl Untyped {
    pub fn word(self) -> &'static str {
        match self {
            Self::Unresolved => "unresolved",
            Self::NotAType => "not-a-type",
            Self::Expression => "needs-expression-typing",
            Self::AliasTarget => "alias-target",
            Self::Bounds => "bounds",
            Self::Generic => "generic",
            Self::Cycle => "cycle",
            Self::Missing => "missing",
            Self::Constraint => "constraint",
        }
    }
}

/// The type of one declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DeclTy {
    /// A type declaration or interface type.
    Type(TypeDef),
    /// A subtype declaration.
    Subtype(Subtype),
    /// Constants, signals, variables, files, interface objects, record
    /// elements, GUARD and generate and loop parameters.
    Object(Subtype),
    Subprogram(Profile),
    /// An enumeration literal of this type.
    Literal(Ty),
    /// A physical unit of this type.
    Unit(Ty),
    Alias(AliasTy),
    /// An attribute declaration with the subtype of its values.
    Attribute(Subtype),
    Untyped(Untyped),
    /// A declaration that has no type: labels, packages, components,
    /// specifications and the like.
    None,
}

impl DeclTy {
    /// The subtype of an object, subtype, attribute or object alias.
    pub fn subtype(&self) -> Option<&Subtype> {
        match self {
            Self::Subtype(s)
            | Self::Object(s)
            | Self::Attribute(s)
            | Self::Alias(AliasTy::Object(s))
            | Self::Alias(AliasTy::Type { subtype: s, .. }) => Some(s),
            _ => None,
        }
    }
}

/// A predefined operation, as declared implicitly after its type (LRM
/// 5.2.6, 5.3.2.4, 5.4.3, 5.5.2, 9.2 and 16.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImplicitOp {
    /// The designator: an operator symbol with its quotes, or a name.
    pub name: Name,
    pub params: Vec<OpParam>,
    pub result: Option<Ty>,
}

impl ImplicitOp {
    pub fn signature(&self) -> Signature {
        Signature {
            params: self.params.iter().map(|p| p.ty.clone()).collect(),
            result: self.result.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OpParam {
    pub name: &'static str,
    pub class: ObjectClass,
    pub mode: Mode,
    pub ty: Ty,
    /// Whether the parameter has a default expression, as the Open_Kind
    /// parameter of FILE_OPEN has (LRM 5.5.2).
    pub default: bool,
}

/// How an overloadable candidate became visible at a place: a fact of
/// name resolution.
pub use crate::resolve::{Candidate, Visibility};
