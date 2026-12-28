//! Access to the HIR of arenas and units, and the facts resolution needs
//! that the item tree does not record yet.
use super::Arena;
use crate::base::{FastMap, Name};
use crate::db::Db;
use crate::hir::{
    self, Body, BodyId, DeclData, DeclExprs, DeclId, Expr, ExprId, ItemTree, RegionData, RegionId,
    Seg,
};
use crate::index::{UnitId, UnitKind, UnitSource, UnitStub, file_units};
use std::sync::Arc;

/// The item tree of an arena: a unit's, or a body's local declarations.
#[derive(Clone)]
pub(crate) enum Items {
    Unit(Arc<ItemTree>),
    Body(Arc<Body>),
}

impl Items {
    pub(crate) fn tree(&self) -> &ItemTree {
        match self {
            Self::Unit(t) => t,
            Self::Body(b) => &b.locals,
        }
    }
}

/// The item tree and the name table of one arena, each fetched on its first
/// use, for code that reads them many times while it computes one result:
/// a walk over the regions of a scope chain then fetches each arena once
/// rather than at every step. It lives no longer than that computation, so
/// every query still records each of its own reads.
pub(crate) struct Held<'a> {
    db: &'a dyn Db,
    pub(crate) arena: Arena,
    items: std::cell::OnceCell<Items>,
    table: std::cell::OnceCell<Arc<super::table::Table>>,
}

impl<'a> Held<'a> {
    pub(crate) fn new(db: &'a dyn Db, arena: Arena) -> Self {
        Self {
            db,
            arena,
            items: std::cell::OnceCell::new(),
            table: std::cell::OnceCell::new(),
        }
    }

    /// An arena whose item tree and table the caller has fetched already.
    pub(crate) fn filled(
        db: &'a dyn Db,
        arena: Arena,
        items: Items,
        table: Arc<super::table::Table>,
    ) -> Self {
        Self {
            db,
            arena,
            items: std::cell::OnceCell::from(items),
            table: std::cell::OnceCell::from(table),
        }
    }

    /// The arena of `slot`, replaced when it holds another one.
    pub(crate) fn of<'s>(db: &'a dyn Db, slot: &'s mut Option<Held<'a>>, arena: Arena) -> &'s Self {
        if slot.as_ref().is_some_and(|h| h.arena != arena) {
            *slot = None;
        }
        slot.get_or_insert_with(|| Held::new(db, arena))
    }

    pub(crate) fn items(&self) -> &Items {
        self.items.get_or_init(|| items(self.db, self.arena))
    }

    pub(crate) fn tree(&self) -> &ItemTree {
        self.items().tree()
    }

    pub(crate) fn table(&self) -> &Arc<super::table::Table> {
        self.table
            .get_or_init(|| super::table::table(self.db, self.arena))
    }

    /// The region whose table entries a region's declarations are in.
    pub(crate) fn lookup(&self, region: RegionId) -> RegionId {
        self.table()
            .lookup
            .get(region.0 as usize)
            .copied()
            .unwrap_or(region)
    }
}

pub(crate) fn items(db: &dyn Db, arena: Arena) -> Items {
    match arena {
        Arena::Unit(u) => Items::Unit(hir::item_tree(db, u)),
        Arena::Body(b) => Items::Body(hir::body(db, b)),
    }
}

/// The expressions of an arena. Only read for the unit being resolved.
#[derive(Clone)]
pub(crate) enum Exprs {
    Unit(Arc<DeclExprs>),
    Body(Arc<Body>),
}

impl Exprs {
    pub(crate) fn expr(&self, id: ExprId) -> &Expr {
        static MISSING: Expr = Expr::Missing;
        let exprs = match self {
            Self::Unit(e) => &e.exprs,
            Self::Body(b) => &b.exprs,
        };
        exprs.get(id.0 as usize).unwrap_or(&MISSING)
    }
    pub(crate) fn decl(&self, id: DeclId) -> &DeclData {
        static NONE: DeclData = DeclData::None;
        let data = match self {
            Self::Unit(e) => &e.decls,
            Self::Body(b) => &b.decl_data,
        };
        data.get(id.0 as usize).unwrap_or(&NONE)
    }
    pub(crate) fn region(&self, id: RegionId) -> &RegionData {
        static NONE: RegionData = RegionData::None;
        match self {
            Self::Unit(e) => e.regions.get(id.0 as usize).unwrap_or(&NONE),
            Self::Body(_) => &NONE,
        }
    }
}

