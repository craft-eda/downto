//! Lowering from the syntax tree to HIR.
//!
//! One [`Lower`] builds one arena: the item tree and declaration
//! expressions of a design unit, or one body. Declarations lower the same
//! way in both. A subprogram body contributes only its specification to the
//! region that declares it; its local declarations and statements are its
//! own body. Expressions recurse only through constructs the parser bounds by
//! its nesting limit; left-nested chains such as `a + b + c` or `a.b.c` are
//! walked iteratively.
use super::expr::{
    Actual, Assoc, BinaryOp, Binding, Choice, Constraint, DeclData, Direction, ElementAssoc,
    EntityAspect, Expr, ExprId, ExternalClass, ExternalPath, Index, NodeKey, PathKind, PathSegment,
    Problem, RegionData, Resolution, Signals, Signature, SourceMap, SubtypeIndication, TypeDef,
    UnaryOp,
};
use super::literal::{self, Literal};
use super::stmt::{
    Delay, ForceMode, InstantiatedUnit, Scheme, Sensitivity, Stmt, StmtId, StmtKind, Values,
    Waveform, Waveforms,
};
use super::tree::{
    Alternative, Decl, DeclId, DeclKind, Entities, EntityClass, Entry, EntryKind, GenerateKind,
    Instances, ItemTree, LabelClass, ListKind, Mark, Mode, ObjectClass, Owner, PackageActuals,
    Purity, Region, RegionId, Seg, SignalKind, SignatureMarks, Src, SubprogramDefault,
    SubprogramForm, Target, TypeKind, UseClause,
};
use crate::Kind;
use crate::base::Name;
use crate::index::{AstIdMap, FileAstId, UnitKind};
use crate::syntax::ast::{AstNode, LibraryUnit};
use crate::syntax::{SyntaxElement, SyntaxKind as K, SyntaxNode, SyntaxToken};

/// Diagnostic codes of lowering.
pub mod code {
    /// Beyond 128-bit integers or the finite range of reals.
    pub const OUT_OF_RANGE: &str = "DT0103";
    /// A bit string does not fit its length.
    pub const BIT_STRING_LENGTH: &str = "DT0020";
    /// A bit string length beyond the implementation limit.
    pub const BIT_STRING_LIMIT: &str = "DT0021";
    /// An operator symbol that names no operator.
    pub const NOT_AN_OPERATOR: &str = "DT0110";
    /// A positional association after a named one.
    pub const POSITIONAL_AFTER_NAMED: &str = "DT0111";
    /// `others` that is not alone in the last alternative.
    pub const OTHERS_NOT_LAST: &str = "DT0112";
}

/// Operators that an operator symbol may name (LRM 9.2).
const OPERATORS: &[&str] = &[
    "and", "or", "nand", "nor", "xor", "xnor", "=", "/=", "<", "<=", ">", ">=", "?=", "?/=", "?<",
    "?<=", "?>", "?>=", "sll", "srl", "sla", "sra", "rol", "ror", "+", "-", "&", "*", "/", "mod",
    "rem", "**", "abs", "not", "??",
];

fn key(node: &SyntaxNode) -> NodeKey {
    let r = node.text_range();
    (r.start, r.end, node.kind())
}

/// First present significant token among the direct children.
fn first_token(node: &SyntaxNode) -> Option<SyntaxToken> {
    node.child_tokens()
        .find(|t| !t.kind().is_trivia() && !t.is_missing())
}

fn has_token(node: &SyntaxNode, kind: Kind) -> bool {
    node.child_tokens()
        .any(|t| t.kind() == kind && !t.is_missing())
}

fn child(node: &SyntaxNode, kind: K) -> Option<SyntaxNode> {
    node.first_child_of(kind)
}

/// The first child node after a present token of `kind`.
fn after(node: &SyntaxNode, kind: Kind) -> Option<SyntaxNode> {
    let mut seen = false;
    for e in node.children_with_tokens() {
        match e {
            // A missing token still marks the position of what follows it.
            SyntaxElement::Token(t) if t.kind() == kind => seen = true,
            SyntaxElement::Node(n) if seen => return Some(n),
            _ => {}
        }
    }
    None
}

/// Whether a declaration lacks a part or its semicolon, or holds text the
/// parser could not place, which is reported there.
fn unparsed(node: &SyntaxNode) -> bool {
    node.significant_tokens()
        .last()
        .is_none_or(|t| t.is_missing() || t.kind() != Kind::Semicolon)
        || node
            .descendants()
            .any(|n| matches!(n.kind(), K::Missing | K::Error))
}

/// The first child that is not a label: a statement's target or name.
fn operand(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.children().find(|n| n.kind() != K::Label)
}

fn is_name(kind: K) -> bool {
    matches!(kind, K::SimpleName | K::SelectedName | K::AttributeName)
}

/// The designator spelled by a token: identifiers fold, character literals
/// stay verbatim, operator symbols fold to lower case inside quotes.
pub(crate) fn designator(token: &SyntaxToken) -> Option<Name> {
    match token.kind() {
        Kind::Identifier | Kind::ExtendedIdentifier => Some(Name::new(token.text())),
        Kind::CharacterLiteral => Some(Name::character(token.text())),
        Kind::StringLiteral => match literal::string(token.text()) {
            Ok(Literal::String(s)) => Some(Name::new(&format!("\"{s}\""))),
            _ => None,
        },
        _ => None,
    }
}

fn defining(node: &SyntaxNode) -> Option<SyntaxToken> {
    first_token(&child(node, K::DefiningName)?)
}

fn label_of(node: &SyntaxNode) -> Option<Name> {
    let label = child(node, K::Label)?;
    designator(&defining(&label)?)
}

/// Statement kinds that carry labels.
fn is_statement(kind: K) -> bool {
    crate::syntax::ast::is_statement(kind)
}

pub(super) struct Lower<'a> {
    ast: &'a AstIdMap,
    /// The unit's item tree, which a concurrent body refers to.
    items: Option<&'a ItemTree>,
    pub tree: ItemTree,
    pub data: Vec<DeclData>,
    pub region_data: Vec<RegionData>,
    pub exprs: Vec<Expr>,
    pub stmts: Vec<Stmt>,
    pub map: SourceMap,
    next_ordinal: Vec<u32>,
    /// Labels of sequential statements awaiting their statement ids.
    pending_labels: Vec<(DeclId, NodeKey)>,
    /// The innermost region of the statements being lowered.
    scope: RegionId,
    /// Every process statement of the unit, in source order.
    pub processes: Vec<FileAstId>,
}

impl<'a> Lower<'a> {
    pub fn new(ast: &'a AstIdMap, items: Option<&'a ItemTree>) -> Self {
        Self {
            ast,
            items,
            tree: ItemTree::default(),
            data: Vec::new(),
            region_data: Vec::new(),
            exprs: Vec::new(),
            stmts: Vec::new(),
            map: SourceMap::default(),
            next_ordinal: Vec::new(),
            pending_labels: Vec::new(),
            scope: ItemTree::ROOT,
            processes: Vec::new(),
        }
    }

    fn problem(&mut self, code: &'static str, range: std::ops::Range<usize>, message: String) {
        self.map.problems.push(Problem {
            code,
            range,
            message,
        });
    }

    // Regions and declarations.

    fn region(&mut self, parent: Option<RegionId>, owner: Owner) -> RegionId {
        let id = RegionId(self.tree.regions.len() as u32);
        self.tree.regions.push(Region {
            parent,
            owner,
            entries: Vec::new(),
            uses: Vec::new(),
        });
        self.region_data.push(RegionData::None);
        self.next_ordinal.push(0);
        id
    }

    fn ordinal(&mut self, region: RegionId) -> u32 {
        let n = &mut self.next_ordinal[region.0 as usize];
        *n += 1;
        *n - 1
    }

    fn entry(&mut self, region: RegionId, kind: EntryKind) {
        let ordinal = self.ordinal(region);
        self.tree.regions[region.0 as usize]
            .entries
            .push(Entry { ordinal, kind });
    }

    fn decl(
        &mut self,
        region: RegionId,
        name: Option<Name>,
        kind: DeclKind,
        src: Src,
        sub: u32,
        data: DeclData,
    ) -> DeclId {
        let id = DeclId(self.tree.decls.len() as u32);
        let ordinal = self.ordinal(region);
        self.tree.decls.push(Decl {
            name,
            kind,
            src,
            ordinal,
            sub,
            region: None,
            target: None,
            mark: None,
            signature: None,
        });
        self.data.push(data);
        self.tree.regions[region.0 as usize].entries.push(Entry {
            ordinal,
            kind: EntryKind::Decl(id),
        });
        id
    }

    /// A region opened by declaration `decl`.
    fn decl_region(&mut self, parent: RegionId, decl: DeclId) -> RegionId {
        let r = self.region(Some(parent), Owner::Decl(decl));
        self.tree.decls[decl.0 as usize].region = Some(r);
        r
    }

    fn ast_id(&self, node: &SyntaxNode) -> Option<FileAstId> {
        self.ast.id(node)
    }

    fn src(&self, node: &SyntaxNode) -> Option<Src> {
        self.ast_id(node).map(Src::Ast)
    }

    fn implicit_ops(&mut self, region: RegionId, decl: DeclId) {
        self.entry(region, EntryKind::ImplicitOps(decl));
    }

    // Design units.

    /// The item tree and declaration expressions of a design unit.
    pub fn unit(&mut self, unit: &LibraryUnit, kind: UnitKind) {
        let root = self.region(None, Owner::Unit(kind));
        for item in context_items(unit) {
            self.context_item(root, &item);
        }
        let node = unit.syntax().clone();
        self.tree.target = match kind {
            UnitKind::Architecture | UnitKind::Configuration | UnitKind::PackageInstance => {
                Some(Target {
                    path: unit.target().as_ref().and_then(target_path),
                    generic_map: child(&node, K::GenericMapAspect).is_some(),
                    signature: false,
                })
            }
            UnitKind::PackageBody => Some(Target {
                path: defining_name(&node).map(|n| vec![Seg::Name(n)]),
                generic_map: false,
                signature: false,
            }),
            _ => None,
        };
        match kind {
            UnitKind::Entity => {
                self.interfaces(root, &node);
                let statements = child(&node, K::ConcurrentStatements);
                if let Some(s) = &statements {
                    self.labels(root, s);
                }
                self.declarative_part(root, &node);
                if let Some(s) = &statements {
                    self.structure(root, s);
                }
            }
            UnitKind::Architecture => {
                let statements = child(&node, K::ConcurrentStatements);
                if let Some(s) = &statements {
                    self.labels(root, s);
                }
                self.declarative_part(root, &node);
                if let Some(s) = &statements {
                    self.structure(root, s);
                }
            }
            UnitKind::Package => {
                self.interfaces(root, &node);
                if let Some(map) = child(&node, K::GenericMapAspect) {
                    self.tree.set_generic_map(root);
                    let map = self.map_aspect(&map);
                    self.region_data[0] = RegionData::GenericMap(map);
                }
                self.declarative_part(root, &node);
            }
            UnitKind::PackageBody => self.declarative_part(root, &node),
            UnitKind::PackageInstance => {
                let target = after(&node, Kind::New);
                let uninstantiated = self.expr_opt(target.as_ref());
                let generic_map = child(&node, K::GenericMapAspect).map(|m| self.map_aspect(&m));
                self.region_data[0] = RegionData::Instance {
                    uninstantiated,
                    generic_map,
                };
            }
            UnitKind::Configuration => {
                self.declarative_part(root, &node);
                if let Some(block) = child(&node, K::BlockConfiguration) {
                    self.block_configuration(root, &block);
                }
            }
            UnitKind::Context => {}
        }
    }

