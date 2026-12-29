//! Declarative regions and declarations: the item tree of a design unit and
//! the local declarations of a body share this structure.
//!
//! An item tree is free of byte offsets and expressions. Declarations refer
//! to their syntax through [`FileAstId`]s, which survive edits elsewhere, so
//! an edit inside a body or in trivia yields an equal tree.
use super::StmtId;
use crate::base::Name;
use crate::index::{FileAstId, UnitKind};
use std::collections::{BTreeMap, BTreeSet};

/// Index of a region in its [`ItemTree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionId(pub u32);

/// Index of a declaration in its [`ItemTree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeclId(pub u32);

/// Regions and declarations in source order. Region 0 is the root: the
/// design unit, or the local declarative part of a body.
///
/// Lookups by AST id and child lists use an index that lowering builds once
/// with [`ItemTree::build_index`]; a tree built by hand falls back to scans.
///
/// It is not `Clone`: who asks for the tree of each declaration in turn would
/// take work quadratic in their number. [`crate::resolve::arena_tree`] shares
/// it.
#[derive(Debug, Default, PartialEq, Eq, Hash)]
pub struct ItemTree {
    pub regions: Vec<Region>,
    pub decls: Vec<Decl>,
    /// The unit this unit extends or instantiates, as written: the entity of
    /// an architecture or configuration, the package of a package body, the
    /// uninstantiated package of a package instantiation. None for other
    /// units and for a body's local declarations.
    pub target: Option<Target>,
    index: TreeIndex,
    facts: Facts,
}

/// Facts about regions that their [`Owner`] does not carry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
struct Facts {
    /// The generate statement of each generate alternative region.
    alternatives: BTreeMap<RegionId, Alternative>,
    /// Regions whose owner's header has a generic map aspect.
    mapped: BTreeSet<RegionId>,
}

/// The if or case generate statement that a generate alternative region
/// ([`Owner::Alternative`]) belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Alternative {
    /// The generate statement; its label is a [`DeclKind::Label`] with this
    /// [`Src::Ast`].
    pub statement: FileAstId,
    /// The generate statement's label.
    pub label: Option<Name>,
    pub kind: GenerateKind,
    /// The position of the alternative in the statement, from 0.
    pub position: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenerateKind {
    If,
    Case,
}

/// The type mark of a subtype indication, as written. Constraints and
/// resolution indications are not part of it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mark {
    /// The simple or selected name; None for any other mark, such as an
    /// attribute name, or a malformed one.
    pub path: Option<Vec<Seg>>,
}

/// Lookup tables derived from the regions and declarations.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
struct TreeIndex {
    built: bool,
    region_of_ast: BTreeMap<FileAstId, RegionId>,
    decls_of_ast: BTreeMap<FileAstId, Vec<DeclId>>,
    children: Vec<Vec<RegionId>>,
    /// The region whose entries contain each declaration.
    decl_region: Vec<RegionId>,
    /// For the first declaration of an identifier list, its length.
    list_len: Vec<u32>,
    /// For an interface list region, the ordinal of its entry in the parent.
    interface_ordinal: Vec<Option<u32>>,
}

impl ItemTree {
    pub const ROOT: RegionId = RegionId(0);

    /// The generate statement of a generate alternative region.
    pub fn alternative(&self, region: RegionId) -> Option<&Alternative> {
        self.facts.alternatives.get(&region)
    }

    /// Whether the header of the region's owner has a generic map aspect:
    /// the root of a package unit, or the region of a package or subprogram
    /// declaration (LRM 4.2.1, 4.7).
    pub fn has_generic_map(&self, region: RegionId) -> bool {
        self.facts.mapped.contains(&region)
    }

    pub(super) fn set_alternative(&mut self, region: RegionId, alternative: Alternative) {
        self.facts.alternatives.insert(region, alternative);
    }

    pub(super) fn set_generic_map(&mut self, region: RegionId) {
        self.facts.mapped.insert(region);
    }

