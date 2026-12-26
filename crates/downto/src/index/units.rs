//! Design units per file and per library, and memoised unit lookup.
use super::{AstIdMap, FileAstId, Issue, Loc, Site, UnitId, UnitKind, UnitSource, code};
use crate::Kind;
use crate::base::Name;
use crate::db::{Db, ManifestUnit, Origin, Project, Shared, SourceFile, parse, shared};
use crate::syntax::ast::{self, AstNode, LibraryUnit};
use crate::syntax::{SyntaxKind, SyntaxNode};
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::{Arc, OnceLock};

#[salsa::tracked(returns(clone))]
pub fn ast_id_map(db: &dyn Db, file: SourceFile) -> Arc<AstIdMap> {
    db.note_execution("ast_id_map");
    static SHARED: Shared<Arc<AstIdMap>> = OnceLock::new();
    shared(&SHARED, "bundled AST ids", db, file, || {
        Arc::new(AstIdMap::from_tree(&parse(db, file).tree))
    })
}

/// One segment of a selected name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Seg {
    Name(Name),
    All,
    /// A character literal or operator symbol suffix.
    Other,
}

/// `[library.]name` after `of` or `new`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Target {
    pub library: Option<Name>,
    pub name: Name,
}

/// One context item. A name that is not well formed is `None` so that the
/// ordinals of the others still locate them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ContextItem {
    Library(Vec<Option<Name>>),
    Use(Vec<Option<Vec<Seg>>>),
    Context(Vec<Option<Vec<Seg>>>),
}

/// `entity name[(architecture)]` or `configuration name` in an entity aspect
/// or a direct instantiation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnitRef {
    pub configuration: bool,
    pub path: Vec<Name>,
    pub architecture: Option<Name>,
}

/// Offset-free summary of one design unit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnitStub {
    pub kind: UnitKind,
    pub name: Name,
    pub ast: FileAstId,
    /// Position among the design units of the file.
    pub ordinal: u32,
    pub target: Option<Target>,
    /// Context clause items, or the items of a context declaration.
    pub context: Vec<ContextItem>,
    /// Whether context items precede a context declaration, which has none
    /// but its own (LRM 13.1).
    pub preceded: bool,
    pub refs: Vec<Option<UnitRef>>,
    /// The architecture of a configuration's block configuration.
    pub config_arch: Option<Name>,
    /// The names of the constants the text of the unit declares without a
    /// value, in nested declarative parts and bodies too: the deferred
    /// constants (LRM 6.4.2.2), and those that are errors.
    pub deferred: Vec<Name>,
}

#[derive(Debug, Default, PartialEq, Eq, Hash)]
pub struct FileUnits {
    units: Vec<UnitStub>,
    /// Per AST id: the index of its unit in `units`.
    by_ast: BTreeMap<FileAstId, usize>,
}

impl FileUnits {
    pub fn new(units: Vec<UnitStub>) -> Self {
        let mut by_ast = BTreeMap::new();
        for (i, u) in units.iter().enumerate() {
            by_ast.entry(u.ast).or_insert(i);
        }
        Self { units, by_ast }
    }
    /// The units of the file in source order.
    pub fn units(&self) -> &[UnitStub] {
        &self.units
    }
    pub fn get(&self, ast: FileAstId) -> Option<&UnitStub> {
        self.units.get(*self.by_ast.get(&ast)?)
    }
}

fn is_identifier(kind: Kind) -> bool {
    matches!(kind, Kind::Identifier | Kind::ExtendedIdentifier)
}

/// Segments of a simple or selected name with the range of each.
pub(crate) fn path(node: &SyntaxNode) -> Option<Vec<(Seg, Range<usize>)>> {
    match node.kind() {
        SyntaxKind::SimpleName => {
            let t = ast::SimpleName::cast(node.clone())?.token()?;
            is_identifier(t.kind()).then(|| vec![(Seg::Name(Name::new(t.text())), t.text_range())])
        }
        SyntaxKind::SelectedName => {
            let selected = ast::SelectedName::cast(node.clone())?;
            let mut segs = path(&selected.prefix()?)?;
            let suffix = selected.suffix()?;
            let seg = match suffix.kind() {
                k if is_identifier(k) => Seg::Name(Name::new(suffix.text())),
                Kind::All => Seg::All,
                _ => Seg::Other,
            };
            segs.push((seg, suffix.text_range()));
            Some(segs)
        }
        _ => None,
    }
}

fn names(segs: Vec<(Seg, Range<usize>)>) -> Option<Vec<Name>> {
    segs.into_iter()
        .map(|(s, _)| match s {
            Seg::Name(n) => Some(n),
            _ => None,
        })
        .collect()
}

