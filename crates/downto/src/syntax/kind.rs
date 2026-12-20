//! Node kinds of the concrete syntax tree. Token kinds are the lexer's `Kind`.

/// Kinds of interior nodes. Names follow IEEE 1076-2008 productions where one exists.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SyntaxKind {
    // Design files and units (LRM 13, 3, 4).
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
    /// PSL `vunit`, `vprop` or `vmode`, kept as tokens.
    VerificationUnit,
    GenericClause,
    PortClause,
    GenericMapAspect,
    PortMapAspect,
    InterfaceList,
    InterfaceObjectDeclaration,
    InterfaceTypeDeclaration,
    InterfaceSubprogramDeclaration,
    InterfacePackageDeclaration,
    DeclarativePart,
    /// Statements kept as balanced tokens until the statement grammar exists.
    OpaqueStatements,
    /// Block configuration and items of a configuration declaration, kept as tokens.
    OpaqueConfiguration,
    /// A defining occurrence: identifier, character literal or operator symbol.
    DefiningName,
    /// Repeated designator after `end`.
    ClosingName,
    IdentifierList,

    // Declarations and specifications (LRM 4 to 7).
    TypeDeclaration,
    SubtypeDeclaration,
    ConstantDeclaration,
    SignalDeclaration,
    VariableDeclaration,
    FileDeclaration,
    FileOpenInformation,
    AliasDeclaration,
    AttributeDeclaration,
    AttributeSpecification,
    EntitySpecification,
    EntityNameList,
    EntityDesignator,
    ComponentDeclaration,
    GroupTemplateDeclaration,
    EntityClassEntry,
    GroupDeclaration,
    GroupConstituentList,
    DisconnectionSpecification,
    SignalList,
    ConfigurationSpecification,
    ComponentSpecification,
    InstantiationList,
    BindingIndication,
    EntityAspect,
    SubprogramDeclaration,
    SubprogramBody,
    SubprogramSpecification,
    SubprogramHeader,
    ParameterList,
    SubprogramInstantiation,
    Signature,
    /// PSL property, sequence or default clock declaration, kept as tokens.
    PslDeclaration,

    // Type definitions (LRM 5).
    EnumerationTypeDefinition,
    RangeTypeDefinition,
    PhysicalTypeDefinition,
    PrimaryUnitDeclaration,
    SecondaryUnitDeclaration,
    ArrayTypeDefinition,
    IndexSubtypeDefinition,
    RecordTypeDefinition,
    ElementDeclaration,
    AccessTypeDefinition,
    FileTypeDefinition,
    ProtectedTypeDefinition,
    ProtectedTypeBody,

    // Subtype indications and constraints (LRM 6.3, 5.3).
    SubtypeIndication,
    ResolutionIndication,
    ArrayElementResolution,
    RecordResolution,
    RecordElementResolution,
    RangeConstraint,
    IndexConstraint,
    ArrayConstraint,
    RecordConstraint,
    RecordElementConstraint,

    // Names and expressions (LRM 8, 9).
    Literal,
    PhysicalLiteral,
    SimpleName,
    OperatorSymbol,
    SelectedName,
    AttributeName,
    /// `prefix(...)`: a call, index, slice or conversion, undecided until types are known.
    Application,
    AssociationList,
    AssociationElement,
    Formal,
    QualifiedExpr,
    ExternalName,
    ExternalPathname,
    ParenExpr,
    Aggregate,
    ElementAssociation,
    Choices,
    Allocator,
    PrefixExpr,
    BinaryExpr,
    RangeExpr,

    // Recovery.
    /// Tokens that could not be parsed in place.
    Error,
    /// A zero-width marker for an absent construct.
    Missing,
}
