//! The declarations of a file as a tree: its design units, the
//! declarations of their regions, and the labelled statements, processes
//! and subprogram bodies with what they declare.
use super::marks::defining_names;
use crate::base::FastMap;
use crate::db::{Db, SourceFile, parse};
use crate::hir::{
    self, BodyId, DeclId, DeclKind, EntryKind, ItemTree, LabelClass, ListKind, RegionId, Src,
    TypeKind,
};
use crate::index::{self, AstPtr, FileAstId, UnitKind, UnitSource};
use crate::resolve::{self, Arena};
use std::ops::Range;
use std::sync::Arc;

/// The kind of a symbol, as the language server protocol numbers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SymbolKind {
    Module = 2,
    Namespace = 3,
    Package = 4,
    Class = 5,
    Method = 6,
    Property = 7,
    Field = 8,
    Enum = 10,
    Interface = 11,
    Function = 12,
    Variable = 13,
    Constant = 14,
    Object = 19,
    EnumMember = 22,
    Struct = 23,
    Event = 24,
    Operator = 25,
    TypeParameter = 26,
}

/// One declaration of a file with the declarations within it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Symbol {
    /// The name as written.
    pub name: String,
    pub kind: SymbolKind,
    /// The declaration, statement or design unit, in bytes.
    pub range: Range<usize>,
    /// Its defining name, within `range`.
    pub selection: Range<usize>,
    pub children: Vec<Symbol>,
}

/// The symbols of the design units of `file`, in order.
pub fn file_symbols(db: &dyn Db, file: SourceFile) -> Arc<Vec<Symbol>> {
    file_symbols_query(db, file)
}

#[salsa::tracked(returns(clone))]
pub fn file_symbols_query(db: &dyn Db, file: SourceFile) -> Arc<Vec<Symbol>> {
    db.note_execution("file symbols");
    let mut out = Vec::new();
    for s in index::file_units(db, file).units().iter() {
        let unit = UnitSource { file, ast: s.ast };
        if let Some(symbol) = unit_symbol(db, unit, s.kind) {
            out.push(symbol);
        }
    }
    Arc::new(out)
}

fn unit_symbol(db: &dyn Db, unit: UnitSource, kind: UnitKind) -> Option<Symbol> {
    let tree = &parse(db, unit.file).tree;
    let node = index::ast_id_map(db, unit.file)
        .ptr(unit.ast)?
        .to_node(tree)?;
    let lib = crate::syntax::ast::LibraryUnit::cast(node.clone())?;
    let name = lib.name()?;
    let kind = match kind {
        UnitKind::Entity => SymbolKind::Interface,
        UnitKind::Architecture => SymbolKind::Class,
        UnitKind::Package | UnitKind::PackageBody | UnitKind::PackageInstance => {
            SymbolKind::Package
        }
        UnitKind::Configuration => SymbolKind::Module,
        UnitKind::Context => SymbolKind::Namespace,
    };
    let mut b = Build::new(db, unit);
    let item_tree = hir::item_tree(db, unit);
    let children = b.region(Arena::Unit(unit), &item_tree, ItemTree::ROOT);
    let range = node.text_range();
    let selection = name.text_range();
    Some(Symbol {
        name: name.text().to_owned(),
        kind,
        range: range.start.min(selection.start)..range.end.max(selection.end),
        selection,
        children,
    })
}

struct Build<'a> {
    db: &'a dyn Db,
    unit: UnitSource,
    text: Arc<str>,
    nodes: resolve::Nodes,
    /// The defining name of each declaration, by arena.
    names: FastMap<Arena, FastMap<DeclId, Range<usize>>>,
    /// The body of each process and subprogram body of the unit, by its
    /// syntax node.
    bodies: FastMap<FileAstId, BodyId>,
    /// The alternative regions of each if and case generate, by arena.
    alternatives: FastMap<Arena, FastMap<FileAstId, Vec<RegionId>>>,
}

