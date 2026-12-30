//! High-level IR: offset-free item trees, declaration expressions and bodies
//! lowered from the syntax tree of each design unit, with source maps.
//!
//! A design unit lowers to three artefacts:
//!
//! - [`item_tree`]: every declarative region of the unit and every
//!   declaration in it, without expressions or byte offsets. This covers the
//!   context clause, interface lists, declarative parts, nested packages,
//!   protected types, records, components, subprogram specifications, the
//!   labels of concurrent statements, the implicit `GUARD` of guarded blocks,
//!   and the regions of labelled processes, blocks, generate alternatives and
//!   configuration items. It excludes everything inside a process or
//!   subprogram body other than its specification. A label of a statement
//!   that owns no region is keyed by name ([`Src::Label`]) and records only
//!   its [`LabelClass`]; an unlabelled process has no region. So changing a
//!   statement's form, or adding or removing an unlabelled process, leaves
//!   the item tree unchanged; [`processes`] lists the process statements.
//! - [`decl_exprs`]: the expressions of those declarations, such as subtype
//!   indications, initial values, defaults and generic maps of instances.
//! - [`body`] per [`BodyId`]: the statements, local declarations and
//!   expressions of a process, a subprogram body or the concurrent
//!   statement part. A subprogram body nested in another body is its own
//!   body; its specification belongs to the enclosing body.
//!
//! An edit confined to bodies, or to whitespace and comments, yields an equal
//! item tree and equal declaration expressions, so Salsa backdates them and
//! their dependents do not re-run. The `_with_source_map` queries add the
//! syntax node of every expression and statement and the diagnostics of
//! lowering; they change with every edit and are meant for reporting.
mod bignum;
mod conform;
mod expr;
pub mod literal;
mod lower;
mod stmt;
mod tree;

pub use conform::spec_tokens_query;
pub use expr::{
    Actual, Assoc, BinaryOp, Binding, Choice, Constraint, DeclData, DeclExprs, Direction,
    ElementAssoc, EntityAspect, Expr, ExprId, ExternalClass, ExternalPath, Index, NodeKey,
    PathKind, PathSegment, Problem, RegionData, Resolution, Signals, Signature, SourceMap,
    SubtypeIndication, TypeDef, UnaryOp,
};
pub use expr::{
    Malformed, applied_constraint, apply_groups, expr_children, expr_trees, is_record_group,
    only_operand, record_element,
};
pub use literal::{Literal, Real};
pub use lower::code;
pub use stmt::{
    Body, BodyId, Delay, ForceMode, InstantiatedUnit, Scheme, Sensitivity, Stmt, StmtId, StmtKind,
    Values, Waveform, Waveforms,
};
pub use tree::{
    Alternative, Decl, DeclId, DeclKind, Entities, EntityClass, Entry, EntryKind, GenerateKind,
    IdentifierList, Instances, ItemTree, LabelClass, ListKind, Mark, Mode, ObjectClass, Owner,
    PackageActuals, Purity, Region, RegionId, Seg, SignalKind, SignatureMarks, Src,
    SubprogramDefault, SubprogramForm, Target, TypeKind, UseClause,
};

use crate::base::{Diagnostic, FileId, Name};
use crate::db::{Db, SharedBy, SourceFile, parse, shared_by};
use crate::index::{FileAstId, UnitId, UnitSource, ast_id_map, file_units};
use crate::syntax::SyntaxNode;
use crate::syntax::ast::LibraryUnit;
use lower::Lower;
use std::sync::{Arc, OnceLock};

/// Everything lowering one unit produces. Compared as a whole, so it
/// changes with every edit of the unit; [`item_tree`] and [`decl_exprs`]
/// project the offset-free parts.
#[derive(Debug, PartialEq, Eq)]
pub struct UnitLowering {
    pub tree: Arc<ItemTree>,
    pub exprs: Arc<DeclExprs>,
    pub map: Arc<SourceMap>,
    /// Every process statement of the unit, in source order.
    pub processes: Arc<[FileAstId]>,
}

/// The syntax node of an item, found through the file's AST id map.
fn item_node(db: &dyn Db, unit: UnitSource, ast: FileAstId) -> Option<SyntaxNode> {
    let tree = &parse(db, unit.file).tree;
    ast_id_map(db, unit.file).ptr(ast)?.to_node(tree)
}

fn unit_kind(db: &dyn Db, unit: UnitSource) -> Option<crate::index::UnitKind> {
    file_units(db, unit.file).get(unit.ast).map(|s| s.kind)
}

