//! Per-arena name tables: what each declarative region declares, at which
//! position, and the stable key of every declaration.
use super::data::{Items, items, stub};
use super::{Arena, DeclKey, Homograph, Pos};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, SourceFile};
use crate::hir::{
    BodyId, BodyKey, DeclId, DeclKind, Entities, EntryKind, ItemTree, ListKind, Mark, Owner,
    RegionId, Seg, Src, TypeKind,
};
use crate::index::{FileAstId, UnitKind, UnitSource};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A step of a region path: the named declaration that opens it with
/// which of the same-named declarations it is, the AST id of the statement
/// or configuration item that owns it, or a loop of a body.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RegionSeg {
    Decl(Name, Homograph),
    Ast(FileAstId),
    Loop(u32),
    /// A region opened by a declaration without a designator.
    Anonymous(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemDef {
    Decl(DeclId),
    /// The predefined operations of this type declaration.
    Implicit(DeclId),
    /// A library name from a library clause, or an implicit STD or WORK.
    Library(Name),
    /// The design unit's own name.
    Unit,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Item {
    pub pos: Pos,
    /// Where the declaration's scope begins: the start of the declaration,
    /// or of the identifier list it belongs to. From there to `pos` the
    /// name hides outer homographs without being visible (LRM 12.2, 12.3).
    pub start: Pos,
    pub def: ItemDef,
    pub overloadable: bool,
}

/// The names of one region. Interface lists contribute to their owner's
/// region; a record's element region is never searched.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct RTable {
    /// The entries of each name, by position. Iterate with
    /// [`RTable::sorted_names`] where the order of names matters.
    pub names: FastMap<Name, Vec<Item>>,
    /// Use clauses and context references: position and index into the
    /// region's `uses`.
    pub uses: Vec<(Pos, u32)>,
    /// An interface list or record: not a lookup region of its own.
    pub transparent: bool,
    /// Aliases without a signature, which may denote a type and then
    /// implicitly alias its literals, units and operations (LRM 6.6.3).
    pub aliases: Vec<(Pos, DeclId)>,
}

impl RTable {
    /// The names of the region with their entries, in the order of names.
    pub fn sorted_names(&self) -> Vec<(&Name, &Vec<Item>)> {
        let mut out: Vec<_> = self.names.iter().collect();
        out.sort_unstable_by(|a, b| a.0.cmp(b.0));
        out
    }
}

impl std::fmt::Debug for RTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RTable")
            .field("names", &DebugNames(self.sorted_names()))
            .field("uses", &self.uses)
            .field("transparent", &self.transparent)
            .field("aliases", &self.aliases)
            .finish()
    }
}

struct DebugNames<'a>(Vec<(&'a Name, &'a Vec<Item>)>);

impl std::fmt::Debug for DebugNames<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.0.iter().copied()).finish()
    }
}

/// The parameter names of a subprogram, to pair a body with its
/// specification.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shape {
    pub function: bool,
    pub params: Vec<Option<Name>>,
    pub body: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    pub regions: Vec<RTable>,
    /// Per declaration: its key, if it has a designator.
    pub keys: Vec<Option<DeclKey>>,
    /// Per declaration: the region whose table holds it and its position.
    pub at: Vec<(RegionId, Pos)>,
    /// Per region: the region whose table holds its entries.
    pub lookup: Vec<RegionId>,
    /// Per region path: the first lookup region that has it, which stands
    /// for the path in the maps below, so that building them hashes each
    /// path once rather than once per declaration.
    pub path_regions: FastMap<Arc<[RegionSeg]>, RegionId>,
    /// Per region path, by its region, designator and homograph identity:
    /// the declaration.
    pub by_key: FastMap<(RegionId, Name, Homograph), DeclId>,
    /// Per declaration: its index among the declarations of its designator
    /// in its region, in order, to tell homographs apart in descriptions.
    pub ordinals: Vec<u32>,
    pub shapes: BTreeMap<DeclId, Shape>,
    /// Per region: the path of its lookup region.
    pub region_paths: Vec<Arc<[RegionSeg]>>,
    /// The end of a design unit's context clause: its own name and its
    /// declarations become visible only after it.
    pub context_end: Pos,
    /// Per region path, by its region, and designator: how many
    /// declarations declare it, without specifications and bodies, which
    /// declare nothing.
    pub homographs: FastMap<(RegionId, Name), usize>,
    /// The attribute specifications listed in each region, by attribute
    /// and by entity designator, or `None` for `others` and `all`: the
    /// earliest position among them (LRM 7.2).
    pub attribute_specs: FastMap<(RegionId, Name, Option<Name>), Pos>,
    /// Per designator: the subprogram bodies that declare it, in
    /// declaration order.
    pub bodies: FastMap<Name, Vec<DeclId>>,
}

