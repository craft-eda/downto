//! Access to the HIR of arenas and units, and the facts resolution needs
//! that the item tree does not record yet.
use super::Arena;
use crate::base::Name;
use crate::db::{Db, SourceFile};
use crate::hir::{
    self, Body, BodyId, DeclData, DeclExprs, DeclId, Expr, ExprId, ItemTree, RegionData, RegionId,
    Seg,
};
use crate::index::{FileAstId, UnitId, UnitKind, UnitSource, UnitStub, file_units};
use std::collections::BTreeMap;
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

pub(crate) fn stub(db: &dyn Db, unit: UnitSource) -> Option<UnitStub> {
    file_units(db, unit.file).get(unit.ast).cloned()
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

/// TEMPORARY ACCESSOR until the item tree links generate alternatives to
/// their if or case generate statement: the AST ids of the alternatives of
/// each if and case generate statement of a unit, in order. Reads the
/// unit's syntax only; equal results backdate.
pub(crate) fn alternatives(db: &dyn Db, unit: UnitSource) -> Arc<Alternatives> {
    alternatives_query(db, unit.file, unit.ast)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Alternatives(pub BTreeMap<FileAstId, Vec<FileAstId>>);

#[salsa::tracked(returns(clone))]
pub fn alternatives_query(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Arc<Alternatives> {
    use crate::syntax::SyntaxKind as K;
    db.note_execution("alternatives");
    let map = crate::index::ast_id_map(db, file);
    let tree = &crate::db::parse(db, file).tree;
    let mut out = BTreeMap::new();
    let Some(root) = map.ptr(ast).and_then(|p| p.to_node(tree)) else {
        return Arc::default();
    };
    for node in root.descendants() {
        let alternative = match node.kind() {
            K::IfGenerate => K::IfGenerateBranch,
            K::CaseGenerate => K::CaseGenerateAlternative,
            _ => continue,
        };
        let Some(id) = map.id(&node) else { continue };
        let alts = node
            .children()
            .filter(|n| n.kind() == alternative)
            .filter_map(|n| map.id(&n))
            .collect();
        out.insert(id, alts);
    }
    Arc::new(Alternatives(out))
}