    fn context_item(&mut self, region: RegionId, item: &SyntaxNode) {
        match item.kind() {
            K::LibraryClause => {
                for name in item.children().filter(|n| n.kind() == K::SimpleName) {
                    if let Some(n) = first_token(&name).and_then(|t| designator(&t)) {
                        self.entry(region, EntryKind::Library(n));
                    }
                }
            }
            K::UseClause => self.use_clause(region, item, false),
            K::ContextReference => self.use_clause(region, item, true),
            _ => {}
        }
    }

    fn use_clause(&mut self, region: RegionId, node: &SyntaxNode, context: bool) {
        for name in node.children() {
            let tokens: Vec<_> = name
                .significant_tokens()
                .filter(|t| t.kind() == Kind::StringLiteral)
                .collect();
            for t in tokens {
                self.check_operator(&t);
            }
        }
        let names = node
            .children()
            .filter(|n| n.kind() != K::Missing)
            .map(|n| use_path(&n))
            .collect();
        let ordinal = self.ordinal(region);
        self.tree.regions[region.0 as usize].uses.push(UseClause {
            ordinal,
            context,
            names,
        });
    }

    /// Generic and port clauses that are direct children of `node`.
    fn interfaces(&mut self, region: RegionId, node: &SyntaxNode) {
        for clause in node.children() {
            let list = match clause.kind() {
                K::GenericClause => ListKind::Generic,
                K::PortClause => ListKind::Port,
                _ => continue,
            };
            if let Some(l) = child(&clause, K::InterfaceList) {
                self.interface_list(region, &l, list);
            }
        }
    }

    fn interface_list(&mut self, region: RegionId, list: &SyntaxNode, kind: ListKind) {
        let r = self.region(Some(region), Owner::Interface(kind));
        self.entry(region, EntryKind::Interface(r));
        for element in list.children() {
            self.interface_element(r, &element, kind);
        }
    }

    fn interface_element(&mut self, region: RegionId, node: &SyntaxNode, list: ListKind) {
        let Some(src) = self.src(node) else { return };
        match node.kind() {
            K::InterfaceObjectDeclaration => {
                let mode = node
                    .child_tokens()
                    .find_map(|t| match t.kind() {
                        Kind::In => Some(Mode::In),
                        Kind::Out => Some(Mode::Out),
                        Kind::Inout => Some(Mode::Inout),
                        Kind::Buffer => Some(Mode::Buffer),
                        Kind::Linkage => Some(Mode::Linkage),
                        _ => None,
                    })
                    .unwrap_or(Mode::In);
                let class = match first_token(node).map(|t| t.kind()) {
                    Some(Kind::Constant) => ObjectClass::Constant,
                    Some(Kind::Signal) => ObjectClass::Signal,
                    Some(Kind::Variable) => ObjectClass::Variable,
                    Some(Kind::File) => ObjectClass::File,
                    _ => match (list, mode) {
                        (ListKind::Generic, _) => ObjectClass::Constant,
                        (ListKind::Port, _) => ObjectClass::Signal,
                        (ListKind::Parameter, Mode::In) => ObjectClass::Constant,
                        (ListKind::Parameter, _) => ObjectClass::Variable,
                    },
                };
                let indication = child(node, K::SubtypeIndication);
                let mark = type_mark(indication.as_ref());
                let subtype = self.subtype_opt(indication.as_ref());
                let default = after(node, Kind::Assign);
                let init = default.as_ref().map(|d| self.expr(d));
                let kind = DeclKind::InterfaceObject {
                    list,
                    class,
                    mode,
                    bus: has_token(node, Kind::Bus),
                    default: init.is_some(),
                };
                let first = self.tree.decls.len();
                self.names(region, node, kind, src, DeclData::Object { subtype, init });
                for d in &mut self.tree.decls[first..] {
                    d.mark = Some(mark.clone());
                }
            }
            K::InterfaceTypeDeclaration => {
                let name = defining_name(node);
                let d = self.decl(
                    region,
                    name,
                    DeclKind::InterfaceType,
                    src,
                    0,
                    DeclData::None,
                );
                self.implicit_ops(region, d);
            }
            K::InterfaceSubprogramDeclaration => {
                let Some(spec) = child(node, K::SubprogramSpecification) else {
                    return;
                };
                let default = if has_token(node, Kind::Box) {
                    SubprogramDefault::Box
                } else if after(node, Kind::Is).is_some() {
                    SubprogramDefault::Name
                } else {
                    SubprogramDefault::None
                };
                let function = has_token(&spec, Kind::Function);
                let name = self.subprogram_designator(&spec, function);
                let result = after(&spec, Kind::Return).map(|n| self.expr(&n));
                let d = self.decl(
                    region,
                    name,
                    DeclKind::InterfaceSubprogram {
                        function,
                        impure: has_token(&spec, Kind::Impure),
                        default,
                    },
                    src,
                    0,
                    DeclData::None,
                );
                if function {
                    self.tree.decls[d.0 as usize].mark =
                        Some(type_mark(after(&spec, Kind::Return).as_ref()));
                }
                let r = self.decl_region(region, d);
                self.spec_interfaces(r, &spec);
                let default = after(node, Kind::Is).map(|n| self.expr(&n));
                self.data[d.0 as usize] = DeclData::InterfaceSubprogram { result, default };
            }
            K::InterfacePackageDeclaration => {
                let name = defining_name(node);
                let target = self.target(node, Kind::New);
                let uninstantiated = self.expr_opt(after(node, Kind::New).as_ref());
                let map = child(node, K::GenericMapAspect).map(|m| self.map_aspect(&m));
                let actuals = match map.as_deref() {
                    Some(
                        [
                            Assoc {
                                formal: None,
                                actual: Actual::Box,
                            },
                        ],
                    ) => PackageActuals::Box,
                    Some(
                        [
                            Assoc {
                                formal: None,
                                actual: Actual::Default,
                            },
                        ],
                    ) => PackageActuals::Default,
                    _ => PackageActuals::Map,
                };
                let d = self.decl(
                    region,
                    name,
                    DeclKind::InterfacePackage { actuals },
                    src,
                    0,
                    DeclData::Package {
                        uninstantiated: Some(uninstantiated),
                        generic_map: map,
                    },
                );
                self.tree.decls[d.0 as usize].target = Some(target);
            }
            _ => {}
        }
    }

    /// One declaration per name of the identifier list of `node`, sharing
    /// `data`.
    fn names(
        &mut self,
        region: RegionId,
        node: &SyntaxNode,
        kind: DeclKind,
        src: Src,
        data: DeclData,
    ) {
        let Some(list) = child(node, K::IdentifierList) else {
            return;
        };
        for (i, name) in list
            .children()
            .filter(|n| n.kind() == K::DefiningName)
            .enumerate()
        {
            let name = first_token(&name).and_then(|t| designator(&t));
            self.decl(region, name, kind.clone(), src, i as u32, data.clone());
        }
    }

    fn declarative_part(&mut self, region: RegionId, owner: &SyntaxNode) {
        if let Some(part) = child(owner, K::DeclarativePart) {
            for item in part.children() {
                self.declaration(region, &item);
            }
        }
    }