impl Table {
    pub fn find(&self, key: &DeclKey) -> Option<DeclId> {
        self.find_at(&key.region, &key.name, &key.which)
    }
    /// The declaration of `name` with identity `which` in the region at
    /// `path`.
    pub fn find_at(&self, path: &[RegionSeg], name: &Name, which: &Homograph) -> Option<DeclId> {
        let r = *self.path_regions.get(path)?;
        self.by_key.get(&(r, name.clone(), which.clone())).copied()
    }
    /// How many declarations of the region at `path` declare `name`,
    /// without specifications and bodies, which declare nothing.
    pub fn homograph_count(&self, path: &[RegionSeg], name: &Name) -> usize {
        self.path_regions
            .get(path)
            .and_then(|r| self.homographs.get(&(*r, name.clone())))
            .copied()
            .unwrap_or(0)
    }
    pub fn key(&self, d: DeclId) -> Option<&DeclKey> {
        self.keys.get(d.0 as usize).and_then(Option::as_ref)
    }
    pub fn region(&self, r: RegionId) -> &RTable {
        static EMPTY: std::sync::OnceLock<RTable> = std::sync::OnceLock::new();
        self.regions
            .get(r.0 as usize)
            .unwrap_or_else(|| EMPTY.get_or_init(RTable::default))
    }
}

/// Whether declarations of this kind are overloadable (LRM 4.5, 12.3):
/// subprograms, enumeration literals and aliases with signatures, which
/// denote one of these. Physical units are not.
pub(crate) fn overloadable(kind: &DeclKind) -> bool {
    matches!(
        kind,
        DeclKind::Subprogram { .. }
            | DeclKind::InterfaceSubprogram { .. }
            | DeclKind::EnumLiteral
            | DeclKind::Alias {
                signature: true,
                ..
            }
    )
}

/// Whether a declaration with a name declares nothing that names can
/// denote: completions and specifications.
pub(crate) fn declares_nothing(kind: &DeclKind) -> bool {
    matches!(
        kind,
        DeclKind::Type(TypeKind::ProtectedBody)
            | DeclKind::PackageBody
            | DeclKind::AttributeSpec { .. }
            | DeclKind::ConfigurationSpec { .. }
            | DeclKind::Disconnection
    )
}

const EQ: &[&str] = &["\"=\"", "\"/=\""];
const ORDER: &[&str] = &["\"<\"", "\"<=\"", "\">\"", "\">=\"", "minimum", "maximum"];
const MATCHING: &[&str] = &[
    "\"?=\"", "\"?/=\"", "\"?<\"", "\"?<=\"", "\"?>\"", "\"?>=\"",
];
const ARITHMETIC: &[&str] = &[
    "\"+\"", "\"-\"", "\"*\"", "\"/\"", "\"mod\"", "\"rem\"", "\"abs\"", "\"**\"",
];
const PHYSICAL: &[&str] = &[
    "\"+\"", "\"-\"", "\"*\"", "\"/\"", "\"mod\"", "\"rem\"", "\"abs\"",
];
const LOGICAL: &[&str] = &[
    "\"and\"", "\"or\"", "\"nand\"", "\"nor\"", "\"xor\"", "\"xnor\"", "\"not\"",
];
const SHIFT: &[&str] = &[
    "\"sll\"", "\"srl\"", "\"sla\"", "\"sra\"", "\"rol\"", "\"ror\"",
];
const BIT_STRINGS: &[&str] = &[
    "to_bstring",
    "to_binary_string",
    "to_ostring",
    "to_octal_string",
    "to_hstring",
    "to_hex_string",
];
const FILE: &[&str] = &[
    "file_open",
    "file_close",
    "read",
    "write",
    "flush",
    "endfile",
];