    /// The parameters of a subprogram or interface subprogram, in order:
    /// the interface objects of its parameter list. With their
    /// [`Decl::name`], class, mode and [`Decl::mark`], and the subprogram's
    /// own [`Decl::mark`] for a function's result, they form its profile.
    pub fn parameters(&self, decl: DeclId) -> Vec<DeclId> {
        self.interface_decls(decl, ListKind::Parameter)
    }

    /// The declarations of the interface lists of kind `list` in the
    /// region of `decl`, in order.
    pub fn interface_decls(&self, decl: DeclId, list: ListKind) -> Vec<DeclId> {
        let Some(region) = self.decl(decl).region else {
            return Vec::new();
        };
        self.region(region)
            .entries
            .iter()
            .filter_map(|e| match e.kind {
                EntryKind::Interface(r) if self.region(r).owner == Owner::Interface(list) => {
                    Some(r)
                }
                _ => None,
            })
            .flat_map(|r| self.region(r).entries.iter())
            .filter_map(|e| match e.kind {
                EntryKind::Decl(d) => Some(d),
                _ => None,
            })
            .collect()
    }

    pub fn region(&self, id: RegionId) -> &Region {
        &self.regions[id.0 as usize]
    }
    pub fn decl(&self, id: DeclId) -> &Decl {
        &self.decls[id.0 as usize]
    }

    /// The AST id that owns `region`, if any.
    fn owner_ast(&self, region: &Region) -> Option<FileAstId> {
        match &region.owner {
            Owner::Process { ast: a }
            | Owner::Block { ast: a }
            | Owner::ForGenerate { ast: a }
            | Owner::Alternative { ast: a, .. }
            | Owner::BlockConfiguration { ast: a, .. }
            | Owner::ComponentConfiguration { ast: a, .. } => Some(*a),
            Owner::Decl(d) => match self.decl(*d).src {
                Src::Ast(a) => Some(a),
                _ => None,
            },
            _ => None,
        }
    }

    /// Build the lookup index; lowering calls this once the tree is complete.
    pub fn build_index(&mut self) {
        let mut index = TreeIndex {
            built: true,
            children: vec![Vec::new(); self.regions.len()],
            interface_ordinal: vec![None; self.regions.len()],
            decl_region: vec![Self::ROOT; self.decls.len()],
            list_len: vec![1; self.decls.len()],
            ..TreeIndex::default()
        };
        for (i, region) in self.regions.iter().enumerate() {
            let id = RegionId(i as u32);
            if let Some(ast) = self.owner_ast(region) {
                index.region_of_ast.entry(ast).or_insert(id);
            }
            if let Some(parent) = region.parent {
                index.children[parent.0 as usize].push(id);
            }
            for entry in &region.entries {
                match entry.kind {
                    EntryKind::Interface(r) => {
                        index.interface_ordinal[r.0 as usize] = Some(entry.ordinal);
                    }
                    EntryKind::Decl(d) => index.decl_region[d.0 as usize] = id,
                    _ => {}
                }
            }
        }
        for i in (1..self.decls.len()).rev() {
            if self.continues(i as u32) {
                index.list_len[i - 1] = index.list_len[i] + 1;
            }
        }
        for (i, decl) in self.decls.iter().enumerate() {
            if let Src::Ast(ast) = decl.src {
                index
                    .decls_of_ast
                    .entry(ast)
                    .or_default()
                    .push(DeclId(i as u32));
            }
        }
        self.index = index;
    }

    /// The region whose owner is the syntax node `ast`: a labelled process,
    /// a block, generate alternative or configuration item, or the region of
    /// a declaration such as a subprogram or package.
    pub fn region_of_ast(&self, ast: FileAstId) -> Option<RegionId> {
        if self.index.built {
            return self.index.region_of_ast.get(&ast).copied();
        }
        self.regions
            .iter()
            .position(|r| self.owner_ast(r) == Some(ast))
            .map(|i| RegionId(i as u32))
    }