    fn declaration(&mut self, region: RegionId, node: &SyntaxNode) {
        match node.kind() {
            K::UseClause => return self.use_clause(region, node, false),
            K::PslDeclaration | K::Error | K::Missing => return,
            _ => {}
        }
        let Some(src) = self.src(node) else { return };
        match node.kind() {
            K::TypeDeclaration => self.type_declaration(region, node, src),
            K::SubtypeDeclaration => {
                let subtype = self.subtype_opt(child(node, K::SubtypeIndication).as_ref());
                self.decl(
                    region,
                    defining_name(node),
                    DeclKind::Subtype,
                    src,
                    0,
                    DeclData::Subtype(subtype),
                );
            }
            K::ConstantDeclaration | K::SignalDeclaration | K::VariableDeclaration => {
                let subtype = self.subtype_opt(child(node, K::SubtypeIndication).as_ref());
                let mut init = after(node, Kind::Assign).map(|n| self.expr(&n));
                let kind = match node.kind() {
                    K::ConstantDeclaration => {
                        let deferred = init.is_none();
                        // A value lost to a syntax error is a missing one.
                        if deferred && unparsed(node) {
                            init = Some(self.missing());
                        }
                        DeclKind::Constant { deferred }
                    }
                    K::SignalDeclaration => DeclKind::Signal(if has_token(node, Kind::Register) {
                        SignalKind::Register
                    } else if has_token(node, Kind::Bus) {
                        SignalKind::Bus
                    } else {
                        SignalKind::Plain
                    }),
                    _ => DeclKind::Variable {
                        shared: has_token(node, Kind::Shared),
                    },
                };
                self.names(region, node, kind, src, DeclData::Object { subtype, init });
            }
            K::FileDeclaration => {
                let subtype = self.subtype_opt(child(node, K::SubtypeIndication).as_ref());
                let info = child(node, K::FileOpenInformation);
                let open_kind = info
                    .as_ref()
                    .and_then(|i| after(i, Kind::Open))
                    .map(|n| self.expr(&n));
                let name = info
                    .as_ref()
                    .and_then(|i| after(i, Kind::Is))
                    .map(|n| self.expr(&n));
                let data = DeclData::File {
                    subtype,
                    open_kind,
                    name,
                };
                self.names(region, node, DeclKind::File, src, data);
            }
            K::AliasDeclaration => {
                let name = self.checked_designator(node);
                let path = self.target(node, Kind::Is);
                let subtype = child(node, K::SubtypeIndication).map(|s| self.subtype(&s));
                let target = self.expr_opt(after(node, Kind::Is).as_ref());
                let signature = child(node, K::Signature).map(|s| self.signature(&s));
                let kind = DeclKind::Alias {
                    subtype: subtype.is_some(),
                    signature: signature.is_some(),
                };
                let data = DeclData::Alias {
                    subtype,
                    target,
                    signature,
                };
                let d = self.decl(region, name, kind, src, 0, data);
                self.tree.decls[d.0 as usize].target = Some(path);
                self.tree.decls[d.0 as usize].signature = signature_marks(node);
            }
            K::AttributeDeclaration => {
                let mark = self.expr_opt(after(node, Kind::Colon).as_ref());
                self.decl(
                    region,
                    defining_name(node),
                    DeclKind::Attribute,
                    src,
                    0,
                    DeclData::Mark(mark),
                );
            }
            K::AttributeSpecification => self.attribute_spec(region, node, src),
            K::ComponentDeclaration => {
                let d = self.decl(
                    region,
                    defining_name(node),
                    DeclKind::Component,
                    src,
                    0,
                    DeclData::None,
                );
                let r = self.decl_region(region, d);
                self.interfaces(r, node);
            }
            K::GroupTemplateDeclaration => {
                let entries = node
                    .children()
                    .filter(|n| n.kind() == K::EntityClassEntry)
                    .map(|e| {
                        (
                            e.child_tokens().find_map(|t| entity_class(t.kind())),
                            e.child_tokens().any(|t| t.kind() == Kind::Box),
                        )
                    })
                    .collect();
                self.decl(
                    region,
                    defining_name(node),
                    DeclKind::GroupTemplate { entries },
                    src,
                    0,
                    DeclData::None,
                );
            }
            K::GroupDeclaration => {
                let template = self.expr_opt(after(node, Kind::Colon).as_ref());
                let constituents = child(node, K::GroupConstituentList)
                    .map(|l| l.children().map(|n| self.expr(&n)).collect())
                    .unwrap_or_default();
                self.decl(
                    region,
                    defining_name(node),
                    DeclKind::Group,
                    src,
                    0,
                    DeclData::Group {
                        template,
                        constituents,
                    },
                );
            }
            K::DisconnectionSpecification => {
                let signals = match child(node, K::SignalList) {
                    Some(l) if has_token(&l, Kind::Others) => Signals::Others,
                    Some(l) if has_token(&l, Kind::All) => Signals::All,
                    Some(l) => Signals::List(l.children().map(|n| self.expr(&n)).collect()),
                    None => Signals::List(Vec::new()),
                };
                let mark = self.expr_opt(after(node, Kind::Colon).as_ref());
                let after_time = self.expr_opt(after(node, Kind::After).as_ref());
                self.decl(
                    region,
                    None,
                    DeclKind::Disconnection,
                    src,
                    0,
                    DeclData::Disconnection {
                        signals,
                        mark,
                        after: after_time,
                    },
                );
            }
            K::ConfigurationSpecification => {
                let spec = child(node, K::ComponentSpecification);
                let instances = spec.as_ref().map_or(Instances::List(Vec::new()), instances);
                let component = self.expr_opt(spec.and_then(|s| after(&s, Kind::Colon)).as_ref());
                let binding = self.binding(child(node, K::BindingIndication).as_ref());
                self.decl(
                    region,
                    None,
                    DeclKind::ConfigurationSpec { instances },
                    src,
                    0,
                    DeclData::ConfigurationSpec { component, binding },
                );
            }
            K::SubprogramDeclaration | K::SubprogramBody => {
                let form = if node.kind() == K::SubprogramBody {
                    SubprogramForm::Body
                } else {
                    SubprogramForm::Declaration
                };
                let Some(spec) = child(node, K::SubprogramSpecification) else {
                    return;
                };
                self.subprogram(region, &spec, form, src);
            }
            K::SubprogramInstantiation => {
                let function = has_token(node, Kind::Function);
                let name = self.subprogram_designator(node, function);
                let target = self.target(node, Kind::New);
                let uninstantiated = after(node, Kind::New).map(|n| self.expr(&n));
                let signature = child(node, K::Signature).map(|s| self.signature(&s));
                let generic_map = child(node, K::GenericMapAspect).map(|m| self.map_aspect(&m));
                let d = self.decl(
                    region,
                    name,
                    DeclKind::Subprogram {
                        function,
                        purity: None,
                        form: SubprogramForm::Instance,
                        generic: false,
                    },
                    src,
                    0,
                    DeclData::Subprogram {
                        result: None,
                        uninstantiated,
                        signature,
                        generic_map,
                    },
                );
                self.tree.decls[d.0 as usize].target = Some(target);
                self.tree.decls[d.0 as usize].signature = signature_marks(node);
            }
            K::PackageDeclaration => {
                // One whose header maps its generics is no uninstantiated
                // package: its declarations are elaborated where it is (LRM
                // 4.7, 14.4.2.9).
                let generic = child(node, K::GenericClause).is_some()
                    && child(node, K::GenericMapAspect).is_none();
                let d = self.decl(
                    region,
                    defining_name(node),
                    DeclKind::Package { generic },
                    src,
                    0,
                    DeclData::None,
                );
                let r = self.decl_region(region, d);
                self.interfaces(r, node);
                if let Some(map) = child(node, K::GenericMapAspect) {
                    self.tree.set_generic_map(r);
                    let map = self.map_aspect(&map);
                    self.data[d.0 as usize] = DeclData::Package {
                        uninstantiated: None,
                        generic_map: Some(map),
                    };
                }
                self.declarative_part(r, node);
            }
            K::PackageBody => {
                let d = self.decl(
                    region,
                    defining_name(node),
                    DeclKind::PackageBody,
                    src,
                    0,
                    DeclData::None,
                );
                let r = self.decl_region(region, d);
                self.declarative_part(r, node);
            }
            K::PackageInstantiation => {
                let target = self.target(node, Kind::New);
                let uninstantiated = self.expr_opt(after(node, Kind::New).as_ref());
                let generic_map = child(node, K::GenericMapAspect).map(|m| self.map_aspect(&m));
                let d = self.decl(
                    region,
                    defining_name(node),
                    DeclKind::PackageInstance,
                    src,
                    0,
                    DeclData::Package {
                        uninstantiated: Some(uninstantiated),
                        generic_map,
                    },
                );
                self.tree.decls[d.0 as usize].target = Some(target);
            }
            _ => {}
        }
    }

    fn type_declaration(&mut self, region: RegionId, node: &SyntaxNode, src: Src) {
        let name = defining_name(node);
        let definition = node
            .children()
            .find(|n| !matches!(n.kind(), K::DefiningName | K::Missing | K::Error));
        let incomplete = !has_token(node, Kind::Is);
        let (kind, data) = match definition.as_ref().map(|d| d.kind()) {
            _ if incomplete => (TypeKind::Incomplete, TypeDef::Incomplete),
            Some(K::EnumerationTypeDefinition) => (TypeKind::Enumeration, TypeDef::Enumeration),
            Some(K::RangeTypeDefinition) => {
                let range = definition.as_ref().and_then(|d| d.children().next());
                (
                    TypeKind::Range,
                    TypeDef::Range(self.expr_opt(range.as_ref())),
                )
            }
            Some(K::PhysicalTypeDefinition) => {
                let range = definition.as_ref().and_then(|d| d.children().next());
                (
                    TypeKind::Physical,
                    TypeDef::Physical(self.expr_opt(range.as_ref())),
                )
            }
            Some(K::ArrayTypeDefinition) => {
                let def = definition.clone().unwrap_or_else(|| node.clone());
                let constrained = child(&def, K::IndexConstraint).is_some();
                (TypeKind::Array { constrained }, self.array_definition(&def))
            }
            Some(K::RecordTypeDefinition) => (TypeKind::Record, TypeDef::Record),
            Some(K::AccessTypeDefinition) => {
                let s = definition
                    .as_ref()
                    .and_then(|d| child(d, K::SubtypeIndication));
                (
                    TypeKind::Access,
                    TypeDef::Access(self.subtype_opt(s.as_ref())),
                )
            }
            Some(K::FileTypeDefinition) => {
                let mark = definition.as_ref().and_then(|d| d.children().next());
                (TypeKind::File, TypeDef::File(self.expr_opt(mark.as_ref())))
            }
            Some(K::ProtectedTypeDefinition) => (TypeKind::Protected, TypeDef::Protected),
            Some(K::ProtectedTypeBody) => (TypeKind::ProtectedBody, TypeDef::ProtectedBody),
            _ => (TypeKind::Missing, TypeDef::Missing),
        };
        let d = self.decl(
            region,
            name,
            DeclKind::Type(kind),
            src,
            0,
            DeclData::Type(data),
        );
        let def = definition.unwrap_or_else(|| node.clone());
        match kind {
            TypeKind::Enumeration => {
                for (i, lit) in def
                    .children()
                    .filter(|n| n.kind() == K::DefiningName)
                    .enumerate()
                {
                    let name = first_token(&lit).and_then(|t| designator(&t));
                    self.decl(
                        region,
                        name,
                        DeclKind::EnumLiteral,
                        src,
                        i as u32,
                        DeclData::None,
                    );
                }
            }
            TypeKind::Physical => {
                for (i, unit) in def
                    .children()
                    .filter(|n| {
                        matches!(
                            n.kind(),
                            K::PrimaryUnitDeclaration | K::SecondaryUnitDeclaration
                        )
                    })
                    .enumerate()
                {
                    let primary = unit.kind() == K::PrimaryUnitDeclaration;
                    let data = if primary {
                        DeclData::None
                    } else {
                        let value = child(&unit, K::PhysicalLiteral);
                        DeclData::Unit(self.expr_opt(value.as_ref()))
                    };
                    self.decl(
                        region,
                        defining_name(&unit),
                        DeclKind::PhysicalUnit { primary },
                        src,
                        i as u32,
                        data,
                    );
                }
            }
            TypeKind::Record => {
                let r = self.decl_region(region, d);
                for element in def.children().filter(|n| n.kind() == K::ElementDeclaration) {
                    let Some(src) = self.src(&element) else {
                        continue;
                    };
                    let subtype = self.subtype_opt(child(&element, K::SubtypeIndication).as_ref());
                    self.names(
                        r,
                        &element,
                        DeclKind::Field,
                        src,
                        DeclData::Object {
                            subtype,
                            init: None,
                        },
                    );
                }
            }
            TypeKind::Protected | TypeKind::ProtectedBody => {
                let r = self.decl_region(region, d);
                self.declarative_part(r, &def);
            }
            _ => {}
        }
        if !matches!(
            kind,
            TypeKind::Incomplete
                | TypeKind::Protected
                | TypeKind::ProtectedBody
                | TypeKind::Missing
        ) {
            self.implicit_ops(region, d);
        }
    }

    fn array_definition(&mut self, def: &SyntaxNode) -> TypeDef {
        let mut indices = Vec::new();
        let mut element = None;
        let mut of = false;
        for e in def.children_with_tokens() {
            match e {
                SyntaxElement::Token(t) if t.kind() == Kind::Of && !t.is_missing() => of = true,
                SyntaxElement::Token(_) => {}
                SyntaxElement::Node(n) if of => {
                    if element.is_none() {
                        element = Some(self.subtype(&n));
                    }
                }
                SyntaxElement::Node(n) => match n.kind() {
                    K::IndexSubtypeDefinition => {
                        let mark = n.children().next();
                        indices.push(Index::Unbounded(self.expr_opt(mark.as_ref())));
                    }
                    K::IndexConstraint => {
                        for r in n.children() {
                            indices.push(Index::Constrained(self.expr(&r)));
                        }
                    }
                    _ => indices.push(Index::Constrained(self.expr(&n))),
                },
            }
        }
        TypeDef::Array {
            indices,
            element: element.unwrap_or_else(|| self.missing()),
        }
    }