/// The name nodes of a context item, in order.
pub(crate) fn item_names(item: &SyntaxNode) -> Vec<SyntaxNode> {
    item.children()
        .filter(|n| matches!(n.kind(), SyntaxKind::SimpleName | SyntaxKind::SelectedName))
        .collect()
}

fn is_item(n: &SyntaxNode) -> bool {
    matches!(
        n.kind(),
        SyntaxKind::LibraryClause | SyntaxKind::UseClause | SyntaxKind::ContextReference
    )
}

/// The byte range of the context items before a library unit, if any.
pub(crate) fn preceding_items(unit: &LibraryUnit) -> Option<Range<usize>> {
    let design = unit.syntax().parent()?;
    let mut items = design.children().filter(is_item);
    let first = items.next()?.text_range();
    let end = items.last().map_or(first.end, |n| n.text_range().end);
    Some(first.start..end)
}

/// Context items of a design unit, or the items of a context declaration.
pub(crate) fn context_nodes(unit: &LibraryUnit) -> Vec<SyntaxNode> {
    if let LibraryUnit::Context(c) = unit {
        return c.syntax().children().filter(is_item).collect();
    }
    unit.syntax()
        .parent()
        .map(|d| d.children().filter(is_item).collect())
        .unwrap_or_default()
}

/// Entity aspects and direct entity or configuration instantiations.
pub(crate) fn ref_nodes(unit: &SyntaxNode) -> Vec<SyntaxNode> {
    refs_and_deferred(unit).0
}

/// The nodes of [`ref_nodes`] and the names of the constants declared
/// without a value, in source order. One walk finds both, as every file is
/// walked here; it leaves out sequences of sequential statements, which
/// hold neither, and the inside of constant declarations.
fn refs_and_deferred(unit: &SyntaxNode) -> (Vec<SyntaxNode>, Vec<Name>) {
    let (mut refs, mut deferred) = (Vec::new(), Vec::new());
    let mut stack = vec![unit.clone()];
    while let Some(n) = stack.pop() {
        match n.kind() {
            SyntaxKind::SequentialStatements => continue,
            SyntaxKind::ConstantDeclaration => {
                if !n.has_token(Kind::Assign)
                    && let Some(names) = ast::ConstantDeclaration::cast(n).and_then(|c| c.names())
                {
                    deferred.extend(
                        names
                            .names()
                            .filter_map(|d| Some(Name::new(d.token()?.text()))),
                    );
                }
                continue;
            }
            SyntaxKind::EntityAspect | SyntaxKind::InstantiatedUnit
                if n.first_significant_token()
                    .is_some_and(|t| matches!(t.kind(), Kind::Entity | Kind::Configuration)) =>
            {
                refs.push(n.clone());
            }
            _ => {}
        }
        let first = stack.len();
        stack.extend(n.children());
        stack[first..].reverse();
    }
    (refs, deferred)
}

/// The name and optional architecture nodes of a reference.
pub(crate) fn ref_parts(node: &SyntaxNode) -> (Option<SyntaxNode>, Option<SyntaxNode>) {
    let mut children = node.children();
    let name = children.next();
    let arch = children
        .next()
        .filter(|n| n.kind() == SyntaxKind::SimpleName);
    (name, arch)
}

fn simple_token_name(node: &SyntaxNode) -> Option<Name> {
    let t = ast::SimpleName::cast(node.clone())?.token()?;
    is_identifier(t.kind()).then(|| Name::new(t.text()))
}

/// The block specification name of a configuration's outer block.
pub(crate) fn config_arch_node(unit: &LibraryUnit) -> Option<SyntaxNode> {
    let LibraryUnit::Configuration(c) = unit else {
        return None;
    };
    c.block_configuration()?.specification()?.name()
}

pub(crate) fn unit_kind(unit: &LibraryUnit) -> Option<UnitKind> {
    Some(match unit {
        LibraryUnit::Entity(_) => UnitKind::Entity,
        LibraryUnit::Architecture(_) => UnitKind::Architecture,
        LibraryUnit::Package(_) => UnitKind::Package,
        LibraryUnit::PackageBody(_) => UnitKind::PackageBody,
        LibraryUnit::PackageInstantiation(_) => UnitKind::PackageInstance,
        LibraryUnit::Configuration(_) => UnitKind::Configuration,
        LibraryUnit::Context(_) => UnitKind::Context,
        LibraryUnit::VerificationUnit(_) => return None,
    })
}