/// Lower a design unit. Salsa keys queries by the file and the unit's AST
/// id, since a unit source is not itself a Salsa struct.
pub fn lower_unit(db: &dyn Db, unit: UnitSource) -> Arc<UnitLowering> {
    lower_unit_query(db, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub fn lower_unit_query(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Arc<UnitLowering> {
    db.note_execution("lower_unit");
    // Lowering reads the unit's own file alone, so a bundled unit is lowered
    // once per process.
    static SHARED: SharedBy<FileAstId, Arc<UnitLowering>> = OnceLock::new();
    shared_by(&SHARED, "bundled unit lowering", db, file, ast, || {
        lower_unit_uncached(db, file, ast)
    })
}

fn lower_unit_uncached(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Arc<UnitLowering> {
    let unit = UnitSource { file, ast };
    let map = ast_id_map(db, unit.file);
    let mut lower = Lower::new(&map, None);
    let node = item_node(db, unit, unit.ast).and_then(LibraryUnit::cast);
    if let (Some(node), Some(kind)) = (node, unit_kind(db, unit)) {
        lower.unit(&node, kind);
    }
    lower.tree.build_index();
    Arc::new(UnitLowering {
        processes: lower.processes.into(),
        tree: Arc::new(lower.tree),
        exprs: Arc::new(DeclExprs {
            exprs: lower.exprs,
            decls: lower.data,
            regions: lower.region_data,
        }),
        map: Arc::new(lower.map),
    })
}

/// The regions and declarations of a design unit. Unchanged by edits
/// confined to bodies or trivia.
pub fn item_tree(db: &dyn Db, unit: UnitSource) -> Arc<ItemTree> {
    item_tree_query(db, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub fn item_tree_query(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Arc<ItemTree> {
    db.note_execution("item_tree");
    lower_unit_query(db, file, ast).tree.clone()
}

/// The expressions of the declarations of [`item_tree`].
pub fn decl_exprs(db: &dyn Db, unit: UnitSource) -> Arc<DeclExprs> {
    decl_exprs_query(db, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub fn decl_exprs_query(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Arc<DeclExprs> {
    db.note_execution("decl_exprs");
    lower_unit_query(db, file, ast).exprs.clone()
}

/// [`decl_exprs`] with its source map and lowering diagnostics.
pub fn decl_exprs_with_source_map(
    db: &dyn Db,
    unit: UnitSource,
) -> (Arc<DeclExprs>, Arc<SourceMap>) {
    let lowering = lower_unit(db, unit);
    (lowering.exprs.clone(), lowering.map.clone())
}

/// The process statements of a unit, labelled or not, in source order.
/// Unchanged by edits that neither add nor remove a process.
pub fn processes(db: &dyn Db, unit: UnitSource) -> Arc<[FileAstId]> {
    processes_query(db, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub fn processes_query(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Arc<[FileAstId]> {
    db.note_execution("processes");
    lower_unit_query(db, file, ast).processes.clone()
}

/// The bodies of a unit: the concurrent statement part of an entity or
/// architecture, then each process, then each subprogram body, in tree
/// order. Bodies nested in these are listed by [`nested_bodies`]. Reads only
/// the item tree and [`processes`].
pub fn bodies(db: &dyn Db, unit: UnitSource) -> Arc<[BodyId]> {
    bodies_query(db, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub fn bodies_query(db: &dyn Db, file: SourceFile, ast: FileAstId) -> Arc<[BodyId]> {
    db.note_execution("bodies");
    let unit = UnitSource { file, ast };
    let tree = item_tree(db, unit);
    let mut out = Vec::new();
    if matches!(
        tree.regions.first().map(|r| &r.owner),
        Some(Owner::Unit(
            crate::index::UnitKind::Entity | crate::index::UnitKind::Architecture
        ))
    ) {
        out.push(BodyId::Concurrent(unit));
    }
    for &ast in processes(db, unit).iter() {
        out.push(BodyId::Process(unit, ast));
    }
    out.extend(subprogram_bodies(&tree, unit));
    out.into()
}

fn subprogram_bodies(tree: &ItemTree, unit: UnitSource) -> impl Iterator<Item = BodyId> + '_ {
    tree.decls
        .iter()
        .filter_map(move |d| match (&d.kind, d.src) {
            (
                DeclKind::Subprogram {
                    form: SubprogramForm::Body,
                    ..
                },
                Src::Ast(ast),
            ) => Some(BodyId::Subprogram(unit, ast)),
            _ => None,
        })
}

/// Subprogram bodies declared in the local declarations of `body`.
pub fn nested_bodies(body: &Body, unit: UnitSource) -> Vec<BodyId> {
    subprogram_bodies(&body.locals, unit).collect()
}

/// The body kind and AST id that, with the file and unit, key body queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyKey {
    Concurrent,
    Process(FileAstId),
    Subprogram(FileAstId),
}

fn split(id: BodyId) -> (SourceFile, FileAstId, BodyKey) {
    match id {
        BodyId::Concurrent(u) => (u.file, u.ast, BodyKey::Concurrent),
        BodyId::Process(u, a) => (u.file, u.ast, BodyKey::Process(a)),
        BodyId::Subprogram(u, a) => (u.file, u.ast, BodyKey::Subprogram(a)),
    }
}

fn join(file: SourceFile, unit: FileAstId, key: BodyKey) -> BodyId {
    let u = UnitSource { file, ast: unit };
    match key {
        BodyKey::Concurrent => BodyId::Concurrent(u),
        BodyKey::Process(a) => BodyId::Process(u, a),
        BodyKey::Subprogram(a) => BodyId::Subprogram(u, a),
    }
}

pub fn lower_body(db: &dyn Db, id: BodyId) -> Arc<(Arc<Body>, Arc<SourceMap>)> {
    let (file, unit, key) = split(id);
    lower_body_query(db, file, unit, key)
}

#[salsa::tracked(returns(clone))]
pub fn lower_body_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Arc<(Arc<Body>, Arc<SourceMap>)> {
    db.note_execution("lower_body");
    // A body reads its own file alone: the item tree of its unit and the
    // syntax of the body.
    type Lowered = Arc<(Arc<Body>, Arc<SourceMap>)>;
    static SHARED: SharedBy<(FileAstId, BodyKey), Lowered> = OnceLock::new();
    shared_by(
        &SHARED,
        "bundled body lowering",
        db,
        file,
        (unit_ast, key),
        || lower_body_uncached(db, file, unit_ast, key),
    )
}

fn lower_body_uncached(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Arc<(Arc<Body>, Arc<SourceMap>)> {
    let id = join(file, unit_ast, key);
    let unit = id.unit();
    let map = ast_id_map(db, unit.file);
    let mut out = Body::default();
    let source = match id {
        BodyId::Concurrent(unit) => {
            let tree = item_tree(db, unit);
            let mut lower = Lower::new(&map, Some(&tree));
            if let Some(node) = item_node(db, unit, unit.ast) {
                out.top = lower.concurrent_body(&node);
            }
            finish(lower, &mut out)
        }
        BodyId::Process(_, ast) | BodyId::Subprogram(_, ast) => {
            let mut lower = Lower::new(&map, None);
            if let Some(node) = item_node(db, unit, ast) {
                let (top, sensitivity) = lower.sequential_body(&node);
                out.top = top;
                out.sensitivity = sensitivity;
            }
            finish(lower, &mut out)
        }
    };
    Arc::new((Arc::new(out), Arc::new(source)))
}

fn finish(mut lower: Lower<'_>, out: &mut Body) -> SourceMap {
    lower.tree.build_index();
    out.locals = lower.tree;
    out.decl_data = lower.data;
    out.exprs = lower.exprs;
    out.stmts = lower.stmts;
    lower.map
}

/// The statements, local declarations and expressions of one body.
/// Unchanged unless the body itself changes.
pub fn body(db: &dyn Db, id: BodyId) -> Arc<Body> {
    let (file, unit, key) = split(id);
    body_query(db, file, unit, key)
}

#[salsa::tracked(returns(clone))]
pub fn body_query(db: &dyn Db, file: SourceFile, unit_ast: FileAstId, key: BodyKey) -> Arc<Body> {
    db.note_execution("body");
    lower_body_query(db, file, unit_ast, key).0.clone()
}

/// [`body`] with its source map and lowering diagnostics.
pub fn body_with_source_map(db: &dyn Db, id: BodyId) -> (Arc<Body>, Arc<SourceMap>) {
    let lowered = lower_body(db, id);
    (lowered.0.clone(), lowered.1.clone())
}

/// Where a body sits, for connecting scopes during name resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyScope {
    /// The body that encloses this one: the process or subprogram body in
    /// whose local declarations a nested subprogram body is declared. None
    /// for a body declared in the design unit, including in a protected
    /// type body or a nested package of the unit.
    pub parent: Option<BodyId>,
    /// The region that contains the body's declaration, in the parent
    /// body's [`Body::locals`] or else in the unit's [`item_tree`]. For an
    /// unlabelled process, which declares nothing, the region of the
    /// innermost block or generate around it, or the root.
    pub region: RegionId,
    /// The declaration of the body in that tree: the subprogram body's
    /// specification ([`SubprogramForm::Body`]) or the label of a labelled
    /// process. The local declarations of the body continue the region the
    /// declaration opens ([`Decl::region`]; for a process, the
    /// [`Owner::Process`] region found by AST id). None for a concurrent
    /// body and an unlabelled process.
    pub decl: Option<DeclId>,
}

/// The enclosing body, region and declaration of a body.
pub fn body_scope(db: &dyn Db, id: BodyId) -> BodyScope {
    let (file, unit, key) = split(id);
    body_scope_query(db, file, unit, key)
}

#[salsa::tracked(returns(clone))]
pub fn body_scope_query(
    db: &dyn Db,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> BodyScope {
    db.note_execution("body_scope");
    let id = join(file, unit_ast, key);
    let unit = id.unit();
    let mut scope = BodyScope {
        parent: None,
        region: ItemTree::ROOT,
        decl: None,
    };
    let (BodyId::Process(_, ast) | BodyId::Subprogram(_, ast)) = id else {
        return scope;
    };
    let Some(node) = item_node(db, unit, ast) else {
        return scope;
    };
    let map = ast_id_map(db, unit.file);
    let unit_tree = item_tree(db, unit);
    // The innermost enclosing body, and the AST ids of the syntax around
    // this body up to it.
    let mut around = Vec::new();
    for a in std::iter::successors(node.parent(), |n| n.parent()) {
        let Some(id) = map.id(&a) else { continue };
        if id == unit.ast {
            break;
        }
        match a.kind() {
            crate::syntax::SyntaxKind::ProcessStatement => {
                scope.parent = Some(BodyId::Process(unit, id));
                break;
            }
            crate::syntax::SyntaxKind::SubprogramBody => {
                scope.parent = Some(BodyId::Subprogram(unit, id));
                break;
            }
            _ => around.push(id),
        }
    }
    let parent_body = scope.parent.map(|p| body(db, p));
    let tree: &ItemTree = parent_body.as_deref().map_or(&unit_tree, |b| &b.locals);
    scope.decl = tree.decls_of_ast(ast).find(|&d| match tree.decl(d).kind {
        DeclKind::Subprogram { .. } => matches!(id, BodyId::Subprogram(..)),
        DeclKind::Label(LabelClass::Process) => matches!(id, BodyId::Process(..)),
        _ => false,
    });
    scope.region = match scope.decl {
        Some(d) => tree.region_of_decl(d),
        None => around
            .iter()
            .find_map(|&a| tree.region_of_ast(a))
            .unwrap_or(ItemTree::ROOT),
    };
    scope
}

/// The kind of a lowered body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    /// The concurrent statement part of an entity or architecture.
    Concurrent,
    Process,
    Function,
    Procedure,
}

/// One lowered body with its source map and the bodies nested in it.
#[derive(Debug, Clone)]
pub struct HirBody {
    pub id: BodyId,
    pub scope: BodyScope,
    pub kind: BodyKind,
    /// The process label or subprogram designator.
    pub name: Option<Name>,
    /// The process or subprogram body node; None for a concurrent body.
    pub ast: Option<FileAstId>,
    pub body: Arc<Body>,
    pub map: Arc<SourceMap>,
    pub nested: Vec<HirBody>,
}

/// One lowered design unit.
#[derive(Debug, Clone)]
pub struct HirUnit {
    pub id: UnitId,
    pub file: FileId,
    pub path: Arc<str>,
    pub tree: Arc<ItemTree>,
    pub exprs: Arc<DeclExprs>,
    pub map: Arc<SourceMap>,
    pub bodies: Vec<HirBody>,
}

/// Every indexed design unit lowered to HIR, with lexical, syntax and
/// lowering diagnostics. Index diagnostics are reported by the unit index.
#[derive(Debug, Clone, Default)]
pub struct HirReport {
    /// Sorted by library, primary unit name, primary before secondary
    /// units, architecture name, path and position.
    pub units: Vec<HirUnit>,
    /// Sorted by path, position and code.
    pub diagnostics: Vec<(Arc<str>, Diagnostic)>,
}
