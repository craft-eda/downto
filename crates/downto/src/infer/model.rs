//! The values of expression typing: what each expression of an arena was
//! typed as, which overload or interpretation was chosen, and why an
//! expression was left to a later stage.
//!
//! Every value here is free of byte offsets. Expressions are referred to
//! by their [`ExprId`] in the arena that holds them.
use crate::base::Name;
use crate::hir::{DeclId, EntityClass, ExprId};
use crate::ty::{Overload, Ty};

/// Why an expression was not typed here. Each reason names a later slice
/// of the type stage; none of them is ever the reason for a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Deferral {
    /// The parts of an aggregate of a type typing does not know, or a
    /// subaggregate that is neither an aggregate nor a string literal (LRM
    /// 9.3.3).
    Aggregate,
    /// A predefined attribute this slice does not type, or an attribute
    /// whose prefix it cannot type.
    Attribute,
    /// The actuals of a generic map or port map.
    Association,
    /// A call of a protected type's method.
    Protected,
    /// An external name's object.
    External,
    /// A type or operation that depends on a generic type of an instance
    /// without an actual, as through an interface package with `<>`.
    Generic,
    /// A formal written as a conversion, an indexed name or a slice.
    Formal,
    /// The operand of a conversion or a target whose type the operand
    /// alone does not tell.
    Context,
    /// An expression nested more deeply than the engine follows.
    Depth,
    /// The arena exceeded its budget of candidate checks.
    Budget,
    /// A name of a declaration the type stage left untyped, such as an
    /// object whose subtype is an attribute.
    Untyped,
    /// Interpretations NVC 1.23.1 and GHDL 6.1.0 resolve differently, left
    /// undecided (decision 0016).
    Disputed,
}

impl Deferral {
    pub fn word(self) -> &'static str {
        match self {
            Self::Aggregate => "aggregate",
            Self::Attribute => "attribute",
            Self::Association => "association",
            Self::Protected => "protected",
            Self::External => "external",
            Self::Generic => "generic",
            Self::Formal => "formal",
            Self::Context => "context",
            Self::Depth => "depth",
            Self::Budget => "budget",
            Self::Untyped => "untyped-declaration",
            Self::Disputed => "disputed",
        }
    }
}

/// How an expression was interpreted.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Via {
    /// A literal, an object or a value with no choice to record.
    Value,
    /// A call of this subprogram or predefined operation, an operator, or
    /// this enumeration literal.
    Overload(Overload),
    /// An indexed name.
    Index,
    /// A slice name.
    Slice,
    /// A type conversion.
    Conversion,
    /// A qualified expression.
    Qualified,
    /// The record element of this name.
    Element(Name),
    /// The object an access value designates.
    Dereference,
    /// A predefined or user-defined attribute.
    Attribute(Name),
    /// A discrete range or range attribute of this type.
    Range,
    /// A subaggregate of a multidimensional array aggregate of this type,
    /// or a string literal in its place.
    Subaggregate,
}

/// What typing decided for one expression.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum Fact {
    /// Not an expression typing visits: a type mark, a formal, a name in a
    /// use clause.
    #[default]
    None,
    /// Typed. `ty` is the type the expression has in its context: for a
    /// universal operand implicitly converted (LRM 9.3.6), the target type,
    /// with `universal` the universal type it had.
    Typed(Box<Typed>),
    Deferred(Deferral),
    /// Not typed because of an error reported here or by an earlier stage.
    Error,
}

/// The type of a typed expression and how it was interpreted.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Typed {
    pub ty: Ty,
    pub universal: Option<Ty>,
    pub via: Via,
}

impl Fact {
    pub fn typed(ty: Ty, universal: Option<Ty>, via: Via) -> Self {
        Fact::Typed(Box::new(Typed { ty, universal, via }))
    }
}

/// An offset-free diagnostic of expression typing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    pub code: &'static str,
    pub expr: ExprId,
    pub message: String,
    /// Declarations the diagnostic names as related sites, with their
    /// notes, in order.
    pub related: Vec<(crate::resolve::Def, &'static str)>,
}

/// An offset-free diagnostic of a statement rule, placed at the statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StmtIssue {
    pub code: &'static str,
    pub stmt: crate::hir::StmtId,
    pub message: String,
}

