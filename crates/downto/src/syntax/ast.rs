//! Typed views over syntax nodes. Each wrapper checks the node kind once and
//! exposes children by role. Accessors return None for absent or malformed parts.
use super::{SyntaxKind, SyntaxNode, SyntaxToken};
use crate::Kind;

pub trait AstNode: Sized + 'static {
    fn can_cast(kind: SyntaxKind) -> bool;
    fn cast(node: SyntaxNode) -> Option<Self>;
    fn syntax(&self) -> &SyntaxNode;
}

macro_rules! ast_nodes {
    ($($name:ident),* $(,)?) => {$(
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(SyntaxNode);
        impl AstNode for $name {
            fn can_cast(kind: SyntaxKind) -> bool {
                kind == SyntaxKind::$name
            }
            fn cast(node: SyntaxNode) -> Option<Self> {
                Self::can_cast(node.kind()).then(|| Self(node))
            }
            fn syntax(&self) -> &SyntaxNode {
                &self.0
            }
        }
    )*};
}

ast_nodes!(
    SourceFile,
    DesignUnit,
    LibraryClause,
    UseClause,
    ContextReference,
    ContextDeclaration,
    EntityDeclaration,
    ArchitectureBody,
    PackageDeclaration,
    PackageBody,
    PackageInstantiation,
    ConfigurationDeclaration,
    VerificationUnit,
    GenericClause,
    PortClause,
    InterfaceList,
    InterfaceObjectDeclaration,
    DeclarativePart,
    DefiningName,
    ClosingName,
    IdentifierList,
    TypeDeclaration,
    SubtypeDeclaration,
    ConstantDeclaration,
    SignalDeclaration,
    VariableDeclaration,
    SubprogramDeclaration,
    SubprogramBody,
    SubprogramSpecification,
    ParameterList,
    RangeTypeDefinition,
    ArrayTypeDefinition,
    IndexConstraint,
    SubtypeIndication,
    RangeConstraint,
    Literal,
    SimpleName,
    SelectedName,
    AttributeName,
    Application,
    AssociationList,
    AssociationElement,
    ParenExpr,
    PrefixExpr,
    BinaryExpr,
    RangeExpr,
);

fn child<N: AstNode>(node: &SyntaxNode) -> Option<N> {
    node.children().find_map(N::cast)
}
fn children<N: AstNode>(node: &SyntaxNode) -> impl Iterator<Item = N> + '_ {
    node.children().filter_map(N::cast)
}
fn token(node: &SyntaxNode, kind: Kind) -> Option<SyntaxToken> {
    node.child_tokens()
        .find(|t| t.kind() == kind && !t.is_missing())
}
/// First significant, present token among the direct children.
fn first_token(node: &SyntaxNode) -> Option<SyntaxToken> {
    node.child_tokens()
        .find(|t| !t.kind().is_trivia() && !t.is_missing())
}

impl SourceFile {
    pub fn design_units(&self) -> impl Iterator<Item = DesignUnit> + '_ {
        children(&self.0)
    }
}

/// A library unit of any kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryUnit {
    Entity(EntityDeclaration),
    Architecture(ArchitectureBody),
    Package(PackageDeclaration),
    PackageBody(PackageBody),
    PackageInstantiation(PackageInstantiation),
    Configuration(ConfigurationDeclaration),
    Context(ContextDeclaration),
    VerificationUnit(VerificationUnit),
}

impl LibraryUnit {
    pub fn cast(node: SyntaxNode) -> Option<Self> {
        Some(match node.kind() {
            SyntaxKind::EntityDeclaration => Self::Entity(EntityDeclaration(node)),
            SyntaxKind::ArchitectureBody => Self::Architecture(ArchitectureBody(node)),
            SyntaxKind::PackageDeclaration => Self::Package(PackageDeclaration(node)),
            SyntaxKind::PackageBody => Self::PackageBody(PackageBody(node)),
            SyntaxKind::PackageInstantiation => {
                Self::PackageInstantiation(PackageInstantiation(node))
            }
            SyntaxKind::ConfigurationDeclaration => {
                Self::Configuration(ConfigurationDeclaration(node))
            }
            SyntaxKind::ContextDeclaration => Self::Context(ContextDeclaration(node)),
            SyntaxKind::VerificationUnit => Self::VerificationUnit(VerificationUnit(node)),
            _ => return None,
        })
    }
    pub fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::Entity(n) => n.syntax(),
            Self::Architecture(n) => n.syntax(),
            Self::Package(n) => n.syntax(),
            Self::PackageBody(n) => n.syntax(),
            Self::PackageInstantiation(n) => n.syntax(),
            Self::Configuration(n) => n.syntax(),
            Self::Context(n) => n.syntax(),
            Self::VerificationUnit(n) => n.syntax(),
        }
    }
    /// The defining designator, when well formed.
    pub fn name(&self) -> Option<SyntaxToken> {
        child::<DefiningName>(self.syntax())?.token()
    }
    /// The name after `of` for architectures and configurations, or after
    /// `new` for package instantiations.
    pub fn target(&self) -> Option<SyntaxNode> {
        match self {
            Self::Architecture(_) | Self::Configuration(_) | Self::PackageInstantiation(_) => self
                .syntax()
                .children()
                .find(|n| matches!(n.kind(), SyntaxKind::SimpleName | SyntaxKind::SelectedName)),
            _ => None,
        }
    }
    pub fn declarative_part(&self) -> Option<DeclarativePart> {
        child(self.syntax())
    }
    /// Whether the unit reached its closing semicolon.
    pub fn is_terminated(&self) -> bool {
        self.syntax()
            .child_tokens()
            .filter(|t| !t.kind().is_trivia())
            .last()
            .is_some_and(|t| t.kind() == Kind::Semicolon && !t.is_missing())
    }
}