pub(crate) fn exprs(db: &dyn Db, arena: Arena) -> Exprs {
    match arena {
        Arena::Unit(u) => Exprs::Unit(hir::decl_exprs(db, u)),
        Arena::Body(b) => Exprs::Body(hir::body(db, b)),
    }
}

/// A unit's summary, shared with its file's: cloning it per use would
/// copy its whole context clause.
pub(crate) struct Stub {
    units: Arc<crate::index::FileUnits>,
    ast: crate::index::FileAstId,
}

impl std::ops::Deref for Stub {
    type Target = UnitStub;
    fn deref(&self) -> &UnitStub {
        self.units.get(self.ast).expect("the unit was found")
    }
}

pub(crate) fn stub(db: &dyn Db, unit: UnitSource) -> Option<Stub> {
    let units = file_units(db, unit.file);
    units.get(unit.ast)?;
    Some(Stub {
        units,
        ast: unit.ast,
    })
}

pub(crate) fn unit_kind(db: &dyn Db, unit: UnitSource) -> Option<UnitKind> {
    file_units(db, unit.file).get(unit.ast).map(|s| s.kind)
}

/// The name-based identity of a unit.
pub fn unit_id(db: &dyn Db, unit: UnitSource) -> Option<UnitId> {
    let stub = stub(db, unit)?;
    let (primary, secondary) = match stub.kind {
        UnitKind::Architecture => (
            stub.target.as_ref().map(|t| t.name.clone())?,
            Some(stub.name.clone()),
        ),
        _ => (stub.name.clone(), None),
    };
    Some(UnitId {
        library: unit.file.library(db),
        kind: stub.kind,
        primary,
        secondary,
    })
}

/// The simple names of a selected name, if the expression is one.
pub(crate) fn name_path(exprs: &Exprs, id: ExprId) -> Option<Vec<Name>> {
    let mut out = Vec::new();
    let mut current = id;
    loop {
        match exprs.expr(current) {
            Expr::Name(n) => {
                out.push(n.clone());
                break;
            }
            Expr::Selected {
                prefix,
                suffix: Some(s),
                all: false,
            } => {
                out.push(s.clone());
                current = *prefix;
            }
            _ => return None,
        }
    }
    out.reverse();
    Some(out)
}

fn target_path(target: Option<&hir::Target>) -> Option<Arc<[Name]>> {
    let path = target?.path.as_ref()?;
    path.iter()
        .map(|s| match s {
            Seg::Name(n) => Some(n.clone()),
            Seg::All => None,
        })
        .collect::<Option<Vec<_>>>()
        .map(Arc::from)
}

/// The uninstantiated package of a package instance unit, as a name path,
/// from its item tree.
pub fn instance_target(db: &dyn Db, unit: UnitSource) -> Option<Arc<[Name]>> {
    if unit_kind(db, unit) != Some(UnitKind::PackageInstance) {
        return None;
    }
    target_path(hir::item_tree(db, unit).target.as_ref())
}

/// The name path that a package or subprogram instance, interface package
/// or alias declaration of an arena names, from its item tree.
pub(crate) fn decl_target(db: &dyn Db, arena: Arena, decl: DeclId) -> Option<Arc<[Name]>> {
    let items = items(db, arena);
    let d = items.tree().decls.get(decl.0 as usize)?;
    target_path(d.target.as_ref())
}

/// Every body of a unit, nested ones included, in tree order.
pub(crate) fn all_bodies(db: &dyn Db, unit: UnitSource) -> Vec<BodyId> {
    let mut out = Vec::new();
    fn walk(db: &dyn Db, unit: UnitSource, b: BodyId, out: &mut Vec<BodyId>) {
        out.push(b);
        let body = hir::body(db, b);
        for n in hir::nested_bodies(&body, unit) {
            walk(db, unit, n, out);
        }
    }
    for &b in hir::bodies(db, unit).iter() {
        walk(db, unit, b, &mut out);
    }
    out
}