/// The typing of every expression of an arena.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Inferred {
    /// One per expression of the arena.
    pub facts: Vec<Fact>,
    /// Conditions that are not BOOLEAN and are converted by the condition
    /// operator `??` (LRM 9.2.9), with the operator chosen.
    pub conditions: Vec<(ExprId, Overload)>,
    /// Simple names as choices of array aggregates, which name resolution
    /// leaves to typing, with the declaration each denotes.
    pub choices: Vec<(ExprId, crate::resolve::DeclKey)>,
    /// The types of loop and generate parameters of the arena whose
    /// discrete range only expression typing tells.
    pub parameters: Vec<(DeclId, Ty)>,
    /// The types of the index ranges of constrained array type definitions
    /// of the arena that only expression typing tells, by declaration and
    /// dimension.
    pub index_types: Vec<(DeclId, u32, Ty)>,
    pub issues: Vec<Issue>,
    /// Diagnostics of declarations rather than expressions: attribute
    /// specifications, groups and aliases, at the declaration's name.
    pub decl_issues: Vec<DeclIssue>,
    /// Diagnostics of the statement rules that belong to a whole
    /// statement rather than one of its expressions.
    pub stmt_issues: Vec<StmtIssue>,
    /// Diagnostics at a declaration of another arena: a formal of a block
    /// header whose block statement has no map for it.
    pub key_issues: Vec<KeyIssue>,
    /// The places that require a static expression and get one, for the
    /// literal classification of strict mode (decision 0033).
    pub static_needs: Vec<super::strict::StaticNeed>,
    /// The places that require a static or globally static expression and
    /// whose class is not decided, for the literal reading of external
    /// constant names in strict mode (DT0912).
    pub static_unknown: Vec<super::strict::StaticNeed>,
    /// The typing of the expressions within an external name, the indices
    /// of its pathname and the constraint of its subtype indication, by
    /// expression: elaboration evaluates them (LRM 8.7), and they are kept
    /// apart from `facts`, which list the expressions of the arena's
    /// declarations and statements.
    pub external_facts: Vec<(ExprId, Fact)>,
    /// The subprogram each generic subprogram of a package or subprogram
    /// instantiation of the arena denotes: its actual, or for `is <>` the
    /// conforming subprogram visible at the instantiation (LRM 6.5.6.2),
    /// by instantiation and formal.
    pub generic_subprograms: Vec<(
        crate::resolve::Container,
        crate::resolve::DeclKey,
        crate::ty::Overload,
    )>,
    /// The same for the generic maps of the component instantiation and
    /// block statements of the arena: by the name of the instantiated unit,
    /// none for a block statement, whose formals are its own, and formal.
    pub map_subprograms: Vec<(Option<ExprId>, crate::resolve::DeclKey, crate::ty::Overload)>,
    /// The formals of the maps of the arena that an error reports to have no
    /// actual, with the code and message of the error.
    pub missing: Vec<(crate::resolve::DeclKey, &'static str, String)>,
    /// The subprogram each generic subprogram the arena declares with a
    /// default subprogram name denotes by default (LRM 6.5.4).
    pub default_subprograms: Vec<(crate::resolve::DeclKey, crate::ty::Overload)>,
    /// What the attribute specifications of the arena decorate, in the
    /// order of the specifications.
    pub decorations: Vec<Decoration>,
    /// The designators of attribute specifications for which `decorations` has
    /// no entity, with the attribute and the class: an error keeps it from
    /// having the attribute, or typing does not know which it is.
    pub undecorated: Vec<(crate::resolve::DeclKey, EntityClass, Name)>,
}

/// An attribute specification with the named entities it gives the attribute
/// (LRM 7.2), without those an error keeps from having it. An alias stands
/// for what it denotes. Predefined operations are left out: no declaration
/// names them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Decoration {
    pub spec: DeclId,
    pub attribute: crate::resolve::DeclKey,
    pub entities: Vec<crate::resolve::Def>,
}

impl Inferred {
    /// The typing of expression `e`, including one within an external
    /// name.
    pub fn fact(&self, e: ExprId) -> Option<&Fact> {
        match self.facts.get(e.0 as usize) {
            Some(Fact::None) | None if !self.external_facts.is_empty() => self
                .external_facts
                .binary_search_by_key(&e, |x| x.0)
                .ok()
                .map(|i| &self.external_facts[i].1),
            f => f,
        }
    }
}

/// An offset-free diagnostic at a declaration named by its key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyIssue {
    pub code: &'static str,
    pub decl: crate::resolve::DeclKey,
    pub message: String,
}

/// An offset-free diagnostic of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeclIssue {
    pub code: &'static str,
    pub decl: DeclId,
    pub message: String,
}

/// Counts of expression typing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExprMetrics {
    pub typed: usize,
    /// Expressions left to later slices, by reason.
    pub deferred: std::collections::BTreeMap<&'static str, usize>,
    /// Expressions not typed because of a diagnosed error.
    pub errors: usize,
    /// Calls, operators and literals whose overload was chosen.
    pub resolved: usize,
}

impl ExprMetrics {
    pub fn add(&mut self, other: &Self) {
        self.typed += other.typed;
        self.errors += other.errors;
        self.resolved += other.resolved;
        for (k, v) in &other.deferred {
            *self.deferred.entry(k).or_default() += v;
        }
    }

    pub fn deferred_total(&self) -> usize {
        self.deferred.values().sum()
    }

    pub fn count(&mut self, fact: &Fact) {
        match fact {
            Fact::None => {}
            Fact::Typed(t) => {
                self.typed += 1;
                if matches!(t.via, Via::Overload(_)) {
                    self.resolved += 1;
                }
            }
            Fact::Deferred(d) => *self.deferred.entry(d.word()).or_default() += 1,
            Fact::Error => self.errors += 1,
        }
    }
}
