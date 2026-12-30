//! Expressions, the expressions of declarations, and source maps.
//!
//! Expressions live in a flat arena per owner: the declarations of a unit
//! ([`DeclExprs`]) or one body ([`super::Body`]). Children are referenced by
//! [`ExprId`], so trees of any depth drop, compare and hash without
//! recursion. `prefix(...)` stays one [`Expr::Apply`]: whether it is a
//! call, an index, a slice or a conversion is decided by typing.
use super::StmtId;
use super::literal::Literal;
use crate::base::Name;
use crate::syntax::SyntaxKind;
use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExprId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expr {
    /// Absent or unparsable syntax; lowering never fails.
    Missing,
    Literal(Literal),
    /// `10 ns`: the value and the unit name.
    Physical {
        value: Literal,
        unit: ExprId,
    },
    /// A simple name, operator symbol or character literal in a name
    /// position, as a designator (see [`super::Decl::name`]).
    Name(Name),
    Selected {
        prefix: ExprId,
        /// None for `.all` and for a missing suffix (with `all` false).
        suffix: Option<Name>,
        all: bool,
    },
    /// `prefix[signature]'designator`. An attribute argument such as
    /// `a'range(2)` is an [`Expr::Apply`] of this expression.
    Attribute {
        prefix: ExprId,
        signature: Option<Signature>,
        designator: Option<Name>,
    },
    Apply {
        prefix: ExprId,
        args: Vec<Assoc>,
    },
    External {
        class: ExternalClass,
        path: ExternalPath,
        subtype: ExprId,
    },
    /// `mark'(operand)` where the operand is a parenthesized expression or
    /// an aggregate.
    Qualified {
        mark: ExprId,
        operand: ExprId,
    },
    /// `new` with a subtype indication or a qualified expression.
    Allocator(ExprId),
    Aggregate(Vec<ElementAssoc>),
    Paren(ExprId),
    Unary {
        op: UnaryOp,
        operand: ExprId,
    },
    Binary {
        op: BinaryOp,
        lhs: ExprId,
        rhs: ExprId,
    },
    Range {
        left: ExprId,
        direction: Direction,
        right: ExprId,
    },
    Subtype(SubtypeIndication),
}

impl Expr {
    /// Whether this, in the place of a type mark, is an expression and so no
    /// type mark, which is a name (LRM 6.3): a type mark in parentheses, a
    /// literal, an operation. A missing expression is none.
    pub fn is_no_type_mark(&self) -> bool {
        !matches!(
            self,
            Expr::Missing
                | Expr::Name(_)
                | Expr::Selected { .. }
                | Expr::Attribute { .. }
                | Expr::Apply { .. }
                | Expr::Subtype(_)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    To,
    Downto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    /// `??`
    Condition,
    Plus,
    Minus,
    Abs,
    Not,
    And,
    Or,
    Nand,
    Nor,
    Xor,
    Xnor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOp {
    And,
    Or,
    Nand,
    Nor,
    Xor,
    Xnor,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    MatchEq,
    MatchNe,
    MatchLt,
    MatchLe,
    MatchGt,
    MatchGe,
    Sll,
    Srl,
    Sla,
    Sra,
    Rol,
    Ror,
    Add,
    Sub,
    Concat,
    Mul,
    Div,
    Mod,
    Rem,
    Pow,
}

impl UnaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Condition => "??",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Abs => "abs",
            Self::Not => "not",
            Self::And => "and",
            Self::Or => "or",
            Self::Nand => "nand",
            Self::Nor => "nor",
            Self::Xor => "xor",
            Self::Xnor => "xnor",
        }
    }
}