impl<'a> Build<'a> {
    fn new(db: &'a dyn Db, unit: UnitSource) -> Self {
        let bodies = crate::infer::arenas(db, unit)
            .into_iter()
            .filter_map(|a| match a {
                Arena::Body(b @ (BodyId::Process(_, ast) | BodyId::Subprogram(_, ast))) => {
                    Some((ast, b))
                }
                _ => None,
            })
            .collect();
        Self {
            db,
            unit,
            text: unit.file.text(db),
            nodes: resolve::Nodes::default(),
            names: FastMap::default(),
            bodies,
            alternatives: FastMap::default(),
        }
    }

    fn name_of(&mut self, arena: Arena, d: DeclId) -> Option<Range<usize>> {
        if !self.names.contains_key(&arena) {
            let found = defining_names(self.db, &self.nodes, arena)
                .into_iter()
                .map(|(id, _, r)| (id, r))
                .collect();
            self.names.insert(arena, found);
        }
        self.names[&arena].get(&d).cloned()
    }

    /// The symbols of the entries of a region, interface lists included.
    fn region(&mut self, arena: Arena, tree: &ItemTree, r: RegionId) -> Vec<Symbol> {
        let mut out: Vec<Symbol> = Vec::new();
        // The literals and units of a type nest under it.
        let mut last_type: Option<(FileAstId, usize)> = None;
        for entry in &tree.region(r).entries {
            match entry.kind {
                EntryKind::Decl(d) => {
                    let decl = tree.decl(d);
                    if matches!(
                        decl.kind,
                        DeclKind::EnumLiteral | DeclKind::PhysicalUnit { .. }
                    ) && let (Src::Ast(a), Some((t, i))) = (decl.src, last_type)
                        && a == t
                    {
                        if let Some(s) = self.decl(arena, tree, d) {
                            out[i].children.push(s);
                        }
                        continue;
                    }
                    if let Some(s) = self.decl(arena, tree, d) {
                        if let (DeclKind::Type(_), Src::Ast(a)) = (&decl.kind, decl.src) {
                            last_type = Some((a, out.len()));
                        }
                        out.push(s);
                    }
                }
                EntryKind::Interface(i) => out.extend(self.region(arena, tree, i)),
                EntryKind::ImplicitOps(_) | EntryKind::Library(_) => {}
            }
        }
        // As written: a region lists labels apart from declarations.
        out.sort_by_key(|s| s.range.start);
        out
    }

    fn decl(&mut self, arena: Arena, tree: &ItemTree, d: DeclId) -> Option<Symbol> {
        let decl = tree.decl(d);
        let selection = self.name_of(arena, d)?;
        let kind = kind_of(&decl.kind, decl.name.as_ref().map(|n| n.as_str()));
        let range = match decl.src {
            Src::Ast(a)
                if !matches!(
                    decl.kind,
                    DeclKind::EnumLiteral | DeclKind::PhysicalUnit { .. }
                ) =>
            {
                self.node_range(a)
            }
            Src::Stmt(s) => match arena {
                Arena::Body(b) => hir::body_with_source_map(self.db, b)
                    .1
                    .stmt_node(s)
                    .map(|(start, end, _)| start..end),
                Arena::Unit(_) => None,
            },
            _ => None,
        }
        .unwrap_or_else(|| selection.clone());
        let mut children = Vec::new();
        if let Some(r) = decl.region {
            children.extend(self.region(arena, tree, r));
        }
        if let Src::Ast(a) = decl.src {
            if matches!(decl.kind, DeclKind::Label(_)) {
                // The regions of a labelled block, generate or process.
                children.extend(self.statement(arena, tree, a));
            }
            if let Some(&b) = self.bodies.get(&a) {
                let body = hir::body(self.db, b);
                children.extend(self.region(Arena::Body(b), &body.locals, ItemTree::ROOT));
            }
        }
        children.sort_by_key(|s| s.range.start);
        Some(Symbol {
            name: self.text[selection.clone()].to_owned(),
            kind,
            range: range.start.min(selection.start)..range.end.max(selection.end),
            selection,
            children,
        })
    }

