//! Types of the declarations of one arena: a unit's item tree, or the
//! local declarations of a body.
//!
//! The arena's own declarations are typed in one pass, on demand and in
//! any order. Declarations of other arenas are read through
//! [`decl_type_query`], one query per declaration, which reads only that
//! arena's item tree, declaration expressions and name resolution. A unit
//! that names a type of a package therefore depends on that type alone:
//! an edit to an initial value or a body of the package re-runs the
//! package's typing, whose unchanged answer for the type keeps the user
//! valid.
use super::lang::{Lang, LangItems, ieee_item, lang_items_query};
use super::model::*;
use super::{code, implicit};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, BodyKey, Constraint, DeclData, DeclId, DeclKind, Expr, ExprId, ItemTree, ListKind,
    Literal, ObjectClass, Resolution, SubprogramForm, SubtypeIndication, TypeDef as HirTypeDef,
};
use crate::hir::{Body, DeclExprs, EntryKind, UnaryOp};
use crate::index::{FileAstId, UnitSource};
use crate::resolve::{
    self, Arena, DeclKey, Def, Res, Site, Table, resolve_body_query, resolve_unit_query,
    table_query,
};
use std::cell::OnceCell;
use std::rc::Rc;
use std::sync::Arc;

/// Where a typing diagnostic points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum At {
    Expr(ExprId),
    Decl(DeclId),
}

/// An offset-free typing diagnostic of an arena.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Issue {
    pub code: &'static str,
    pub at: At,
    pub message: String,
}

/// The type of every declaration of an arena, by [`DeclId`], with the
/// diagnostics of typing them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArenaTypes {
    pub decls: Vec<DeclTy>,
    pub issues: Vec<Issue>,
}

pub(crate) fn split(arena: Arena) -> (SourceFile, FileAstId, Option<BodyKey>) {
    match arena {
        Arena::Unit(u) => (u.file, u.ast, None),
        Arena::Body(b) => match b {
            hir::BodyId::Concurrent(u) => (u.file, u.ast, Some(BodyKey::Concurrent)),
            hir::BodyId::Process(u, a) => (u.file, u.ast, Some(BodyKey::Process(a))),
            hir::BodyId::Subprogram(u, a) => (u.file, u.ast, Some(BodyKey::Subprogram(a))),
        },
    }
}

fn join(file: SourceFile, unit: FileAstId, key: Option<BodyKey>) -> Arena {
    let u = UnitSource { file, ast: unit };
    match key {
        None => Arena::Unit(u),
        Some(BodyKey::Concurrent) => Arena::Body(hir::BodyId::Concurrent(u)),
        Some(BodyKey::Process(a)) => Arena::Body(hir::BodyId::Process(u, a)),
        Some(BodyKey::Subprogram(a)) => Arena::Body(hir::BodyId::Subprogram(u, a)),
    }
}

/// The types of the declarations of an arena.
pub fn arena_types(db: &dyn Db, project: Project, arena: Arena) -> Arc<ArenaTypes> {
    let (file, ast, key) = split(arena);
    arena_types_query(db, project, file, ast, key)
}

/// What typing reads of an arena besides its declarations: the resolution
/// of each expression and the incomplete type declarations, by the key of
/// the type they declare. Indexed once per arena, so every typer opened
/// over the arena, one per instantiation in it, shares it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ArenaIndex {
    res: FastMap<ExprId, Res>,
    incompletes: FastMap<DeclKey, DeclId>,
}

impl ArenaIndex {
    /// The types declared by the incomplete type declarations of the arena,
    /// by the key of the type they declare.
    pub fn incompletes(&self) -> impl Iterator<Item = &DeclKey> {
        self.incompletes.keys()
    }
}

#[salsa::tracked(returns(clone))]
pub fn arena_index_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<ArenaIndex> {
    db.note_execution("arena_index");
    let arena = join(file, unit_ast, key);
    let resolved = match arena {
        Arena::Unit(u) => resolve_unit_query(db, project, u.file, u.ast),
        Arena::Body(_) => resolve_body_query(
            db,
            project,
            file,
            unit_ast,
            key.unwrap_or(BodyKey::Concurrent),
        ),
    };
    let mut res = FastMap::default();
    for u in &resolved.uses {
        if let Site::Expr(a, e) = &u.site
            && *a == arena
        {
            res.insert(*e, u.res.clone());
        }
    }
    let table = table(db, arena);
    let mut incompletes = FastMap::default();
    let mut scan = |tree: &ItemTree| {
        for (i, decl) in tree.decls.iter().enumerate() {
            if matches!(decl.kind, DeclKind::Type(crate::hir::TypeKind::Incomplete))
                && let Some(k) = table.key(DeclId(i as u32))
            {
                incompletes.entry(k.clone()).or_insert(DeclId(i as u32));
            }
        }
    };
    match arena {
        Arena::Unit(u) => scan(&hir::item_tree(db, u)),
        Arena::Body(b) => scan(&hir::body(db, b).locals),
    }
    Arc::new(ArenaIndex { res, incompletes })
}

pub(crate) fn table(db: &dyn Db, arena: Arena) -> Arc<Table> {
    let (file, ast, key) = split(arena);
    table_query(db, file, ast, key)
}

#[salsa::tracked(returns(clone), cycle_result = arena_types_cycle)]
pub fn arena_types_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<ArenaTypes> {
    db.note_execution("arena_types");
    let arena = join(file, unit_ast, key);
    let mut t = Typer::new(db, project, arena);
    for i in 0..t.tree().decls.len() {
        t.get(DeclId(i as u32));
    }
    Arc::new(ArenaTypes {
        decls: t.out.into_dense(),
        issues: t.issues,
    })
}

fn arena_types_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _file: SourceFile,
    _unit_ast: FileAstId,
    _key: Option<BodyKey>,
) -> Arc<ArenaTypes> {
    db.note_execution("type cycle");
    Arc::default()
}

/// The type of one declaration, seen the way its key says: a declaration
/// of an uninstantiated package seen through a package instance carries
/// that instance in every type of the package it mentions.
#[salsa::tracked(returns(clone), cycle_result = decl_type_cycle)]
pub fn decl_type_query(db: &dyn Db, project: Project, key: DeclKey) -> DeclTy {
    db.note_execution("decl_type");
    let base = key.uninstantiated();
    let Some(d) = table(db, base.arena).find(&base) else {
        return DeclTy::Untyped(Untyped::Unresolved);
    };
    let types = arena_types(db, project, base.arena);
    let Some(t) = types.decls.get(d.0 as usize).cloned() else {
        return DeclTy::Untyped(Untyped::Unresolved);
    };
    match &key.instance {
        None => t,
        Some(_) => {
            let mut t = t;
            super::generic::seen_through(db, project, &mut t, &key);
            t
        }
    }
}

fn decl_type_cycle(db: &dyn Db, _id: salsa::Id, _project: Project, _key: DeclKey) -> DeclTy {
    db.note_execution("type cycle");
    DeclTy::Untyped(Untyped::Cycle)
}

/// The signature of the subprogram `key` declares or names as an alias, apart
/// from its [`decl_type_query`]: an operation asks for that of every visible
/// operator, and need not copy the names and subtypes of their parameters.
/// None when it has no type here.
#[salsa::tracked(returns(clone), cycle_result = operator_signature_cycle)]
pub fn operator_signature_query(
    db: &dyn Db,
    project: Project,
    key: DeclKey,
) -> Option<Arc<Signature>> {
    db.note_execution("operator_signature");
    signature_of(&decl_type_query(db, project, key))
}

fn operator_signature_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _key: DeclKey,
) -> Option<Arc<Signature>> {
    db.note_execution("type cycle");
    None
}

fn signature_of(t: &DeclTy) -> Option<Arc<Signature>> {
    match t {
        DeclTy::Subprogram(p) | DeclTy::Alias(AliasTy::Subprogram { profile: p, .. }) => {
            Some(Arc::new(p.signature()))
        }
        _ => None,
    }
}

/// The type of a declaration of any arena. An alias of a predefined
/// operation, seen through an instance, has that of the type there
/// ([`alias_operation_query`]). Typing asks [`decl_type_query`] instead.
pub fn decl_type(db: &dyn Db, project: Project, key: &DeclKey) -> DeclTy {
    if key.instance.is_none() {
        return decl_type_query(db, project, key.clone());
    }
    seen_decl_type(db, project, key)
}

/// [`decl_type`] of a declaration seen through an instance.
#[inline(never)]
fn seen_decl_type(db: &dyn Db, project: Project, key: &DeclKey) -> DeclTy {
    let mut t = decl_type_query(db, project, key.clone());
    if let DeclTy::Alias(AliasTy::Subprogram { target, .. }) = &mut t
        && matches!(target, Overload::Implicit(..))
        && let Some(o) = alias_operation_query(db, project, key.clone())
    {
        *target = o;
    }
    t
}

/// The predefined operation that the alias `key`, seen through an instance,
/// denotes there (LRM 4.9, 6.6.3). Which index it has depends on the
/// operations of types of other declarations, so it is not known while the
/// arena that declares the instance is typed: [`decl_type_query`] gives the
/// index of the operation in the uninstantiated package.
#[salsa::tracked(returns(clone))]
pub fn alias_operation_query(db: &dyn Db, project: Project, key: DeclKey) -> Option<Overload> {
    db.note_execution("alias_operation");
    let written = decl_type_query(db, project, key.uninstantiated());
    let DeclTy::Alias(AliasTy::Subprogram { mut target, .. }) = written else {
        return None;
    };
    super::generic::seen_overload(db, project, &key, &mut target);
    Some(target)
}

/// The definition of a declared type, if `ty` is one.
pub fn type_def(db: &dyn Db, project: Project, ty: &Ty) -> Option<TypeDef> {
    match ty {
        Ty::Decl(k) => match decl_type(db, project, k) {
            DeclTy::Type(t) => Some(t),
            _ => None,
        },
        _ => None,
    }
}

/// The holder of an arena's declarations and expressions.
enum Holder {
    Unit(Arc<ItemTree>, Arc<DeclExprs>),
    Body(Arc<Body>),
}

/// Where a subtype indication stands, for the rules about which types it
/// may denote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// A subtype declaration, attribute, alias or other place without
    /// further rules.
    Plain,
    /// The element subtype of an array or record type.
    Element,
    /// The designated subtype of an access type.
    Designated,
    /// The type mark of a file type.
    FileOf,
    /// The index subtype of an array type.
    Index,
    /// An object of this class.
    Object(Holds),
}

/// Object classes that restrict their types (LRM 6.4.2, 6.5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holds {
    Constant,
    Signal,
    Variable,
    Shared,
    File,
}

pub(crate) struct Typer<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    holder: Holder,
    table: Arc<Table>,
    index: Arc<ArenaIndex>,
    lang: Arc<LangItems>,
    out: Memo,
    issues: Vec<Issue>,
    /// The declaration being typed, innermost first.
    current: Option<DeclId>,
    /// The types of declarations of this arena seen through instances of
    /// generic packages declared in it.
    seen: FastMap<DeclKey, DeclTy>,
    /// The type declarations of the arena with their literals and units,
    /// found once.
    owners: OnceCell<FastMap<hir::Src, Owned>>,
    /// The operator symbols looked up.
    operators: Vec<Operators>,
    /// The item tree and name table of the arena, for looking them up.
    held: resolve::Held<'a>,
}

/// An operator symbol, with the signatures of the operators it denotes at
/// each place that was asked for, one place for all that see the same ones.
struct Operators {
    symbol: &'static str,
    name: Name,
    seen: FastMap<resolve::Frame, Rc<[Arc<Signature>]>>,
}

/// A type declaration and the literals and units it declares, in order.
#[derive(Default)]
struct Owned {
    ty: Option<DeclId>,
    literals: Vec<DeclId>,
    units: Vec<DeclId>,
}

impl<'a> Typer<'a> {
    fn new(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        let mut t = Self::open(db, project, arena);
        let n = t.tree().decls.len();
        t.out = Memo::Dense(vec![None; n], vec![false; n]);
        t
    }

    // For generic substitution: an arena's instantiations typed on their own.