    fn attribute_spec(&mut self, region: RegionId, node: &SyntaxNode, src: Src) {
        let name = node
            .children()
            .next()
            .filter(|n| n.kind() == K::SimpleName)
            .and_then(|n| first_token(&n))
            .and_then(|t| designator(&t));
        let spec = child(node, K::EntitySpecification);
        let list = spec.as_ref().and_then(|s| child(s, K::EntityNameList));
        let mut signatures = Vec::new();
        let entities = match &list {
            Some(l) if has_token(l, Kind::Others) => Entities::Others,
            Some(l) if has_token(l, Kind::All) => Entities::All,
            Some(l) => Entities::List(
                l.children()
                    .filter(|n| n.kind() == K::EntityDesignator)
                    .map(|d| {
                        if let Some(t) = first_token(&d).filter(|t| t.kind() == Kind::StringLiteral)
                        {
                            self.check_operator(&t);
                        }
                        let signature = child(&d, K::Signature).map(|s| self.signature(&s));
                        let has = signature.is_some();
                        signatures.push(signature);
                        (first_token(&d).and_then(|t| designator(&t)), has)
                    })
                    .collect(),
            ),
            None => Entities::List(Vec::new()),
        };
        let class = spec
            .as_ref()
            .and_then(|s| s.child_tokens().find_map(|t| entity_class(t.kind())));
        let value = self.expr_opt(after(node, Kind::Is).as_ref());
        self.decl(
            region,
            name,
            DeclKind::AttributeSpec { class, entities },
            src,
            0,
            DeclData::AttributeSpec { signatures, value },
        );
    }

    /// The designator of a subprogram, alias or subprogram instantiation,
    /// reporting an operator symbol that names no operator.
    fn checked_designator(&mut self, node: &SyntaxNode) -> Option<Name> {
        let token = defining(node)?;
        if token.kind() == Kind::StringLiteral {
            self.check_operator(&token);
        }
        designator(&token)
    }

    fn check_operator(&mut self, token: &SyntaxToken) {
        if let Ok(Literal::String(s)) = literal::string(token.text())
            && !OPERATORS.contains(&s.to_ascii_lowercase().as_str())
        {
            self.problem(
                code::NOT_AN_OPERATOR,
                token.text_range(),
                format!("operator symbol \"{s}\" does not name an operator"),
            );
        }
    }

    /// The designator of a subprogram specification or instantiation. Only
    /// a function may be named by an operator symbol (LRM 4.2.1).
    fn subprogram_designator(&mut self, node: &SyntaxNode, function: bool) -> Option<Name> {
        if !function {
            let token = defining(node)?;
            if token.kind() == Kind::StringLiteral {
                self.problem(
                    code::NOT_AN_OPERATOR,
                    token.text_range(),
                    "a procedure cannot be named by an operator symbol".to_owned(),
                );
            }
            return designator(&token);
        }
        self.checked_designator(node)
    }

    /// The name path after the token `keyword` (`new` or `is`), whether a
    /// generic map follows, and whether a signature follows.
    fn target(&self, node: &SyntaxNode, keyword: Kind) -> Target {
        Target {
            path: after(node, keyword).as_ref().and_then(target_path),
            generic_map: child(node, K::GenericMapAspect).is_some(),
            signature: child(node, K::Signature).is_some(),
        }
    }

    /// Generic and parameter lists of a subprogram specification.
    fn spec_interfaces(&mut self, region: RegionId, spec: &SyntaxNode) {
        if let Some(header) = child(spec, K::SubprogramHeader) {
            for clause in header.children().filter(|n| n.kind() == K::GenericClause) {
                if let Some(l) = child(&clause, K::InterfaceList) {
                    self.interface_list(region, &l, ListKind::Generic);
                }
            }
        }
        if let Some(params) = child(spec, K::ParameterList)
            && let Some(l) = child(&params, K::InterfaceList)
        {
            self.interface_list(region, &l, ListKind::Parameter);
        }
    }

    fn subprogram(&mut self, region: RegionId, spec: &SyntaxNode, form: SubprogramForm, src: Src) {
        let function = has_token(spec, Kind::Function);
        let name = self.subprogram_designator(spec, function);
        let purity = if has_token(spec, Kind::Pure) {
            Some(Purity::Pure)
        } else if has_token(spec, Kind::Impure) {
            Some(Purity::Impure)
        } else {
            None
        };
        let header = child(spec, K::SubprogramHeader);
        let d = self.decl(
            region,
            name,
            DeclKind::Subprogram {
                function,
                purity,
                form,
                generic: header.is_some(),
            },
            src,
            0,
            DeclData::None,
        );
        if function {
            self.tree.decls[d.0 as usize].mark =
                Some(type_mark(after(spec, Kind::Return).as_ref()));
        }
        let r = self.decl_region(region, d);
        self.spec_interfaces(r, spec);
        let generic_map = header
            .and_then(|h| child(&h, K::GenericMapAspect))
            .map(|m| self.map_aspect(&m));
        if generic_map.is_some() {
            self.tree.set_generic_map(r);
        }
        let result = after(spec, Kind::Return).map(|n| self.expr(&n));
        self.data[d.0 as usize] = DeclData::Subprogram {
            result,
            uninstantiated: None,
            signature: None,
            generic_map,
        };
    }

    fn binding(&mut self, node: Option<&SyntaxNode>) -> Binding {
        let aspect = node.and_then(|n| child(n, K::EntityAspect)).map(|a| {
            match first_token(&a).map(|t| t.kind()) {
                Some(Kind::Entity) => {
                    let mut nodes = a.children();
                    let name = nodes.next();
                    let architecture = after(&a, Kind::LeftParen)
                        .and_then(|n| first_token(&n))
                        .and_then(|t| designator(&t));
                    EntityAspect::Entity {
                        name: self.expr_opt(name.as_ref()),
                        architecture,
                    }
                }
                Some(Kind::Configuration) => {
                    EntityAspect::Configuration(self.expr_opt(a.children().next().as_ref()))
                }
                _ => EntityAspect::Open,
            }
        });
        let generic_map = node
            .and_then(|n| child(n, K::GenericMapAspect))
            .map(|m| self.map_aspect(&m));
        let port_map = node
            .and_then(|n| child(n, K::PortMapAspect))
            .map(|m| self.map_aspect(&m));
        Binding {
            aspect,
            generic_map,
            port_map,
        }
    }

    fn block_configuration(&mut self, parent: RegionId, node: &SyntaxNode) {
        let Some(ast) = self.ast_id(node) else { return };
        let spec = child(node, K::BlockSpecification);
        let name = spec
            .as_ref()
            .and_then(|s| s.children().next())
            .filter(|n| n.kind() == K::SimpleName)
            .and_then(|n| first_token(&n))
            .and_then(|t| designator(&t));
        let r = self.region(Some(parent), Owner::BlockConfiguration { ast, name });
        let index = spec
            .as_ref()
            .and_then(|s| after(s, Kind::LeftParen))
            .map(|n| self.expr(&n));
        self.region_data[r.0 as usize] = RegionData::BlockConfiguration { index };
        for item in node.children() {
            match item.kind() {
                K::UseClause => self.use_clause(r, &item, false),
                K::BlockConfiguration => self.block_configuration(r, &item),
                K::ComponentConfiguration => self.component_configuration(r, &item),
                _ => {}
            }
        }
    }

    fn component_configuration(&mut self, parent: RegionId, node: &SyntaxNode) {
        let Some(ast) = self.ast_id(node) else { return };
        let spec = child(node, K::ComponentSpecification);
        let list = spec.as_ref().map_or(Instances::List(Vec::new()), instances);
        let r = self.region(
            Some(parent),
            Owner::ComponentConfiguration {
                ast,
                instances: list,
            },
        );
        let component = self.expr_opt(spec.and_then(|s| after(&s, Kind::Colon)).as_ref());
        let binding = child(node, K::BindingIndication).map(|b| self.binding(Some(&b)));
        self.region_data[r.0 as usize] = RegionData::ComponentConfiguration { component, binding };
        if let Some(block) = child(node, K::BlockConfiguration) {
            self.block_configuration(r, &block);
        }
    }

    // Concurrent structure in the item tree.

    /// Labels of the statements of a statement part, declared at the start
    /// of the declarative part.
    fn labels(&mut self, region: RegionId, statements: &SyntaxNode) {
        for s in statements.children().filter(|s| is_statement(s.kind())) {
            let Some(name) = label_of(&s) else { continue };
            let class = label_class(s.kind());
            // A statement that owns no region is keyed by its label alone, so
            // that changing its form leaves the item tree unchanged.
            let src = match class {
                LabelClass::Statement => Src::Label,
                _ => match self.src(&s) {
                    Some(src) => src,
                    None => continue,
                },
            };
            self.decl(
                region,
                Some(name),
                DeclKind::Label(class),
                src,
                0,
                DeclData::None,
            );
        }
    }