/// Design units that are indexed: a well-formed name and a final semicolon,
/// as in the syntax-level unit index, and a target where one is required.
pub(crate) fn indexed_units(root: &SyntaxNode) -> Vec<(u32, LibraryUnit)> {
    let Some(file) = ast::SourceFile::cast(root.clone()) else {
        return Vec::new();
    };
    file.design_units()
        .enumerate()
        .filter_map(|(ordinal, design)| {
            let unit = design.library_unit()?;
            let kind = unit_kind(&unit)?;
            let name = unit.name()?;
            if !is_identifier(name.kind()) || !unit.is_terminated() {
                return None;
            }
            if matches!(kind, UnitKind::Architecture | UnitKind::Configuration)
                && unit.target().and_then(|t| path(&t)).is_none()
            {
                return None;
            }
            Some((ordinal as u32, unit))
        })
        .collect()
}

fn stub(map: &AstIdMap, ordinal: u32, unit: &LibraryUnit) -> Option<UnitStub> {
    let kind = unit_kind(unit)?;
    let target = unit
        .target()
        .and_then(|t| names(path(&t)?))
        .and_then(|mut n| {
            let name = n.pop()?;
            match n.len() {
                0 => Some(Target {
                    library: None,
                    name,
                }),
                1 => Some(Target {
                    library: n.pop(),
                    name,
                }),
                _ => None,
            }
        });
    let context = context_nodes(unit)
        .iter()
        .map(|item| {
            let names = item_names(item);
            match item.kind() {
                SyntaxKind::LibraryClause => {
                    ContextItem::Library(names.iter().map(simple_token_name).collect())
                }
                SyntaxKind::UseClause => ContextItem::Use(
                    names
                        .iter()
                        .map(|n| Some(path(n)?.into_iter().map(|(s, _)| s).collect()))
                        .collect(),
                ),
                _ => ContextItem::Context(
                    names
                        .iter()
                        .map(|n| Some(path(n)?.into_iter().map(|(s, _)| s).collect()))
                        .collect(),
                ),
            }
        })
        .collect();
    let (refs, deferred) = refs_and_deferred(unit.syntax());
    let refs = refs
        .iter()
        .map(|node| {
            let configuration = node.first_significant_token()?.kind() == Kind::Configuration;
            let (name, arch) = ref_parts(node);
            Some(UnitRef {
                configuration,
                path: names(path(&name?)?)?,
                architecture: arch.as_ref().and_then(simple_token_name),
            })
        })
        .collect();
    Some(UnitStub {
        kind,
        name: Name::new(unit.name()?.text()),
        ast: map.id(unit.syntax())?,
        ordinal,
        target,
        context,
        preceded: kind == UnitKind::Context && preceding_items(unit).is_some(),
        refs,
        config_arch: config_arch_node(unit).as_ref().and_then(simple_token_name),
        deferred,
    })
}

/// The design units of one file. Offset-free, so edits that keep every
/// unit's name, target, context and unit references, and the names of its
/// constants without a value, backdate.
#[salsa::tracked(returns(clone))]
pub fn file_units(db: &dyn Db, file: SourceFile) -> Arc<FileUnits> {
    db.note_execution("file_units");
    static SHARED: Shared<Arc<FileUnits>> = OnceLock::new();
    shared(&SHARED, "bundled units", db, file, || {
        let parse = parse(db, file);
        let map = ast_id_map(db, file);
        Arc::new(FileUnits::new(
            indexed_units(&parse.tree)
                .iter()
                .filter_map(|(ordinal, unit)| stub(&map, *ordinal, unit))
                .collect(),
        ))
    })
}

/// One indexed design unit within a library.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Entry {
    pub kind: UnitKind,
    pub source: UnitSource,
    pub path: Arc<str>,
    pub ordinal: u32,
    /// From a bundled standard library file.
    pub bundled: bool,
}

/// Units of one library. Duplicates are retained, each list sorted by path
/// and position.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct UnitMap {
    pub primaries: BTreeMap<Name, Vec<Entry>>,
    /// Keyed by primary name, kind and architecture name.
    pub secondaries: BTreeMap<(Name, UnitKind, Option<Name>), Vec<Entry>>,
    /// Duplicates and architectures of entities in other libraries.
    pub issues: Vec<Issue>,
}