impl BinaryOp {
    pub fn symbol(self) -> &'static str {
        use BinaryOp::*;
        match self {
            And => "and",
            Or => "or",
            Nand => "nand",
            Nor => "nor",
            Xor => "xor",
            Xnor => "xnor",
            Eq => "=",
            Ne => "/=",
            Lt => "<",
            Le => "<=",
            Gt => ">",
            Ge => ">=",
            MatchEq => "?=",
            MatchNe => "?/=",
            MatchLt => "?<",
            MatchLe => "?<=",
            MatchGt => "?>",
            MatchGe => "?>=",
            Sll => "sll",
            Srl => "srl",
            Sla => "sla",
            Sra => "sra",
            Rol => "rol",
            Ror => "ror",
            Add => "+",
            Sub => "-",
            Concat => "&",
            Mul => "*",
            Div => "/",
            Mod => "mod",
            Rem => "rem",
            Pow => "**",
        }
    }
}

/// `[type_mark {, type_mark}] [return type_mark]`
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Signature {
    pub params: Vec<ExprId>,
    pub result: Option<ExprId>,
}

/// One association element. The formal part, if any, is kept as an
/// expression: a name, or a conversion or type conversion applied to one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Assoc {
    pub formal: Option<ExprId>,
    pub actual: Actual,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Actual {
    /// An expression, name, range or subtype indication.
    Expr(ExprId),
    /// `inertial expression`
    Inertial(ExprId),
    Open,
    /// `<>` in an interface package's generic map.
    Box,
    /// `default` in an interface package's generic map.
    Default,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ElementAssoc {
    /// None for a positional association.
    pub choices: Option<Vec<Choice>>,
    pub value: ExprId,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Choice {
    /// An expression, discrete range or element name.
    Expr(ExprId),
    Others,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExternalClass {
    Constant,
    Signal,
    Variable,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExternalPath {
    pub kind: PathKind,
    pub segments: Vec<PathSegment>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathKind {
    /// `@library.package.object`
    Package,
    /// `.root.label.object`
    Absolute,
    /// `^.^.label.object`: the number of `^` steps.
    Relative(u32),
}

/// A pathname element with its generate index, if any.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PathSegment {
    pub name: Option<Name>,
    pub index: Option<ExprId>,
}

/// `[resolution] type_mark [constraint]`
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SubtypeIndication {
    pub resolution: Option<Resolution>,
    pub mark: ExprId,
    pub constraint: Option<Constraint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resolution {
    /// A resolution function name.
    Function(ExprId),
    /// `(resolution)`: of the array elements.
    Element(Box<Resolution>),
    /// `(field resolution, ...)`
    Record(Vec<(Option<Name>, Resolution)>),
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Constraint {
    /// `range r`
    Range(ExprId),
    /// `(r, ...)` or `(open)`, followed by an element constraint.
    Array {
        /// None for `(open)`.
        index: Option<Vec<ExprId>>,
        element: Option<Box<Constraint>>,
    },
    /// `(field constraint, ...)`
    Record(Vec<(Option<Name>, Option<Constraint>)>),
}

/// Expressions of the declarations in a unit's item tree: subtype
/// indications, initial values, defaults, type definitions, attribute values,
/// generic maps of package and subprogram instances and configuration
/// bindings. Indexed in parallel with the item tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct DeclExprs {
    pub exprs: Vec<Expr>,
    /// One entry per declaration of the item tree.
    pub decls: Vec<DeclData>,
    /// One entry per region of the item tree.
    pub regions: Vec<RegionData>,
}

impl DeclExprs {
    pub fn expr(&self, id: ExprId) -> &Expr {
        &self.exprs[id.0 as usize]
    }
}

/// The expressions of one declaration.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum DeclData {
    #[default]
    None,
    /// Constants, signals, variables, interface objects and record fields.
    Object {
        subtype: ExprId,
        init: Option<ExprId>,
    },
    File {
        subtype: ExprId,
        open_kind: Option<ExprId>,
        name: Option<ExprId>,
    },
    Subtype(ExprId),
    Type(TypeDef),
    Alias {
        subtype: Option<ExprId>,
        target: ExprId,
        signature: Option<Signature>,
    },
    /// The type mark of an attribute declaration or of a group's template.
    Mark(ExprId),
    AttributeSpec {
        /// One per entity designator.
        signatures: Vec<Option<Signature>>,
        value: ExprId,
    },
    Subprogram {
        result: Option<ExprId>,
        /// The uninstantiated subprogram of an instance.
        uninstantiated: Option<ExprId>,
        signature: Option<Signature>,
        generic_map: Option<Vec<Assoc>>,
    },
    InterfaceSubprogram {
        result: Option<ExprId>,
        default: Option<ExprId>,
    },
    /// A package with a generic map, a package instance or an interface
    /// package.
    Package {
        uninstantiated: Option<ExprId>,
        generic_map: Option<Vec<Assoc>>,
    },
    Group {
        template: ExprId,
        constituents: Vec<ExprId>,
    },
    Disconnection {
        signals: Signals,
        mark: ExprId,
        after: ExprId,
    },
    ConfigurationSpec {
        component: ExprId,
        binding: Binding,
    },
    /// The discrete range of a for generate or loop parameter.
    Parameter(ExprId),
    /// The value of a secondary physical unit.
    Unit(ExprId),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeDef {
    Enumeration,
    Range(ExprId),
    Physical(ExprId),
    Array {
        indices: Vec<Index>,
        element: ExprId,
    },
    Record,
    Access(ExprId),
    File(ExprId),
    Protected,
    ProtectedBody,
    Incomplete,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Index {
    /// `type_mark range <>`
    Unbounded(ExprId),
    /// A discrete range or subtype.
    Constrained(ExprId),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Signals {
    Others,
    All,
    List(Vec<ExprId>),
}

/// `[use entity_aspect] [generic map] [port map]`
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Binding {
    pub aspect: Option<EntityAspect>,
    pub generic_map: Option<Vec<Assoc>>,
    pub port_map: Option<Vec<Assoc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntityAspect {
    Entity {
        name: ExprId,
        architecture: Option<Name>,
    },
    Configuration(ExprId),
    Open,
}

/// The expressions of one region.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum RegionData {
    #[default]
    None,
    /// A package instance unit: the uninstantiated package and generic map.
    Instance {
        uninstantiated: ExprId,
        generic_map: Option<Vec<Assoc>>,
    },
    /// A package unit with a generic map after its generic clause.
    GenericMap(Vec<Assoc>),
    /// The generate index, range or alternative label of a block
    /// configuration, as written in parentheses.
    BlockConfiguration { index: Option<ExprId> },
    ComponentConfiguration {
        component: ExprId,
        binding: Option<Binding>,
    },
}

/// Diagnostic produced by lowering, with its byte range.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Problem {
    pub code: &'static str,
    pub range: Range<usize>,
    pub message: String,
}

/// Key of a syntax node: start, end and kind. Ordered, unlike `AstPtr`.
pub type NodeKey = (usize, usize, SyntaxKind);

/// Both directions between syntax nodes and HIR ids of one arena, plus the
/// diagnostics of lowering it. Declarations need no entry: their
/// [`super::Src`] locates them through the file's AST id map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceMap {
    /// Node of each expression; None for an expression that stands for an
    /// absent part, which is always [`Expr::Missing`].
    pub exprs: Vec<Option<NodeKey>>,
    pub expr_of: BTreeMap<NodeKey, ExprId>,
    pub stmts: Vec<NodeKey>,
    pub stmt_of: BTreeMap<NodeKey, StmtId>,
    pub problems: Vec<Problem>,
}

impl SourceMap {
    pub fn expr_node(&self, id: ExprId) -> Option<NodeKey> {
        self.exprs.get(id.0 as usize).copied().flatten()
    }
    pub fn stmt_node(&self, id: StmtId) -> Option<NodeKey> {
        self.stmts.get(id.0 as usize).copied()
    }
    pub fn expr(&self, start: usize, end: usize, kind: SyntaxKind) -> Option<ExprId> {
        self.expr_of.get(&(start, end, kind)).copied()
    }
    pub fn stmt(&self, start: usize, end: usize, kind: SyntaxKind) -> Option<StmtId> {
        self.stmt_of.get(&(start, end, kind)).copied()
    }
}

/// Why the groups after a type mark, in a subtype indication written as a
/// name, form no constraint (LRM 5.3.2.1, 5.3.3): the expression at fault
/// and the rule it breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Malformed {
    pub at: ExprId,
    pub why: &'static str,
}

/// The type mark and the constraint of a subtype indication written as a
/// name with parenthesised groups, as an actual of a generic type is
/// parsed: `bit_vector(1 downto 0)`, `t(open)(3 downto 0)`, `r(f(0 to 1))`.
/// Each group is read as the declaration grammar reads it (LRM 5.3.2.1,
/// 5.3.3): a record constraint when its first element is a simple name
/// followed by parenthesised groups, `(open)` for an open index, an index
/// constraint otherwise, each later group the element constraint of the
/// one before. None when `e` has no group; the first group that cannot be
/// a constraint otherwise.
pub fn applied_constraint(
    expr: &dyn Fn(ExprId) -> Expr,
    e: ExprId,
) -> Option<Result<(ExprId, Constraint), Malformed>> {
    let (mark, groups) = match apply_chain(expr, e) {
        Ok(c) => c,
        Err(m) => return Some(Err(m)),
    };
    if groups.is_empty() {
        return None;
    }
    Some(groups_constraint(expr, &groups, 0).map(|c| (mark, c)))
}

/// The prefix of a chain of applications and its argument lists, innermost
/// first.
pub fn apply_groups(expr: &dyn Fn(ExprId) -> Expr, e: ExprId) -> Option<(ExprId, Vec<Vec<Assoc>>)> {
    let (at, groups) = apply_chain(expr, e).ok()?;
    Some((at, groups.into_iter().map(|(_, g)| g).collect()))
}

/// The prefix of a chain of applications and its applications with their
/// argument lists, innermost first.
#[allow(clippy::type_complexity)]
fn apply_chain(
    expr: &dyn Fn(ExprId) -> Expr,
    e: ExprId,
) -> Result<(ExprId, Vec<(ExprId, Vec<Assoc>)>), Malformed> {
    let mut groups = Vec::new();
    let mut at = e;
    while let Expr::Apply { prefix, args } = expr(at) {
        if groups.len() >= 64 {
            return Err(Malformed {
                at: e,
                why: "it nests more than 64 constraints",
            });
        }
        groups.push((at, args));
        at = prefix;
    }
    groups.reverse();
    Ok((at, groups))
}

/// The operand of a call with the arguments `args` that can convert it: the one
/// actual, for the whole parameter by its position or by its simple name (LRM
/// 6.5.7.1). `is_name` tells simple names.
pub fn only_operand(args: &[Assoc], is_name: impl FnOnce(ExprId) -> bool) -> Option<ExprId> {
    match args {
        [
            Assoc {
                formal,
                actual: Actual::Expr(x),
            },
        ] if formal.is_none_or(is_name) => Some(*x),
        _ => None,
    }
}

/// The simple name and the groups of `e` when it has the form of a record
/// element constraint, `f(0 to 1)` or `f(open)(3 downto 0)`: an argument
/// list of such elements, first, is read as a record constraint, as the
/// declaration grammar reads one (LRM 5.3.3).
pub fn record_element(
    expr: &dyn Fn(ExprId) -> Expr,
    e: ExprId,
) -> Option<(ExprId, Vec<Vec<Assoc>>)> {
    match apply_groups(expr, e) {
        Some((p, g)) if !g.is_empty() && matches!(expr(p), Expr::Name(_)) => Some((p, g)),
        _ => None,
    }
}

/// Whether the argument list `group` of a subtype indication written as a
/// name is a record constraint: its first element is a record element
/// constraint.
pub fn is_record_group(expr: &dyn Fn(ExprId) -> Expr, group: &[Assoc]) -> bool {
    matches!(
        group.first(),
        Some(Assoc { formal: None, actual: Actual::Expr(x) }) if record_element(expr, *x).is_some()
    )
}

fn groups_constraint(
    expr: &dyn Fn(ExprId) -> Expr,
    groups: &[(ExprId, Vec<Assoc>)],
    depth: u32,
) -> Result<Constraint, Malformed> {
    let Some(((app, first), rest)) = groups.split_first() else {
        unreachable!("a constraint is read from at least one group");
    };
    let app = *app;
    if depth > 64 {
        return Err(Malformed {
            at: app,
            why: "it nests more than 64 constraints",
        });
    }
    // The expression an association is reported at: its formal, its
    // actual, or the application for `open`.
    let at = |a: &Assoc| match (a.formal, &a.actual) {
        (Some(f), _) => f,
        (None, Actual::Expr(x) | Actual::Inertial(x)) => *x,
        _ => app,
    };
    if is_record_group(expr, first) {
        // A record constraint takes no element constraint after it.
        if let Some((next, _)) = rest.first() {
            return Err(Malformed {
                at: *next,
                why: "a record constraint takes no constraint after it",
            });
        }
        let mut list = Vec::new();
        for a in first {
            let not_element = Malformed {
                at: at(a),
                why: "each element of a record constraint is a record element name with its constraint",
            };
            let Assoc {
                formal: None,
                actual: Actual::Expr(x),
            } = a
            else {
                return Err(not_element);
            };
            let Ok((p, g)) = apply_chain(expr, *x) else {
                return Err(not_element);
            };
            let Expr::Name(n) = expr(p) else {
                return Err(not_element);
            };
            if g.is_empty() {
                return Err(not_element);
            }
            list.push((Some(n), Some(groups_constraint(expr, &g, depth + 1)?)));
        }
        return Ok(Constraint::Record(list));
    }
    let index = match first.as_slice() {
        [
            Assoc {
                formal: None,
                actual: Actual::Open,
            },
        ] => None,
        _ => {
            let mut list = Vec::new();
            for a in first {
                match a {
                    Assoc {
                        formal: None,
                        actual: Actual::Expr(x),
                    } => list.push(*x),
                    Assoc {
                        formal: Some(f), ..
                    } => {
                        return Err(Malformed {
                            at: *f,
                            why: "an index constraint names no formal",
                        });
                    }
                    Assoc {
                        actual: Actual::Open,
                        ..
                    } => {
                        return Err(Malformed {
                            at: app,
                            why: "open stands alone in its index constraint",
                        });
                    }
                    a => {
                        return Err(Malformed {
                            at: at(a),
                            why: "each element of an index constraint is a discrete range",
                        });
                    }
                }
            }
            Some(list)
        }
    };
    let element = if rest.is_empty() {
        None
    } else {
        Some(Box::new(groups_constraint(expr, rest, depth + 1)?))
    };
    Ok(Constraint::Array { index, element })
}

/// The expressions of the trees rooted at `roots`, subtype indications and
/// their constraints included. Each expression is visited once, so the work
/// is linear in the size of the trees.
pub fn expr_trees(
    expr: impl Fn(ExprId) -> Expr,
    roots: Vec<ExprId>,
) -> crate::base::FastSet<ExprId> {
    let mut seen = crate::base::FastSet::default();
    let mut stack = roots;
    let mut constraints: Vec<Constraint> = Vec::new();
    while let Some(e) = stack.pop() {
        if !seen.insert(e) {
            continue;
        }
        match expr(e) {
            Expr::Subtype(si) => {
                stack.push(si.mark);
                constraints.extend(si.constraint);
            }
            Expr::Apply { prefix, args } => {
                stack.push(prefix);
                for a in args.iter() {
                    stack.extend(a.formal);
                    if let Actual::Expr(v) | Actual::Inertial(v) = a.actual {
                        stack.push(v);
                    }
                }
            }
            ref other => expr_children(other, &mut stack),
        }
        while let Some(c) = constraints.pop() {
            match c {
                Constraint::Range(r) => stack.push(r),
                Constraint::Array { index, element } => {
                    stack.extend(index.into_iter().flatten());
                    constraints.extend(element.map(|b| *b));
                }
                Constraint::Record(list) => {
                    constraints.extend(list.into_iter().filter_map(|(_, c)| c));
                }
            }
        }
    }
    seen
}

/// The direct children of an expression, in reverse source order.
pub fn expr_children(e: &Expr, out: &mut Vec<ExprId>) {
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
                    if let Choice::Expr(x) = c {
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
