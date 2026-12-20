//! Declarative regions and declarations: the item tree of a design unit and
//! the local declarations of a body share this structure.
//!
//! An item tree is free of byte offsets and expressions. Declarations refer
//! to their syntax through [`FileAstId`]s, which survive edits elsewhere, so
//! an edit inside a body or in trivia yields an equal tree.
use super::StmtId;
use crate::base::Name;
use crate::index::{FileAstId, UnitKind};
use crate::syntax::SyntaxKind;

/// Index of a region in its [`ItemTree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionId(pub u32);

/// Index of a declaration in its [`ItemTree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeclId(pub u32);

/// Regions and declarations in source order. Region 0 is the root: the
/// design unit, or the local declarative part of a body.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ItemTree {
    pub regions: Vec<Region>,
    pub decls: Vec<Decl>,
}

impl ItemTree {
    pub const ROOT: RegionId = RegionId(0);

    pub fn region(&self, id: RegionId) -> &Region {
        &self.regions[id.0 as usize]
    }
    pub fn decl(&self, id: DeclId) -> &Decl {
        &self.decls[id.0 as usize]
    }
    /// The region whose owner is the syntax node `ast`: a process, block,
    /// generate alternative or configuration item, or the region of a
    /// declaration such as a subprogram or package.
    pub fn region_of_ast(&self, ast: FileAstId) -> Option<RegionId> {
        self.regions
            .iter()
            .position(|r| match &r.owner {
                Owner::Process { ast: a }
                | Owner::Block { ast: a }
                | Owner::ForGenerate { ast: a }
                | Owner::Alternative { ast: a, .. }
                | Owner::BlockConfiguration { ast: a, .. }
                | Owner::ComponentConfiguration { ast: a, .. } => *a == ast,
                Owner::Decl(d) => self.decl(*d).src == Src::Ast(ast),
                _ => false,
            })
            .map(|i| RegionId(i as u32))
    }
    /// Declarations whose syntax node is `ast`, in order.
    pub fn decls_of_ast(&self, ast: FileAstId) -> impl Iterator<Item = DeclId> + '_ {
        self.decls
            .iter()
            .enumerate()
            .filter(move |(_, d)| d.src == Src::Ast(ast))
            .map(|(i, _)| DeclId(i as u32))
    }
    /// Child regions of `parent` in creation order.
    pub fn children(&self, parent: RegionId) -> impl Iterator<Item = RegionId> + '_ {
        self.regions
            .iter()
            .enumerate()
            .filter(move |(_, r)| r.parent == Some(parent))
            .map(|(i, _)| RegionId(i as u32))
    }
}

/// One declarative region (LRM 12.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Region {
    /// The enclosing region in the same tree. Region 0 has none: a unit's
    /// enclosing regions are other units, which resolution links, and a
    /// body's root continues the region of its owner (see [`Owner::Body`]).
    pub parent: Option<RegionId>,
    pub owner: Owner,
    /// Declarations, implicit operation markers, interface lists and library
    /// names in declaration order. Ordinals increase along the list and are
    /// shared with [`Region::uses`].
    pub entries: Vec<Entry>,
    pub uses: Vec<UseClause>,
}

/// What a region belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Owner {
    /// The design unit itself: its context clause, interface lists,
    /// statement labels and declarative part.
    Unit(UnitKind),
    /// A generic, port or parameter list of the enclosing region's owner.
    /// Its entries belong to the owner's declarative region; the list is
    /// a region of its own so later stages can tell the lists apart.
    Interface(ListKind),
    /// A package, package body, protected type declaration or body, record
    /// type, component or subprogram declared by this declaration.
    Decl(DeclId),
    /// A process statement. Its declarations and statements are its body.
    Process {
        ast: FileAstId,
    },
    Block {
        ast: FileAstId,
    },
    /// A for generate: the parameter and the generate body.
    ForGenerate {
        ast: FileAstId,
    },
    /// One alternative of an if or case generate, with its alternative label.
    Alternative {
        ast: FileAstId,
        label: Option<Name>,
    },
    /// A block configuration and the block, generate or architecture it
    /// configures, as written.
    BlockConfiguration {
        ast: FileAstId,
        name: Option<Name>,
    },
    /// A component configuration and the labels it configures.
    ComponentConfiguration {
        ast: FileAstId,
        instances: Instances,
    },
    /// The local declarative part of a body. It continues the region of the
    /// process or subprogram that owns the body, found by the same AST id.
    Body,
    /// A for loop: its parameter. Only in bodies.
    Loop {
        stmt: StmtId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListKind {
    Generic,
    Port,
    Parameter,
}

/// A region entry with its ordinal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Entry {
    pub ordinal: u32,
    pub kind: EntryKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntryKind {
    Decl(DeclId),
    /// The predefined operations of the type declared by this declaration,
    /// expanded by the type layer. Directly follows the type declaration.
    ImplicitOps(DeclId),
    /// An interface list: a child region.
    Interface(RegionId),
    /// A logical library name from a library clause.
    Library(Name),
}

/// A use clause or context reference with the names it lists.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UseClause {
    pub ordinal: u32,
    /// A context reference rather than a use clause.
    pub context: bool,
    /// Each selected name, None where it is not well formed.
    pub names: Vec<Option<Vec<Seg>>>,
}