/// Each copy of a duplicated unit is reported with the others as related
/// sites; a bundled copy is only related when the host supplies another.
fn duplicates(issues: &mut Vec<Issue>, id: &UnitId, entries: &[Entry]) {
    if entries.len() < 2 {
        return;
    }
    let host = entries.iter().any(|e| !e.bundled);
    for entry in entries.iter().filter(|e| !host || !e.bundled) {
        issues.push(Issue {
            code: code::DUPLICATE_UNIT,
            site: Site {
                unit: entry.source,
                loc: Loc::UnitName,
            },
            message: format!("duplicate design unit {id}"),
            related: entries
                .iter()
                .filter(|e| e.source != entry.source)
                .map(|e| {
                    let note = if e.bundled {
                        "also declared here (bundled)"
                    } else {
                        "also declared here"
                    };
                    (
                        Site {
                            unit: e.source,
                            loc: Loc::UnitName,
                        },
                        note.to_owned(),
                    )
                })
                .collect(),
        });
    }
}

/// What [`library_units`] needs of one design unit of a file.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Declared {
    pub kind: UnitKind,
    pub name: Name,
    pub ast: FileAstId,
    pub ordinal: u32,
    /// The entity of an architecture.
    pub entity: Option<Target>,
}

impl Declared {
    pub(crate) fn of_stub(stub: &UnitStub) -> Self {
        Self {
            kind: stub.kind,
            name: stub.name.clone(),
            ast: stub.ast,
            ordinal: stub.ordinal,
            entity: stub
                .target
                .clone()
                .filter(|_| stub.kind == UnitKind::Architecture),
        }
    }
}

/// The design units of a file as its manifest lists them, in source order,
/// or `None` if it lists a node kind that is not a design unit.
pub(crate) fn from_manifest(manifest: &[ManifestUnit]) -> Option<Vec<Declared>> {
    let mut seen: BTreeMap<(SyntaxKind, &Name), u32> = BTreeMap::new();
    manifest
        .iter()
        .enumerate()
        .map(|(ordinal, unit)| {
            let kind = match unit.kind {
                SyntaxKind::EntityDeclaration => UnitKind::Entity,
                SyntaxKind::ArchitectureBody => UnitKind::Architecture,
                SyntaxKind::PackageDeclaration => UnitKind::Package,
                SyntaxKind::PackageBody => UnitKind::PackageBody,
                SyntaxKind::PackageInstantiation => UnitKind::PackageInstance,
                SyntaxKind::ConfigurationDeclaration => UnitKind::Configuration,
                SyntaxKind::ContextDeclaration => UnitKind::Context,
                _ => return None,
            };
            let nth = seen.entry((unit.kind, &unit.name)).or_default();
            let ast = FileAstId::of_unit(unit.kind, unit.name.as_str(), *nth);
            *nth += 1;
            Some(Declared {
                kind,
                name: unit.name.clone(),
                ast,
                ordinal: ordinal as u32,
                entity: unit.entity.clone().map(|name| Target {
                    library: None,
                    name,
                }),
            })
        })
        .collect()
}

/// The design units of a file: from the manifest of a bundled file, which
/// spares parsing it, or else from [`file_units`].
fn declared(db: &dyn Db, file: SourceFile) -> Vec<Declared> {
    file.manifest(db)
        .and_then(|m| from_manifest(&m))
        .unwrap_or_else(|| {
            file_units(db, file)
                .units
                .iter()
                .map(Declared::of_stub)
                .collect()
        })
}

/// All units analysed into `library`.
#[salsa::tracked(returns(clone))]
pub fn library_units(db: &dyn Db, project: Project, library: Name) -> Arc<UnitMap> {
    db.note_execution("library_units");
    let mut map = UnitMap::default();
    for &file in project.files(db).iter() {
        if file.library(db) != library {
            continue;
        }
        let path = file.path(db);
        let bundled = matches!(file.origin(db), Origin::Bundled(_));
        for stub in declared(db, file) {
            let entry = Entry {
                bundled,
                kind: stub.kind,
                source: UnitSource {
                    file,
                    ast: stub.ast,
                },
                path: path.clone(),
                ordinal: stub.ordinal,
            };
            match stub.kind {
                UnitKind::Architecture => {
                    let Some(target) = &stub.entity else { continue };
                    if let Some(prefix) = &target.library
                        && prefix.as_str() != "work"
                        && *prefix != library
                    {
                        map.issues.push(Issue {
                            code: code::FOREIGN_ENTITY,
                            site: Site {
                                unit: entry.source,
                                loc: Loc::Target { seg: 0 },
                            },
                            message: "architecture and entity must belong to the same library"
                                .to_owned(),
                            related: Vec::new(),
                        });
                        continue;
                    }
                    map.secondaries
                        .entry((
                            target.name.clone(),
                            UnitKind::Architecture,
                            Some(stub.name.clone()),
                        ))
                        .or_default()
                        .push(entry);
                }
                UnitKind::PackageBody => map
                    .secondaries
                    .entry((stub.name.clone(), UnitKind::PackageBody, None))
                    .or_default()
                    .push(entry),
                _ => map
                    .primaries
                    .entry(stub.name.clone())
                    .or_default()
                    .push(entry),
            }
        }
    }
    let order = |e: &Entry| (e.path.clone(), e.ordinal);
    for (name, entries) in &mut map.primaries {
        entries.sort_by_key(order);
        let id = UnitId {
            library: library.clone(),
            kind: entries[0].kind,
            primary: name.clone(),
            secondary: None,
        };
        duplicates(&mut map.issues, &id, entries);
    }
    for ((primary, kind, secondary), entries) in &mut map.secondaries {
        entries.sort_by_key(order);
        let id = UnitId {
            library: library.clone(),
            kind: *kind,
            primary: primary.clone(),
            secondary: secondary.clone(),
        };
        duplicates(&mut map.issues, &id, entries);
    }
    Arc::new(map)
}