/// The designators of the operations a type declaration implicitly
/// declares (LRM 5 and 9.2). Without element types the array set is the
/// union over element classes; typing keeps only those that apply. The
/// lists are built once per process and shared: a table lists them for
/// every type declaration.
pub(crate) fn implicit_names(
    kind: &DeclKind,
    name: Option<&Name>,
    standard: bool,
) -> &'static [Name] {
    use std::sync::OnceLock;
    /// The classes of type declarations with distinct lists.
    #[derive(Clone, Copy)]
    enum Class {
        Enumeration,
        /// BOOLEAN or BIT of STD.STANDARD.
        Logical,
        Bit,
        Range,
        Physical,
        Array,
        BitVector,
        Equality,
        Access,
        File,
    }
    const CLASSES: usize = 10;
    static LISTS: [OnceLock<Vec<Name>>; CLASSES] = [const { OnceLock::new() }; CLASSES];
    let named = |n: &str| standard && name.is_some_and(|x| x.as_str() == n);
    let class = match kind {
        DeclKind::Type(TypeKind::Enumeration) if named("bit") => Class::Bit,
        DeclKind::Type(TypeKind::Enumeration) if named("boolean") => Class::Logical,
        DeclKind::Type(TypeKind::Enumeration) => Class::Enumeration,
        DeclKind::Type(TypeKind::Range) => Class::Range,
        DeclKind::Type(TypeKind::Physical) => Class::Physical,
        DeclKind::Type(TypeKind::Array { .. }) if named("bit_vector") => Class::BitVector,
        DeclKind::Type(TypeKind::Array { .. }) => Class::Array,
        DeclKind::Type(TypeKind::Record) | DeclKind::InterfaceType => Class::Equality,
        DeclKind::Type(TypeKind::Access) => Class::Access,
        DeclKind::Type(TypeKind::File) => Class::File,
        _ => return &[],
    };
    LISTS[class as usize].get_or_init(|| {
        let mut out: Vec<&str> = Vec::new();
        match class {
            Class::Enumeration | Class::Logical | Class::Bit => {
                out.extend(EQ);
                out.extend(ORDER);
                out.push("to_string");
                if matches!(class, Class::Logical | Class::Bit) {
                    out.extend(LOGICAL);
                    out.extend(["rising_edge", "falling_edge"]);
                }
                // BIT and STD_ULOGIC of IEEE.STD_LOGIC_1164 declare the
                // matching relations; typing keeps them for those types
                // only.
                out.extend(MATCHING);
                if matches!(class, Class::Bit) {
                    out.push("\"??\"");
                }
            }
            Class::Range => {
                out.extend(EQ);
                out.extend(ORDER);
                out.extend(ARITHMETIC);
                out.push("to_string");
            }
            Class::Physical => {
                out.extend(EQ);
                out.extend(ORDER);
                out.extend(PHYSICAL);
                out.push("to_string");
            }
            Class::Array | Class::BitVector => {
                out.extend(EQ);
                out.extend(ORDER);
                out.push("\"&\"");
                out.extend(LOGICAL);
                out.extend(SHIFT);
                out.extend(MATCHING);
                out.push("to_string");
                if matches!(class, Class::BitVector) {
                    out.extend(BIT_STRINGS);
                }
            }
            Class::Equality => out.extend(EQ),
            Class::Access => {
                out.extend(EQ);
                out.push("deallocate");
            }
            Class::File => out.extend(FILE),
        }
        let mut names: Vec<Name> = out.into_iter().map(Name::new).collect();
        names.sort();
        names.dedup();
        names
    })
}

pub(crate) fn table(db: &dyn Db, arena: Arena) -> Arc<Table> {
    match arena {
        Arena::Unit(u) => table_query(db, u.file, u.ast, None),
        Arena::Body(b) => {
            let (file, unit, key) = split(b);
            table_query(db, file, unit, Some(key))
        }
    }
}

pub(crate) fn split(id: BodyId) -> (SourceFile, FileAstId, BodyKey) {
    match id {
        BodyId::Concurrent(u) => (u.file, u.ast, BodyKey::Concurrent),
        BodyId::Process(u, a) => (u.file, u.ast, BodyKey::Process(a)),
        BodyId::Subprogram(u, a) => (u.file, u.ast, BodyKey::Subprogram(a)),
    }
}