/// A segment of a selected name in a use clause.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Seg {
    /// An identifier, character literal or operator symbol.
    Name(Name),
    All,
}

/// Where a declaration comes from in the syntax tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Src {
    /// The declaration, interface element, element declaration or statement
    /// node; for enumeration literals and physical units, the type
    /// declaration.
    Ast(FileAstId),
    /// A sequential statement of a body: its label or its loop parameter.
    Stmt(StmtId),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Decl {
    /// The designator: an identifier folded per [`Name`], a character
    /// literal verbatim, or an operator symbol in lower case with its quotes.
    /// None for a specification that declares nothing and for a malformed
    /// designator.
    pub name: Option<Name>,
    pub kind: DeclKind,
    pub src: Src,
    /// Position in the region's entry sequence.
    pub ordinal: u32,
    /// Position among the names one node declares: an identifier list, the
    /// literals of an enumeration or the units of a physical type.
    pub sub: u32,
    /// The region this declaration opens, if any.
    pub region: Option<RegionId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DeclKind {
    Type(TypeKind),
    Subtype,
    Constant {
        /// No initial value: a deferred constant.
        deferred: bool,
    },
    Signal(SignalKind),
    Variable {
        shared: bool,
    },
    File,
    /// Whether an alias denotes an object or not is decided by resolution.
    Alias {
        subtype: bool,
        signature: bool,
    },
    Attribute,
    /// The name is the attribute designator; a specification declares nothing.
    AttributeSpec {
        class: Option<EntityClass>,
        entities: Entities,
    },
    Component,
    Subprogram {
        function: bool,
        purity: Option<Purity>,
        form: SubprogramForm,
        /// The specification has a generic list.
        generic: bool,
    },
    Package {
        generic: bool,
    },
    PackageBody,
    PackageInstance,
    InterfaceObject {
        list: ListKind,
        class: ObjectClass,
        mode: Mode,
        bus: bool,
        default: bool,
    },
    InterfaceType,
    InterfaceSubprogram {
        function: bool,
        default: SubprogramDefault,
    },
    InterfacePackage {
        actuals: PackageActuals,
    },
    GroupTemplate,
    Group,
    /// `disconnect`: declares nothing.
    Disconnection,
    /// `for labels : component binding`: declares nothing.
    ConfigurationSpec {
        instances: Instances,
    },
    /// A statement label, implicitly declared at the start of the
    /// declarative part of the innermost enclosing region.
    Label(SyntaxKind),
    EnumLiteral,
    PhysicalUnit {
        primary: bool,
    },
    Field,
    GenerateParameter,
    LoopParameter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeKind {
    Enumeration,
    /// `range ...`: an integer or floating type, decided by its bounds.
    Range,
    Physical,
    Array {
        constrained: bool,
    },
    Record,
    Access,
    File,
    Protected,
    ProtectedBody,
    /// `type t;`
    Incomplete,
    /// A definition the parser could not read.
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalKind {
    Plain,
    Register,
    Bus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Purity {
    Pure,
    Impure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubprogramForm {
    Declaration,
    /// The specification of a body; the body is its own [`super::BodyId`].
    Body,
    Instance,
}

/// The class of an interface object, explicit or implied (LRM 6.5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectClass {
    Constant,
    Signal,
    Variable,
    File,
}

/// The mode of an interface object; `in` when omitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    In,
    Out,
    Inout,
    Buffer,
    Linkage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubprogramDefault {
    None,
    /// `is <>`
    Box,
    /// `is name`
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackageActuals {
    /// `generic map (<>)`
    Box,
    /// `generic map (default)`
    Default,
    /// An explicit generic map.
    Map,
}

/// The entity class of an attribute specification (LRM 7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityClass {
    Entity,
    Architecture,
    Configuration,
    Procedure,
    Function,
    Package,
    Type,
    Subtype,
    Constant,
    Signal,
    Variable,
    Component,
    Label,
    Literal,
    Units,
    Group,
    File,
    Property,
    Sequence,
}

/// The entity name list of an attribute specification.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Entities {
    Others,
    All,
    /// Designators, each with whether a signature follows it.
    List(Vec<(Option<Name>, bool)>),
}

/// The instantiation list of a configuration specification or component
/// configuration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Instances {
    Others,
    All,
    List(Vec<Option<Name>>),
}