    /// Declarations whose syntax node is `ast`, in order.
    pub fn decls_of_ast(&self, ast: FileAstId) -> impl Iterator<Item = DeclId> + '_ {
        let indexed = self
            .index
            .built
            .then(|| self.index.decls_of_ast.get(&ast))
            .flatten();
        let scanned = (!self.index.built).then(|| {
            self.decls
                .iter()
                .enumerate()
                .filter(move |(_, d)| d.src == Src::Ast(ast))
                .map(|(i, _)| DeclId(i as u32))
        });
        indexed
            .into_iter()
            .flatten()
            .copied()
            .chain(scanned.into_iter().flatten())
    }

    /// Child regions of `parent` in creation order.
    pub fn children(&self, parent: RegionId) -> impl Iterator<Item = RegionId> + '_ {
        let indexed = self
            .index
            .built
            .then(|| self.index.children.get(parent.0 as usize))
            .flatten();
        let scanned = (!self.index.built).then(|| {
            self.regions
                .iter()
                .enumerate()
                .filter(move |(_, r)| r.parent == Some(parent))
                .map(|(i, _)| RegionId(i as u32))
        });
        indexed
            .into_iter()
            .flatten()
            .copied()
            .chain(scanned.into_iter().flatten())
    }

    /// The region whose entries contain `decl`.
    pub fn region_of_decl(&self, decl: DeclId) -> RegionId {
        if self.index.built {
            return self.index.decl_region[decl.0 as usize];
        }
        self.regions
            .iter()
            .position(|r| r.entries.iter().any(|e| e.kind == EntryKind::Decl(decl)))
            .map_or(Self::ROOT, |i| RegionId(i as u32))
    }

    /// For a generic, port or parameter list, the ordinal of its
    /// [`EntryKind::Interface`] entry in the enclosing region: name lookup
    /// enters the list at that point of the enclosing region, so earlier
    /// entries of the list are visible to later ones and to everything after
    /// the entry. None for other regions.
    pub fn interface_ordinal(&self, region: RegionId) -> Option<u32> {
        if self.index.built {
            return self
                .index
                .interface_ordinal
                .get(region.0 as usize)
                .copied()
                .flatten();
        }
        let parent = self.region(region).parent?;
        self.region(parent)
            .entries
            .iter()
            .find_map(|e| match e.kind {
                EntryKind::Interface(r) if r == region => Some(e.ordinal),
                _ => None,
            })
    }

    /// The ordinal of the first name of the identifier list that declares
    /// `decl`; its own ordinal for any other declaration.
    ///
    /// A declaration of several names (`variable a, b : t := e;`) is
    /// equivalent to a sequence of single-name declarations, one per name in
    /// order (LRM 2008 6.4.2.1, 6.5.2), each with its own copy of the shared
    /// subtype indication and initial value. Resolve copy `k` at the ordinal
    /// of name `k` ([`Decl::ordinal`]): names `1..k` of the list are visible
    /// in it, name `k` is being declared, so a reference to it is an error
    /// rather than a reference to an outer homograph, and later names are not
    /// yet declared. Since every copy declares one of the names, a reference
    /// to any name of the list in the shared expressions is an error for the
    /// copy that declares it. [`ItemTree::list`] gives each name's position.
    pub fn list_ordinal(&self, decl: DeclId) -> u32 {
        let d = self.decl(decl);
        match d.kind {
            DeclKind::Constant { .. }
            | DeclKind::Signal(_)
            | DeclKind::Variable { .. }
            | DeclKind::File
            | DeclKind::InterfaceObject { .. }
            | DeclKind::Field => d.ordinal - d.sub,
            _ => d.ordinal,
        }
    }

    /// The identifier list that declares `decl`: its first declaration, the
    /// position of `decl` in it from 0 and the number of names. A
    /// declaration of one name, or of a kind without identifier lists, is a
    /// list of one. The names of a list are consecutive declarations.
    pub fn list(&self, decl: DeclId) -> IdentifierList {
        let d = self.decl(decl);
        let single = IdentifierList {
            first: decl,
            position: 0,
            len: 1,
        };
        if !matches!(
            d.kind,
            DeclKind::Constant { .. }
                | DeclKind::Signal(_)
                | DeclKind::Variable { .. }
                | DeclKind::File
                | DeclKind::InterfaceObject { .. }
                | DeclKind::Field
        ) {
            return single;
        }
        let first = DeclId(decl.0 - d.sub);
        let len = match self.index.list_len.get(first.0 as usize) {
            Some(&n) if self.index.built => n,
            _ => {
                let mut n = 1;
                while self.continues(first.0 + n) {
                    n += 1;
                }
                n
            }
        };
        IdentifierList {
            first,
            position: d.sub,
            len,
        }
    }

    /// Whether declaration `i` continues the identifier list before it.
    fn continues(&self, i: u32) -> bool {
        let (Some(d), Some(prev)) = (
            self.decls.get(i as usize),
            i.checked_sub(1).and_then(|p| self.decls.get(p as usize)),
        ) else {
            return false;
        };
        d.sub > 0 && d.sub == prev.sub + 1 && d.src == prev.src && d.kind == prev.kind
    }
}