    /// Regions of the processes, blocks and generates of a statement part.
    fn structure(&mut self, region: RegionId, statements: &SyntaxNode) {
        for s in statements.children() {
            let Some(ast) = self.ast_id(&s) else { continue };
            match s.kind() {
                K::ProcessStatement => {
                    self.processes.push(ast);
                    // Only a labelled process has a region in the item tree:
                    // adding or removing an unlabelled one is a body edit.
                    if label_of(&s).is_some() {
                        self.region(Some(region), Owner::Process { ast });
                    }
                }
                K::BlockStatement => {
                    let r = self.region(Some(region), Owner::Block { ast });
                    if let Some(header) = child(&s, K::BlockHeader) {
                        self.interfaces(r, &header);
                    }
                    if has_token(&s, Kind::LeftParen) {
                        self.decl(
                            r,
                            Some(Name::new("guard")),
                            DeclKind::Guard,
                            Src::Implicit,
                            0,
                            DeclData::None,
                        );
                    }
                    self.block_body(r, &s);
                }
                K::ForGenerate => {
                    let r = self.region(Some(region), Owner::ForGenerate { ast });
                    if let Some(p) = child(&s, K::ParameterSpecification) {
                        let range = self.expr_opt(after(&p, Kind::In).as_ref());
                        self.decl(
                            r,
                            defining_name(&p),
                            DeclKind::GenerateParameter,
                            Src::Ast(ast),
                            0,
                            DeclData::Parameter(range),
                        );
                    }
                    if let Some(body) = child(&s, K::GenerateStatementBody) {
                        self.block_body(r, &body);
                    }
                }
                K::IfGenerate | K::CaseGenerate => {
                    let alternative = if s.kind() == K::IfGenerate {
                        K::IfGenerateBranch
                    } else {
                        K::CaseGenerateAlternative
                    };
                    let kind = if s.kind() == K::IfGenerate {
                        GenerateKind::If
                    } else {
                        GenerateKind::Case
                    };
                    let statement = ast;
                    let generate_label = label_of(&s);
                    for (position, alt) in
                        s.children().filter(|n| n.kind() == alternative).enumerate()
                    {
                        let Some(ast) = self.ast_id(&alt) else {
                            continue;
                        };
                        let label = label_of(&alt);
                        let r = self.region(Some(region), Owner::Alternative { ast, label });
                        self.tree.set_alternative(
                            r,
                            Alternative {
                                statement,
                                label: generate_label.clone(),
                                kind,
                                position: position as u32,
                            },
                        );
                        if let Some(body) = child(&alt, K::GenerateStatementBody) {
                            self.block_body(r, &body);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Labels, declarative part and nested structure of a block or
    /// generate body.
    fn block_body(&mut self, region: RegionId, node: &SyntaxNode) {
        let statements = child(node, K::ConcurrentStatements);
        if let Some(s) = &statements {
            self.labels(region, s);
        }
        self.declarative_part(region, node);
        if let Some(s) = &statements {
            self.structure(region, s);
        }
    }

    // Bodies.

    /// The local declarations and statements of a process or subprogram body.
    pub fn sequential_body(&mut self, node: &SyntaxNode) -> (Vec<StmtId>, Option<Sensitivity>) {
        let root = self.region(None, Owner::Body);
        self.scope = root;
        let sensitivity = (node.kind() == K::ProcessStatement)
            .then(|| child(node, K::SensitivityList))
            .flatten()
            .map(|list| {
                if has_token(&list, Kind::All) {
                    Sensitivity::All
                } else {
                    Sensitivity::List(list.children().map(|n| self.expr(&n)).collect())
                }
            });
        let statements = child(node, K::SequentialStatements);
        if let Some(s) = &statements {
            self.sequential_labels(root, s);
        }
        self.declarative_part(root, node);
        let top = statements.map(|s| self.sequential(&s)).unwrap_or_default();
        for (decl, key) in std::mem::take(&mut self.pending_labels) {
            if let Some(&id) = self.map.stmt_of.get(&key) {
                self.tree.decls[decl.0 as usize].src = Src::Stmt(id);
            }
        }
        (top, sensitivity)
    }

    /// The concurrent statements of an entity or architecture.
    pub fn concurrent_body(&mut self, unit: &SyntaxNode) -> Vec<StmtId> {
        self.region(None, Owner::Body);
        child(unit, K::ConcurrentStatements)
            .map(|s| self.concurrent(&s))
            .unwrap_or_default()
    }

    /// Labels of every sequential statement in a body, in preorder.
    fn sequential_labels(&mut self, root: RegionId, statements: &SyntaxNode) {
        let mut stack = vec![statements.clone()];
        let mut found = Vec::new();
        while let Some(node) = stack.pop() {
            for s in node.children() {
                if is_statement(s.kind())
                    && let Some(name) = label_of(&s)
                {
                    found.push((name, s.clone()));
                }
                if matches!(
                    s.kind(),
                    K::IfStatement
                        | K::IfBranch
                        | K::CaseStatement
                        | K::CaseStatementAlternative
                        | K::LoopStatement
                        | K::SequentialStatements
                ) {
                    stack.push(s);
                }
            }
        }
        found.sort_by_key(|(_, s)| s.text_range().start);
        for (name, s) in found {
            // Patched to the statement once it is lowered.
            let d = self.decl(
                root,
                Some(name),
                DeclKind::Label(label_class(s.kind())),
                Src::Stmt(StmtId(u32::MAX)),
                0,
                DeclData::None,
            );
            self.pending_labels.push((d, key(&s)));
        }
    }

    fn push_stmt(&mut self, node: &SyntaxNode, stmt: Stmt) -> StmtId {
        let id = StmtId(self.stmts.len() as u32);
        self.stmts.push(stmt);
        let k = key(node);
        self.map.stmts.push(k);
        self.map.stmt_of.insert(k, id);
        id
    }

    fn sequential(&mut self, statements: &SyntaxNode) -> Vec<StmtId> {
        statements
            .children()
            .filter(|s| is_statement(s.kind()))
            .filter_map(|s| self.sequential_statement(&s))
            .collect()
    }

    fn sequential_statement(&mut self, node: &SyntaxNode) -> Option<StmtId> {
        let label = label_of(node);
        let kind = match node.kind() {
            K::WaitStatement => {
                let on = child(node, K::SensitivityClause)
                    .and_then(|c| child(&c, K::SensitivityList))
                    .map(|l| l.children().map(|n| self.expr(&n)).collect())
                    .unwrap_or_default();
                let until = child(node, K::ConditionClause)
                    .map(|c| self.expr_opt(c.children().next().as_ref()));
                let timeout = child(node, K::TimeoutClause)
                    .map(|c| self.expr_opt(c.children().next().as_ref()));
                StmtKind::Wait { on, until, timeout }
            }
            K::AssertionStatement | K::ConcurrentAssertion => self.assertion(node),
            K::ReportStatement => StmtKind::Report {
                message: self.expr_opt(after(node, Kind::Report).as_ref()),
                severity: after(node, Kind::Severity).map(|n| self.expr(&n)),
            },
            K::SimpleSignalAssignment
            | K::ConditionalSignalAssignment
            | K::SelectedSignalAssignment => self.signal_assignment(node),
            K::SimpleForceAssignment | K::ConditionalForceAssignment => {
                let target = self.expr_opt(operand(node).as_ref());
                let mode = force_mode(node);
                let value = self.values(node, Kind::Force);
                StmtKind::Force {
                    target,
                    mode,
                    value,
                }
            }
            K::SelectedForceAssignment => {
                let (selector, matching, target) = self.selected_head(node);
                let mode = force_mode(node);
                let value = self.selected_values(node, selector, matching);
                StmtKind::Force {
                    target,
                    mode,
                    value,
                }
            }
            K::SimpleReleaseAssignment => StmtKind::Release {
                target: self.expr_opt(operand(node).as_ref()),
                mode: force_mode(node),
            },
            K::SimpleVariableAssignment | K::ConditionalVariableAssignment => {
                let target = self.expr_opt(operand(node).as_ref());
                let value = self.values(node, Kind::Assign);
                StmtKind::VariableAssign { target, value }
            }
            K::SelectedVariableAssignment => {
                let (selector, matching, target) = self.selected_head(node);
                let value = self.selected_values(node, selector, matching);
                StmtKind::VariableAssign { target, value }
            }
            K::ProcedureCallStatement => StmtKind::Call(self.expr_opt(operand(node).as_ref())),
            K::IfStatement => {
                let branches = node
                    .children()
                    .filter(|n| n.kind() == K::IfBranch)
                    .map(|b| {
                        let condition = b
                            .children()
                            .find(|n| n.kind() != K::SequentialStatements)
                            .map(|c| self.expr(&c));
                        let body = child(&b, K::SequentialStatements)
                            .map(|s| self.sequential(&s))
                            .unwrap_or_default();
                        (condition, body)
                    })
                    .collect();
                StmtKind::If { branches }
            }
            K::CaseStatement => {
                let matching = has_token(node, Kind::Question);
                let selector = self.expr_opt(after(node, Kind::Case).as_ref());
                let alternatives: Vec<_> = node
                    .children()
                    .filter(|n| n.kind() == K::CaseStatementAlternative)
                    .map(|a| {
                        let choices = self.choices(child(&a, K::Choices).as_ref());
                        let body = child(&a, K::SequentialStatements)
                            .map(|s| self.sequential(&s))
                            .unwrap_or_default();
                        (choices, body)
                    })
                    .collect();
                self.check_others(node, alternatives.iter().map(|(c, _)| c.as_slice()));
                StmtKind::Case {
                    matching,
                    selector,
                    alternatives,
                }
            }
            K::LoopStatement => return Some(self.loop_statement(node, label)),
            K::NextStatement | K::ExitStatement => {
                let target = crate::syntax::ast::loop_label(node)
                    .and_then(|n| first_token(&n))
                    .and_then(|t| designator(&t));
                let condition = after(node, Kind::When).map(|n| self.expr(&n));
                if node.kind() == K::NextStatement {
                    StmtKind::Next {
                        label: target,
                        condition,
                    }
                } else {
                    StmtKind::Exit {
                        label: target,
                        condition,
                    }
                }
            }
            K::ReturnStatement => StmtKind::Return(operand(node).map(|n| self.expr(&n))),
            K::NullStatement => StmtKind::Null,
            _ => return None,
        };
        Some(self.push_stmt(
            node,
            Stmt {
                label,
                postponed: false,
                kind,
            },
        ))
    }

    fn loop_statement(&mut self, node: &SyntaxNode, label: Option<Name>) -> StmtId {
        // Reserve the id first: the loop's region refers to it.
        let id = self.push_stmt(
            node,
            Stmt {
                label,
                postponed: false,
                kind: StmtKind::Null,
            },
        );
        let scheme = child(node, K::IterationScheme);
        let outer = self.scope;
        let scheme = match scheme {
            Some(s) if has_token(&s, Kind::While) => {
                Scheme::While(self.expr_opt(after(&s, Kind::While).as_ref()))
            }
            Some(s) => {
                let r = self.region(Some(outer), Owner::Loop { stmt: id });
                let p = child(&s, K::ParameterSpecification);
                let range = self.expr_opt(p.as_ref().and_then(|p| after(p, Kind::In)).as_ref());
                let parameter = self.decl(
                    r,
                    p.as_ref().and_then(defining_name),
                    DeclKind::LoopParameter,
                    Src::Stmt(id),
                    0,
                    DeclData::Parameter(range),
                );
                self.scope = r;
                Scheme::For {
                    region: r,
                    parameter,
                }
            }
            None => Scheme::Forever,
        };
        let body = child(node, K::SequentialStatements)
            .map(|s| self.sequential(&s))
            .unwrap_or_default();
        self.scope = outer;
        self.stmts[id.0 as usize].kind = StmtKind::Loop { scheme, body };
        id
    }

    fn assertion(&mut self, node: &SyntaxNode) -> StmtKind {
        StmtKind::Assert {
            condition: self.expr_opt(after(node, Kind::Assert).as_ref()),
            report: after(node, Kind::Report).map(|n| self.expr(&n)),
            severity: after(node, Kind::Severity).map(|n| self.expr(&n)),
        }
    }

    /// `with selector select [?] target`
    fn selected_head(&mut self, node: &SyntaxNode) -> (ExprId, bool, ExprId) {
        let selector = self.expr_opt(after(node, Kind::With).as_ref());
        let target = self.expr_opt(after(node, Kind::Select).as_ref());
        (selector, has_token(node, Kind::Question), target)
    }

    fn delay(&mut self, node: &SyntaxNode) -> Option<Delay> {
        let d = child(node, K::DelayMechanism)?;
        Some(if has_token(&d, Kind::Transport) {
            Delay::Transport
        } else {
            Delay::Inertial {
                reject: after(&d, Kind::Reject).map(|n| self.expr(&n)),
            }
        })
    }

    fn signal_assignment(&mut self, node: &SyntaxNode) -> StmtKind {
        let selected = matches!(
            node.kind(),
            K::SelectedSignalAssignment | K::ConcurrentSelectedSignalAssignment
        );
        let (head, target) = if selected {
            let (s, m, t) = self.selected_head(node);
            (Some((s, m)), t)
        } else {
            (None, self.expr_opt(operand(node).as_ref()))
        };
        let guarded = has_token(node, Kind::Guarded);
        let delay = self.delay(node);
        let value = if let Some((selector, matching)) = head {
            let alternatives = child(node, K::SelectedWaveforms)
                .map(|l| {
                    l.children()
                        .filter(|n| n.kind() == K::SelectedWaveform)
                        .map(|w| {
                            let waveform = self.waveform(child(&w, K::Waveform).as_ref());
                            let choices = self.choices(child(&w, K::Choices).as_ref());
                            (waveform, choices)
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            self.check_others(node, alternatives.iter().map(|(_, c)| c.as_slice()));
            Waveforms::Selected {
                selector,
                matching,
                alternatives,
            }
        } else if let Some(list) = child(node, K::ConditionalWaveforms) {
            Waveforms::Conditional(
                list.children()
                    .filter(|n| n.kind() == K::ConditionalWaveform)
                    .map(|c| {
                        let waveform = self.waveform(child(&c, K::Waveform).as_ref());
                        let condition = after(&c, Kind::When).map(|n| self.expr(&n));
                        (waveform, condition)
                    })
                    .collect(),
            )
        } else {
            Waveforms::Simple(self.waveform(child(node, K::Waveform).as_ref()))
        };
        StmtKind::SignalAssign {
            target,
            guarded,
            delay,
            value,
        }
    }

    fn waveform(&mut self, node: Option<&SyntaxNode>) -> Waveform {
        let Some(node) = node else {
            return Waveform::Elements(Vec::new());
        };
        if has_token(node, Kind::Unaffected) {
            return Waveform::Unaffected;
        }
        Waveform::Elements(
            node.children()
                .filter(|n| n.kind() == K::WaveformElement)
                .map(|e| {
                    let value = self.expr_opt(e.children().next().as_ref());
                    let time = after(&e, Kind::After).map(|n| self.expr(&n));
                    (value, time)
                })
                .collect(),
        )
    }

    /// The value after `keyword` (`:=` or `force`): an expression or
    /// conditional expressions.
    fn values(&mut self, node: &SyntaxNode, keyword: Kind) -> Values {
        if let Some(list) = child(node, K::ConditionalExpressions) {
            return Values::Conditional(
                list.children()
                    .filter(|n| n.kind() == K::ConditionalExpression)
                    .map(|c| {
                        let value = self.expr_opt(c.children().next().as_ref());
                        let condition = after(&c, Kind::When).map(|n| self.expr(&n));
                        (value, condition)
                    })
                    .collect(),
            );
        }
        Values::Simple(self.expr_opt(after(node, keyword).as_ref()))
    }

    fn selected_values(&mut self, node: &SyntaxNode, selector: ExprId, matching: bool) -> Values {
        let alternatives: Vec<_> = child(node, K::SelectedExpressions)
            .map(|l| {
                l.children()
                    .filter(|n| n.kind() == K::SelectedExpression)
                    .map(|e| {
                        let value = self.expr_opt(e.children().next().as_ref());
                        let choices = self.choices(child(&e, K::Choices).as_ref());
                        (value, choices)
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.check_others(node, alternatives.iter().map(|(_, c)| c.as_slice()));
        Values::Selected {
            selector,
            matching,
            alternatives,
        }
    }

    fn choices(&mut self, node: Option<&SyntaxNode>) -> Vec<Choice> {
        let Some(node) = node else {
            return Vec::new();
        };
        node.children_with_tokens()
            .filter_map(|e| match e {
                SyntaxElement::Token(t) if t.kind() == Kind::Others && !t.is_missing() => {
                    Some(Choice::Others)
                }
                SyntaxElement::Token(_) => None,
                SyntaxElement::Node(n) => Some(Choice::Expr(self.expr(&n))),
            })
            .collect()
    }

    /// `others` may only be the single choice of the last alternative.
    fn check_others<'c>(
        &mut self,
        node: &SyntaxNode,
        alternatives: impl Iterator<Item = &'c [Choice]>,
    ) {
        let alternatives: Vec<&[Choice]> = alternatives.collect();
        let n = alternatives.len();
        let misplaced = alternatives.iter().enumerate().any(|(i, choices)| {
            choices.contains(&Choice::Others) && (i + 1 != n || choices.len() != 1)
        });
        if misplaced {
            let range = others_range(node).unwrap_or_else(|| node.text_range());
            self.problem(
                code::OTHERS_NOT_LAST,
                range,
                "'others' must be the only choice of the last alternative".to_owned(),
            );
        }
    }

    fn concurrent(&mut self, statements: &SyntaxNode) -> Vec<StmtId> {
        statements
            .children()
            .filter(|s| is_statement(s.kind()))
            .filter_map(|s| self.concurrent_statement(&s))
            .collect()
    }

    fn item_region(&self, node: &SyntaxNode) -> RegionId {
        self.ast_id(node)
            .and_then(|ast| self.items?.region_of_ast(ast))
            .unwrap_or(ItemTree::ROOT)
    }

    fn generate_body(&mut self, body: Option<SyntaxNode>) -> Vec<StmtId> {
        body.and_then(|b| child(&b, K::ConcurrentStatements))
            .map(|s| self.concurrent(&s))
            .unwrap_or_default()
    }

    fn concurrent_statement(&mut self, node: &SyntaxNode) -> Option<StmtId> {
        let label = label_of(node);
        let postponed = first_token(node).is_some_and(|t| t.kind() == Kind::Postponed);
        let kind = match node.kind() {
            K::ProcessStatement => StmtKind::Process {
                ast: self.ast_id(node)?,
            },
            K::BlockStatement => {
                let region = self.item_region(node);
                let guard = after(node, Kind::LeftParen).map(|n| self.expr(&n));
                let header = child(node, K::BlockHeader);
                let generic_map = header
                    .as_ref()
                    .and_then(|h| child(h, K::GenericMapAspect))
                    .map(|m| self.map_aspect(&m));
                let port_map = header
                    .as_ref()
                    .and_then(|h| child(h, K::PortMapAspect))
                    .map(|m| self.map_aspect(&m));
                let body = child(node, K::ConcurrentStatements)
                    .map(|s| self.concurrent(&s))
                    .unwrap_or_default();
                StmtKind::Block {
                    region,
                    guard,
                    generic_map,
                    port_map,
                    body,
                }
            }
            K::ConcurrentProcedureCall => StmtKind::Call(self.expr_opt(operand(node).as_ref())),
            K::ConcurrentAssertion => self.assertion(node),
            K::ConcurrentSimpleSignalAssignment
            | K::ConcurrentConditionalSignalAssignment
            | K::ConcurrentSelectedSignalAssignment => self.signal_assignment(node),
            K::ComponentInstantiation => {
                let unit = child(node, K::InstantiatedUnit);
                let keyword = unit.as_ref().and_then(first_token).map(|t| t.kind());
                let name = unit.as_ref().and_then(|u| u.children().next());
                let name = self.expr_opt(name.as_ref());
                let unit = match keyword {
                    Some(Kind::Entity) => InstantiatedUnit::Entity {
                        name,
                        architecture: unit
                            .as_ref()
                            .and_then(|u| after(u, Kind::LeftParen))
                            .and_then(|n| first_token(&n))
                            .and_then(|t| designator(&t)),
                    },
                    Some(Kind::Configuration) => InstantiatedUnit::Configuration(name),
                    k => InstantiatedUnit::Component {
                        name,
                        keyword: k == Some(Kind::Component),
                    },
                };
                let generic_map = child(node, K::GenericMapAspect).map(|m| self.map_aspect(&m));
                let port_map = child(node, K::PortMapAspect).map(|m| self.map_aspect(&m));
                StmtKind::Instance {
                    unit,
                    generic_map,
                    port_map,
                }
            }
            K::AmbiguousInstantiationOrCall => {
                StmtKind::InstanceOrCall(self.expr_opt(operand(node).as_ref()))
            }
            K::ForGenerate => {
                let region = self.item_region(node);
                let parameter = self.ast_id(node).and_then(|ast| {
                    let items = self.items?;
                    items
                        .decls_of_ast(ast)
                        .find(|&d| items.decl(d).kind == DeclKind::GenerateParameter)
                });
                let body = self.generate_body(child(node, K::GenerateStatementBody));
                StmtKind::ForGenerate {
                    region,
                    parameter,
                    body,
                }
            }
            K::IfGenerate => {
                let alternatives = node
                    .children()
                    .filter(|n| n.kind() == K::IfGenerateBranch)
                    .map(|b| {
                        let condition = b
                            .children()
                            .find(|n| !matches!(n.kind(), K::Label | K::GenerateStatementBody))
                            .map(|c| self.expr(&c));
                        let region = self.item_region(&b);
                        let body = self.generate_body(child(&b, K::GenerateStatementBody));
                        (condition, region, body)
                    })
                    .collect();
                StmtKind::IfGenerate { alternatives }
            }
            K::CaseGenerate => {
                let selector = self.expr_opt(after(node, Kind::Case).as_ref());
                let alternatives: Vec<_> = node
                    .children()
                    .filter(|n| n.kind() == K::CaseGenerateAlternative)
                    .map(|a| {
                        let choices = self.choices(child(&a, K::Choices).as_ref());
                        let region = self.item_region(&a);
                        let body = self.generate_body(child(&a, K::GenerateStatementBody));
                        (choices, region, body)
                    })
                    .collect();
                self.check_others(node, alternatives.iter().map(|(c, _, _)| c.as_slice()));
                StmtKind::CaseGenerate {
                    selector,
                    alternatives,
                }
            }
            K::PslDirective => StmtKind::Psl,
            _ => return None,
        };
        Some(self.push_stmt(
            node,
            Stmt {
                label,
                postponed,
                kind,
            },
        ))
    }

    // Expressions.

    fn alloc(&mut self, expr: Expr, node: Option<&SyntaxNode>) -> ExprId {
        let id = ExprId(self.exprs.len() as u32);
        self.exprs.push(expr);
        let k = node.map(key);
        self.map.exprs.push(k);
        if let Some(k) = k {
            self.map.expr_of.insert(k, id);
        }
        id
    }

    fn missing(&mut self) -> ExprId {
        self.alloc(Expr::Missing, None)
    }

    fn expr_opt(&mut self, node: Option<&SyntaxNode>) -> ExprId {
        match node {
            Some(n) => self.expr(n),
            None => self.missing(),
        }
    }

    fn subtype_opt(&mut self, node: Option<&SyntaxNode>) -> ExprId {
        match node {
            Some(n) => self.subtype(n),
            None => self.missing(),
        }
    }

    /// A subtype indication, or whatever expression stands in its place.
    fn subtype(&mut self, node: &SyntaxNode) -> ExprId {
        self.expr(node)
    }

    pub fn expr(&mut self, node: &SyntaxNode) -> ExprId {
        // Walk the left spine of chained names and binary operators
        // iteratively, then build each level bottom-up.
        let mut spine = Vec::new();
        let mut current = node.clone();
        while matches!(
            current.kind(),
            K::BinaryExpr | K::SelectedName | K::AttributeName | K::Application
        ) {
            let Some(first) = current.children().next() else {
                break;
            };
            spine.push(current);
            current = first;
        }
        let mut id = self.leaf(&current);
        for level in spine.into_iter().rev() {
            id = self.spine_level(&level, id);
        }
        id
    }

    fn spine_level(&mut self, node: &SyntaxNode, first: ExprId) -> ExprId {
        let expr = match node.kind() {
            K::BinaryExpr => {
                let op = first_token(node).and_then(|t| binary_op(t.kind()));
                let rhs = self.expr_opt(node.children().nth(1).as_ref());
                match op {
                    Some(op) => Expr::Binary {
                        op,
                        lhs: first,
                        rhs,
                    },
                    None => Expr::Missing,
                }
            }
            K::SelectedName => {
                let suffix = selected_suffix(node);
                let all = suffix.as_ref().is_some_and(|t| t.kind() == Kind::All);
                if let Some(t) = suffix.as_ref().filter(|t| t.kind() == Kind::StringLiteral) {
                    self.check_operator(t);
                }
                Expr::Selected {
                    prefix: first,
                    suffix: suffix.as_ref().and_then(designator),
                    all,
                }
            }
            K::AttributeName => {
                let signature = child(node, K::Signature).map(|s| self.signature(&s));
                let designator = tick_designator(node);
                Expr::Attribute {
                    prefix: first,
                    signature,
                    designator,
                }
            }
            _ => {
                let args = child(node, K::AssociationList)
                    .map(|l| self.assocs(&l))
                    .unwrap_or_default();
                Expr::Apply {
                    prefix: first,
                    args,
                }
            }
        };
        self.alloc(expr, Some(node))
    }

    fn leaf(&mut self, node: &SyntaxNode) -> ExprId {
        let expr = match node.kind() {
            K::Literal => {
                let token = first_token(node);
                Expr::Literal(self.literal(token.as_ref()))
            }
            K::PhysicalLiteral => {
                let token = first_token(node);
                let value = match token {
                    Some(t) => self.literal(Some(&t)),
                    None => Literal::Integer(1),
                };
                let unit = node.children().next();
                let unit = self.expr_opt(unit.as_ref());
                Expr::Physical { value, unit }
            }
            K::SimpleName => match first_token(node).and_then(|t| designator(&t)) {
                Some(n) => Expr::Name(n),
                None => Expr::Missing,
            },
            K::OperatorSymbol => match first_token(node) {
                Some(t) => {
                    self.check_operator(&t);
                    designator(&t).map_or(Expr::Missing, Expr::Name)
                }
                None => Expr::Missing,
            },
            K::QualifiedExpr => {
                let mut children = node.children();
                let mark = children.next();
                let operand = children.next();
                let mark = self.expr_opt(mark.as_ref());
                let operand = self.expr_opt(operand.as_ref());
                Expr::Qualified { mark, operand }
            }
            K::ExternalName => self.external_name(node),
            K::ParenExpr => Expr::Paren(self.expr_opt(node.children().next().as_ref())),
            K::Aggregate => self.aggregate(node),
            K::Allocator => Expr::Allocator(self.expr_opt(node.children().next().as_ref())),
            K::PrefixExpr => {
                let op = first_token(node).and_then(|t| unary_op(t.kind()));
                let operand = self.expr_opt(node.children().next().as_ref());
                match op {
                    Some(op) => Expr::Unary { op, operand },
                    None => Expr::Missing,
                }
            }
            K::RangeExpr => {
                let mut children = node.children();
                let left = children.next();
                let right = children.next();
                let direction = match first_token(node).map(|t| t.kind()) {
                    Some(Kind::Downto) => Direction::Downto,
                    _ => Direction::To,
                };
                let left = self.expr_opt(left.as_ref());
                let right = self.expr_opt(right.as_ref());
                Expr::Range {
                    left,
                    direction,
                    right,
                }
            }
            K::SubtypeIndication => Expr::Subtype(self.subtype_indication(node)),
            // Missing and error nodes and anything unexpected.
            _ => return self.missing(),
        };
        self.alloc(expr, Some(node))
    }

    fn literal(&mut self, token: Option<&SyntaxToken>) -> Literal {
        let Some(token) = token else {
            return Literal::Error;
        };
        let text = token.text();
        let decoded = match token.kind() {
            Kind::DecimalLiteral => literal::decimal(text),
            Kind::BasedLiteral => literal::based(text),
            Kind::CharacterLiteral => literal::character(text),
            Kind::StringLiteral => literal::string(text),
            Kind::BitStringLiteral => literal::bit_string(text),
            Kind::Null => Ok(Literal::Null),
            _ => Err(None),
        };
        match decoded {
            Ok(value) => value,
            Err(Some(e)) => {
                self.problem(e.code(), token.text_range(), e.message());
                Literal::Error
            }
            Err(None) => Literal::Error,
        }
    }

    fn external_name(&mut self, node: &SyntaxNode) -> Expr {
        let class = match node
            .child_tokens()
            .map(|t| t.kind())
            .find(|k| matches!(k, Kind::Constant | Kind::Signal | Kind::Variable))
        {
            Some(Kind::Constant) => ExternalClass::Constant,
            Some(Kind::Variable) => ExternalClass::Variable,
            _ => ExternalClass::Signal,
        };
        let mut kind = PathKind::Relative(0);
        let mut segments: Vec<PathSegment> = Vec::new();
        if let Some(path) = child(node, K::ExternalPathname) {
            let mut first = true;
            for e in path.children_with_tokens() {
                match e {
                    SyntaxElement::Token(t) if t.is_missing() || t.kind().is_trivia() => {}
                    SyntaxElement::Token(t) => match (std::mem::take(&mut first), t.kind()) {
                        (true, Kind::At) => kind = PathKind::Package,
                        (true, Kind::Dot) => kind = PathKind::Absolute,
                        (_, Kind::Caret) => {
                            if let PathKind::Relative(n) = &mut kind {
                                *n += 1;
                            }
                        }
                        (_, Kind::Identifier | Kind::ExtendedIdentifier) => {
                            segments.push(PathSegment {
                                name: designator(&t),
                                index: None,
                            });
                        }
                        _ => {}
                    },
                    SyntaxElement::Node(n) => {
                        let index = self.expr(&n);
                        if let Some(last) = segments.last_mut() {
                            last.index = Some(index);
                        }
                    }
                }
            }
        }
        let subtype = self.subtype_opt(child(node, K::SubtypeIndication).as_ref());
        Expr::External {
            class,
            path: ExternalPath { kind, segments },
            subtype,
        }
    }

    fn aggregate(&mut self, node: &SyntaxNode) -> Expr {
        let mut elements = Vec::new();
        for e in node
            .children()
            .filter(|n| n.kind() == K::ElementAssociation)
        {
            let choices_node = child(&e, K::Choices);
            let choices = choices_node.as_ref().map(|c| self.choices(Some(c)));
            let value = e.children().find(|n| n.kind() != K::Choices);
            let value = self.expr_opt(value.as_ref());
            elements.push(ElementAssoc { choices, value });
        }
        let named = elements.iter().position(|e| e.choices.is_some());
        if let Some(first) = named
            && let Some(bad) = elements[first..].iter().position(|e| e.choices.is_none())
        {
            let range = node
                .children()
                .filter(|n| n.kind() == K::ElementAssociation)
                .nth(first + bad)
                .map_or_else(|| node.text_range(), |n| n.text_range());
            self.problem(
                code::POSITIONAL_AFTER_NAMED,
                range,
                "positional association after a named association".to_owned(),
            );
        }
        let n = elements.len();
        let others = elements.iter().enumerate().any(|(i, e)| {
            e.choices
                .as_deref()
                .is_some_and(|c| c.contains(&Choice::Others) && (i + 1 != n || c.len() != 1))
        });
        if others {
            let range = others_range(node).unwrap_or_else(|| node.text_range());
            self.problem(
                code::OTHERS_NOT_LAST,
                range,
                "'others' must be the only choice of the last element association".to_owned(),
            );
        }
        Expr::Aggregate(elements)
    }

    fn assocs(&mut self, list: &SyntaxNode) -> Vec<Assoc> {
        let mut out = Vec::new();
        let mut named = false;
        let mut reported = false;
        for e in list
            .children()
            .filter(|n| n.kind() == K::AssociationElement)
        {
            let formal = child(&e, K::Formal).map(|f| {
                let inner = f.children().next();
                self.formal_part(inner.as_ref())
            });
            if formal.is_some() {
                named = true;
            } else if named && !reported {
                reported = true;
                self.problem(
                    code::POSITIONAL_AFTER_NAMED,
                    e.text_range(),
                    "positional association after a named association".to_owned(),
                );
            }
            let value = e.children().find(|n| n.kind() != K::Formal);
            let actual = if has_token(&e, Kind::Open) {
                Actual::Open
            } else if has_token(&e, Kind::Box) {
                Actual::Box
            } else if has_token(&e, Kind::Default) {
                Actual::Default
            } else if has_token(&e, Kind::Inertial) {
                Actual::Inertial(self.expr_opt(value.as_ref()))
            } else {
                Actual::Expr(self.expr_opt(value.as_ref()))
            };
            out.push(Assoc { formal, actual });
        }
        out
    }

    /// The formal part of an association. A string literal there is the
    /// operator symbol that names a generic function (LRM 6.5.7.1).
    fn formal_part(&mut self, node: Option<&SyntaxNode>) -> ExprId {
        let symbol = node
            .filter(|n| n.kind() == K::Literal)
            .and_then(first_token)
            .filter(|t| t.kind() == Kind::StringLiteral);
        match symbol.as_ref().and_then(designator) {
            Some(n) => self.alloc(Expr::Name(n), node),
            None => self.expr_opt(node),
        }
    }

    fn map_aspect(&mut self, aspect: &SyntaxNode) -> Vec<Assoc> {
        child(aspect, K::AssociationList)
            .map(|l| self.assocs(&l))
            .unwrap_or_default()
    }

    fn signature(&mut self, node: &SyntaxNode) -> Signature {
        let mut params = Vec::new();
        let mut result = None;
        let mut returned = false;
        for e in node.children_with_tokens() {
            match e {
                SyntaxElement::Token(t) if t.kind() == Kind::Return => returned = true,
                SyntaxElement::Token(_) => {}
                SyntaxElement::Node(n) if returned => result = Some(self.expr(&n)),
                SyntaxElement::Node(n) => params.push(self.expr(&n)),
            }
        }
        Signature { params, result }
    }

    fn subtype_indication(&mut self, node: &SyntaxNode) -> SubtypeIndication {
        let resolution = child(node, K::ResolutionIndication).map(|r| self.resolution(&r));
        let mark = node
            .children()
            .find(|n| is_name(n.kind()) || matches!(n.kind(), K::OperatorSymbol | K::Missing));
        let mark = self.expr_opt(mark.as_ref());
        let constraint = node
            .children()
            .find(|n| {
                matches!(
                    n.kind(),
                    K::RangeConstraint
                        | K::IndexConstraint
                        | K::ArrayConstraint
                        | K::RecordConstraint
                )
            })
            .map(|c| self.constraint(&c));
        SubtypeIndication {
            resolution,
            mark,
            constraint,
        }
    }

    fn resolution(&mut self, node: &SyntaxNode) -> Resolution {
        if let Some(a) = child(node, K::ArrayElementResolution) {
            return match child(&a, K::ResolutionIndication) {
                Some(r) => Resolution::Element(Box::new(self.resolution(&r))),
                None => Resolution::Missing,
            };
        }
        if let Some(r) = child(node, K::RecordResolution) {
            return Resolution::Record(
                r.children()
                    .filter(|n| n.kind() == K::RecordElementResolution)
                    .map(|e| {
                        let name = child(&e, K::SimpleName)
                            .and_then(|n| first_token(&n))
                            .and_then(|t| designator(&t));
                        let resolution = match child(&e, K::ResolutionIndication) {
                            Some(r) => self.resolution(&r),
                            None => Resolution::Missing,
                        };
                        (name, resolution)
                    })
                    .collect(),
            );
        }
        match node
            .children()
            .find(|n| is_name(n.kind()) || n.kind() == K::OperatorSymbol)
        {
            Some(n) => Resolution::Function(self.expr(&n)),
            None => Resolution::Missing,
        }
    }

    fn constraint(&mut self, node: &SyntaxNode) -> Constraint {
        match node.kind() {
            K::RangeConstraint => Constraint::Range(self.expr_opt(node.children().next().as_ref())),
            K::IndexConstraint => Constraint::Array {
                index: self.index_constraint(node),
                element: None,
            },
            K::ArrayConstraint => {
                let mut children = node.children();
                let index = children.next().and_then(|i| self.index_constraint(&i));
                let element = children.next().map(|e| Box::new(self.constraint(&e)));
                Constraint::Array { index, element }
            }
            K::RecordConstraint => Constraint::Record(
                node.children()
                    .filter(|n| n.kind() == K::RecordElementConstraint)
                    .map(|e| {
                        let name = child(&e, K::SimpleName)
                            .and_then(|n| first_token(&n))
                            .and_then(|t| designator(&t));
                        let constraint = e
                            .children()
                            .find(|n| {
                                matches!(
                                    n.kind(),
                                    K::IndexConstraint | K::ArrayConstraint | K::RecordConstraint
                                )
                            })
                            .map(|c| self.constraint(&c));
                        (name, constraint)
                    })
                    .collect(),
            ),
            _ => Constraint::Array {
                index: Some(Vec::new()),
                element: None,
            },
        }
    }

    /// The ranges of an index constraint, or None for `(open)`.
    fn index_constraint(&mut self, node: &SyntaxNode) -> Option<Vec<ExprId>> {
        if node.kind() != K::IndexConstraint {
            return Some(Vec::new());
        }
        if has_token(node, Kind::Open) {
            return None;
        }
        Some(node.children().map(|r| self.expr(&r)).collect())
    }
}

/// Context items of a design unit, or the items of a context declaration.
fn context_items(unit: &LibraryUnit) -> Vec<SyntaxNode> {
    let is_item = |n: &SyntaxNode| {
        matches!(
            n.kind(),
            K::LibraryClause | K::UseClause | K::ContextReference
        )
    };
    if let LibraryUnit::Context(c) = unit {
        return c.syntax().children().filter(is_item).collect();
    }
    unit.syntax()
        .parent()
        .map(|d| d.children().filter(is_item).collect())
        .unwrap_or_default()
}

fn defining_name(node: &SyntaxNode) -> Option<Name> {
    defining(node).and_then(|t| designator(&t))
}

fn force_mode(node: &SyntaxNode) -> Option<ForceMode> {
    node.child_tokens().find_map(|t| match t.kind() {
        Kind::In => Some(ForceMode::In),
        Kind::Out => Some(ForceMode::Out),
        _ => None,
    })
}

fn instances(spec: &SyntaxNode) -> Instances {
    let Some(list) = child(spec, K::InstantiationList) else {
        return Instances::List(Vec::new());
    };
    if has_token(&list, Kind::Others) {
        Instances::Others
    } else if has_token(&list, Kind::All) {
        Instances::All
    } else {
        Instances::List(
            list.children()
                .map(|n| first_token(&n).and_then(|t| designator(&t)))
                .collect(),
        )
    }
}

/// Range of the first `others` token below `node`.
fn others_range(node: &SyntaxNode) -> Option<std::ops::Range<usize>> {
    node.significant_tokens()
        .find(|t| t.kind() == Kind::Others)
        .map(|t| t.text_range())
}

fn selected_suffix(node: &SyntaxNode) -> Option<SyntaxToken> {
    let mut dot = false;
    for t in node.child_tokens() {
        if t.kind() == Kind::Dot {
            dot = true;
        } else if dot && !t.kind().is_trivia() {
            return (!t.is_missing()).then_some(t);
        }
    }
    None
}

fn tick_designator(node: &SyntaxNode) -> Option<Name> {
    let mut tick = false;
    for t in node.child_tokens() {
        if t.kind() == Kind::Tick {
            tick = true;
        } else if tick && !t.kind().is_trivia() {
            if t.is_missing() {
                return None;
            }
            return match t.kind() {
                Kind::Range => Some(Name::new("range")),
                Kind::Subtype => Some(Name::new("subtype")),
                _ => designator(&t),
            };
        }
    }
    None
}

/// The type mark of a subtype indication, or of a bare type mark such as a
/// function's result.
fn type_mark(node: Option<&SyntaxNode>) -> Mark {
    let name = match node {
        Some(n) if n.kind() == K::SubtypeIndication => n
            .children()
            .find(|c| is_name(c.kind()) || matches!(c.kind(), K::OperatorSymbol | K::Missing)),
        other => other.cloned(),
    };
    Mark {
        path: name.as_ref().and_then(target_path),
    }
}

/// The marks of the signature that is a direct child of `node`, if any.
fn signature_marks(node: &SyntaxNode) -> Option<SignatureMarks> {
    let signature = child(node, K::Signature)?;
    let mut marks = SignatureMarks {
        params: Vec::new(),
        result: None,
    };
    let mut returned = false;
    for e in signature.children_with_tokens() {
        match e {
            SyntaxElement::Token(t) if t.kind() == Kind::Return => returned = true,
            SyntaxElement::Token(_) => {}
            SyntaxElement::Node(n) if returned => marks.result = Some(type_mark(Some(&n))),
            SyntaxElement::Node(n) => marks.params.push(type_mark(Some(&n))),
        }
    }
    Some(marks)
}

/// The class of the label of a statement of kind `kind`.
fn label_class(kind: K) -> LabelClass {
    match kind {
        K::ProcessStatement => LabelClass::Process,
        K::BlockStatement => LabelClass::Block,
        K::ForGenerate | K::IfGenerate | K::CaseGenerate => LabelClass::Generate,
        K::LoopStatement => LabelClass::Loop,
        _ => LabelClass::Statement,
    }
}

/// The path of a simple or selected name that names a declaration, without
/// `all`; None for anything else.
fn target_path(node: &SyntaxNode) -> Option<Vec<Seg>> {
    use_path(node).filter(|segs| !segs.contains(&Seg::All))
}

/// The path of a use clause name, or None if it is not well formed.
fn use_path(node: &SyntaxNode) -> Option<Vec<Seg>> {
    let mut segs = Vec::new();
    let mut current = node.clone();
    loop {
        match current.kind() {
            K::SimpleName | K::OperatorSymbol => {
                segs.push(Seg::Name(designator(&first_token(&current)?)?));
                break;
            }
            K::SelectedName => {
                let suffix = selected_suffix(&current)?;
                segs.push(match suffix.kind() {
                    Kind::All => Seg::All,
                    _ => Seg::Name(designator(&suffix)?),
                });
                let prefix = current.children().next()?;
                current = prefix;
            }
            _ => return None,
        }
    }
    segs.reverse();
    Some(segs)
}

fn entity_class(kind: Kind) -> Option<EntityClass> {
    Some(match kind {
        Kind::Entity => EntityClass::Entity,
        Kind::Architecture => EntityClass::Architecture,
        Kind::Configuration => EntityClass::Configuration,
        Kind::Procedure => EntityClass::Procedure,
        Kind::Function => EntityClass::Function,
        Kind::Package => EntityClass::Package,
        Kind::Type => EntityClass::Type,
        Kind::Subtype => EntityClass::Subtype,
        Kind::Constant => EntityClass::Constant,
        Kind::Signal => EntityClass::Signal,
        Kind::Variable => EntityClass::Variable,
        Kind::Component => EntityClass::Component,
        Kind::Label => EntityClass::Label,
        Kind::Literal => EntityClass::Literal,
        Kind::Units => EntityClass::Units,
        Kind::Group => EntityClass::Group,
        Kind::File => EntityClass::File,
        Kind::Property => EntityClass::Property,
        Kind::Sequence => EntityClass::Sequence,
        _ => return None,
    })
}

fn unary_op(kind: Kind) -> Option<UnaryOp> {
    Some(match kind {
        Kind::Condition => UnaryOp::Condition,
        Kind::Plus => UnaryOp::Plus,
        Kind::Minus => UnaryOp::Minus,
        Kind::Abs => UnaryOp::Abs,
        Kind::Not => UnaryOp::Not,
        Kind::And => UnaryOp::And,
        Kind::Or => UnaryOp::Or,
        Kind::Nand => UnaryOp::Nand,
        Kind::Nor => UnaryOp::Nor,
        Kind::Xor => UnaryOp::Xor,
        Kind::Xnor => UnaryOp::Xnor,
        _ => return None,
    })
}

fn binary_op(kind: Kind) -> Option<BinaryOp> {
    use BinaryOp as B;
    Some(match kind {
        Kind::And => B::And,
        Kind::Or => B::Or,
        Kind::Nand => B::Nand,
        Kind::Nor => B::Nor,
        Kind::Xor => B::Xor,
        Kind::Xnor => B::Xnor,
        Kind::Equal => B::Eq,
        Kind::NotEqual => B::Ne,
        Kind::Less => B::Lt,
        Kind::LessEqual => B::Le,
        Kind::Greater => B::Gt,
        Kind::GreaterEqual => B::Ge,
        Kind::MatchEqual => B::MatchEq,
        Kind::MatchNotEqual => B::MatchNe,
        Kind::MatchLess => B::MatchLt,
        Kind::MatchLessEqual => B::MatchLe,
        Kind::MatchGreater => B::MatchGt,
        Kind::MatchGreaterEqual => B::MatchGe,
        Kind::Sll => B::Sll,
        Kind::Srl => B::Srl,
        Kind::Sla => B::Sla,
        Kind::Sra => B::Sra,
        Kind::Rol => B::Rol,
        Kind::Ror => B::Ror,
        Kind::Plus => B::Add,
        Kind::Minus => B::Sub,
        Kind::Ampersand => B::Concat,
        Kind::Star => B::Mul,
        Kind::Slash => B::Div,
        Kind::Mod => B::Mod,
        Kind::Rem => B::Rem,
        Kind::Power => B::Pow,
        _ => return None,
    })
}