/// What a reference accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Expect {
    /// Any primary unit except a context declaration.
    Primary,
    Entity,
    /// An uninstantiated package.
    Package,
    /// A package or package instance, as the prefix of a selected name.
    PackageLike,
    Configuration,
    Context,
    /// An architecture of the given entity; the lookup needs `secondary`.
    Architecture,
    PackageBody,
}

impl Expect {
    pub(crate) fn accepts(self, kind: UnitKind) -> bool {
        match self {
            Self::Primary => kind.is_primary() && kind != UnitKind::Context,
            Self::Entity => kind == UnitKind::Entity,
            Self::Package => kind == UnitKind::Package,
            Self::PackageLike => matches!(kind, UnitKind::Package | UnitKind::PackageInstance),
            Self::Configuration => kind == UnitKind::Configuration,
            Self::Context => kind == UnitKind::Context,
            Self::Architecture => kind == UnitKind::Architecture,
            Self::PackageBody => kind == UnitKind::PackageBody,
        }
    }
    pub fn word(self) -> &'static str {
        match self {
            Self::Primary => "a primary unit",
            Self::Entity => "an entity",
            Self::Package => "an uninstantiated package",
            Self::PackageLike => "a package",
            Self::Configuration => "a configuration",
            Self::Context => "a context declaration",
            Self::Architecture => "an architecture",
            Self::PackageBody => "a package body",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnitLookup {
    Found(UnitId, UnitSource),
    Missing,
    Ambiguous(Arc<[UnitSource]>),
    /// The only unit of that name has another kind.
    WrongKind(UnitKind),
}

/// Look up a unit by name. Memoised: a `Missing` answer depends on the
/// library's unit map, so adding the unit later repairs it, and an unchanged
/// answer keeps its dependents valid.
#[salsa::tracked(returns(clone))]
pub fn lookup_unit(
    db: &dyn Db,
    project: Project,
    library: Name,
    expect: Expect,
    primary: Name,
    secondary: Option<Name>,
) -> UnitLookup {
    db.note_execution("lookup_unit");
    let map = library_units(db, project, library.clone());
    let entries = match expect {
        Expect::Architecture => {
            map.secondaries
                .get(&(primary.clone(), UnitKind::Architecture, secondary.clone()))
        }
        Expect::PackageBody => map
            .secondaries
            .get(&(primary.clone(), UnitKind::PackageBody, None)),
        _ => map.primaries.get(&primary),
    };
    match entries.map(Vec::as_slice) {
        None | Some([]) => UnitLookup::Missing,
        Some([entry]) if expect.accepts(entry.kind) => UnitLookup::Found(
            UnitId {
                library,
                kind: entry.kind,
                primary,
                secondary,
            },
            entry.source,
        ),
        Some([entry]) => UnitLookup::WrongKind(entry.kind),
        Some(many) => UnitLookup::Ambiguous(many.iter().map(|e| e.source).collect()),
    }
}

/// Architectures and the package body of a primary unit, sorted by name.
#[salsa::tracked(returns(clone))]
pub fn secondaries(db: &dyn Db, project: Project, primary: UnitId) -> Arc<[UnitId]> {
    db.note_execution("secondaries");
    let map = library_units(db, project, primary.library.clone());
    let mut ids: Vec<UnitId> = map
        .secondaries
        .range((primary.primary.clone(), UnitKind::Entity, None)..)
        .take_while(|((p, _, _), _)| *p == primary.primary)
        .map(|((p, kind, secondary), _)| UnitId {
            library: primary.library.clone(),
            kind: *kind,
            primary: p.clone(),
            secondary: secondary.clone(),
        })
        .collect();
    ids.dedup();
    ids.into()
}