impl DesignUnit {
    pub fn context_items(&self) -> impl Iterator<Item = SyntaxNode> + '_ {
        self.0.children().filter(|n| {
            matches!(
                n.kind(),
                SyntaxKind::LibraryClause | SyntaxKind::UseClause | SyntaxKind::ContextReference
            )
        })
    }
    pub fn library_unit(&self) -> Option<LibraryUnit> {
        self.0.children().find_map(LibraryUnit::cast)
    }
}

impl LibraryClause {
    pub fn names(&self) -> impl Iterator<Item = SimpleName> + '_ {
        children(&self.0)
    }
}

impl UseClause {
    /// The selected names, in order.
    pub fn names(&self) -> impl Iterator<Item = SyntaxNode> + '_ {
        self.0
            .children()
            .filter(|n| n.kind() != SyntaxKind::Missing)
    }
}

impl DefiningName {
    /// The identifier, character literal or operator symbol, if not erroneous.
    pub fn token(&self) -> Option<SyntaxToken> {
        first_token(&self.0)
    }
}

impl SimpleName {
    pub fn token(&self) -> Option<SyntaxToken> {
        first_token(&self.0)
    }
}

impl SelectedName {
    pub fn prefix(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
    /// The suffix token after the dot: identifier, literal, operator symbol or `all`.
    pub fn suffix(&self) -> Option<SyntaxToken> {
        let mut after_dot = false;
        for t in self.0.child_tokens() {
            if t.kind() == Kind::Dot {
                after_dot = true;
            } else if after_dot && !t.kind().is_trivia() {
                return (!t.is_missing()).then_some(t);
            }
        }
        None
    }
}

impl AttributeName {
    pub fn prefix(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
    pub fn designator(&self) -> Option<SyntaxToken> {
        let mut after_tick = false;
        for t in self.0.child_tokens() {
            if t.kind() == Kind::Tick {
                after_tick = true;
            } else if after_tick && !t.kind().is_trivia() {
                return (!t.is_missing()).then_some(t);
            }
        }
        None
    }
}

impl Application {
    pub fn prefix(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
    pub fn arguments(&self) -> Option<AssociationList> {
        child(&self.0)
    }
}

impl AssociationList {
    pub fn elements(&self) -> impl Iterator<Item = AssociationElement> + '_ {
        children(&self.0)
    }
}

impl AssociationElement {
    pub fn formal(&self) -> Option<SyntaxNode> {
        self.0.first_child_of(SyntaxKind::Formal)
    }
    /// The actual expression, range or subtype indication, unless `open` or a box.
    pub fn actual(&self) -> Option<SyntaxNode> {
        self.0.children().find(|n| n.kind() != SyntaxKind::Formal)
    }
    pub fn is_open(&self) -> bool {
        token(&self.0, Kind::Open).is_some()
    }
}

impl ParenExpr {
    pub fn expr(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
}

impl PrefixExpr {
    pub fn op(&self) -> Option<SyntaxToken> {
        first_token(&self.0)
    }
    pub fn operand(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
}

impl BinaryExpr {
    pub fn lhs(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
    pub fn op(&self) -> Option<SyntaxToken> {
        first_token(&self.0)
    }
    pub fn rhs(&self) -> Option<SyntaxNode> {
        self.0.children().nth(1)
    }
}

impl RangeExpr {
    pub fn left(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
    /// `to` or `downto`.
    pub fn direction(&self) -> Option<SyntaxToken> {
        first_token(&self.0)
    }
    pub fn right(&self) -> Option<SyntaxNode> {
        self.0.children().nth(1)
    }
}

impl Literal {
    pub fn token(&self) -> Option<SyntaxToken> {
        first_token(&self.0)
    }
}

impl DeclarativePart {
    pub fn declarations(&self) -> impl Iterator<Item = SyntaxNode> + '_ {
        self.0.children()
    }
}

impl IdentifierList {
    pub fn names(&self) -> impl Iterator<Item = DefiningName> + '_ {
        children(&self.0)
    }
}

impl ConstantDeclaration {
    pub fn names(&self) -> Option<IdentifierList> {
        child(&self.0)
    }
    pub fn subtype(&self) -> Option<SubtypeIndication> {
        child(&self.0)
    }
    /// The expression after `:=`.
    pub fn initializer(&self) -> Option<SyntaxNode> {
        let mut seen = false;
        for e in self.0.children_with_tokens() {
            match e {
                super::SyntaxElement::Token(t) if t.kind() == Kind::Assign => seen = true,
                super::SyntaxElement::Node(n) if seen => return Some(n),
                _ => {}
            }
        }
        None
    }
}

impl SubtypeIndication {
    /// The type mark: the last name before any constraint.
    pub fn type_mark(&self) -> Option<SyntaxNode> {
        self.0.children().find(|n| {
            matches!(
                n.kind(),
                SyntaxKind::SimpleName | SyntaxKind::SelectedName | SyntaxKind::AttributeName
            )
        })
    }
    pub fn resolution(&self) -> Option<SyntaxNode> {
        self.0.first_child_of(SyntaxKind::ResolutionIndication)
    }
    pub fn constraint(&self) -> Option<SyntaxNode> {
        self.0.children().find(|n| {
            matches!(
                n.kind(),
                SyntaxKind::RangeConstraint
                    | SyntaxKind::IndexConstraint
                    | SyntaxKind::ArrayConstraint
                    | SyntaxKind::RecordConstraint
            )
        })
    }
}

impl RangeConstraint {
    pub fn range(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
}

impl IndexConstraint {
    pub fn ranges(&self) -> impl Iterator<Item = SyntaxNode> + '_ {
        self.0.children()
    }
}

impl TypeDeclaration {
    pub fn name(&self) -> Option<DefiningName> {
        child(&self.0)
    }
    pub fn definition(&self) -> Option<SyntaxNode> {
        self.0
            .children()
            .find(|n| n.kind() != SyntaxKind::DefiningName)
    }
}

impl RangeTypeDefinition {
    pub fn range(&self) -> Option<SyntaxNode> {
        self.0.children().next()
    }
}

impl ArrayTypeDefinition {
    pub fn index_constraint(&self) -> Option<IndexConstraint> {
        child(&self.0)
    }
    pub fn element(&self) -> Option<SubtypeIndication> {
        child(&self.0)
    }
}

impl SubtypeDeclaration {
    pub fn name(&self) -> Option<DefiningName> {
        child(&self.0)
    }
    pub fn subtype(&self) -> Option<SubtypeIndication> {
        child(&self.0)
    }
}

impl SubprogramDeclaration {
    pub fn specification(&self) -> Option<SubprogramSpecification> {
        child(&self.0)
    }
}

impl SubprogramSpecification {
    pub fn name(&self) -> Option<DefiningName> {
        child(&self.0)
    }
    pub fn is_function(&self) -> bool {
        token(&self.0, Kind::Function).is_some()
    }
    pub fn is_impure(&self) -> bool {
        token(&self.0, Kind::Impure).is_some()
    }
    pub fn has_header(&self) -> bool {
        self.0
            .first_child_of(SyntaxKind::SubprogramHeader)
            .is_some()
    }
    pub fn parameters(&self) -> Option<ParameterList> {
        child(&self.0)
    }
    /// The type mark after `return`.
    pub fn return_type(&self) -> Option<SyntaxNode> {
        let mut seen = false;
        for e in self.0.children_with_tokens() {
            match e {
                super::SyntaxElement::Token(t) if t.kind() == Kind::Return => seen = true,
                super::SyntaxElement::Node(n) if seen => return Some(n),
                _ => {}
            }
        }
        None
    }
}

impl ParameterList {
    pub fn interfaces(&self) -> impl Iterator<Item = SyntaxNode> + '_ {
        self.0
            .first_child_of(SyntaxKind::InterfaceList)
            .into_iter()
            .flat_map(|l| l.children().collect::<Vec<_>>())
    }
}

impl InterfaceObjectDeclaration {
    pub fn names(&self) -> Option<IdentifierList> {
        child(&self.0)
    }
    /// Explicit class keyword: constant, signal, variable or file.
    pub fn class(&self) -> Option<Kind> {
        first_token(&self.0).map(|t| t.kind()).filter(|k| {
            matches!(
                k,
                Kind::Constant | Kind::Signal | Kind::Variable | Kind::File
            )
        })
    }
    pub fn mode(&self) -> Option<Kind> {
        self.0.child_tokens().map(|t| t.kind()).find(|k| {
            matches!(
                k,
                Kind::In | Kind::Out | Kind::Inout | Kind::Buffer | Kind::Linkage
            )
        })
    }
    pub fn subtype(&self) -> Option<SubtypeIndication> {
        child(&self.0)
    }
    pub fn has_default(&self) -> bool {
        token(&self.0, Kind::Assign).is_some()
    }
}