    /// The symbols of the regions of the statement `ast` of a tree: a block
    /// or for generate's own region, each alternative of an if or case
    /// generate.
    fn statement(&mut self, arena: Arena, tree: &ItemTree, ast: FileAstId) -> Vec<Symbol> {
        let mut out = Vec::new();
        if let Some(r) = tree.region_of_ast(ast) {
            out.extend(self.region(arena, tree, r));
        }
        let alternatives = self
            .alternatives
            .entry(arena)
            .or_insert_with(|| {
                let mut by: FastMap<FileAstId, Vec<RegionId>> = FastMap::default();
                for i in 0..tree.regions.len() {
                    let r = RegionId(i as u32);
                    if let Some(a) = tree.alternative(r) {
                        by.entry(a.statement).or_default().push(r);
                    }
                }
                by
            })
            .get(&ast)
            .cloned()
            .unwrap_or_default();
        for r in alternatives {
            out.extend(self.region(arena, tree, r));
        }
        out
    }

    fn node_range(&self, ast: FileAstId) -> Option<Range<usize>> {
        let ptr: AstPtr = index::ast_id_map(self.db, self.unit.file).ptr(ast)?.clone();
        Some(ptr.range)
    }
}

fn kind_of(kind: &DeclKind, name: Option<&str>) -> SymbolKind {
    match kind {
        DeclKind::Type(TypeKind::Record) => SymbolKind::Struct,
        DeclKind::Type(TypeKind::Enumeration) => SymbolKind::Enum,
        DeclKind::Type(_) | DeclKind::Subtype => SymbolKind::Class,
        DeclKind::Constant { .. } | DeclKind::PhysicalUnit { .. } => SymbolKind::Constant,
        DeclKind::Signal(_)
        | DeclKind::Variable { .. }
        | DeclKind::File
        | DeclKind::Alias { .. }
        | DeclKind::Guard
        | DeclKind::GenerateParameter
        | DeclKind::LoopParameter => SymbolKind::Variable,
        DeclKind::Attribute => SymbolKind::Property,
        DeclKind::Component => SymbolKind::Interface,
        DeclKind::Subprogram { .. } | DeclKind::InterfaceSubprogram { .. }
            if name.is_some_and(|n| n.starts_with('"')) =>
        {
            SymbolKind::Operator
        }
        DeclKind::Subprogram { .. } | DeclKind::InterfaceSubprogram { .. } => SymbolKind::Function,
        DeclKind::Package { .. }
        | DeclKind::PackageBody
        | DeclKind::PackageInstance
        | DeclKind::InterfacePackage { .. } => SymbolKind::Package,
        DeclKind::InterfaceObject { list, .. } => match list {
            ListKind::Generic => SymbolKind::Constant,
            ListKind::Port => SymbolKind::Field,
            ListKind::Parameter => SymbolKind::Variable,
        },
        DeclKind::InterfaceType => SymbolKind::TypeParameter,
        DeclKind::GroupTemplate { .. } | DeclKind::Group => SymbolKind::Namespace,
        DeclKind::Label(c) => match c {
            LabelClass::Process => SymbolKind::Event,
            LabelClass::Block | LabelClass::Generate => SymbolKind::Namespace,
            LabelClass::Loop | LabelClass::Statement => SymbolKind::Object,
        },
        DeclKind::EnumLiteral => SymbolKind::EnumMember,
        DeclKind::Field => SymbolKind::Field,
        DeclKind::AttributeSpec { .. }
        | DeclKind::Disconnection
        | DeclKind::ConfigurationSpec { .. } => SymbolKind::Method,
    }
}