/// What a concurrent statement of a unit instantiates (LRM 11.7.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Instantiated {
    /// A component, by its name as written when it is a simple or
    /// selected name.
    Component(Option<Vec<Name>>),
    /// An entity or a configuration.
    Unit,
    /// Not a component instantiation statement.
    Other,
}

/// What the concurrent statement labelled `label` immediately within
/// `region` of a unit instantiates. A query of its own, so that a
/// configuration specification depends on the instantiated unit alone, not
/// on the whole statement part.
#[salsa::tracked(returns(clone))]
pub fn instantiated_query(
    db: &dyn Db,
    file: crate::db::SourceFile,
    unit_ast: crate::index::FileAstId,
    region: RegionId,
    label: Name,
) -> Instantiated {
    db.note_execution("instantiated");
    instantiations_query(db, file, unit_ast)
        .get(&(region, label))
        .cloned()
        .unwrap_or(Instantiated::Other)
}

/// What each labelled concurrent statement of a unit instantiates, by its
/// region and label: read once for all configuration specifications.
#[salsa::tracked(returns(clone))]
pub fn instantiations_query(
    db: &dyn Db,
    file: crate::db::SourceFile,
    unit_ast: crate::index::FileAstId,
) -> Arc<FastMap<(RegionId, Name), Instantiated>> {
    db.note_execution("instantiations");
    let unit = UnitSource {
        file,
        ast: unit_ast,
    };
    let body = hir::body(db, BodyId::Concurrent(unit));
    let exprs = Exprs::Body(body.clone());
    // The statements immediately within each region of the statement part.
    let mut lists: Vec<(RegionId, &[hir::StmtId])> = vec![(ItemTree::ROOT, &body.top)];
    let mut i = 0;
    while i < lists.len() {
        for &s in lists[i].1 {
            match body.stmts.get(s.0 as usize).map(|s| &s.kind) {
                Some(hir::StmtKind::Block {
                    region, body: b, ..
                })
                | Some(hir::StmtKind::ForGenerate {
                    region, body: b, ..
                }) => lists.push((*region, b)),
                Some(hir::StmtKind::IfGenerate { alternatives }) => {
                    lists.extend(alternatives.iter().map(|(_, r, b)| (*r, b.as_slice())));
                }
                Some(hir::StmtKind::CaseGenerate { alternatives, .. }) => {
                    lists.extend(alternatives.iter().map(|(_, r, b)| (*r, b.as_slice())));
                }
                _ => {}
            }
        }
        i += 1;
    }
    let mut out = FastMap::default();
    for (region, list) in lists {
        for s in list.iter().filter_map(|s| body.stmts.get(s.0 as usize)) {
            let Some(label) = &s.label else { continue };
            // Of statements with one label the first counts.
            out.entry((region, label.clone()))
                .or_insert_with(|| instantiated_by(&exprs, &s.kind));
        }
    }
    Arc::new(out)
}

/// The generic map of each block statement of a unit, by the region of the
/// block: read once for all generic packages of its blocks.
#[salsa::tracked(returns(clone))]
pub fn block_maps_query(
    db: &dyn Db,
    file: crate::db::SourceFile,
    unit_ast: crate::index::FileAstId,
) -> Arc<FastMap<RegionId, Vec<hir::Assoc>>> {
    db.note_execution("block maps");
    let unit = UnitSource {
        file,
        ast: unit_ast,
    };
    let body = hir::body(db, BodyId::Concurrent(unit));
    let maps = body.stmts.iter().filter_map(|s| match &s.kind {
        hir::StmtKind::Block {
            region,
            generic_map: Some(map),
            ..
        } => Some((*region, map.clone())),
        _ => None,
    });
    Arc::new(maps.collect())
}

fn instantiated_by(exprs: &Exprs, stmt: &hir::StmtKind) -> Instantiated {
    match stmt {
        hir::StmtKind::Instance {
            unit: hir::InstantiatedUnit::Component { name, .. },
            ..
        } => Instantiated::Component(name_path(exprs, *name)),
        hir::StmtKind::InstanceOrCall(e) => Instantiated::Component(name_path(exprs, *e)),
        hir::StmtKind::Instance { .. } => Instantiated::Unit,
        _ => Instantiated::Other,
    }
}