    /// A typer of `arena` that types only the declarations it is asked
    /// for: its cost does not grow with the size of the arena.
    pub(super) fn open(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        let holder = match arena {
            Arena::Unit(u) => Holder::Unit(hir::item_tree(db, u), hir::decl_exprs(db, u)),
            Arena::Body(b) => Holder::Body(hir::body(db, b)),
        };
        let (file, ast, key) = split(arena);
        Self {
            db,
            project,
            arena,
            holder,
            table: table(db, arena),
            index: arena_index_query(db, project, file, ast, key),
            lang: lang_items_query(db, project),
            out: Memo::Sparse(FastMap::default(), FastSet::default()),
            issues: Vec::new(),
            current: None,
            seen: FastMap::default(),
            owners: OnceCell::new(),
            operators: Vec::new(),
            held: resolve::Held::new(db, arena),
        }
    }
    pub(super) fn arena(&self) -> Arena {
        self.arena
    }
    pub(super) fn db(&self) -> &'a dyn Db {
        self.db
    }
    pub(super) fn project(&self) -> Project {
        self.project
    }
    pub(super) fn table(&self) -> &Table {
        &self.table
    }
    pub(super) fn res_of(&self, e: ExprId) -> Option<&Res> {
        self.index.res.get(&e)
    }
    pub(super) fn decl(&self, d: DeclId) -> &crate::hir::Decl {
        self.tree().decl(d)
    }
    pub(super) fn decl_data(&self, d: DeclId) -> DeclData {
        self.data(d)
    }
    pub(super) fn region_data(&self, r: crate::hir::RegionId) -> crate::hir::RegionData {
        match &self.holder {
            Holder::Unit(_, e) => e.regions.get(r.0 as usize).cloned().unwrap_or_default(),
            Holder::Body(_) => crate::hir::RegionData::None,
        }
    }
    /// The subtype the actual of a generic type denotes.
    /// The subtype the actual `e` of a generic type denotes, a subtype
    /// indication checked by the rules of every subtype indication (LRM
    /// 6.3, 6.5.7.2). Written as a name with parenthesised groups, as an
    /// actual can be (`bit_vector(1 downto 0)`, `t(open)(3 downto 0)`,
    /// `r(f(0 to 1))`), its groups are the constraint
    /// [`hir::applied_constraint`] reads them as.
    pub(super) fn type_actual(&mut self, e: ExprId) -> Result<Subtype, Untyped> {
        let before = self.issues.len();
        let s = if matches!(self.expr(e), Expr::Apply { .. }) {
            let (mark, c) = match hir::applied_constraint(&|x| self.expr(x), e) {
                Some(Ok(mc)) => mc,
                Some(Err(m)) => {
                    // The groups after the mark form no constraint, as the
                    // declaration grammar reads one: no subtype indication.
                    let mark = hir::apply_groups(&|x| self.expr(x), e).map_or(e, |(m, _)| m);
                    self.mark(mark)?;
                    self.issue(
                        code::CONSTRAINT,
                        At::Expr(m.at),
                        format!(
                            "the groups after the type mark form no constraint, as {}, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)",
                            m.why
                        ),
                    );
                    return Err(Untyped::Constraint);
                }
                None => return Err(Untyped::Expression),
            };
            let mut s = self.mark(mark)?;
            s.constraint = Some(self.constraint(&s, &c, mark));
            s
        } else {
            self.indication(e, Place::Plain)?
        };
        // One whose constraint does not fit denotes no subtype an instance
        // could be judged with.
        if self.issues[before..]
            .iter()
            .any(|i| i.code == code::CONSTRAINT)
        {
            return Err(Untyped::Constraint);
        }
        Ok(s)
    }
    /// The diagnostics of what this typer typed.
    pub(super) fn into_issues(self) -> Vec<Issue> {
        self.issues
    }
    pub(super) fn type_of(&mut self, k: &DeclKey) -> DeclTy {
        self.of_key(k)
    }
    /// The base types a signature's type marks denote.
    fn signature_bases(&mut self, sig: &hir::Signature) -> Result<Signature, Untyped> {
        let params = sig.params.iter().map(|&p| self.signature_mark(p));
        Ok(Signature {
            params: params.collect::<Result<_, _>>()?,
            result: sig.result.map(|r| self.signature_mark(r)).transpose()?,
        })
    }

    /// The base type that the type mark `e` of a signature denotes.
    pub(super) fn signature_mark(&mut self, e: ExprId) -> Result<Ty, Untyped> {
        match self.expr(e) {
            // A prefix of another attribute only (LRM 16.2.2), which typing
            // reports.
            Expr::Attribute {
                designator: Some(n),
                ..
            } if n.as_str() == "base" => Err(Untyped::Expression),
            _ => self.mark(e).map(|s| s.base),
        }
    }

    /// The base type that the simple name `e` denotes where the declaration
    /// `d` is, whatever name resolution has for it as visible by selection.
    pub(super) fn directly_visible_type(&mut self, d: DeclId, e: ExprId) -> Option<Ty> {
        let Expr::Name(n) = self.expr(e) else {
            return None;
        };
        let &(region, pos) = self.table.at.get(d.0 as usize)?;
        let scope = resolve::ScopeId {
            arena: self.arena,
            region,
        };
        let found = resolve::candidates_at(self.db, self.project, scope, pos, &n);
        match found.as_slice() {
            [
                resolve::Candidate {
                    def: Def::Decl(k), ..
                },
            ] => self.named(k, e).ok().map(|s| s.base),
            _ => None,
        }
    }

    fn tree(&self) -> &ItemTree {
        match &self.holder {
            Holder::Unit(t, _) => t,
            Holder::Body(b) => &b.locals,
        }
    }

    pub(super) fn expr(&self, id: ExprId) -> Expr {
        let exprs = match &self.holder {
            Holder::Unit(_, e) => &e.exprs,
            Holder::Body(b) => &b.exprs,
        };
        exprs.get(id.0 as usize).cloned().unwrap_or(Expr::Missing)
    }

    pub(super) fn data(&self, d: DeclId) -> DeclData {
        let data = match &self.holder {
            Holder::Unit(_, e) => &e.decls,
            Holder::Body(b) => &b.decl_data,
        };
        data.get(d.0 as usize).cloned().unwrap_or_default()
    }

    fn issue(&mut self, code: &'static str, at: At, message: String) {
        self.issues.push(Issue { code, at, message });
    }

    fn key(&self, d: DeclId) -> Option<DeclKey> {
        self.table.key(d).cloned()
    }

    /// The type of a declaration of this arena, computed once.
    fn get(&mut self, d: DeclId) -> DeclTy {
        if let Some(t) = self.out.get(d) {
            return t.clone();
        }
        if !self.out.start(d) {
            return DeclTy::Untyped(Untyped::Cycle);
        }
        let outer = self.current.replace(d);
        let t = self.compute(d);
        self.current = outer;
        self.out.finish(d, t.clone());
        t
    }

    /// The type of a declaration of any arena. One of this arena seen
    /// through an instance of a generic package declared here is typed here
    /// too: the types of the whole arena, which this typer may be computing,
    /// are not needed for it, only what the declaration and the actuals of
    /// the instance name.
    fn of_key(&mut self, k: &DeclKey) -> DeclTy {
        if k.arena != self.arena {
            return decl_type_query(self.db, self.project, k.clone());
        }
        if k.instance.is_none() {
            return match self.table.find(k) {
                Some(d) => self.get(d),
                None => decl_type_query(self.db, self.project, k.clone()),
            };
        }
        let Some(d) = self.table.find(&k.uninstantiated()) else {
            return DeclTy::Untyped(Untyped::Unresolved);
        };
        if let Some(t) = self.seen.get(k) {
            return t.clone();
        }
        let mut t = self.get(d);
        if t == DeclTy::Untyped(Untyped::Cycle) {
            return t;
        }
        super::generic::seen_through(self.db, self.project, &mut t, k);
        self.seen.insert(k.clone(), t.clone());
        t
    }

    /// Whether `k` is declared in this arena or seen through an instance
    /// declared in it.
    fn here(&self, k: &DeclKey) -> bool {
        let mut k = k;
        loop {
            if k.arena == self.arena {
                return true;
            }
            match k.instance.as_ref().map(|i| &i.container) {
                Some(resolve::Container::Decl(c)) => k = c,
                _ => return false,
            }
        }
    }

    /// The predefined operations of a type. Those of a type of another
    /// arena are kept per type; those of a type of this arena depend on
    /// the declarations being typed.
    fn implicit_ops_of(&mut self, ty: &Ty) -> Arc<[super::model::ImplicitOp]> {
        match ty {
            Ty::Decl(k) if self.here(k) => {
                let lang = self.lang.clone();
                implicit::ops(self, &lang, ty).into()
            }
            _ => implicit::implicit_ops(self.db, self.project, ty),
        }
    }

    fn kind_of(&self, k: &DeclKey) -> Option<DeclKind> {
        resolve::decl_kind_query(self.db, k.arena.unit().file, k.uninstantiated())
    }

    /// The definition of a type.
    fn def_of(&mut self, ty: &Ty) -> Option<TypeDef> {
        match ty {
            Ty::Decl(k) => match self.of_key(k) {
                DeclTy::Type(t) => Some(t),
                _ => None,
            },
            _ => None,
        }
    }

    /// The class of a type, or None when it is not known: an untyped
    /// declaration, or a generic type seen through an interface package or
    /// an instance that gives it no actual. Checks
    /// that depend on the class skip such types and never report them.
    fn class_of(&mut self, ty: &Ty) -> Option<Class> {
        match ty {
            Ty::UniversalInteger => Some(Class::UniversalInteger),
            Ty::UniversalReal => Some(Class::UniversalReal),
            Ty::Error => None,
            Ty::Decl(_) if self.opaque(ty) => None,
            Ty::Decl(_) => self.def_of(ty).map(|t| t.class()),
        }
    }

    /// Whether a type is a generic type seen through a package instance or
    /// an interface package. Its class is that of the actual, which is not
    /// substituted here, so nothing that depends on the class is checked.
    fn opaque(&mut self, ty: &Ty) -> bool {
        match ty {
            Ty::Decl(k) => {
                k.instance.is_some()
                    && self
                        .def_of(ty)
                        .is_some_and(|d| d.class() == Class::Interface)
            }
            _ => false,
        }
    }

    /// Whether a signature mentions a type whose class is not known.
    fn signature_opaque(&mut self, sig: &Signature) -> bool {
        let types: Vec<Ty> = sig
            .params
            .iter()
            .chain(sig.result.iter())
            .cloned()
            .collect();
        types
            .iter()
            .any(|t| *t == Ty::Error || self.opaque(t) || self.class_of(t).is_none())
    }

    fn lang_ty(&self, lang: Lang) -> Ty {
        self.lang
            .key(lang)
            .map_or(Ty::Error, |k| Ty::Decl(k.clone()))
    }

    fn compute(&mut self, d: DeclId) -> DeclTy {
        let decl = self.tree().decl(d).clone();
        let data = self.data(d);
        match &decl.kind {
            DeclKind::Type(_) | DeclKind::InterfaceType => self.type_decl(d),
            DeclKind::Subtype => match data {
                DeclData::Subtype(e) => match self.indication(e, Place::Plain) {
                    Ok(s) => DeclTy::Subtype(s),
                    Err(u) => DeclTy::Untyped(u),
                },
                _ => DeclTy::Untyped(Untyped::Missing),
            },
            DeclKind::Constant { .. }
            | DeclKind::Signal(_)
            | DeclKind::Variable { .. }
            | DeclKind::File
            | DeclKind::InterfaceObject { .. }
            | DeclKind::Field => self.object(d, &decl.kind, &data),
            DeclKind::Guard => DeclTy::Object(Subtype::of(self.lang_ty(Lang::Boolean))),
            DeclKind::GenerateParameter | DeclKind::LoopParameter => match data {
                DeclData::Parameter(e) => match self.discrete(e) {
                    Some(s) => DeclTy::Object(s),
                    None => DeclTy::Untyped(Untyped::Expression),
                },
                _ => DeclTy::Untyped(Untyped::Missing),
            },
            DeclKind::Alias { .. } => self.alias(d, &data),
            DeclKind::Attribute => match data {
                DeclData::Mark(e) => match self.indication(e, Place::Plain) {
                    Ok(s) => DeclTy::Attribute(s),
                    Err(u) => DeclTy::Untyped(u),
                },
                _ => DeclTy::Untyped(Untyped::Missing),
            },
            DeclKind::Subprogram {
                form: SubprogramForm::Instance,
                ..
            } => super::generic::subprogram_instance(self, d),
            DeclKind::Subprogram { function, .. }
            | DeclKind::InterfaceSubprogram { function, .. } => {
                let result = match data {
                    DeclData::Subprogram { result, .. }
                    | DeclData::InterfaceSubprogram { result, .. } => result,
                    _ => None,
                };
                self.profile(d, *function, result)
            }
            DeclKind::EnumLiteral => match self.owner_type(d) {
                Some(t) => DeclTy::Literal(t),
                None => DeclTy::Untyped(Untyped::Missing),
            },
            DeclKind::PhysicalUnit { .. } => {
                let Some(t) = self.owner_type(d) else {
                    return DeclTy::Untyped(Untyped::Missing);
                };
                if let DeclData::Unit(e) = data {
                    self.unit_value(e, d, &t);
                }
                DeclTy::Unit(t)
            }
            _ => DeclTy::None,
        }
    }

    /// The declarations of the type declaration at `src`.
    fn owned(&self, src: hir::Src) -> Option<&Owned> {
        self.owners
            .get_or_init(|| {
                let mut out: FastMap<hir::Src, Owned> = FastMap::default();
                let decls = &self.tree().decls;
                self.db.note_steps("type member", decls.len());
                for (i, x) in decls.iter().enumerate() {
                    let d = DeclId(i as u32);
                    match x.kind {
                        DeclKind::Type(_) if x.sub == 0 => {
                            out.entry(x.src).or_default().ty.get_or_insert(d);
                        }
                        DeclKind::EnumLiteral => out.entry(x.src).or_default().literals.push(d),
                        DeclKind::PhysicalUnit { .. } => {
                            out.entry(x.src).or_default().units.push(d);
                        }
                        _ => {}
                    }
                }
                out
            })
            .get(&src)
    }

    /// The type declared by the declaration that declares literal or unit
    /// `d`.
    fn owner_type(&self, d: DeclId) -> Option<Ty> {
        let ty = self.owned(self.tree().decl(d).src)?.ty?;
        self.key(ty).map(Ty::Decl)
    }

    /// The literals or units of the type declaration `d`, in order.
    fn members(&self, d: DeclId, unit: bool) -> Arc<[Name]> {
        let tree = self.tree();
        let Some(o) = self.owned(tree.decl(d).src) else {
            return Arc::default();
        };
        let list = if unit { &o.units } else { &o.literals };
        list.iter()
            .filter_map(|&x| tree.decl(x).name.clone())
            .collect()
    }

    /// A secondary unit must be defined by an integer multiple of a unit of
    /// its own type (LRM 5.2.4.1).
    fn unit_value(&mut self, e: ExprId, d: DeclId, ty: &Ty) {
        let unit = match self.expr(e) {
            Expr::Physical { value, unit } => {
                if matches!(value, hir::Literal::Real(_)) {
                    let name = self.tree().decl(d).name.clone();
                    self.issue(
                        code::UNIT,
                        At::Expr(e),
                        format!(
                            "secondary unit {} must be an integer multiple of a unit, so its literal takes no point (LRM 5.2.4.1)",
                            name.map_or_else(String::new, |n| n.to_string())
                        ),
                    );
                }
                unit
            }
            Expr::Name(_) => e,
            _ => return,
        };
        let Some(Res::Def(Def::Decl(k))) = self.index.res.get(&unit).cloned() else {
            return;
        };
        let theirs = match self.of_key(&k) {
            DeclTy::Unit(t) => Some(t),
            _ => None,
        };
        if theirs.as_ref() != Some(ty) {
            let name = self.tree().decl(d).name.clone();
            self.issue(
                code::UNIT,
                At::Expr(unit),
                format!(
                    "unit {} is not a unit of the type that declares {}",
                    k.name,
                    name.map_or_else(String::new, |n| n.to_string())
                ),
            );
        }
    }

    fn type_decl(&mut self, d: DeclId) -> DeclTy {
        let decl = self.tree().decl(d).clone();
        let Some(key) = self.key(d) else {
            return DeclTy::Untyped(Untyped::Missing);
        };
        let lang = self.lang.of(&key).or_else(|| ieee_item(self.db, &key));
        let declared = resolve::declared_generic(self.db, self.project, &key);
        let ty = Ty::Decl(declared.unwrap_or_else(|| key.clone()));
        let mk = |kind| {
            DeclTy::Type(TypeDef {
                ty: ty.clone(),
                kind,
                lang,
            })
        };
        if decl.kind == DeclKind::InterfaceType {
            return mk(TypeKind::Interface);
        }
        let DeclData::Type(def) = self.data(d) else {
            return DeclTy::Untyped(Untyped::Missing);
        };
        match def {
            HirTypeDef::Enumeration => mk(TypeKind::Enumeration {
                literals: self.members(d, false),
            }),
            HirTypeDef::Range(e) => match self.bounds_class(e) {
                Ok(true) => mk(TypeKind::Floating),
                Ok(false) => mk(TypeKind::Integer),
                Err(u) => DeclTy::Untyped(u),
            },
            HirTypeDef::Physical(e) => {
                if let Ok(true) = self.bounds_class(e) {
                    self.issue(
                        code::BOUNDS,
                        At::Expr(e),
                        "the range of a physical type must have integer bounds".into(),
                    );
                }
                mk(TypeKind::Physical {
                    units: self.members(d, true),
                })
            }
            HirTypeDef::Array { indices, element } => {
                let constrained = matches!(
                    decl.kind,
                    DeclKind::Type(crate::hir::TypeKind::Array { constrained: true })
                );
                let mut out = Vec::new();
                for index in &indices {
                    out.push(match index {
                        hir::Index::Unbounded(m) => Index {
                            subtype: self.indication(*m, Place::Index).ok(),
                            unbounded: true,
                        },
                        hir::Index::Constrained(e) => Index {
                            subtype: self.discrete(*e),
                            unbounded: false,
                        },
                    });
                }
                match self.indication(element, Place::Element) {
                    Ok(element) => mk(TypeKind::Array {
                        indices: out,
                        element,
                        constrained,
                    }),
                    Err(u) => DeclTy::Untyped(u),
                }
            }
            HirTypeDef::Record => {
                let mut fields = Vec::new();
                let region = decl.region;
                let entries: Vec<DeclId> = region
                    .map(|r| {
                        self.tree()
                            .region(r)
                            .entries
                            .iter()
                            .filter_map(|e| match e.kind {
                                EntryKind::Decl(f) => Some(f),
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                for f in entries {
                    let name = self.tree().decl(f).name.clone();
                    match (self.get(f), name) {
                        (DeclTy::Object(s), Some(n)) => fields.push((n, s)),
                        (DeclTy::Untyped(u), _) => return DeclTy::Untyped(u),
                        _ => {}
                    }
                }
                mk(TypeKind::Record {
                    fields: fields.into(),
                })
            }
            HirTypeDef::Access(e) => match self.indication(e, Place::Designated) {
                Ok(designated) => mk(TypeKind::Access { designated }),
                Err(u) => DeclTy::Untyped(u),
            },
            HirTypeDef::File(e) => match self.indication(e, Place::FileOf) {
                Ok(of) => {
                    // Only an array type mark gives the LENGTH form; a
                    // record keeps the two-parameter READ (LRM 5.5.2).
                    let array = matches!(
                        self.def_of(&of.base),
                        Some(TypeDef {
                            kind: TypeKind::Array { .. },
                            ..
                        })
                    );
                    let unbounded = array && self.unbounded(&of, 0);
                    mk(TypeKind::File { of, unbounded })
                }
                Err(u) => DeclTy::Untyped(u),
            },
            HirTypeDef::Protected => mk(TypeKind::Protected),
            HirTypeDef::ProtectedBody => DeclTy::None,
            // With its full declaration it declares one type, whose key
            // both share (LRM 5.4.2).
            HirTypeDef::Incomplete => DeclTy::Type(TypeDef {
                ty: ty.clone(),
                kind: TypeKind::Incomplete {
                    completed: matches!(&ty, Ty::Decl(k)
                        if self.table.find(k).is_some_and(|f| f != d)),
                },
                lang,
            }),
            HirTypeDef::Missing => DeclTy::Untyped(Untyped::Missing),
        }
    }

    /// Whether the bounds of a range type definition are floating (true)
    /// or integer (false), decided by the types of the bound expressions
    /// (LRM 5.2.3.1, 5.2.5.1).
    fn bounds_class(&mut self, e: ExprId) -> Result<bool, Untyped> {
        let (left, right) = match self.expr(e) {
            Expr::Range { left, right, .. } => (left, right),
            Expr::Missing => return Err(Untyped::Missing),
            _ => {
                return match self
                    .discrete_or_range(e)
                    .and_then(|s| self.class_of(&s.base))
                {
                    Some(c) if c.is_discrete() => Ok(false),
                    Some(Class::Floating | Class::UniversalReal) => Ok(true),
                    _ => Err(Untyped::Bounds),
                };
            }
        };
        let l = self.numeric_class(left);
        let r = self.numeric_class(right);
        match (l, r) {
            (Some(a), Some(b)) if a != b => {
                self.issue(
                    code::BOUNDS,
                    At::Expr(e),
                    "the bounds of a range type definition must both be integer or both floating"
                        .into(),
                );
                Ok(a)
            }
            (Some(a), _) | (None, Some(a)) => Ok(a),
            (None, None) => {
                // Bounds of a known type that is neither integer nor
                // floating (LRM 5.2.1).
                for b in [left, right] {
                    if let Some([t]) = self.value_types(b, 0).as_deref()
                        && let Some(c) = self.class_of(t)
                        && !matches!(
                            c,
                            Class::Integer
                                | Class::Floating
                                | Class::UniversalInteger
                                | Class::UniversalReal
                        )
                    {
                        let name = self.ty_name(t);
                        self.issue(
                            code::BOUNDS,
                            At::Expr(b),
                            format!(
                                "the bounds of a range type definition must be of an integer or floating type, not {name}"
                            ),
                        );
                        break;
                    }
                }
                Err(Untyped::Bounds)
            }
        }
    }

    /// Whether an expression is of a floating type (true) or an integer
    /// type (false), where its form or the declarations it names tell. The
    /// bounds of a range type definition are of one of them (LRM 5.2.3.1,
    /// 5.2.5.1), so its other possible types do not count.
    fn numeric_class(&mut self, e: ExprId) -> Option<bool> {
        let types = self.value_types(e, 0)?;
        let mut class = None;
        for t in &types {
            let c = match self.class_of(t)? {
                Class::Integer | Class::UniversalInteger => false,
                Class::Floating | Class::UniversalReal => true,
                _ => continue,
            };
            if class.is_some_and(|x| x != c) {
                return None;
            }
            class = Some(c);
        }
        class
    }

    /// The possible types of a value expression, as far as its form and
    /// the declarations its names denote tell without overload
    /// resolution. None when that needs expression typing.
    fn value_types(&mut self, e: ExprId, depth: u32) -> Option<Vec<Ty>> {
        if depth > 64 {
            return None;
        }
        match self.expr(e) {
            Expr::Literal(Literal::Integer(_)) => Some(vec![Ty::UniversalInteger]),
            Expr::Literal(Literal::Real(_)) => Some(vec![Ty::UniversalReal]),
            Expr::Physical { unit, .. } => self.value_types(unit, depth + 1),
            Expr::Paren(x) => self.value_types(x, depth + 1),
            Expr::Unary {
                op: op @ (UnaryOp::Plus | UnaryOp::Minus | UnaryOp::Abs),
                operand,
            } => {
                let t = self.value_types(operand, depth + 1)?;
                let predefined = self.numeric(&t)?.then(|| t.clone());
                self.operation(op.symbol(), &[Some(t)], predefined)
            }
            Expr::Binary { op, lhs, rhs } => {
                use crate::hir::BinaryOp as B;
                if !matches!(
                    op,
                    B::Add | B::Sub | B::Mul | B::Div | B::Mod | B::Rem | B::Pow
                ) {
                    return None;
                }
                let l = self.value_types(lhs, depth + 1)?;
                let r = self.value_types(rhs, depth + 1);
                if op == B::Pow {
                    // The exponent does not decide the type of a power (LRM
                    // 9.2.8).
                    let power = self.numeric(&l)?
                        && r.as_ref().is_none_or(|r| self.numeric(r) != Some(false));
                    let predefined = power.then(|| l.clone());
                    return self.operation(op.symbol(), &[Some(l), r], predefined);
                }
                let r = r?;
                // An operand of another type has no predefined operation of
                // these (LRM 9.2.5 to 9.2.7).
                let predefined = if self.numeric(&l)? && self.numeric(&r)? {
                    Some(self.predefined_result(op, &l, &r)?)
                } else {
                    None
                };
                self.operation(op.symbol(), &[Some(l), Some(r)], predefined)
            }
            Expr::Qualified { mark, .. } => self.mark(mark).ok().map(|s| vec![s.base]),
            Expr::Name(_) | Expr::Selected { .. } | Expr::Literal(Literal::Char(_)) => {
                let res = self.index.res.get(&e).cloned()?;
                let defs: Vec<Def> = match res {
                    Res::Def(d) => vec![d],
                    Res::Overloaded(ds) => ds.to_vec(),
                    // An element of a record object, or a method.
                    Res::Deferred(_) => {
                        return match self.object_subtype(e) {
                            Some(s) => Some(vec![s.base]),
                            None => self.method_results(e, &[], depth),
                        };
                    }
                    _ => return None,
                };
                let mut out = Vec::new();
                for d in defs {
                    let Def::Decl(k) = d else { return None };
                    let t = match self.of_key(&k) {
                        DeclTy::Literal(t) | DeclTy::Unit(t) => t,
                        DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s)) => s.base,
                        DeclTy::Subprogram(p)
                            if p.params.is_empty() || self.rest_has_defaults(&k, &[]) =>
                        {
                            p.result?.base
                        }
                        DeclTy::Subprogram(_) => continue,
                        _ => return None,
                    };
                    if !out.contains(&t) {
                        out.push(t);
                    }
                }
                (!out.is_empty()).then_some(out)
            }
            Expr::Attribute {
                prefix,
                designator: Some(n),
                ..
            } => match n.as_str() {
                "high" | "low" | "left" | "right" => {
                    let s = self.prefix_subtype(prefix)?;
                    let mut def = self.def_of(&s.base);
                    // The attribute of an access value is that of the object
                    // it designates (LRM 8.1, 16.2.3), which is an array.
                    let mut dereferenced = false;
                    if let Some(TypeDef {
                        kind: TypeKind::Access { designated },
                        ..
                    }) = &def
                    {
                        let designated = designated.base.clone();
                        def = self.def_of(&designated);
                        dereferenced = true;
                    }
                    match def {
                        Some(TypeDef {
                            kind: TypeKind::Array { indices, .. },
                            ..
                        }) => indices.first()?.subtype.clone().map(|s| vec![s.base]),
                        _ if dereferenced => None,
                        _ => Some(vec![s.base]),
                    }
                }
                "length" | "pos" => Some(vec![Ty::UniversalInteger]),
                _ => None,
            },
            Expr::Apply { prefix, args } => {
                if let Expr::Attribute {
                    prefix: p,
                    designator: Some(n),
                    ..
                } = self.expr(prefix)
                {
                    return match n.as_str() {
                        "pos" => Some(vec![Ty::UniversalInteger]),
                        "val" | "succ" | "pred" | "leftof" | "rightof" => {
                            self.prefix_subtype(p).map(|s| vec![s.base])
                        }
                        _ => None,
                    };
                }
                match self.index.res.get(&prefix).cloned() {
                    Some(Res::Def(Def::Decl(k))) if self.is_type_like(&k) => {
                        self.mark(prefix).ok().map(|s| vec![s.base])
                    }
                    Some(Res::Def(d @ (Def::Decl(_) | Def::Implicit(_)))) if self.callable(&d) => {
                        self.call_results(prefix, &[d], &args, depth)
                    }
                    Some(Res::Overloaded(ds)) => self.call_results(prefix, &ds, &args, depth),
                    _ => match self.object_subtype(e) {
                        Some(s) => Some(vec![s.base]),
                        None => self.method_results(prefix, &args, depth),
                    },
                }
            }
            _ => None,
        }
    }

    /// Whether the one type of `types` is a numeric or physical type. None
    /// when there are several, or its class is not known.
    fn numeric(&mut self, types: &[Ty]) -> Option<bool> {
        let [t] = types else { return None };
        Some(matches!(
            self.class_of(t)?,
            Class::Integer
                | Class::Floating
                | Class::Physical
                | Class::UniversalInteger
                | Class::UniversalReal
        ))
    }

    /// The type the predefined operation `op` gives operands of the numeric
    /// types `l` and `r` (LRM 9.2.5, 9.2.7). None when that needs
    /// expression typing.
    fn predefined_result(&mut self, op: hir::BinaryOp, l: &[Ty], r: &[Ty]) -> Option<Vec<Ty>> {
        use crate::hir::BinaryOp as B;
        let ([a], [b]) = (l, r) else { return None };
        let universal = |t: &Ty| matches!(t, Ty::UniversalInteger | Ty::UniversalReal);
        let one = if a == b {
            // The quotient of two values of one physical type is
            // universal_integer (LRM 9.2.7).
            if op == B::Div && matches!(self.class_of(a), Some(Class::Physical)) {
                &Ty::UniversalInteger
            } else {
                a
            }
        } else if universal(a) && universal(b) {
            if !matches!(op, B::Mul | B::Div) {
                return None;
            }
            &Ty::UniversalReal
        } else if universal(a) {
            b
        } else if universal(b) {
            a
        } else {
            return None;
        };
        Some(vec![one.clone()])
    }

    /// The possible types of an operation: the result `predefined` of the
    /// predefined one, if any, and that of each declared operator `symbol`
    /// visible at the declaration being typed that takes operands of these
    /// types, any where they are not known (LRM 4.5.2, 12.5). None when a
    /// visible operator is not typed.
    fn operation(
        &mut self,
        symbol: &'static str,
        operands: &[Option<Vec<Ty>>],
        predefined: Option<Vec<Ty>>,
    ) -> Option<Vec<Ty>> {
        let mut out = predefined.unwrap_or_default();
        for s in self.declared_operators(symbol)?.iter() {
            let Some(result) = &s.result else { continue };
            if s.params.len() == operands.len()
                && (s.params.iter().zip(operands))
                    .all(|(p, o)| o.as_ref().is_none_or(|o| self.takes(p, o)))
                && !out.contains(result)
            {
                out.push(result.clone());
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The signatures of the operators `symbol`, declared or named by an
    /// alias, that are visible at the declaration being typed. None when it
    /// has no place or one of them has no type here. Places that see the same
    /// declarations share them.
    fn declared_operators(&mut self, symbol: &'static str) -> Option<Rc<[Arc<Signature>]>> {
        let (region, pos) = *self.table.at.get(self.current?.0 as usize)?;
        let n = match self.operators.iter().position(|o| o.symbol == symbol) {
            Some(n) => n,
            None => {
                self.operators.push(Operators {
                    symbol,
                    name: Name::new(&format!("\"{symbol}\"")),
                    seen: FastMap::default(),
                });
                self.operators.len() - 1
            }
        };
        let name = &self.operators[n].name;
        let at = resolve::Frame::new(self.arena, region, pos);
        let at = resolve::canonical_frame(self.db, at, name, Some(&self.held));
        if let Some(known) = self.operators[n].seen.get(&at) {
            return Some(known.clone());
        }
        let found =
            resolve::resolve_name_at_query(self.db, self.project, at.scope, at.pos, name.clone());
        let mut out = Vec::new();
        for d in found.direct.iter().chain(&found.via_use) {
            let Def::Decl(k) = d else { continue };
            out.push(if k.arena == self.arena {
                signature_of(&self.of_key(k))?
            } else {
                operator_signature_query(self.db, self.project, k.clone())?
            });
        }
        let out: Rc<[Arc<Signature>]> = out.into();
        self.operators[n].seen.insert(at, out.clone());
        Some(out)
    }

    /// Whether a parameter of type `p` takes an operand of one of `types`.
    fn takes(&mut self, p: &Ty, types: &[Ty]) -> bool {
        if types.contains(p) {
            return true;
        }
        let integer = types.contains(&Ty::UniversalInteger);
        let real = types.contains(&Ty::UniversalReal);
        // The class copies the definition of the type.
        (integer || real)
            && match self.class_of(p) {
                Some(Class::Integer | Class::UniversalInteger) => integer,
                Some(Class::Floating | Class::UniversalReal) => real,
                _ => false,
            }
    }

    fn callable(&mut self, d: &Def) -> bool {
        match d {
            Def::Implicit(_) => true,
            Def::Decl(k) => matches!(self.of_key(k), DeclTy::Subprogram(_)),
            _ => false,
        }
    }

    /// The result types of the functions among `defs` that accept the
    /// positional arguments `args`, as far as their types are known.
    fn call_results(
        &mut self,
        prefix: ExprId,
        defs: &[Def],
        args: &[hir::Assoc],
        depth: u32,
    ) -> Option<Vec<Ty>> {
        let name = match self.expr(prefix) {
            Expr::Name(n) => Some(n),
            Expr::Selected { suffix, .. } => suffix,
            _ => None,
        };
        let mut arg_types = Vec::new();
        for a in args {
            arg_types.push(match (&a.formal, &a.actual) {
                (None, hir::Actual::Expr(x)) => self.value_types(*x, depth + 1),
                _ => None,
            });
        }
        let mut signatures: Vec<(Vec<Ty>, Ty)> = Vec::new();
        let given = args.len();
        for d in defs {
            match d {
                Def::Decl(k) => {
                    if let DeclTy::Subprogram(p) = self.of_key(k)
                        && let Some(r) = &p.result
                    {
                        let mut s = p.signature();
                        if given < s.params.len() && self.rest_has_defaults(k, args) {
                            s.params.truncate(given);
                        }
                        if given > 0
                            && let Some(element) = self.indexed_result(k, &r.base, given)
                        {
                            signatures.push(element);
                        }
                        signatures.push((s.params, r.base.clone()));
                    }
                }
                Def::Implicit(k) => {
                    let ty = implicit::implicit_type(self.db(), self.project(), k);
                    for op in self.implicit_ops_of(&ty).iter() {
                        if Some(&op.name) == name.as_ref()
                            && let Some(r) = op.result.clone()
                        {
                            signatures.push((op.signature().params, r));
                        }
                    }
                }
                _ => return None,
            }
        }
        let mut out = Vec::new();
        for (params, result) in signatures {
            if params.len() != given {
                continue;
            }
            let mut fits = true;
            for (p, a) in params.iter().zip(&arg_types) {
                let Some(types) = a else { continue };
                if !self.takes(p, types) {
                    fits = false;
                    break;
                }
            }
            if fits && !out.contains(&result) {
                out.push(result);
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The index types and the element type of the array type `result` of the
    /// function `k`, where a call can leave all parameters to their defaults:
    /// `given` expressions in parentheses can then index the array it returns
    /// instead of being its actuals (LRM 8.1, 8.4).
    fn indexed_result(&mut self, k: &DeclKey, result: &Ty, given: usize) -> Option<(Vec<Ty>, Ty)> {
        if !self.rest_has_defaults(k, &[]) {
            return None;
        }
        let TypeKind::Array {
            indices, element, ..
        } = self.def_of(result)?.kind
        else {
            return None;
        };
        if indices.len() != given {
            return None;
        }
        let of = indices.iter().map(|i| Some(i.subtype.clone()?.base));
        Some((of.collect::<Option<_>>()?, element.base))
    }

    /// The result types of the methods that the selected name `e` can denote,
    /// where its prefix is an object of a protected type (LRM 5.6.2, 8.3),
    /// and that accept the arguments `args`.
    fn method_results(&mut self, e: ExprId, args: &[hir::Assoc], depth: u32) -> Option<Vec<Ty>> {
        let Expr::Selected {
            prefix,
            suffix: Some(name),
            all: false,
        } = self.expr(e)
        else {
            return None;
        };
        let object = self.object_subtype(prefix)?;
        if self.class_of(&object.base) != Some(Class::Protected) {
            return None;
        }
        let Ty::Decl(k) = object.base else {
            return None;
        };
        let of = resolve::Container::Decl(k);
        let defs = resolve::exported_query(self.db, self.project, of, None, name);
        self.call_results(e, &defs, args, depth)
    }

    /// Whether a call of the subprogram `k` with the arguments `args` can
    /// leave its other parameters to their defaults (LRM 9.3.4).
    fn rest_has_defaults(&self, k: &DeclKey, args: &[hir::Assoc]) -> bool {
        let base = k.uninstantiated();
        let (file, ast, key) = split(base.arena);
        let Some(d) = resolve::table_query(self.db, file, ast, key).find(&base) else {
            return false;
        };
        let read = |tree: &hir::ItemTree| {
            let has_default = |p| {
                matches!(
                    tree.decl(p).kind,
                    DeclKind::InterfaceObject { default: true, .. }
                )
            };
            let params = tree.parameters(d);
            if args.iter().any(|a| a.formal.is_some()) {
                let defaults = params.iter().filter(|p| has_default(**p)).count();
                return defaults + args.len() >= params.len();
            }
            params.into_iter().skip(args.len()).all(has_default)
        };
        match base.arena {
            Arena::Unit(u) => read(&hir::item_tree(self.db, u)),
            Arena::Body(b) => read(&hir::body(self.db, b).locals),
        }
    }

    fn is_type_like(&self, k: &DeclKey) -> bool {
        matches!(
            self.kind_of(k),
            Some(DeclKind::Type(_) | DeclKind::Subtype | DeclKind::InterfaceType)
        )
    }

    /// Whether a declaration denotes a type or subtype, directly or as an
    /// alias of one.
    fn denotes_type(&mut self, k: &DeclKey) -> bool {
        self.is_type_like(k)
            || (matches!(self.kind_of(k), Some(DeclKind::Alias { .. }))
                && matches!(self.of_key(k), DeclTy::Alias(AliasTy::Type { .. })))
    }

    /// The subtype of the prefix of an attribute: the subtype a type mark
    /// denotes, or the subtype of an object.
    fn prefix_subtype(&mut self, prefix: ExprId) -> Option<Subtype> {
        let Some(Res::Def(Def::Decl(k))) = self.index.res.get(&prefix).cloned() else {
            return self.object_subtype(prefix);
        };
        if self.denotes_type(&k)
            && let Ok(s) = self.named(&k, prefix)
        {
            return Some(s);
        }
        match self.of_key(&k) {
            DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s)) => Some(s),
            _ => None,
        }
    }

    /// The subtype of a discrete range: an index constraint element, a
    /// for parameter's range or a constrained index of an array type.
    fn discrete(&mut self, e: ExprId) -> Option<Subtype> {
        let s = self.discrete_or_range(e)?;
        if let Some(c) = self.class_of(&s.base)
            && !c.is_discrete()
        {
            self.issue(
                code::WRONG_CLASS,
                At::Expr(e),
                format!(
                    "a discrete range must be of a discrete type, not {}",
                    c.word()
                ),
            );
        }
        Some(s)
    }

    /// The types `types` of one bound of a discrete range whose other bound
    /// is of type universal_integer: of several, those of an integer type,
    /// the only ones both bounds can be of (LRM 5.3.2.2, 9.3.6).
    fn with_universal(&mut self, mut types: Vec<Ty>) -> Vec<Ty> {
        if types.len() > 1 {
            types.retain(|t| {
                matches!(
                    self.class_of(t),
                    None | Some(Class::Integer | Class::UniversalInteger)
                )
            });
        }
        types
    }

    fn discrete_or_range(&mut self, e: ExprId) -> Option<Subtype> {
        match self.expr(e) {
            Expr::Paren(x) => self.discrete_or_range(x),
            Expr::Subtype(_) => self.indication(e, Place::Plain).ok(),
            Expr::Name(_) | Expr::Selected { .. } => {
                let Some(Res::Def(Def::Decl(k))) = self.index.res.get(&e).cloned() else {
                    return None;
                };
                if self.denotes_type(&k) {
                    self.named(&k, e).ok()
                } else {
                    None
                }
            }
            Expr::Range { left, right, .. } => {
                let l = self.value_types(left, 0)?;
                let r = self.value_types(right, 0)?;
                let mut common: Vec<Ty> = if l.iter().all(|t| *t == Ty::UniversalInteger) {
                    self.with_universal(r)
                } else if r.iter().all(|t| *t == Ty::UniversalInteger) {
                    self.with_universal(l)
                } else {
                    l.iter().filter(|t| r.contains(t)).cloned().collect()
                };
                // A universal bound that an operator could give INTEGER too is
                // of type INTEGER either way.
                if common.len() > 1
                    && let Some(i) = common.iter().position(|t| *t == Ty::UniversalInteger)
                    && common.contains(&self.lang_ty(Lang::Integer))
                {
                    common.remove(i);
                }
                match common.as_slice() {
                    // Universal bounds give INTEGER (LRM 5.3.2.2).
                    [Ty::UniversalInteger] => Some(Subtype::of(self.lang_ty(Lang::Integer))),
                    [one] => Some(Subtype::of(one.clone())),
                    _ => None,
                }
            }
            Expr::Attribute {
                prefix,
                designator: Some(n),
                ..
            } if matches!(n.as_str(), "range" | "reverse_range") => self.range_of(prefix, 1),
            Expr::Apply { prefix, args } => match self.expr(prefix) {
                Expr::Attribute {
                    prefix: p,
                    designator: Some(n),
                    ..
                } if matches!(n.as_str(), "range" | "reverse_range") => {
                    let dim = match args.first().map(|a| &a.actual) {
                        Some(hir::Actual::Expr(x)) => match self.expr(*x) {
                            Expr::Literal(Literal::Integer(v)) => u32::try_from(v).ok()?,
                            _ => return None,
                        },
                        _ => 1,
                    };
                    self.range_of(p, dim)
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// The subtype of `prefix'range(dim)`.
    fn range_of(&mut self, prefix: ExprId, dim: u32) -> Option<Subtype> {
        let s = self.prefix_subtype(prefix)?;
        let mut kind = self.def_of(&s.base)?.kind;
        if let TypeKind::Access { designated } = &kind {
            let designated = designated.clone();
            kind = self.def_of(&designated.base)?.kind;
        }
        match kind {
            TypeKind::Array { indices, .. } => {
                indices.get(dim.checked_sub(1)? as usize)?.subtype.clone()
            }
            // The 'RANGE of a generic type, which has no class, is reported
            // where its attribute name is typed (LRM 6.5.3, 16.2.3).
            k if !matches!(
                k,
                TypeKind::Record { .. } | TypeKind::Access { .. } | TypeKind::Interface
            ) =>
            {
                Some(s)
            }
            _ => None,
        }
    }

    /// The subtype a subtype indication or type mark denotes, checked
    /// against the rules of its place.
    fn indication(&mut self, e: ExprId, place: Place) -> Result<Subtype, Untyped> {
        let (si, mark) = match self.expr(e) {
            Expr::Subtype(si) => {
                let mark = si.mark;
                (Some(si), mark)
            }
            _ => (None, e),
        };
        let mut s = self.mark(mark)?;
        if let Some(si) = &si {
            // The designated subtype of an access type may name a type
            // before its full declaration only without a constraint (LRM
            // 5.4.2), whatever the full declaration allows.
            if place == Place::Designated
                && (si.constraint.is_some() || si.resolution.is_some())
                && self.incomplete(&s)
            {
                let name = s.mark.as_ref().map(|k| k.name.to_string());
                self.issue(
                    code::CIRCULAR,
                    At::Expr(mark),
                    format!(
                        "type {} is incomplete here: as the designated subtype of an access type it takes no constraint or resolution before its full declaration",
                        name.unwrap_or_default()
                    ),
                );
                return Ok(s);
            }
            self.constrain(&mut s, si);
        }
        self.check_place(&s, place, mark);
        Ok(s)
    }

    fn constrain(&mut self, s: &mut Subtype, si: &SubtypeIndication) {
        // An indication with an error resolves in a way not known.
        if let Some(r) = &si.resolution {
            s.resolution = Some(
                self.resolution(r, &s.base, si.mark)
                    .unwrap_or(ResolutionInd::Unknown),
            );
        }
        // A mark written as an attribute carries the constraints of the
        // subtype it denotes, as `ul'element` those of the element subtype
        // of `ul`; the constraint is imposed on them, and `(open)` keeps
        // their index ranges (LRM 5.3.2.2, 6.3, 16.2.3).
        if let Some(c) = &si.constraint {
            let new = self.constraint(s, c, si.mark);
            s.constraint = Some(match s.constraint.take() {
                Some(old) => super::element::merge(old, new),
                None => new,
            });
        }
    }

    /// The subtype a type mark denotes.
    fn mark(&mut self, e: ExprId) -> Result<Subtype, Untyped> {
        match self.expr(e) {
            Expr::Name(_) | Expr::Selected { .. } => match self.index.res.get(&e).cloned() {
                Some(Res::Def(Def::Decl(k))) => self.named(&k, e),
                Some(Res::Overloaded(defs)) => {
                    let types: Vec<DeclKey> = defs
                        .iter()
                        .filter_map(|d| match d {
                            Def::Decl(k) if self.is_type_like(k) => Some(k.clone()),
                            _ => None,
                        })
                        .collect();
                    match types.as_slice() {
                        [one] => self.named(one, e),
                        _ => Err(Untyped::Unresolved),
                    }
                }
                Some(Res::Def(_)) => Err(Untyped::NotAType),
                _ => Err(Untyped::Unresolved),
            },
            Expr::Attribute {
                prefix,
                designator: Some(n),
                ..
            } => self.attribute_mark(prefix, &n),
            Expr::Subtype(_) => self.indication(e, Place::Plain),
            Expr::Missing => Err(Untyped::Missing),
            _ => Err(Untyped::Expression),
        }
    }

    /// `x'subtype`, `x'element` and `t'base` as type marks, and chains of
    /// them, as `u'element'element`: each attribute of the chain denotes a
    /// subtype that is the prefix of the next. The chain is read from its
    /// innermost prefix outwards, without recursion.
    fn attribute_mark(&mut self, prefix: ExprId, n: &Name) -> Result<Subtype, Untyped> {
        let mut words = vec![n.clone()];
        let mut head = prefix;
        while let Expr::Attribute {
            prefix: p,
            designator: Some(d),
            ..
        } = self.expr(head)
            && matches!(d.as_str(), "subtype" | "base" | "element")
        {
            // Only `'ELEMENT` is read of a prefix that is itself such an
            // attribute; the type stage leaves other chains to typing.
            if words.last().is_some_and(|w| w.as_str() != "element") {
                return Err(Untyped::Expression);
            }
            words.push(d);
            head = p;
        }
        let mut s = self.prefix_subtype(head).ok_or(Untyped::Expression)?;
        let mut is_type = self.prefix_is_type(head);
        // Whether `s` is a base type: the element subtype of the base type
        // of an array type is the base type of a composite element subtype,
        // and so again at every depth (LRM 5.3.2.1).
        let mut base = false;
        for w in words.iter().rev() {
            s = self.attribute_of(s, is_type, w)?;
            base = match w.as_str() {
                "base" => true,
                "element" if base => {
                    let composite = self.def_of(&s.base).is_some_and(|d| {
                        matches!(d.kind, TypeKind::Array { .. } | TypeKind::Record { .. })
                    });
                    if composite {
                        s = Subtype::of(s.base);
                    }
                    composite
                }
                _ => false,
            };
            is_type = true;
        }
        Ok(s)
    }

    /// The subtype attribute `n` denotes of a prefix of subtype `s`, which
    /// names a type or subtype where `is_type`, and an object otherwise.
    fn attribute_of(&mut self, s: Subtype, is_type: bool, n: &Name) -> Result<Subtype, Untyped> {
        let attribute = |mut s: Subtype| {
            s.constraint.get_or_insert(ConstraintShape::Attribute);
            s
        };
        match n.as_str() {
            "subtype" => Ok(attribute(s)),
            "base" => Ok(Subtype::of(s.base)),
            // Of an object, the fully constrained element subtype; of an
            // array subtype, its element subtype with the element
            // constraints the subtype gives (LRM 16.2.3).
            "element" if is_type => super::element::element_subtype(&s, &mut |k| self.of_key(k))
                .ok_or(Untyped::Expression),
            "element" => {
                // Of an access value, that of the array it designates (LRM
                // 8.1).
                let array = match self.def_of(&s.base).map(|d| d.kind) {
                    Some(TypeKind::Access { designated }) => designated.base,
                    _ => s.base,
                };
                match self.def_of(&array).map(|d| d.kind) {
                    Some(TypeKind::Array { element, .. }) => Ok(attribute(element)),
                    _ => Err(Untyped::Expression),
                }
            }
            _ => Err(Untyped::Expression),
        }
    }

    /// Whether the prefix of an attribute names a type or subtype.
    fn prefix_is_type(&mut self, prefix: ExprId) -> bool {
        matches!(self.index.res.get(&prefix).cloned(), Some(Res::Def(Def::Decl(k))) if self.denotes_type(&k))
    }

    /// The subtype a named type, subtype or alias of either denotes.
    fn named(&mut self, k: &DeclKey, at: ExprId) -> Result<Subtype, Untyped> {
        let declared = resolve::declared_generic(self.db, self.project, k);
        let k = declared.as_ref().unwrap_or(k);
        let kind = self.kind_of(k);
        match kind {
            // A generic type seen through an instance denotes its actual
            // subtype (LRM 6.5.3).
            Some(DeclKind::InterfaceType)
                if k.instance.is_none()
                    && let Some(s) =
                        super::generic::mapped_actual(self.db(), self.project(), k) =>
            {
                Ok(s)
            }
            Some(DeclKind::InterfaceType) if k.instance.is_some() => match self.of_key(k) {
                DeclTy::Subtype(s) => Ok(s),
                _ => Ok(Subtype::of(Ty::Decl(k.clone()))).map(|mut s| {
                    s.mark = Some(k.clone());
                    s
                }),
            },
            Some(DeclKind::Type(_) | DeclKind::InterfaceType) => Ok(Subtype {
                base: Ty::Decl(k.clone()),
                mark: Some(k.clone()),
                resolution: None,
                constraint: None,
            }),
            Some(DeclKind::Subtype) => match self.of_key(k) {
                DeclTy::Subtype(s) => Ok(Subtype {
                    base: s.base,
                    mark: Some(k.clone()),
                    resolution: None,
                    constraint: None,
                }),
                DeclTy::Untyped(u) => Err(u),
                _ => Err(Untyped::Unresolved),
            },
            Some(DeclKind::Alias { .. }) => match self.of_key(k) {
                DeclTy::Alias(AliasTy::Type { subtype, .. }) => Ok(subtype),
                DeclTy::Untyped(u) => Err(u),
                _ => {
                    self.issue(
                        code::NOT_A_TYPE,
                        At::Expr(at),
                        format!("alias {} does not denote a type or subtype", k.name),
                    );
                    Err(Untyped::NotAType)
                }
            },
            _ => Err(Untyped::NotAType),
        }
    }

    /// Whether `s` names a type declared incomplete, at a place before its
    /// full declaration. A use inside the full declaration is name
    /// resolution's (DT0213).
    fn incomplete(&self, s: &Subtype) -> bool {
        let (Some(k), Some(here)) = (&s.mark, self.current) else {
            return false;
        };
        if k.instance.is_some() {
            return false;
        }
        if k.arena == self.arena {
            return self.index.incompletes.contains_key(k)
                && self.table.find(k).is_none_or(|full| here < full);
        }
        // Inside a subprogram body declared, directly or through other
        // subprogram bodies, in the declarative part of the type: the place
        // is that body's declaration there.
        let mut arena = self.arena;
        let mut at = None;
        while let Arena::Body(b @ hir::BodyId::Subprogram(u, _)) = arena {
            let scope = hir::body_scope(self.db, b);
            arena = scope.parent.map_or(Arena::Unit(u), Arena::Body);
            at = scope.decl;
            if arena == k.arena {
                break;
            }
        }
        let (true, Some(here)) = (arena == k.arena, at) else {
            return false;
        };
        let t = table(self.db, arena);
        if t.find(k).is_some_and(|full| here > full) {
            return false;
        }
        let declared = |tree: &ItemTree| {
            tree.decls.iter().enumerate().any(|(i, d)| {
                matches!(d.kind, DeclKind::Type(crate::hir::TypeKind::Incomplete))
                    && t.key(DeclId(i as u32)) == Some(k)
            })
        };
        match arena {
            Arena::Unit(u) => declared(&hir::item_tree(self.db, u)),
            Arena::Body(b) => declared(&hir::body(self.db, b).locals),
        }
    }

    /// Whether type mark `at` is an attribute name whose innermost prefix
    /// names a declaration other than the type of `s`.
    fn through_other_type(&self, at: ExprId, s: &Subtype) -> bool {
        let mut e = at;
        let mut attribute = false;
        while let Expr::Attribute { prefix, .. } = self.expr(e) {
            e = prefix;
            attribute = true;
        }
        attribute
            && !matches!(
                (self.index.res.get(&e), &s.mark),
                (Some(Res::Def(Def::Decl(k))), Some(m)) if k == m
            )
    }

    /// Report a subtype its place does not admit (LRM 5.3.2.1, 5.3.3.1,
    /// 5.4.1, 5.4.2, 5.5.1, 6.4.2).
    fn check_place(&mut self, s: &Subtype, place: Place, at: ExprId) {
        if self.incomplete(s) && place != Place::Designated {
            // An attribute of another type, as `b'element` of an array type
            // `b` whose element is the incomplete type, uses that type
            // through `b`, whose own definition is the use reported.
            if self.through_other_type(at, s) {
                return;
            }
            let name = s
                .mark
                .as_ref()
                .map(|k| k.name.to_string())
                .unwrap_or_default();
            self.issue(
                code::CIRCULAR,
                At::Expr(at),
                format!(
                    "type {name} is incomplete here: before its full declaration it may only be the designated type of an access type"
                ),
            );
            return;
        }
        let Some(class) = self.class_of(&s.base) else {
            return;
        };
        let ty = self.ty_name(&s.base);
        let problem = match place {
            Place::Plain => None,
            Place::Element if matches!(class, Class::File | Class::Protected) => Some(format!(
                "an element of a composite type cannot be of {} type {ty}",
                class.word()
            )),
            Place::Designated if matches!(class, Class::File | Class::Protected) => Some(format!(
                "an access type cannot designate {} type {ty}",
                class.word()
            )),
            Place::FileOf => self.file_problem(&s.base, class, &ty),
            Place::Index if !class.is_discrete() => Some(format!(
                "an index subtype must be discrete, and {ty} is {} type",
                class.a_word()
            )),
            Place::Object(holds) => {
                let (bad, what) = match holds {
                    Holds::Constant | Holds::Signal => (
                        matches!(class, Class::File | Class::Access | Class::Protected)
                            || self.has_access(&s.base, 0),
                        if holds == Holds::Constant {
                            "a constant"
                        } else {
                            "a signal"
                        },
                    ),
                    Holds::Variable => (class == Class::File, "a variable"),
                    Holds::Shared => (
                        !matches!(class, Class::Protected | Class::Interface),
                        "a shared variable",
                    ),
                    Holds::File => (
                        !matches!(class, Class::File | Class::Interface),
                        "a file object",
                    ),
                };
                if !bad {
                    None
                } else if holds == Holds::Shared {
                    Some(format!(
                        "a shared variable must be of a protected type, and {ty} is {} type",
                        class.a_word()
                    ))
                } else if holds == Holds::File {
                    Some(format!(
                        "a file object must be of a file type, and {ty} is {} type",
                        class.a_word()
                    ))
                } else if matches!(class, Class::File | Class::Access | Class::Protected) {
                    Some(format!("{what} cannot be of {} type {ty}", class.word()))
                } else {
                    Some(format!(
                        "{what} cannot be of type {ty}, which has an access subelement"
                    ))
                }
            }
            _ => None,
        };
        if let Some(message) = problem {
            let code = if matches!(place, Place::Object(_)) {
                code::OBJECT_CLASS
            } else {
                code::WRONG_CLASS
            };
            self.issue(code, At::Expr(at), message);
        } else if place == Place::FileOf {
            self.file_constrained(s, &ty, at);
        }
    }

    /// The type of the values of a file must be fully constrained but for
    /// the index range of an array (LRM 5.5.1): the element subtype of an
    /// array type, and a record type. The rule is on the base type, read
    /// here as the type its declaration writes, so a subtype that gives the
    /// ranges the declaration leaves open is the deviation DT0919.
    fn file_constrained(&mut self, s: &Subtype, ty: &str, at: ExprId) {
        let array = self.class_of(&s.base) == Some(Class::Array);
        let mut of_key = |k: &DeclKey| self.of_key(k);
        let whole = Subtype {
            mark: match &s.base {
                Ty::Decl(k) => Some(k.clone()),
                _ => None,
            },
            ..Subtype::of(s.base.clone())
        };
        let part = |s: &Subtype, of_key: &mut dyn FnMut(&DeclKey) -> DeclTy| {
            if array {
                super::fully_constrained(&super::element_subtype(s, of_key)?, of_key)
            } else {
                super::fully_constrained(s, of_key)
            }
        };
        if part(&whole, &mut of_key) != Some(false) {
            return;
        }
        let given = part(s, &mut of_key);
        let what = if array {
            "has an element subtype that is not fully constrained"
        } else {
            "is not fully constrained"
        };
        match given {
            Some(false) => self.issue(
                code::WRONG_CLASS,
                At::Expr(at),
                format!("a file type cannot hold values of type {ty}, which {what} (LRM 5.5.1)"),
            ),
            Some(true) => self.issue(
                crate::base::strict::FILE_OF_CONSTRAINED,
                At::Expr(at),
                format!(
                    "the subtype of the values of this file is constrained, but its base type {ty} {what}, which LRM 5.5.1 requires of the base type"
                ),
            ),
            None => {}
        }
    }

    /// What the type mark of a file type may not denote (LRM 5.5.1).
    fn file_problem(&mut self, ty: &Ty, class: Class, name: &str) -> Option<String> {
        if class == Class::Interface {
            return Some(format!(
                "a file type cannot hold values of the generic type {name}"
            ));
        }
        if matches!(class, Class::File | Class::Access | Class::Protected) {
            return Some(format!(
                "a file type cannot hold values of {} type {name}",
                class.word()
            ));
        }
        if let Some(TypeDef {
            kind: TypeKind::Array { indices, .. },
            ..
        }) = self.def_of(ty)
            && indices.len() > 1
        {
            return Some(format!(
                "a file type cannot hold values of the multidimensional array type {name}"
            ));
        }
        self.has_access(ty, 0).then(|| {
            format!("a file type cannot hold values of type {name}, which has an access subelement")
        })
    }

    /// Whether a composite type has a subelement of an access type.
    fn has_access(&mut self, ty: &Ty, depth: u32) -> bool {
        if depth > 32 {
            return false;
        }
        match self.def_of(ty).map(|t| t.kind) {
            Some(TypeKind::Access { .. }) => depth > 0,
            Some(TypeKind::Array { element, .. }) => {
                self.class_of(&element.base) == Some(Class::Access)
                    || self.has_access(&element.base, depth + 1)
            }
            Some(TypeKind::Record { fields }) => fields.iter().any(|(_, s)| {
                self.class_of(&s.base) == Some(Class::Access) || self.has_access(&s.base, depth + 1)
            }),
            _ => false,
        }
    }

    pub(crate) fn ty_name(&self, ty: &Ty) -> String {
        match ty {
            Ty::Decl(k) => k.name.to_string(),
            Ty::UniversalInteger => "universal_integer".into(),
            Ty::UniversalReal => "universal_real".into(),
            Ty::Error => "?".into(),
        }
    }

    /// Check a constraint against the subtype it constrains (LRM 6.3) and
    /// give its shape.
    fn constraint(&mut self, s: &Subtype, c: &Constraint, at: ExprId) -> ConstraintShape {
        let mut def = self.def_of(&s.base);
        // A subtype that denotes a base type, as one an attribute chain
        // ending at 'BASE declares, has the base type's element subtypes
        // (LRM 5.3.2.1, 5.3.3).
        if let Some(d) = &mut def
            && matches!(d.kind, TypeKind::Array { .. } | TypeKind::Record { .. })
            && let Some(kind) = super::element::definition(s, &mut |k| self.of_key(k))
        {
            d.kind = kind;
        }
        let ty = self.ty_name(&s.base);
        // An interface type has no class to constrain (LRM 6.5.3).
        let def = match def {
            _ if self.opaque(&s.base) => None,
            Some(d) if d.class() == Class::Interface => {
                self.issue(
                    code::CONSTRAINT,
                    At::Expr(at),
                    format!("{ty} is a generic type and takes no constraint"),
                );
                None
            }
            d => d,
        };
        match c {
            Constraint::Range(r) => {
                if let Some(d) = &def
                    && !d.class().is_scalar()
                {
                    self.issue(
                        code::CONSTRAINT,
                        At::Expr(at),
                        format!(
                            "a range constraint needs a scalar type, and {ty} is {} type",
                            d.class().a_word()
                        ),
                    );
                } else if def.is_some() {
                    self.check_range_type(*r, &s.base, "range constraint");
                }
                ConstraintShape::Range
            }
            Constraint::Array { index, element } => {
                // An access type's constraint applies to its designated
                // array type.
                let array = match def.as_ref().map(|d| &d.kind) {
                    Some(TypeKind::Access { designated }) => {
                        let designated = designated.clone();
                        self.def_of(&designated.base)
                    }
                    _ => def.clone(),
                };
                let mut shape_element = None;
                match array.as_ref().map(|d| &d.kind) {
                    Some(TypeKind::Array {
                        indices,
                        element: el,
                        ..
                    }) => {
                        if let Some(list) = index {
                            if list.len() != indices.len() {
                                self.issue(
                                    code::CONSTRAINT,
                                    At::Expr(at),
                                    format!(
                                        "{ty} has {} {}, but the index constraint has {} {}",
                                        indices.len(),
                                        plural(indices.len(), "dimension"),
                                        list.len(),
                                        plural(list.len(), "range")
                                    ),
                                );
                            } else if self.index_constrained(s) {
                                let what = if s.constraint.is_some() {
                                    format!("the element subtype of {ty}")
                                } else {
                                    s.mark.as_ref().map_or(ty.clone(), |k| k.name.to_string())
                                };
                                self.issue(
                                    code::CONSTRAINT,
                                    At::Expr(at),
                                    format!(
                                        "{what} is already constrained and takes no index constraint"
                                    ),
                                );
                            }
                            for (i, &r) in list.iter().enumerate() {
                                let index = indices
                                    .get(i)
                                    .and_then(|x| x.subtype.as_ref())
                                    .map(|x| x.base.clone());
                                if let Some(index) = index
                                    && list.len() == indices.len()
                                {
                                    self.check_range_type(r, &index, "index constraint");
                                } else if !matches!(self.expr(r), Expr::Range { .. }) {
                                    self.discrete(r);
                                }
                            }
                        }
                        if let Some(ec) = element {
                            let el = el.clone();
                            shape_element = Some(Box::new(self.constraint(&el, ec, at)));
                        }
                    }
                    Some(d) => {
                        let message = if def.as_ref().is_some_and(|x| x.class() == Class::Access) {
                            format!(
                                "an index constraint on access type {ty} needs an array designated type, not {} type",
                                d.class().a_word()
                            )
                        } else {
                            format!(
                                "an index constraint needs an array type, and {ty} is {} type",
                                d.class().a_word()
                            )
                        };
                        self.issue(code::CONSTRAINT, At::Expr(at), message);
                    }
                    _ => {}
                }
                ConstraintShape::Array {
                    indices: index.as_ref().map(|l| l.len() as u32),
                    element: shape_element,
                }
            }
            Constraint::Record(list) => {
                let mut out = Vec::new();
                match def.as_ref().map(|d| &d.kind) {
                    Some(TypeKind::Record { fields }) => {
                        let fields = fields.clone();
                        for (name, c) in list {
                            let Some(name) = name else { continue };
                            match fields.iter().find(|(n, _)| n == name) {
                                Some((_, fs)) => {
                                    if let Some(c) = c {
                                        let shape = self.constraint(fs, c, at);
                                        out.push((name.clone(), shape));
                                    }
                                }
                                None => self.issue(
                                    code::CONSTRAINT,
                                    At::Expr(at),
                                    format!("record type {ty} has no element {name}"),
                                ),
                            }
                        }
                    }
                    Some(d) => self.issue(
                        code::CONSTRAINT,
                        At::Expr(at),
                        format!(
                            "a record constraint needs a record type, and {ty} is {} type",
                            d.class().a_word()
                        ),
                    ),
                    _ => {}
                }
                ConstraintShape::Record(out)
            }
        }
    }

    /// Report a range or discrete range of a constraint whose type is known
    /// and is not `ty` (LRM 5.2.1, 5.3.2.2). Universal bounds fit any type of
    /// their class. Ranges whose type is not known here are left alone.
    fn check_range_type(&mut self, r: ExprId, ty: &Ty, what: &str) {
        let Some(class) = self.class_of(ty) else {
            return;
        };
        let fits = |t: &Ty| {
            t == ty
                || *t == Ty::Error
                || (*t == Ty::UniversalInteger && class == Class::Integer)
                || (*t == Ty::UniversalReal && class == Class::Floating)
        };
        let found: Option<Ty> = match self.expr(r) {
            Expr::Range { left, right, .. } => {
                let mut bad = None;
                for b in [left, right] {
                    if let Some(types) = self.value_types(b, 0)
                        && !types.is_empty()
                        && !types.iter().any(fits)
                        && let [t] = types.as_slice()
                    {
                        bad = Some(t.clone());
                        break;
                    }
                }
                bad
            }
            _ => self.discrete(r).map(|s| s.base).filter(|t| !fits(t)),
        };
        if let Some(t) = found
            && !self.opaque(&t)
        {
            let (a, b) = (self.ty_name(&t), self.ty_name(ty));
            self.issue(
                code::CONSTRAINT,
                At::Expr(r),
                format!("the {what} is a range of {a}, but must be of {b}"),
            );
        }
    }

    /// Whether the named subtype `s` stands for has an index constraint
    /// already: a constrained array type, or a subtype with one.
    fn index_constrained(&mut self, s: &Subtype) -> bool {
        if matches!(
            s.constraint,
            Some(ConstraintShape::Array {
                indices: Some(_),
                ..
            })
        ) {
            return true;
        }
        let Some(mut k) = s.mark.clone() else {
            return false;
        };
        for _ in 0..32 {
            match self.of_key(&k) {
                DeclTy::Type(TypeDef {
                    kind: TypeKind::Array { constrained, .. },
                    ..
                }) => return constrained,
                DeclTy::Subtype(sub) => {
                    if matches!(
                        sub.constraint,
                        Some(ConstraintShape::Array {
                            indices: Some(_),
                            ..
                        })
                    ) {
                        return true;
                    }
                    match sub.mark {
                        Some(m) => k = m,
                        None => return false,
                    }
                }
                _ => return false,
            }
        }
        false
    }

    /// A resolution indication for values of `target` (LRM 4.6, 6.3).
    fn resolution(&mut self, r: &Resolution, target: &Ty, at: ExprId) -> Option<ResolutionInd> {
        match r {
            Resolution::Function(e) => {
                let defs: Vec<Def> = match self.index.res.get(e).cloned()? {
                    Res::Def(d) => vec![d],
                    Res::Overloaded(ds) => ds.to_vec(),
                    _ => return None,
                };
                let mut any = false;
                for d in &defs {
                    let Def::Decl(k) = d else { continue };
                    let profile = match self.of_key(k) {
                        DeclTy::Subprogram(p) => p,
                        DeclTy::Alias(AliasTy::Subprogram { profile, .. }) => profile,
                        DeclTy::Untyped(_) => return None,
                        _ => continue,
                    };
                    // Name resolution reports a procedure (DT0218).
                    if !profile.function {
                        continue;
                    }
                    any = true;
                    if self.resolves(&profile, target) {
                        return Some(ResolutionInd::Function(k.clone()));
                    }
                }
                if any && *target != Ty::Error && !self.opaque(target) {
                    let name = match &defs[0] {
                        Def::Decl(k) => k.name.to_string(),
                        _ => String::new(),
                    };
                    let ty = self.ty_name(target);
                    self.issue(
                        code::RESOLUTION,
                        At::Expr(*e),
                        format!(
                            "{name} is not a resolution function for {ty}: it must be a function of one parameter of a one-dimensional unconstrained array of {ty}, returning {ty}"
                        ),
                    );
                }
                None
            }
            Resolution::Element(_) | Resolution::Record(_) if self.opaque(target) => None,
            Resolution::Element(inner) => match self.def_of(target).map(|d| d.kind) {
                Some(TypeKind::Array { element, .. }) => self
                    .resolution(inner, &element.base, at)
                    .map(|r| ResolutionInd::Element(Box::new(r))),
                Some(_) => {
                    let ty = self.ty_name(target);
                    self.issue(
                        code::RESOLUTION,
                        At::Expr(at),
                        format!("an element resolution needs an array type, not {ty}"),
                    );
                    None
                }
                None => None,
            },
            Resolution::Record(list) => match self.def_of(target).map(|d| d.kind) {
                Some(TypeKind::Record { fields }) => {
                    let mut out = Vec::new();
                    for (name, r) in list {
                        let Some(name) = name else { continue };
                        match fields.iter().find(|(n, _)| n == name) {
                            Some((_, fs)) => {
                                let x = self
                                    .resolution(r, &fs.base, at)
                                    .unwrap_or(ResolutionInd::Unknown);
                                out.push((name.clone(), x));
                            }
                            None => {
                                let ty = self.ty_name(target);
                                self.issue(
                                    code::RESOLUTION,
                                    At::Expr(at),
                                    format!("record type {ty} has no element {name}"),
                                );
                            }
                        }
                    }
                    Some(ResolutionInd::Record(out))
                }
                Some(_) => {
                    let ty = self.ty_name(target);
                    self.issue(
                        code::RESOLUTION,
                        At::Expr(at),
                        format!("a record resolution needs a record type, not {ty}"),
                    );
                    None
                }
                None => None,
            },
            Resolution::Missing => None,
        }
    }

    /// Whether a function resolves values of `target`.
    fn resolves(&mut self, p: &Profile, target: &Ty) -> bool {
        if !p.function || p.params.len() != 1 {
            return false;
        }
        if p.result.as_ref().map(|r| &r.base) != Some(target) {
            return false;
        }
        let param = p.params[0].subtype.clone();
        match self.def_of(&param.base).map(|d| d.kind) {
            Some(TypeKind::Array {
                indices, element, ..
            }) => {
                indices.len() == 1
                    && element.base == *target
                    && !matches!(
                        param.constraint,
                        Some(ConstraintShape::Array {
                            indices: Some(_),
                            ..
                        })
                    )
                    && !self.index_constrained(&param)
            }
            _ => false,
        }
    }

    fn object(&mut self, d: DeclId, kind: &DeclKind, data: &DeclData) -> DeclTy {
        let e = match data {
            DeclData::Object { subtype, .. } | DeclData::File { subtype, .. } => *subtype,
            _ => return DeclTy::Untyped(Untyped::Missing),
        };
        let place = match kind {
            DeclKind::Constant { .. } => Place::Object(Holds::Constant),
            DeclKind::Signal(_) => Place::Object(Holds::Signal),
            DeclKind::Variable { shared: true } => Place::Object(Holds::Shared),
            DeclKind::Variable { shared: false } => Place::Object(Holds::Variable),
            DeclKind::File => Place::Object(Holds::File),
            DeclKind::InterfaceObject { class, .. } => Place::Object(match class {
                ObjectClass::Constant => Holds::Constant,
                ObjectClass::Signal => Holds::Signal,
                ObjectClass::Variable => Holds::Variable,
                ObjectClass::File => Holds::File,
            }),
            DeclKind::Field => Place::Element,
            _ => Place::Plain,
        };
        let _ = d;
        match self.indication(e, place) {
            Ok(s) => {
                // A signal or variable declaration needs a fully constrained
                // subtype (LRM 6.4.2.3, 6.4.2.4); a mark given by an
                // attribute takes its bounds from an object and is trusted.
                let what = match kind {
                    DeclKind::Signal(_) => Some("a signal"),
                    DeclKind::Variable { shared: false } => Some("a variable"),
                    _ => None,
                };
                let mark = match self.expr(e) {
                    Expr::Subtype(si) => si.mark,
                    _ => e,
                };
                if let Some(what) = what
                    && !matches!(self.expr(mark), Expr::Attribute { .. })
                    && self.unbounded(&s, 0)
                {
                    let name = s
                        .mark
                        .as_ref()
                        .map_or_else(|| self.ty_name(&s.base), |m| m.name.to_string());
                    self.issue(
                        code::OBJECT_CLASS,
                        At::Expr(e),
                        format!(
                            "{what} must have a fully constrained subtype, and {name} is not fully constrained here"
                        ),
                    );
                }
                DeclTy::Object(s)
            }
            Err(u) => DeclTy::Untyped(u),
        }
    }

    /// The constraints a subtype has, itself or through its marks: an index
    /// constraint (or a constrained array type), an element constraint and
    /// a record constraint.
    fn constraints_along(&mut self, s: &Subtype) -> (bool, bool, bool) {
        let (mut index, mut element, mut record) = (false, false, false);
        let mut note = |c: &Option<ConstraintShape>| match c {
            Some(ConstraintShape::Array {
                indices,
                element: e,
            }) => {
                index |= indices.is_some();
                element |= e.is_some();
            }
            Some(ConstraintShape::Record(_)) => record = true,
            Some(ConstraintShape::Attribute) => {
                index = true;
                element = true;
                record = true;
            }
            _ => {}
        };
        note(&s.constraint);
        let mut next = s.mark.clone();
        let mut constrained_type = false;
        for _ in 0..32 {
            let Some(k) = next.take() else { break };
            match self.of_key(&k) {
                DeclTy::Subtype(sub) | DeclTy::Alias(AliasTy::Type { subtype: sub, .. }) => {
                    note(&sub.constraint);
                    next = sub.mark;
                }
                DeclTy::Type(TypeDef {
                    kind: TypeKind::Array { constrained, .. },
                    ..
                }) => constrained_type = constrained,
                _ => {}
            }
        }
        (index || constrained_type, element, record)
    }

    /// Whether a subtype surely leaves an index range of itself or of a
    /// subelement open. Unknown parts count as constrained.
    fn unbounded(&mut self, s: &Subtype, depth: u32) -> bool {
        if depth > 16 {
            return false;
        }
        let Some(def) = self.def_of(&s.base) else {
            return false;
        };
        let (index, element, record) = self.constraints_along(s);
        match def.kind {
            TypeKind::Array {
                element: el,
                constrained,
                ..
            } => {
                if !(index || constrained) {
                    return true;
                }
                !element && self.unbounded(&el, depth + 1)
            }
            TypeKind::Record { fields } => {
                !record && fields.iter().any(|(_, f)| self.unbounded(f, depth + 1))
            }
            _ => false,
        }
    }

    fn profile(&mut self, d: DeclId, function: bool, result: Option<ExprId>) -> DeclTy {
        let mut params = Vec::new();
        for p in self.tree().parameters(d) {
            let decl = self.tree().decl(p).clone();
            let DeclKind::InterfaceObject {
                list: ListKind::Parameter,
                class,
                mode,
                ..
            } = decl.kind
            else {
                continue;
            };
            match self.get(p) {
                DeclTy::Object(s) => params.push(Param {
                    name: decl.name.clone(),
                    class,
                    mode,
                    subtype: s,
                }),
                DeclTy::Untyped(u) => return DeclTy::Untyped(u),
                _ => return DeclTy::Untyped(Untyped::Missing),
            }
        }
        let result = match (function, result) {
            (true, Some(e)) => match self.mark(e) {
                Ok(s) => Some(s),
                Err(u) => return DeclTy::Untyped(u),
            },
            (true, None) => return DeclTy::Untyped(Untyped::Missing),
            (false, _) => None,
        };
        DeclTy::Subprogram(Profile {
            function,
            params,
            result,
        })
    }

    fn alias(&mut self, d: DeclId, data: &DeclData) -> DeclTy {
        const VALUE_ATTRIBUTES: &[&str] = &[
            "event",
            "active",
            "last_event",
            "last_active",
            "last_value",
            "driving",
            "driving_value",
            "image",
            "value",
            "pos",
            "val",
            "succ",
            "pred",
            "leftof",
            "rightof",
            "left",
            "right",
            "high",
            "low",
            "length",
            "ascending",
            "simple_name",
            "instance_name",
            "path_name",
        ];
        let DeclData::Alias {
            subtype,
            target,
            signature,
        } = data.clone()
        else {
            return DeclTy::Untyped(Untyped::Missing);
        };
        let res = self.index.res.get(&target).cloned();
        if let Some(sig) = signature {
            return self.subprogram_alias(d, target, res, &sig);
        }
        // An attribute name denotes an object only for the signal-valued
        // attributes; the others give values, which no alias can denote
        // (LRM 6.6.1).
        if let Expr::Attribute {
            designator: Some(n),
            ..
        } = self.expr(target)
            && VALUE_ATTRIBUTES.contains(&n.as_str())
        {
            self.issue(
                code::ALIAS,
                At::Expr(target),
                format!("an alias cannot denote the value of attribute '{n}"),
            );
            return DeclTy::Untyped(Untyped::AliasTarget);
        }
        // An attribute that denotes a subtype, or one of the implicit
        // signals of LRM 16.2.4, with or without its parameter.
        let attribute = match self.expr(target) {
            Expr::Attribute {
                prefix,
                designator: Some(n),
                ..
            } => Some((prefix, n)),
            Expr::Apply { prefix, .. } => match self.expr(prefix) {
                Expr::Attribute {
                    prefix: p,
                    designator: Some(n),
                    ..
                } => Some((p, n)),
                _ => None,
            },
            _ => None,
        };
        if let Some((prefix, n)) = attribute {
            if matches!(n.as_str(), "subtype" | "element") && subtype.is_none() {
                return match self.attribute_mark(prefix, &n) {
                    Ok(s) => DeclTy::Alias(AliasTy::Type {
                        subtype: s,
                        of_subtype: true,
                    }),
                    Err(u) => DeclTy::Untyped(u),
                };
            }
            if matches!(n.as_str(), "delayed" | "stable" | "quiet" | "transaction") {
                let of = self.object_subtype(target);
                let written = match subtype {
                    Some(e) => match self.indication(e, Place::Plain) {
                        Ok(s) => Some(s),
                        Err(u) => return DeclTy::Untyped(u),
                    },
                    None => None,
                };
                return match written.or(of) {
                    Some(s) => DeclTy::Alias(AliasTy::Object(s)),
                    None => DeclTy::Untyped(Untyped::AliasTarget),
                };
            }
        }
        let defs: Vec<Def> = match &res {
            Some(Res::Def(def)) => vec![def.clone()],
            Some(Res::Overloaded(ds)) => ds.to_vec(),
            Some(Res::Deferred(_)) | None => Vec::new(),
            Some(_) => return DeclTy::Untyped(Untyped::Unresolved),
        };
        let name = self.tree().decl(d).name.clone();
        if let [Def::Decl(k)] = defs.as_slice() {
            let kind = self.kind_of(k);
            match kind {
                Some(DeclKind::Type(_) | DeclKind::Subtype | DeclKind::InterfaceType) => {
                    return match self.named(k, target) {
                        Ok(s) => {
                            if let Some(e) = subtype {
                                self.issue(
                                    code::ALIAS,
                                    At::Expr(e),
                                    "an alias of a type or subtype takes no subtype indication"
                                        .into(),
                                );
                            }
                            DeclTy::Alias(AliasTy::Type {
                                subtype: s,
                                of_subtype: kind == Some(DeclKind::Subtype),
                            })
                        }
                        Err(u) => DeclTy::Untyped(u),
                    };
                }
                Some(DeclKind::Alias { .. }) => {
                    if let DeclTy::Alias(a @ AliasTy::Type { .. }) = self.of_key(k) {
                        return DeclTy::Alias(a);
                    }
                }
                _ => {}
            }
        }
        // An alias of an object: its subtype is the one written, or the
        // object's (LRM 6.6.2).
        let object = match defs.as_slice() {
            [Def::Decl(k)]
                if matches!(
                    self.kind_of(k),
                    Some(
                        DeclKind::Constant { .. }
                            | DeclKind::Signal(_)
                            | DeclKind::Variable { .. }
                            | DeclKind::File
                            | DeclKind::InterfaceObject { .. }
                            | DeclKind::Guard
                            | DeclKind::Alias { .. }
                            | DeclKind::GenerateParameter
                            | DeclKind::LoopParameter
                    )
                ) =>
            {
                match self.of_key(k) {
                    DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s)) => Some(Some(s)),
                    DeclTy::Alias(_) => None,
                    _ => Some(None),
                }
            }
            [Def::Decl(k)]
                if matches!(
                    self.kind_of(k),
                    Some(
                        DeclKind::Subprogram { .. }
                            | DeclKind::InterfaceSubprogram { .. }
                            | DeclKind::EnumLiteral
                    )
                ) =>
            {
                // Without a subtype indication name resolution reports the
                // missing signature (DT0218).
                if subtype.is_some() {
                    self.issue(
                        code::ALIAS,
                        At::Expr(target),
                        format!(
                            "an alias of {} needs a signature",
                            if self.kind_of(k) == Some(DeclKind::EnumLiteral) {
                                "an enumeration literal"
                            } else {
                                "a subprogram"
                            }
                        ),
                    );
                }
                return DeclTy::Untyped(Untyped::NotAType);
            }
            [_] => None,
            _ if matches!(self.expr(target), Expr::Name(_)) && !defs.is_empty() => None,
            // An indexed, sliced or selected name of an object.
            _ => Some(self.object_subtype(target)),
        };
        let _ = name;
        match object {
            None => DeclTy::Alias(AliasTy::Other),
            Some(of) => {
                let written = match subtype {
                    Some(e) => match self.indication(e, Place::Plain) {
                        Ok(s) => Some((s, e)),
                        Err(u) => return DeclTy::Untyped(u),
                    },
                    None => None,
                };
                match (written, of) {
                    (Some((s, e)), Some(o)) => {
                        if s.base != o.base
                            && s.base != Ty::Error
                            && o.base != Ty::Error
                            && !self.opaque(&s.base)
                            && !self.opaque(&o.base)
                        {
                            let (a, b) = (self.ty_name(&s.base), self.ty_name(&o.base));
                            self.issue(
                                code::ALIAS,
                                At::Expr(e),
                                format!(
                                    "the subtype of an object alias must have the type of the object: {a} is not {b}"
                                ),
                            );
                        }
                        DeclTy::Alias(AliasTy::Object(s))
                    }
                    (Some((s, _)), None) => DeclTy::Alias(AliasTy::Object(s)),
                    (None, Some(o)) => DeclTy::Alias(AliasTy::Object(o)),
                    (None, None) => DeclTy::Untyped(Untyped::AliasTarget),
                }
            }
        }
    }

    /// The subtype of a name of an object, an element of one or a slice
    /// of one, where the prefixes' types tell without overload resolution.
    pub(super) fn object_subtype(&mut self, e: ExprId) -> Option<Subtype> {
        // The innermost prefix, then its parts from the outermost inwards.
        let mut links = Vec::new();
        let mut x = e;
        loop {
            x = match self.expr(x) {
                Expr::Paren(y) => y,
                // The implicit signals of LRM 16.2.4.
                Expr::Apply { prefix, .. }
                    if matches!(self.expr(prefix), Expr::Attribute { .. }) =>
                {
                    prefix
                }
                Expr::Attribute {
                    prefix,
                    designator: Some(n),
                    ..
                } if n.as_str() == "delayed" => prefix,
                Expr::Apply { prefix, .. } => {
                    links.push(x);
                    prefix
                }
                Expr::Selected {
                    prefix,
                    suffix: Some(_),
                    all: false,
                } if matches!(self.index.res.get(&x), Some(Res::Deferred(_))) => {
                    links.push(x);
                    prefix
                }
                _ => break,
            };
        }
        let mut s = self.whole_subtype(x)?;
        for x in links.into_iter().rev() {
            s = self.part_subtype(x, s)?;
        }
        Some(s)
    }

    /// The subtype of the object that the name `e`, no part of another
    /// object, denotes.
    fn whole_subtype(&mut self, e: ExprId) -> Option<Subtype> {
        match self.expr(e) {
            Expr::External { subtype, .. } => self.indication(subtype, Place::Plain).ok(),
            Expr::Attribute {
                designator: Some(n),
                ..
            } => match n.as_str() {
                "stable" | "quiet" => Some(Subtype::of(self.lang_ty(Lang::Boolean))),
                "transaction" => Some(Subtype::of(self.lang_ty(Lang::Bit))),
                _ => None,
            },
            Expr::Name(_) | Expr::Selected { all: false, .. } => {
                match self.index.res.get(&e).cloned()? {
                    Res::Def(Def::Decl(k)) => match self.of_key(&k) {
                        DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s)) => Some(s),
                        _ => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The subtype of the element, slice or record element `e` of an object
    /// of subtype `p`.
    fn part_subtype(&mut self, e: ExprId, p: Subtype) -> Option<Subtype> {
        match self.expr(e) {
            Expr::Selected {
                suffix: Some(n), ..
            } => {
                let mut def = self.def_of(&p.base)?;
                if let TypeKind::Access { designated } = &def.kind {
                    let designated = designated.clone();
                    def = self.def_of(&designated.base)?;
                }
                match def.kind {
                    TypeKind::Record { fields } => {
                        fields.iter().find(|(f, _)| *f == n).map(|(_, s)| s.clone())
                    }
                    _ => None,
                }
            }
            Expr::Apply { args, .. } => {
                let TypeKind::Array {
                    indices, element, ..
                } = self.def_of(&p.base)?.kind
                else {
                    return None;
                };
                if self.is_slice(&args) {
                    Some(Subtype::of(p.base))
                } else if args.len() == indices.len() {
                    Some(element)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Whether the arguments of a name of an array are the discrete range
    /// of a slice: a range, or a subtype indication, which an attribute can give
    /// (LRM 5.3.2.1, 8.5).
    pub(super) fn is_slice(&self, args: &[hir::Assoc]) -> bool {
        let [
            hir::Assoc {
                actual: hir::Actual::Expr(x),
                ..
            },
        ] = args
        else {
            return false;
        };
        match self.expr(*x) {
            Expr::Range { .. } | Expr::Subtype(_) => true,
            Expr::Attribute {
                designator: Some(d),
                ..
            } => matches!(
                d.as_str(),
                "range" | "reverse_range" | "subtype" | "element" | "base"
            ),
            Expr::Apply { prefix, .. } => matches!(
                self.expr(prefix),
                Expr::Attribute { designator: Some(d), .. }
                    if matches!(d.as_str(), "range" | "reverse_range")
            ),
            Expr::Name(_) | Expr::Selected { .. } => {
                matches!(self.index.res.get(x), Some(Res::Def(Def::Decl(k))) if self.is_type_like(k))
            }
            _ => false,
        }
    }

    /// An alias with a signature denotes the one subprogram, literal or
    /// predefined operation whose profile the signature describes (LRM
    /// 6.6.3, 4.5.3).
    fn subprogram_alias(
        &mut self,
        d: DeclId,
        target: ExprId,
        res: Option<Res>,
        sig: &hir::Signature,
    ) -> DeclTy {
        let defs: Vec<Def> = match res {
            Some(Res::Def(def)) => vec![def],
            Some(Res::Overloaded(ds)) => ds.to_vec(),
            _ => return DeclTy::Untyped(Untyped::Unresolved),
        };
        let wanted = match self.signature_bases(sig) {
            Ok(s) => s,
            Err(u) => return DeclTy::Untyped(u),
        };
        let name = self.tree().decl(d).target.as_ref().and_then(|t| {
            t.path.as_ref().and_then(|p| match p.last() {
                Some(hir::Seg::Name(n)) => Some(n.clone()),
                _ => None,
            })
        });
        let mut found: Vec<(Overload, Profile)> = Vec::new();
        let mut unknown = self.signature_opaque(&wanted);
        for def in &defs {
            match def {
                Def::Decl(k) => match self.of_key(k) {
                    DeclTy::Subprogram(p)
                    | DeclTy::Alias(AliasTy::Subprogram { profile: p, .. }) => {
                        unknown |= self.signature_opaque(&p.signature());
                        if p.signature() == wanted {
                            found.push((Overload::Decl(k.clone()), p));
                        }
                    }
                    DeclTy::Literal(t) => {
                        if wanted.params.is_empty() && wanted.result.as_ref() == Some(&t) {
                            found.push((
                                Overload::Decl(k.clone()),
                                Profile {
                                    function: true,
                                    params: Vec::new(),
                                    result: Some(Subtype::of(t)),
                                },
                            ));
                        }
                    }
                    DeclTy::Untyped(u) => return DeclTy::Untyped(u),
                    _ => {}
                },
                Def::Implicit(k) => {
                    let ty = implicit::implicit_type(self.db(), self.project(), k);
                    let ops = self.implicit_ops_of(&ty);
                    for (i, op) in ops.iter().enumerate() {
                        if Some(&op.name) == name.as_ref() && op.signature() == wanted {
                            found.push((
                                Overload::Implicit(ty.clone(), i as u32),
                                implicit::op_profile(op),
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        match found.into_iter().next() {
            Some((target, profile)) => DeclTy::Alias(AliasTy::Subprogram { target, profile }),
            // A profile of an unknown or generic type may match once the
            // actual is known; nothing is reported.
            None if unknown => DeclTy::Untyped(Untyped::Generic),
            None => {
                let n = name.map_or_else(String::new, |n| n.to_string());
                self.issue(
                    code::ALIAS,
                    At::Expr(target),
                    format!("no visible subprogram or literal {n} matches the signature"),
                );
                DeclTy::Untyped(Untyped::NotAType)
            }
        }
    }
}

impl implicit::Defs for Typer<'_> {
    fn def(&mut self, ty: &Ty) -> Option<TypeDef> {
        self.def_of(ty)
    }
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        word.to_owned()
    } else {
        format!("{word}s")
    }
}

/// The declaration types a typer has computed: for every declaration of
/// the arena when it types the whole arena, or only for those asked for
/// when it was opened for an instantiation.
enum Memo {
    Dense(Vec<Option<DeclTy>>, Vec<bool>),
    Sparse(FastMap<DeclId, DeclTy>, FastSet<DeclId>),
}

impl Memo {
    fn get(&self, d: DeclId) -> Option<&DeclTy> {
        match self {
            Memo::Dense(out, _) => out.get(d.0 as usize).and_then(Option::as_ref),
            Memo::Sparse(out, _) => out.get(&d),
        }
    }

    /// Mark `d` as being computed; false if it already is, or is not a
    /// declaration of the arena.
    fn start(&mut self, d: DeclId) -> bool {
        match self {
            Memo::Dense(_, busy) => match busy.get_mut(d.0 as usize) {
                Some(b) if !*b => {
                    *b = true;
                    true
                }
                _ => false,
            },
            Memo::Sparse(_, busy) => busy.insert(d),
        }
    }

    fn finish(&mut self, d: DeclId, t: DeclTy) {
        match self {
            Memo::Dense(out, busy) => {
                let i = d.0 as usize;
                busy[i] = false;
                out[i] = Some(t);
            }
            Memo::Sparse(out, busy) => {
                busy.remove(&d);
                out.insert(d, t);
            }
        }
    }

    fn into_dense(self) -> Vec<DeclTy> {
        match self {
            Memo::Dense(out, _) => out
                .into_iter()
                .map(|d| d.unwrap_or(DeclTy::Untyped(Untyped::Cycle)))
                .collect(),
            Memo::Sparse(..) => Vec::new(),
        }
    }
}