/// The position of a declaration in the identifier list that declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdentifierList {
    /// The declaration of the first name.
    pub first: DeclId,
    /// The position of the declaration in the list, from 0.
    pub position: u32,
    /// The number of names in the list.
    pub len: u32,
}

/// The name of a unit, package, subprogram or object that a declaration
/// instantiates, aliases or extends, as a syntactic path, so name
/// resolution can build scopes from the item tree alone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Target {
    /// The simple or selected name as written; None where the name is not
    /// a simple or selected name (an indexed or sliced alias target, an
    /// attribute or an external name) or is malformed.
    pub path: Option<Vec<Seg>>,
    /// A generic map follows: an explicit one for instantiations, or any
    /// map for an interface package (whose kind [`DeclKind::InterfacePackage`]
    /// records).
    pub generic_map: bool,
    /// A signature follows the name.
    pub signature: bool,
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
    /// The label of a concurrent statement that owns no region (an
    /// assignment, assertion, call, instance or PSL directive). The
    /// statement is the one with this label in the concurrent body; keying
    /// by name keeps the item tree equal when the statement's form changes.
    Label,
    /// Implicitly declared: the `GUARD` signal of a guarded block.
    Implicit,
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
    /// What a package or subprogram instantiation, interface package or
    /// alias names. None for other declarations.
    pub target: Option<Target>,
    /// The type mark of an interface object, or the result type mark of a
    /// function or interface function. None for other declarations.
    pub mark: Option<Mark>,
    /// The type marks of the signature of an alias or subprogram
    /// instantiation. None for other declarations and when no signature
    /// follows.
    pub signature: Option<SignatureMarks>,
}

/// The type marks of a signature (LRM 4.5.3), as written.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignatureMarks {
    pub params: Vec<Mark>,
    pub result: Option<Mark>,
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
        /// Uninstantiated: a generic list, and no generic map in the header.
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
        impure: bool,
        default: SubprogramDefault,
    },
    InterfacePackage {
        actuals: PackageActuals,
    },
    /// The entity class of each entry, and whether a box follows it (LRM
    /// 6.9).
    GroupTemplate {
        entries: Vec<(Option<EntityClass>, bool)>,
    },
    Group,
    /// `disconnect`: declares nothing.
    Disconnection,
    /// `for labels : component binding`: declares nothing.
    ConfigurationSpec {
        instances: Instances,
    },
    /// A statement label, implicitly declared at the start of the
    /// declarative part of the innermost enclosing region.
    Label(LabelClass),
    /// The signal `GUARD` of type BOOLEAN that a block with a guard
    /// condition implicitly declares (LRM 11.2), first in the block's
    /// declarative part.
    Guard,
    EnumLiteral,
    PhysicalUnit {
        primary: bool,
    },
    Field,
    GenerateParameter,
    LoopParameter,
}

/// What a label labels, coarsely enough that changing a statement's form
/// keeps it: whether it owns a region of the item tree, and loops for
/// `next` and `exit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LabelClass {
    Process,
    Block,
    /// A for, if or case generate.
    Generate,
    /// A sequential loop statement.
    Loop,
    /// Any other statement: assignments, assertions, calls, instances,
    /// sequential compound statements and PSL directives.
    Statement,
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