pub(crate) fn join(file: SourceFile, unit: FileAstId, key: BodyKey) -> BodyId {
    let u = UnitSource { file, ast: unit };
    match key {
        BodyKey::Concurrent => BodyId::Concurrent(u),
        BodyKey::Process(a) => BodyId::Process(u, a),
        BodyKey::Subprogram(a) => BodyId::Subprogram(u, a),
    }
}

/// The name table of a unit (`key` None) or of one of its bodies.
#[salsa::tracked(returns(clone))]
pub fn table_query(
    db: &dyn Db,
    file: SourceFile,
    ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<Table> {
    db.note_execution("resolve_table");
    let unit = UnitSource { file, ast };
    let arena = match key {
        None => Arena::Unit(unit),
        Some(k) => Arena::Body(join(file, ast, k)),
    };
    let items = items(db, arena);
    let mut stub_kind = None;
    let mut standard = false;
    let mut unit_name = None;
    let mut context_items = 0;
    if key.is_none()
        && let Some(s) = stub(db, unit)
    {
        stub_kind = Some(s.kind);
        standard = file.library(db).as_str() == "std" && s.name.as_str() == "standard";
        unit_name = Some(s.name.clone());
        context_items = s
            .context
            .iter()
            .filter(|c| !matches!(c, crate::index::ContextItem::Library(_)))
            .count();
    }
    let mut t = build(arena, &items, stub_kind, unit_name, standard, context_items);
    t.attribute_specs = attribute_specs(items.tree(), &t.at);
    for (d, s) in &t.shapes {
        if s.body
            && let Some(k) = t.keys.get(d.0 as usize).and_then(Option::as_ref)
        {
            t.bodies.entry(k.name.clone()).or_default().push(*d);
        }
    }
    if key.is_some() {
        t.context_end = Pos::START;
    }
    Arc::new(t)
}

/// The earliest attribute specification of each attribute for each entity
/// designator, and for `others` and `all`, in each region.
fn attribute_specs(
    tree: &ItemTree,
    at: &[(RegionId, Pos)],
) -> FastMap<(RegionId, Name, Option<Name>), Pos> {
    let mut specs: FastMap<(RegionId, Name, Option<Name>), Pos> = FastMap::default();
    for (r, region) in tree.regions.iter().enumerate() {
        for e in &region.entries {
            let EntryKind::Decl(s) = e.kind else { continue };
            let sd = tree.decl(s);
            let DeclKind::AttributeSpec { entities, .. } = &sd.kind else {
                continue;
            };
            let Some(a) = &sd.name else { continue };
            let Some(&(_, pos)) = at.get(s.0 as usize) else {
                continue;
            };
            let mut note = |entity: Option<Name>| {
                specs
                    .entry((RegionId(r as u32), a.clone(), entity))
                    .and_modify(|p| *p = (*p).min(pos))
                    .or_insert(pos);
            };
            match entities {
                Entities::Others | Entities::All => note(None),
                Entities::List(list) => {
                    for n in list.iter().filter_map(|(n, _)| n.as_ref()) {
                        note(Some(n.clone()));
                    }
                }
            }
        }
    }
    specs
}

fn build(
    arena: Arena,
    items: &Items,
    kind: Option<UnitKind>,
    unit_name: Option<Name>,
    standard: bool,
    context_items: usize,
) -> Table {
    let tree = items.tree();
    let n_regions = tree.regions.len();
    let n_decls = tree.decls.len();
    let mut t = Table {
        regions: vec![RTable::default(); n_regions],
        keys: vec![None; n_decls],
        at: vec![(ItemTree::ROOT, Pos::START); n_decls],
        lookup: (0..n_regions as u32).map(RegionId).collect(),
        path_regions: FastMap::with_capacity_and_hasher(n_regions, Default::default()),
        by_key: FastMap::with_capacity_and_hasher(n_decls, Default::default()),
        ordinals: Vec::new(),
        shapes: BTreeMap::new(),
        region_paths: Vec::new(),
        homographs: FastMap::with_capacity_and_hasher(n_decls, Default::default()),
        attribute_specs: FastMap::default(),
        bodies: FastMap::default(),
        context_end: Pos::START,
    };
    // Lookup regions: interface lists belong to their owner, transitively.
    for i in 0..n_regions {
        let mut r = RegionId(i as u32);
        while let Owner::Interface(_) = tree.region(r).owner {
            match tree.region(r).parent {
                Some(p) => r = p,
                None => break,
            }
        }
        t.lookup[i] = r;
        if matches!(tree.regions[i].owner, Owner::Interface(_)) {
            t.regions[i].transparent = true;
        }
        if let Owner::Decl(d) = tree.regions[i].owner
            && matches!(tree.decl(d).kind, DeclKind::Type(TypeKind::Record))
        {
            t.regions[i].transparent = true;
        }
    }
    // Positions of declarations, flattened into their lookup region.
    let mut entries: Vec<(RegionId, Pos, EntryKind)> = Vec::with_capacity(n_decls);
    for (i, region) in tree.regions.iter().enumerate() {
        let r = RegionId(i as u32);
        if matches!(region.owner, Owner::Interface(_)) {
            continue;
        }
        for use_clause in region.uses.iter().enumerate() {
            t.regions[i]
                .uses
                .push((Pos::at(use_clause.1.ordinal, 0), use_clause.0 as u32));
        }
        for entry in &region.entries {
            let pos = Pos::at(entry.ordinal, 0);
            match &entry.kind {
                EntryKind::Interface(list) => {
                    for e in &tree.region(*list).entries {
                        let p = Pos::at(entry.ordinal, e.ordinal + 1);
                        entries.push((r, p, e.kind.clone()));
                    }
                }
                k => entries.push((r, pos, k.clone())),
            }
        }
    }
    for (r, pos, kind) in &entries {
        match kind {
            EntryKind::Decl(d) => t.at[d.0 as usize] = (*r, *pos),
            EntryKind::ImplicitOps(_) | EntryKind::Library(_) | EntryKind::Interface(_) => {}
        }
    }
    // Record elements are located before their record type, in the
    // record's region: their subtypes cannot see the record.
    for (i, region) in tree.regions.iter().enumerate() {
        if let Owner::Decl(d) = region.owner
            && matches!(tree.decl(d).kind, DeclKind::Type(TypeKind::Record))
        {
            let (outer, _) = t.at[d.0 as usize];
            let pos = Pos::at(tree.decl(d).ordinal, 0);
            for e in &region.entries {
                if let EntryKind::Decl(f) = e.kind {
                    t.at[f.0 as usize] = (outer, pos);
                }
            }
            let _ = i;
        }
    }
    // Homograph identities, then keys.
    let literal_types: FastMap<Src, Name> = tree
        .decls
        .iter()
        .filter(|d| matches!(d.kind, DeclKind::Type(TypeKind::Enumeration)))
        .filter_map(|d| Some((d.src, d.name.clone()?)))
        .collect();
    let mut nth: Vec<Homograph> = vec![Homograph::default(); n_decls];
    let mut ordinals: Vec<u32> = vec![0; n_decls];
    let mut home: Vec<RegionId> = vec![ItemTree::ROOT; n_decls];
    // An incomplete type declaration and the full declaration that
    // completes it declare one type (LRM 5.8): the full declaration is its
    // identity, and names of the incomplete one denote it.
    let mut completed_by: Vec<Option<DeclId>> = vec![None; n_decls];
    // Per region, reused: its declarations, the open incomplete types and
    // the counts of each designator and of each designator and profile.
    // Only a region of its own lookup has declarations here, as interface
    // lists contribute to their owner's.
    let mut list: Vec<DeclId> = Vec::new();
    let mut open: FastMap<&Name, DeclId> = FastMap::default();
    let mut counts: FastMap<&Name, u32> = FastMap::default();
    let mut same: FastMap<(&Name, Arc<str>), u32> = FastMap::default();
    for (i, &lookup) in t.lookup.iter().enumerate() {
        list.clear();
        collect_decls(tree, RegionId(i as u32), &mut list);
        if list.is_empty() {
            continue;
        }
        empty(&mut open, list.len());
        for &d in &list {
            let decl = tree.decl(d);
            let Some(name) = &decl.name else {
                continue;
            };
            match decl.kind {
                DeclKind::Type(TypeKind::Incomplete) => {
                    open.entry(name).or_insert(d);
                }
                DeclKind::Type(_) => {
                    if let Some(incomplete) = open.remove(name) {
                        completed_by[incomplete.0 as usize] = Some(d);
                    }
                }
                _ => {}
            }
        }
        empty(&mut counts, list.len());
        empty(&mut same, list.len());
        for &d in &list {
            home[d.0 as usize] = lookup;
            let Some(name) = &tree.decl(d).name else {
                continue;
            };
            if completed_by[d.0 as usize].is_some() {
                continue;
            }
            let c = counts.entry(name).or_default();
            ordinals[d.0 as usize] = *c;
            *c += 1;
            let profile = profile(tree, d, &literal_types);
            let c = same.entry((name, profile.clone())).or_default();
            nth[d.0 as usize] = Homograph { profile, nth: *c };
            *c += 1;
        }
    }
    let mut paths: Vec<Option<Arc<[RegionSeg]>>> = vec![None; n_regions];
    for i in 0..n_regions {
        region_path(tree, RegionId(i as u32), &t.lookup, &nth, &mut paths);
    }
    t.ordinals = ordinals;
    t.region_paths = paths
        .iter()
        .map(|p| p.clone().unwrap_or_else(|| Arc::from([])))
        .collect();
    // The region standing for each path: the first lookup region with it.
    let mut canon: Vec<RegionId> = vec![ItemTree::ROOT; n_regions];
    for (i, &lookup) in t.lookup.iter().enumerate() {
        if lookup.0 as usize == i {
            let r = *t
                .path_regions
                .entry(t.region_paths[i].clone())
                .or_insert(lookup);
            canon[i] = r;
        }
    }
    for (i, decl) in tree.decls.iter().enumerate() {
        let Some(name) = decl.name.clone() else {
            continue;
        };
        if completed_by[i].is_some() {
            continue;
        }
        let home = home[i];
        let region = t.region_paths[home.0 as usize].clone();
        let at = canon[home.0 as usize];
        let key = DeclKey {
            arena,
            region,
            name: name.clone(),
            which: nth[i].clone(),
            instance: None,
        };
        if !declares_nothing(&decl.kind) {
            *t.homographs.entry((at, name.clone())).or_default() += 1;
        }
        t.by_key
            .insert((at, name, nth[i].clone()), DeclId(i as u32));
        t.keys[i] = Some(key);
        if let DeclKind::Subprogram { function, form, .. } = decl.kind {
            let params = decl
                .region
                .map(|r| {
                    tree.region(r)
                        .entries
                        .iter()
                        .filter_map(|e| match e.kind {
                            EntryKind::Interface(l)
                                if tree.region(l).owner
                                    == Owner::Interface(ListKind::Parameter) =>
                            {
                                Some(l)
                            }
                            _ => None,
                        })
                        .flat_map(|l| tree.region(l).entries.iter())
                        .filter_map(|e| match e.kind {
                            EntryKind::Decl(p) => Some(tree.decl(p).name.clone()),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default();
            t.shapes.insert(
                DeclId(i as u32),
                Shape {
                    function,
                    params,
                    body: form == crate::hir::SubprogramForm::Body,
                },
            );
        }
    }
    // A subprogram body completing a specification of its region is not
    // another homograph of it.
    // Specifications by the region standing for their path.
    let spec_at = |d: DeclId| canon[home[d.0 as usize].0 as usize];
    type Spec<'s> = (RegionId, &'s Name, bool, &'s [Option<Name>]);
    let specs: FastSet<Spec> = t
        .shapes
        .iter()
        .filter(|(_, s)| !s.body)
        .filter_map(|(d, s)| {
            let k = t.keys[d.0 as usize].as_ref()?;
            Some((spec_at(*d), &k.name, s.function, s.params.as_slice()))
        })
        .collect();
    let mut completing: Vec<(RegionId, Name)> = Vec::new();
    for (d, s) in &t.shapes {
        let Some(k) = t.keys[d.0 as usize].as_ref() else {
            continue;
        };
        if s.body && specs.contains(&(spec_at(*d), &k.name, s.function, s.params.as_slice())) {
            completing.push((spec_at(*d), k.name.clone()));
        }
    }
    drop(specs);
    for key in completing {
        if let Some(c) = t.homographs.get_mut(&key) {
            *c = c.saturating_sub(1);
        }
    }
    for (i, full) in completed_by.iter().enumerate() {
        if let Some(full) = full {
            t.keys[i] = t.keys[full.0 as usize].clone();
        }
    }
    // Names.
    for (r, pos, kind) in entries {
        let i = t.lookup[r.0 as usize].0 as usize;
        match kind {
            EntryKind::Decl(d) => {
                let decl = tree.decl(d);
                let Some(name) = decl.name.clone() else {
                    continue;
                };
                if declares_nothing(&decl.kind) {
                    continue;
                }
                if matches!(
                    decl.kind,
                    DeclKind::Alias {
                        signature: false,
                        ..
                    }
                ) {
                    t.regions[i].aliases.push((pos, d));
                }
                // An identifier list is a sequence of single declarations
                // whose scopes all begin at the list.
                let delta = u64::from(decl.ordinal - tree.list_ordinal(d));
                let start = if pos.0 & 0xFFFF_FFFF == 0 {
                    Pos(pos.0 - (delta << 32))
                } else {
                    Pos(pos.0 - delta)
                };
                t.regions[i].names.entry(name).or_default().push(Item {
                    pos,
                    start,
                    def: ItemDef::Decl(d),
                    overloadable: overloadable(&decl.kind),
                });
            }
            EntryKind::ImplicitOps(d) => {
                let decl = tree.decl(d);
                for name in implicit_names(&decl.kind, decl.name.as_ref(), standard)
                    .iter()
                    .cloned()
                {
                    t.regions[i].names.entry(name).or_default().push(Item {
                        pos,
                        start: pos,
                        def: ItemDef::Implicit(d),
                        overloadable: true,
                    });
                }
            }
            EntryKind::Library(name) => {
                t.regions[i]
                    .names
                    .entry(name.clone())
                    .or_default()
                    .push(Item {
                        pos,
                        start: pos,
                        def: ItemDef::Library(name),
                        overloadable: false,
                    });
            }
            EntryKind::Interface(_) => {}
        }
    }
    // The end of the context clause: just before the first declaration,
    // interface list or use clause after the context items. Library
    // clauses occur only in context clauses.
    if let Some(root) = tree.regions.first() {
        let first_entry = root
            .entries
            .iter()
            .filter(|e| !matches!(e.kind, EntryKind::Library(_)))
            .map(|e| e.ordinal)
            .min();
        let first_use = root.uses.get(context_items).map(|u| u.ordinal);
        t.context_end = match first_entry.into_iter().chain(first_use).min() {
            Some(0) => Pos::START,
            Some(o) => Pos::through(o - 1),
            None => Pos(Pos::END.0 - 1),
        };
    }
    // A design unit's own name and the implicit library clause.
    if let (Some(kind), Arena::Unit(_)) = (kind, arena)
        && !t.regions.is_empty()
    {
        let context_end = t.context_end;
        let root = &mut t.regions[0];
        if kind != UnitKind::PackageBody
            && let Some(name) = unit_name
        {
            root.names.entry(name).or_default().insert(
                0,
                Item {
                    pos: context_end,
                    start: context_end,
                    def: ItemDef::Unit,
                    overloadable: false,
                },
            );
        }
        if kind != UnitKind::Context {
            for lib in ["std", "work"] {
                let name = Name::new(lib);
                root.names.entry(name.clone()).or_default().insert(
                    0,
                    Item {
                        pos: Pos::START,
                        start: Pos::START,
                        def: ItemDef::Library(name),
                        overloadable: false,
                    },
                );
            }
        }
    }
    for rt in &mut t.regions {
        for items in rt.names.values_mut() {
            items.sort_by_key(|i| i.pos);
        }
        rt.aliases.sort_by_key(|(pos, _)| *pos);
    }
    t
}

/// Empty `map` for about `n` entries. Clearing a map costs its capacity, so
/// one that a larger region filled is replaced: a design unit can have as many
/// record types as declarations.
fn empty<K, V>(map: &mut FastMap<K, V>, n: usize) {
    if map.capacity() > 8 * n + 64 {
        *map = FastMap::default();
    } else {
        map.clear();
    }
}

/// Declarations of a region in entry order, interface lists flattened.
fn collect_decls(tree: &ItemTree, r: RegionId, out: &mut Vec<DeclId>) {
    if matches!(tree.region(r).owner, Owner::Interface(_)) {
        return;
    }
    fn go(tree: &ItemTree, r: RegionId, out: &mut Vec<DeclId>) {
        for e in &tree.region(r).entries {
            match e.kind {
                EntryKind::Decl(d) => out.push(d),
                EntryKind::Interface(l) => go(tree, l, out),
                _ => {}
            }
        }
    }
    go(tree, r, out);
}

/// The profile of a declaration as written, which tells its homographs
/// apart without depending on their order: see [`Homograph`].
fn profile(tree: &ItemTree, d: DeclId, literal_types: &FastMap<Src, Name>) -> Arc<str> {
    fn mark(out: &mut String, m: Option<&Mark>) {
        match m.and_then(|m| m.path.as_ref()?.last()) {
            Some(Seg::Name(n)) => out.push_str(n.as_str()),
            Some(Seg::All) => out.push_str("all"),
            None => out.push('?'),
        }
    }
    let decl = tree.decl(d);
    let mut out = String::new();
    match &decl.kind {
        DeclKind::Subprogram { function, .. } | DeclKind::InterfaceSubprogram { function, .. } => {
            out.push_str(if *function { "function(" } else { "procedure(" });
            for (i, p) in tree.parameters(d).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                mark(&mut out, tree.decl(p).mark.as_ref());
            }
            out.push(')');
            if *function {
                mark(&mut out, decl.mark.as_ref());
            }
        }
        DeclKind::Alias {
            signature: true, ..
        } => {
            out.push_str("alias[");
            if let Some(sig) = &decl.signature {
                for (i, p) in sig.params.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    mark(&mut out, Some(p));
                }
                if let Some(r) = &sig.result {
                    out.push_str(" return ");
                    mark(&mut out, Some(r));
                }
            }
            out.push(']');
        }
        DeclKind::EnumLiteral => {
            out.push_str("literal of ");
            if let Some(t) = literal_types.get(&decl.src) {
                out.push_str(t.as_str());
            }
        }
        _ => {}
    }
    if out.is_empty() {
        // Most declarations: one shared empty profile.
        static EMPTY: std::sync::OnceLock<Arc<str>> = std::sync::OnceLock::new();
        return EMPTY.get_or_init(|| Arc::from("")).clone();
    }
    Arc::from(out)
}

fn region_path(
    tree: &ItemTree,
    r: RegionId,
    lookup: &[RegionId],
    nth: &[Homograph],
    paths: &mut Vec<Option<Arc<[RegionSeg]>>>,
) -> Arc<[RegionSeg]> {
    if let Some(p) = &paths[r.0 as usize] {
        return p.clone();
    }
    let region = tree.region(r);
    let path: Arc<[RegionSeg]> = match (&region.owner, region.parent) {
        (Owner::Interface(_), Some(_)) => {
            region_path(tree, lookup[r.0 as usize], lookup, nth, paths)
        }
        (_, None) => Arc::from([]),
        (owner, Some(parent)) => {
            let mut p = region_path(tree, lookup[parent.0 as usize], lookup, nth, paths).to_vec();
            p.push(match owner {
                Owner::Decl(d) => match &tree.decl(*d).name {
                    Some(n) => RegionSeg::Decl(n.clone(), nth[d.0 as usize].clone()),
                    None => RegionSeg::Anonymous(tree.decl(*d).ordinal),
                },
                Owner::Process { ast }
                | Owner::Block { ast }
                | Owner::ForGenerate { ast }
                | Owner::Alternative { ast, .. }
                | Owner::BlockConfiguration { ast, .. }
                | Owner::ComponentConfiguration { ast, .. } => RegionSeg::Ast(*ast),
                Owner::Loop { stmt } => RegionSeg::Loop(stmt.0),
                _ => RegionSeg::Anonymous(r.0),
            });
            Arc::from(p)
        }
    };
    paths[r.0 as usize] = Some(path.clone());
    path
}
