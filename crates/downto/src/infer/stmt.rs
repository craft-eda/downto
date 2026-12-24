//! The rules of sequential statements that typing decides beyond the types
//! of their expressions (LRM 1076-2008 clause 10, with 4.2.2.1, 4.2.2.3,
//! 4.3, 6.5.2, 8.1 and 11.3): what an assignment may target, where a wait
//! or return statement may stand, what a sensitivity list may name, which
//! actuals a procedure call may pass, which objects an expression may
//! read, what a pure function may reference and what type a case selector
//! may have.
//!
//! The rules read the name resolution of the arena, the declarations it
//! names and the facts expression typing committed; they never retype an
//! expression. A name whose declaration or interpretation is not known
//! here is never diagnosed. The rules apply to concurrent statements too,
//! as to their equivalent processes; the rules of the concurrent forms
//! themselves are in [`super::conc`].
use super::code;
use super::engine::Engine;
use super::model::{Fact, Issue, StmtIssue, Via};
use crate::base::Name;
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual, Assoc, Body, BodyId, BodyKey, DeclData, DeclKind, Expr, ExprId, ForceMode,
    ItemTree, ListKind, Mode, ObjectClass, Owner as RegionOwner, Purity, RegionId, SignalKind,
    StmtId, StmtKind, TypeKind as HirTypeKind, Waveform, Waveforms,
};
use crate::index::FileAstId;
use crate::resolve::{Arena, DeclKey, Def, Defer, Res, Site};
use crate::ty::{self, Class, DeclTy, Lang, Overload, Ty};

/// What runs a body's statements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Kind {
    /// The concurrent statements of a unit: left to the concurrent slice.
    #[default]
    Concurrent,
    Process,
    Function,
    Procedure,
}

/// The owner of the statements being typed, as the statement rules need
/// it.
#[derive(Debug, Clone, Default)]
pub(super) struct Owner {
    pub kind: Kind,
    /// A process with a sensitivity list, `all` included (LRM 11.3).
    pub sensitized: bool,
    /// A pure function (LRM 4.2.1, 4.3).
    pub pure: bool,
    /// A subprogram that stands inside a protected type body, as a method
    /// or nested in one (LRM 10.2).
    pub protected: bool,
    /// A subprogram declared within a process statement (LRM 10.5.2.2).
    pub in_process: bool,
    /// Statements of the statement part of an entity declaration,
    /// directly or in a process there, which must be passive (LRM 3.2.4).
    pub entity: bool,
    /// The formal parameters of the subprogram.
    pub params: Vec<DeclKey>,
}

impl Owner {
    pub(super) fn sequential(&self) -> bool {
        self.kind != Kind::Concurrent
    }

    /// Why no wait statement may be executed here, if none may: in a
    /// function, in a subprogram of a protected type body (LRM 10.2) or in
    /// a process with a sensitivity list (LRM 11.3), also through the
    /// procedures they are parents of.
    pub(super) fn no_wait(&self) -> Option<&'static str> {
        match self.kind {
            Kind::Function => Some("in a function (LRM 10.2)"),
            _ if self.protected => {
                Some("in a subprogram declared within a protected type body (LRM 10.2)")
            }
            Kind::Process if self.sensitized => {
                Some("in a process with a sensitivity list (LRM 11.3)")
            }
            _ => None,
        }
    }
}

/// The owner of a body's statements.
pub(super) fn owner_of(db: &dyn Db, id: BodyId, body: &Body) -> Owner {
    let mut owner = Owner::default();
    let entity = || {
        crate::resolve::unit_id(db, id.unit()).map(|u| u.kind)
            == Some(crate::index::UnitKind::Entity)
    };
    match id {
        BodyId::Concurrent(_) => {
            owner.entity = entity();
            return owner;
        }
        BodyId::Process(..) => {
            owner.kind = Kind::Process;
            owner.sensitized = body.sensitivity.is_some();
            owner.entity = entity();
            return owner;
        }
        BodyId::Subprogram(..) => {}
    }
    let scope = hir::body_scope(db, id);
    let parent = scope.parent.map_or(Arena::Unit(id.unit()), Arena::Body);
    let tree = arena_tree(db, parent);
    let Some(d) = scope.decl else {
        return owner;
    };
    let DeclKind::Subprogram {
        function, purity, ..
    } = &tree.decl(d).kind
    else {
        return owner;
    };
    owner.kind = if *function {
        Kind::Function
    } else {
        Kind::Procedure
    };
    owner.pure = *function && *purity != Some(Purity::Impure);
    let (file, ast, key) = super::split(parent);
    let table = crate::resolve::table_query(db, file, ast, key);
    owner.params = tree
        .parameters(d)
        .into_iter()
        .filter_map(|p| table.key(p).cloned())
        .collect();
    // The bodies and regions around this one.
    let (mut tree, mut region, mut up) = (tree, scope.region, scope.parent);
    loop {
        if in_protected_body(&tree, region) {
            owner.protected = true;
        }
        let Some(b) = up else { break };
        if matches!(b, BodyId::Process(..)) {
            owner.in_process = true;
        }
        let s = hir::body_scope(db, b);
        let parent = s.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        tree = arena_tree(db, parent);
        region = s.region;
        up = s.parent;
    }
    owner
}

/// Whether a declaration lies within the declarative region a subprogram
/// body forms (LRM 12.1): in its body or a body nested in it, or one of
/// its parameters.
pub(super) fn within(db: &dyn Db, k: &DeclKey, id: BodyId, params: &[DeclKey]) -> bool {
    if params.contains(k) {
        return true;
    }
    let mut at = k.arena;
    while let Arena::Body(b) = at {
        if b == id {
            return true;
        }
        match hir::body_scope(db, b).parent {
            Some(p) => at = Arena::Body(p),
            None => return false,
        }
    }
    false
}

/// Whether a declaration is elaborated anew at each execution (LRM
/// 14.6): a parameter, a loop parameter, or a declaration within a
/// subprogram body.
pub(super) fn dynamically_elaborated(db: &dyn Db, k: &DeclKey, o: Option<&Object>) -> bool {
    if o.is_some_and(|o| matches!(o.origin, Origin::Parameter | Origin::LoopParameter)) {
        return true;
    }
    let mut at = k.arena;
    while let Arena::Body(b) = at {
        if matches!(b, BodyId::Subprogram(..)) {
            return true;
        }
        match hir::body_scope(db, b).parent {
            Some(p) => at = Arena::Body(p),
            None => return false,
        }
    }
    false
}

/// The class of an object (LRM 6.4.2), as the statement rules tell them
/// apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjClass {
    Constant,
    Signal,
    Variable,
    File,
}

/// Which kind of declaration an object comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    /// An object declaration of its class.
    Declared,
    /// A shared variable.
    Shared,
    /// A generic constant.
    Generic,
    /// A port.
    Port,
    /// A formal parameter of a subprogram.
    Parameter,
    /// A loop parameter (LRM 10.10).
    LoopParameter,
    /// A generate parameter (LRM 11.8).
    GenerateParameter,
    /// An object designated by an access value: a variable (LRM 5.4.1).
    Designated,
    /// An implicit signal: `GUARD` or a signal attribute (LRM 4.3).
    Implicit,
}

/// An object a name denotes, with the declaration of its root object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Object {
    pub class: ObjClass,
    pub origin: Origin,
    pub mode: Option<Mode>,
    /// A guarded signal (LRM 6.4.2.3): of kind bus or register.
    pub guarded: bool,
    /// The declaration of the root object: of the object an alias denotes,
    /// not of the alias.
    pub key: Option<DeclKey>,
}

impl Object {
    /// Whether this is the signal GUARD a guard condition declares (LRM
    /// 11.2): the one implicit signal with a declaration.
    pub fn implicit_guard(&self) -> bool {
        self.origin == Origin::Implicit && self.key.is_some()
    }
}

/// What a name or expression denotes, for the statement rules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Denotes {
    /// Not known here: never diagnosed.
    Unknown,
    /// A value that is not the name of an object: a literal, a call, an
    /// operator or a value attribute.
    Value,
    /// A named entity that is not an object: a type, subprogram, label or
    /// package.
    Other,
    /// An aggregate, whose rules as a target are those of aggregate targets.
    Aggregate,
    Object(Object),
}

const SIGNAL_ATTRIBUTES: [&str; 4] = ["delayed", "stable", "quiet", "transaction"];

/// The attributes of a signal whose value reading reads the signal (LRM
/// 6.5.2); the first four are implicit signals whose explicit ancestor is
/// the prefix (LRM 4.3).
pub(super) const READ_ATTRIBUTES: [&str; 9] = [
    "delayed",
    "stable",
    "quiet",
    "transaction",
    "event",
    "active",
    "last_event",
    "last_active",
    "last_value",
];

/// Whether an attribute name reads its prefix (see [`READ_ATTRIBUTES`]).
pub(super) fn reads_prefix(designator: Option<&Name>) -> bool {
    designator.is_some_and(|n| READ_ATTRIBUTES.contains(&n.as_str()))
}

fn interface_class(c: ObjectClass) -> ObjClass {
    match c {
        ObjectClass::Constant => ObjClass::Constant,
        ObjectClass::Signal => ObjClass::Signal,
        ObjectClass::Variable => ObjClass::Variable,
        ObjectClass::File => ObjClass::File,
    }
}

pub(super) fn kind_of(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
    let base = k.uninstantiated();
    crate::resolve::decl_kind_query(db, base.arena.unit().file, base)
}

fn object(class: ObjClass, origin: Origin, k: &DeclKey) -> Denotes {
    Denotes::Object(Object {
        class,
        origin,
        mode: None,
        guarded: false,
        key: Some(k.clone()),
    })
}

/// What a declaration denotes as an object.
pub(crate) fn decl_denotes(db: &dyn Db, project: Project, k: &DeclKey) -> Denotes {
    let Some(kind) = kind_of(db, k) else {
        return Denotes::Unknown;
    };
    match kind {
        DeclKind::Constant { .. } => object(ObjClass::Constant, Origin::Declared, k),
        DeclKind::Signal(s) => Denotes::Object(Object {
            class: ObjClass::Signal,
            origin: Origin::Declared,
            mode: None,
            guarded: s != SignalKind::Plain,
            key: Some(k.clone()),
        }),
        DeclKind::Variable { shared } => object(
            ObjClass::Variable,
            if shared {
                Origin::Shared
            } else {
                Origin::Declared
            },
            k,
        ),
        DeclKind::File => object(ObjClass::File, Origin::Declared, k),
        DeclKind::InterfaceObject {
            list,
            class,
            mode,
            bus,
            ..
        } => Denotes::Object(Object {
            class: interface_class(class),
            origin: match list {
                ListKind::Generic => Origin::Generic,
                ListKind::Port => Origin::Port,
                ListKind::Parameter => Origin::Parameter,
            },
            mode: (class != ObjectClass::File).then_some(mode),
            guarded: bus,
            key: Some(k.clone()),
        }),
        DeclKind::Guard => object(ObjClass::Signal, Origin::Implicit, k),
        DeclKind::LoopParameter => object(ObjClass::Constant, Origin::LoopParameter, k),
        DeclKind::GenerateParameter => object(ObjClass::Constant, Origin::GenerateParameter, k),
        DeclKind::Alias { .. } => match ty::decl_type(db, project, k) {
            DeclTy::Alias(ty::AliasTy::Object(_)) => {
                let base = k.uninstantiated();
                let (file, ast, key) = super::split(base.arena);
                alias_query(db, project, file, ast, key, base)
            }
            DeclTy::Alias(_) => Denotes::Other,
            _ => Denotes::Unknown,
        },
        DeclKind::InterfaceType
        | DeclKind::Type(_)
        | DeclKind::Subtype
        | DeclKind::Subprogram { .. }
        | DeclKind::InterfaceSubprogram { .. }
        | DeclKind::EnumLiteral
        | DeclKind::PhysicalUnit { .. }
        | DeclKind::Label(_)
        | DeclKind::Component
        | DeclKind::Package { .. }
        | DeclKind::PackageInstance
        | DeclKind::InterfacePackage { .. }
        | DeclKind::Attribute => Denotes::Other,
        _ => Denotes::Unknown,
    }
}

/// The object an object alias denotes (LRM 6.6.2), followed to its root.
#[salsa::tracked(returns(clone), cycle_result = alias_cycle)]
pub fn alias_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
    alias: DeclKey,
) -> Denotes {
    let (k, through) = match alias_name(db, project, file, unit_ast, key, &alias) {
        Ok((k, steps)) => (k, !steps.is_empty()),
        Err(d) => return d,
    };
    let root = decl_denotes(db, project, &k);
    // A selected or indexed name of an access value denotes the object it
    // designates (LRM 8.3, 8.4).
    if through && let Denotes::Object(o) = &root {
        let access = o.key.as_ref().is_some_and(|k| {
            ty::decl_type(db, project, k)
                .subtype()
                .and_then(|s| ty::type_def(db, project, &s.base))
                .is_some_and(|d| d.class() == Class::Access)
        });
        if access {
            return designated();
        }
    }
    root
}

/// The path from the object an object alias denotes to the part it names,
/// through any aliases of aliases (LRM 6.6.2): empty for the whole object.
/// None when the alias does not lead to a declared object.
pub(super) fn alias_path(db: &dyn Db, project: Project, alias: &DeclKey) -> Option<Vec<AliasStep>> {
    let mut k = alias.uninstantiated();
    let mut path = Vec::new();
    for _ in 0..16 {
        let (file, ast, key) = super::split(k.arena);
        let (root, mut steps) = alias_name(db, project, file, ast, key, &k).ok()?;
        steps.extend(path);
        path = steps;
        match kind_of(db, &root)? {
            DeclKind::Alias { .. } => k = root.uninstantiated(),
            _ => return Some(path),
        }
    }
    None
}

/// One step of the name an object alias aliases, from its root: a record
/// element, or an index or slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum AliasStep {
    Element(Name),
    Index,
}

/// The declaration at the root of the name an object alias aliases, and
/// the elements, indexes, slices and dereferences on the way from it; or
/// what the alias denotes when the name has no such root.
fn alias_name(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
    alias: &DeclKey,
) -> Result<(DeclKey, Vec<AliasStep>), Denotes> {
    let arena = super::join(file, unit_ast, key);
    let table = crate::resolve::table_query(db, file, unit_ast, key);
    let Some(d) = table.find(alias) else {
        return Err(Denotes::Unknown);
    };
    // The expressions of the arena, shared rather than copied, and the
    // resolution of each of its names by a lookup: each alias of an arena
    // costs the length of its own name.
    let unit_exprs;
    let body_exprs;
    let (target, exprs): (ExprId, &[Expr]) = match arena {
        Arena::Unit(u) => {
            unit_exprs = hir::decl_exprs(db, u);
            match unit_exprs.decls.get(d.0 as usize) {
                Some(DeclData::Alias { target, .. }) => (*target, &unit_exprs.exprs),
                _ => return Err(Denotes::Unknown),
            }
        }
        Arena::Body(b) => {
            body_exprs = hir::body(db, b);
            match body_exprs.decl_data.get(d.0 as usize) {
                Some(DeclData::Alias { target, .. }) => (*target, &body_exprs.exprs),
                _ => return Err(Denotes::Unknown),
            }
        }
    };
    let names = alias_res_query(db, project, file, unit_ast, key);
    let res = |e: ExprId| names.0.get(&e).cloned();
    // The prefix chain of the aliased name down to its root.
    let mut e = target;
    let mut steps = Vec::new();
    loop {
        // The work of following the name: its own expressions, never the
        // whole arena.
        db.note_steps("infer alias name", 1);
        match exprs.get(e.0 as usize) {
            Some(Expr::Name(_)) => break,
            Some(Expr::Selected { all: true, .. }) => return Err(designated()),
            Some(Expr::Selected { prefix, suffix, .. }) => match res(e) {
                Some(Res::Deferred(Defer::Field)) => {
                    steps.push(suffix.clone().map_or(AliasStep::Index, AliasStep::Element));
                    e = *prefix;
                }
                _ => break,
            },
            Some(Expr::Apply { prefix, .. }) => {
                steps.push(AliasStep::Index);
                e = *prefix;
            }
            Some(Expr::Attribute { designator, .. }) => {
                return Err(match designator {
                    Some(n) if SIGNAL_ATTRIBUTES.contains(&n.as_str()) => Denotes::Object(Object {
                        class: ObjClass::Signal,
                        origin: Origin::Implicit,
                        mode: None,
                        guarded: false,
                        key: None,
                    }),
                    _ => Denotes::Unknown,
                });
            }
            Some(Expr::External { class, .. }) => return Err(external(*class)),
            _ => return Err(Denotes::Unknown),
        }
    }
    let Some(Res::Def(Def::Decl(k))) = res(e) else {
        return Err(Denotes::Unknown);
    };
    steps.reverse();
    Ok((k, steps))
}

/// The resolution of each name expression of an arena, narrowed by
/// profile, for following the names of object aliases.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AliasRes(crate::base::FastMap<ExprId, Res>);

#[salsa::tracked(returns(clone))]
pub fn alias_res_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> std::sync::Arc<AliasRes> {
    db.note_execution("alias_res");
    let arena = super::join(file, unit_ast, key);
    // The expressions of the names the aliases of the arena declare: only
    // their resolutions are kept.
    let unit_exprs;
    let body_exprs;
    let (decls, exprs): (&[DeclData], &[Expr]) = match arena {
        Arena::Unit(u) => {
            unit_exprs = hir::decl_exprs(db, u);
            (&unit_exprs.decls, &unit_exprs.exprs)
        }
        Arena::Body(b) => {
            body_exprs = hir::body(db, b);
            (&body_exprs.decl_data, &body_exprs.exprs)
        }
    };
    let mut wanted: crate::base::FastSet<ExprId> = crate::base::FastSet::default();
    let mut todo: Vec<ExprId> = decls
        .iter()
        .filter_map(|d| match d {
            DeclData::Alias { target, .. } => Some(*target),
            _ => None,
        })
        .collect();
    while let Some(e) = todo.pop() {
        if wanted.insert(e)
            && let Some(x) = exprs.get(e.0 as usize)
        {
            super::engine::children(x, &mut todo);
        }
    }
    let mut res = crate::base::FastMap::default();
    if !wanted.is_empty() {
        let resolved = ty::narrowed(db, project, arena);
        for u in &resolved.uses {
            if let Site::Expr(a, e) = &u.site
                && *a == arena
                && wanted.contains(e)
            {
                res.entry(*e).or_insert_with(|| u.res.clone());
            }
        }
    }
    std::sync::Arc::new(AliasRes(res))
}

fn alias_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _file: SourceFile,
    _unit_ast: FileAstId,
    _key: Option<BodyKey>,
    _alias: DeclKey,
) -> Denotes {
    Denotes::Unknown
}

fn designated() -> Denotes {
    Denotes::Object(Object {
        class: ObjClass::Variable,
        origin: Origin::Designated,
        mode: None,
        guarded: false,
        key: None,
    })
}

pub(crate) fn external(class: crate::hir::ExternalClass) -> Denotes {
    let class = match class {
        crate::hir::ExternalClass::Constant => ObjClass::Constant,
        crate::hir::ExternalClass::Signal => ObjClass::Signal,
        crate::hir::ExternalClass::Variable => ObjClass::Variable,
    };
    Denotes::Object(Object {
        class,
        origin: Origin::Declared,
        mode: None,
        guarded: false,
        key: None,
    })
}

/// Words for a class and origin, for messages.
pub(super) fn what(o: &Object) -> &'static str {
    match (o.origin, o.class) {
        (Origin::Generic, _) => "a generic",
        (Origin::Port, _) => "a port",
        (Origin::LoopParameter, _) => "a loop parameter",
        (Origin::GenerateParameter, _) => "a generate parameter",
        (Origin::Implicit, _) => "an implicit signal",
        (Origin::Parameter, ObjClass::Constant) => "a constant parameter",
        (Origin::Parameter, ObjClass::Signal) => "a signal parameter",
        (Origin::Parameter, ObjClass::Variable) => "a variable parameter",
        (Origin::Parameter, ObjClass::File) => "a file parameter",
        (Origin::Shared, _) => "a shared variable",
        (_, ObjClass::Constant) => "a constant",
        (_, ObjClass::Signal) => "a signal",
        (_, ObjClass::Variable) => "a variable",
        (_, ObjClass::File) => "a file",
    }
}

pub(super) fn mode_word(m: Mode) -> &'static str {
    match m {
        Mode::In => "in",
        Mode::Out => "out",
        Mode::Inout => "inout",
        Mode::Buffer => "buffer",
        Mode::Linkage => "linkage",
    }
}

/// One formal parameter of a called subprogram.
pub(super) struct Formal {
    pub(super) name: Option<Name>,
    pub(super) class: ObjClass,
    pub(super) mode: Mode,
}

impl Engine<'_> {
    /// The rules of one statement, after its expressions are typed.
    pub(super) fn statement_rules(&mut self, owner: &Owner, id: StmtId, kind: &StmtKind) {
        if !owner.sequential() {
            self.conc_statement(id, kind);
        }
        match kind {
            StmtKind::Wait { on, .. } => self.wait_statement(owner, id, on),
            StmtKind::SignalAssign { .. } | StmtKind::Force { .. } | StmtKind::Release { .. } => {
                self.signal_target(owner, id, kind);
                self.selected_assignment(kind);
            }
            StmtKind::VariableAssign { target, .. } => {
                self.variable_target(owner, id, *target);
                self.selected_assignment(kind);
            }
            StmtKind::Call(e) | StmtKind::InstanceOrCall(e) => {
                self.procedure_statement(owner, id, *e)
            }
            StmtKind::Case {
                matching, selector, ..
            } => self.selector_type(*selector, *matching, false),
            StmtKind::CaseGenerate { selector, .. } => self.selector_type(*selector, false, true),
            StmtKind::Return(value) => self.return_statement(owner, id, *value),
            _ => {}
        }
    }

    /// The owner of a body's statements.
    pub(super) fn owner(&mut self, id: BodyId, body: &Body) -> Owner {
        owner_of(self.db, id, body)
    }

    pub(super) fn fact(&self, e: ExprId) -> &Fact {
        static NONE: Fact = Fact::None;
        self.out.facts.get(e.0 as usize).unwrap_or(&NONE)
    }

    pub(super) fn fact_type(&self, e: ExprId) -> Option<Ty> {
        match self.fact(e) {
            Fact::Typed(t) => Some(t.ty.clone()),
            _ => None,
        }
    }

    pub(super) fn stmt_issue(&mut self, code: &'static str, stmt: StmtId, message: String) {
        self.out.stmt_issues.push(StmtIssue {
            code,
            stmt,
            message,
        });
    }

    /// A diagnostic at an expression that keeps the expression's fact.
    pub(super) fn expr_issue(&mut self, code: &'static str, e: ExprId, message: String) {
        self.out.issues.push(Issue {
            related: Vec::new(),
            code,
            expr: e,
            message,
        });
    }

    /// The designator of the root name of a name, for messages.
    pub(super) fn root_name(&self, e: ExprId) -> String {
        let mut e = e;
        loop {
            match self.src.expr(e) {
                Expr::Name(n) => return n.to_string(),
                Expr::Selected {
                    suffix: Some(n),
                    prefix,
                    ..
                } => match self.res.get(&e) {
                    Some(Res::Deferred(Defer::Field)) => e = *prefix,
                    _ => return n.to_string(),
                },
                Expr::Selected { prefix, .. }
                | Expr::Apply { prefix, .. }
                | Expr::Attribute { prefix, .. } => e = *prefix,
                // The object an external name denotes, by the last name of
                // its path.
                Expr::External { path, .. } => {
                    return match path.segments.last().and_then(|s| s.name.as_ref()) {
                        Some(n) => format!("the external name of {n}"),
                        None => "the external name".into(),
                    };
                }
                _ => break,
            }
        }
        "the name".into()
    }

    /// Whether the value of `e` is of an access type.
    fn access_valued(&mut self, e: ExprId) -> bool {
        match self.fact_type(e) {
            Some(t) => self.class(&t) == Some(Class::Access),
            None => false,
        }
    }

    /// What a name or expression of this arena denotes.
    pub(super) fn denotes(&mut self, e: ExprId) -> Denotes {
        // An element or slice is of the class of the object its prefix
        // denotes; of the object it designates when the prefix is an access
        // value (LRM 8.3, 8.4, 8.5).
        let mut whole = e;
        while let Some(prefix) = self.whole_of(whole) {
            if self.access_valued(prefix) {
                return designated();
            }
            whole = prefix;
        }
        match self.root_denotes(whole) {
            d if whole == e => d,
            d @ (Denotes::Object(_) | Denotes::Value) => d,
            _ => Denotes::Unknown,
        }
    }

    /// The prefix of `e` when `e` is an element or slice of what the prefix
    /// denotes.
    fn whole_of(&self, e: ExprId) -> Option<ExprId> {
        match self.src.expr(e) {
            Expr::Selected {
                prefix,
                suffix: Some(_),
                all: false,
            } if matches!(self.res.get(&e), Some(Res::Deferred(Defer::Field))) => Some(*prefix),
            Expr::Apply { prefix, .. }
                if !self.signal_attribute(*prefix)
                    && matches!(self.fact(e), Fact::Typed(t)
                        if matches!(t.via, Via::Index | Via::Slice)) =>
            {
                Some(*prefix)
            }
            _ => None,
        }
    }

    /// Whether `e` is an attribute that names an implicit signal.
    fn signal_attribute(&self, e: ExprId) -> bool {
        matches!(self.src.expr(e), Expr::Attribute { designator: Some(n), .. }
            if SIGNAL_ATTRIBUTES.contains(&n.as_str()))
    }

    /// What `e`, no element or slice, denotes.
    fn root_denotes(&mut self, e: ExprId) -> Denotes {
        match self.src.expr(e).clone() {
            Expr::Name(_) => self.name_denotes(e),
            Expr::Selected { all: true, .. } => designated(),
            Expr::Selected {
                suffix: Some(_), ..
            } => match self.res.get(&e) {
                Some(Res::Deferred(Defer::External)) => Denotes::Unknown,
                Some(_) => self.name_denotes(e),
                None => Denotes::Unknown,
            },
            // `s'DELAYED(T)`: the implicit signal the attribute names.
            Expr::Apply { prefix, .. } if self.signal_attribute(prefix) => {
                self.root_denotes(prefix)
            }
            Expr::Apply { .. } => match self.fact(e) {
                Fact::Typed(_) => Denotes::Value,
                _ => Denotes::Unknown,
            },
            Expr::Attribute { designator, .. } => match designator {
                Some(n) if SIGNAL_ATTRIBUTES.contains(&n.as_str()) => Denotes::Object(Object {
                    class: ObjClass::Signal,
                    origin: Origin::Implicit,
                    mode: None,
                    guarded: false,
                    key: None,
                }),
                Some(_) => match self.fact(e) {
                    Fact::Typed(_) => Denotes::Value,
                    _ => Denotes::Unknown,
                },
                None => Denotes::Unknown,
            },
            Expr::External { class, .. } => external(class),
            Expr::Aggregate(_) => Denotes::Aggregate,
            // An aggregate in parentheses is neither a name nor an
            // aggregate, whatever its type (LRM 9.1, 10.5.2.1, 10.6.2.1).
            Expr::Paren(_) if matches!(self.src.expr(self.unparen(e)), Expr::Aggregate(_)) => {
                Denotes::Value
            }
            Expr::Literal(_)
            | Expr::Physical { .. }
            | Expr::Qualified { .. }
            | Expr::Allocator(_)
            | Expr::Paren(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. } => match self.fact(e) {
                Fact::Typed(_) => Denotes::Value,
                _ => Denotes::Unknown,
            },
            Expr::Missing | Expr::Selected { .. } | Expr::Range { .. } | Expr::Subtype(_) => {
                Denotes::Unknown
            }
        }
    }

    fn name_denotes(&mut self, e: ExprId) -> Denotes {
        match self.res.get(&e).cloned() {
            Some(Res::Def(Def::Decl(k))) => match decl_denotes(self.db, self.project, &k) {
                // A function called without arguments is a value.
                Denotes::Other if matches!(self.fact(e), Fact::Typed(t) if matches!(t.via, Via::Overload(_))) => {
                    Denotes::Value
                }
                d => d,
            },
            Some(Res::Overloaded(_) | Res::Def(Def::Implicit(_))) => match self.fact(e) {
                Fact::Typed(_) => Denotes::Value,
                _ => Denotes::Unknown,
            },
            Some(Res::Def(_)) => Denotes::Other,
            _ => Denotes::Unknown,
        }
    }

    // Assignments.

    /// The target of a signal assignment, force or release: a name that
    /// denotes a signal (LRM 10.5.2.1), which a waveform assignment may
    /// update only where its mode allows (LRM 6.5.2) and, in a procedure
    /// outside a process, only through a parameter (LRM 10.5.2.2).
    pub(super) fn signal_target(&mut self, owner: &Owner, stmt: StmtId, kind: &StmtKind) {
        let (target, words) = match kind {
            StmtKind::SignalAssign { target, .. } => (*target, "a signal assignment"),
            StmtKind::Force { target, .. } => (*target, "a force assignment"),
            StmtKind::Release { target, .. } => (*target, "a release assignment"),
            _ => return,
        };
        // A process in an entity statement part is passive: it contains no
        // signal assignment, of which force and release are forms (LRM
        // 11.3, 3.2.4, 10.5.2.1).
        if owner.entity && owner.kind == Kind::Process {
            self.stmt_issue(
                code::PASSIVE,
                stmt,
                format!("a process in an entity statement part must be passive, so it cannot contain {words} (LRM 11.3, 3.2.4)"),
            );
            return;
        }
        let o = match self.denotes(target) {
            // An aggregate target follows the rules of aggregate targets
            // (DT0321), checked where aggregates are typed; each signal it
            // names is updated as a target is.
            Denotes::Aggregate => {
                if matches!(kind, StmtKind::SignalAssign { .. }) {
                    self.aggregate_target_elements(owner, target, true);
                }
                return;
            }
            Denotes::Object(o) => o,
            Denotes::Unknown => return,
            Denotes::Value | Denotes::Other => {
                self.stmt_issue(
                    code::ASSIGNMENT_TARGET,
                    stmt,
                    format!("the target of {words} must be a name of a signal (LRM 10.5.2.1)"),
                );
                return;
            }
        };
        let name = self.root_name(target);
        if o.class != ObjClass::Signal {
            self.stmt_issue(
                code::ASSIGNMENT_TARGET,
                stmt,
                format!(
                    "{name} is {}: the target of {words} must be a signal (LRM 10.5.2.1)",
                    what(&o)
                ),
            );
            return;
        }
        // Every signal assignment in a process, force and release
        // included, defines a driver of its target (LRM 14.7.2, 10.5.2.1).
        if o.implicit_guard() {
            self.stmt_issue(
                code::GUARD_SOURCE,
                stmt,
                format!("{name} is the implicit signal GUARD of a block, which has no source, so {words} cannot target it (LRM 11.2, 14.7.2)"),
            );
            return;
        }
        match kind {
            StmtKind::SignalAssign { value, .. } => {
                if let Some(m @ (Mode::In | Mode::Linkage)) = o.mode {
                    self.stmt_issue(
                        code::MODE,
                        stmt,
                        format!(
                            "{name} is {} of mode {}: it cannot be updated by a signal assignment (LRM 6.5.2)",
                            what(&o),
                            mode_word(m)
                        ),
                    );
                    return;
                }
                if owner.kind == Kind::Procedure
                    && !owner.in_process
                    && o.origin != Origin::Parameter
                    && o.origin != Origin::Implicit
                {
                    self.stmt_issue(
                        code::DRIVER,
                        stmt,
                        format!(
                            "{name} is not a parameter: a procedure declared outside a process drives only its signal parameters (LRM 10.5.2.2)"
                        ),
                    );
                    return;
                }
                // In a concurrent assignment any null element is an error
                // (DT0372).
                if owner.sequential()
                    && has_null(&self.src, value)
                    && !o.guarded
                    && matches!(o.origin, Origin::Declared | Origin::Port)
                {
                    self.stmt_issue(
                        code::NULL_WAVEFORM,
                        stmt,
                        format!(
                            "{name} is not a guarded signal: only a guarded signal takes a null waveform element (LRM 10.5.2.2)"
                        ),
                    );
                }
            }
            StmtKind::Force {
                mode: Some(ForceMode::Out),
                ..
            } if o.origin == Origin::Port && o.mode == Some(Mode::In) => {
                self.stmt_issue(
                    code::MODE,
                    stmt,
                    format!(
                        "{name} is a port of mode in: it cannot take a force of mode out (LRM 10.5.2.1)"
                    ),
                );
            }
            _ => {}
        }
    }

    /// The target of a variable assignment: a name that denotes a variable
    /// not of a protected type (LRM 10.6.2.1), which it may update only
    /// where its mode allows (LRM 6.5.2).
    pub(super) fn variable_target(&mut self, owner: &Owner, stmt: StmtId, target: ExprId) {
        if !owner.sequential() {
            return;
        }
        let o = match self.denotes(target) {
            // An aggregate target follows the rules of aggregate targets
            // (DT0321), checked where aggregates are typed; each variable
            // it names is updated as a target is.
            Denotes::Aggregate => {
                self.aggregate_target_elements(owner, target, false);
                return;
            }
            Denotes::Object(o) => o,
            Denotes::Unknown => return,
            Denotes::Value | Denotes::Other => {
                self.stmt_issue(
                    code::ASSIGNMENT_TARGET,
                    stmt,
                    "the target of a variable assignment must be a name of a variable (LRM 10.6.2.1)"
                        .into(),
                );
                return;
            }
        };
        let name = self.root_name(target);
        if o.class != ObjClass::Variable {
            self.stmt_issue(
                code::ASSIGNMENT_TARGET,
                stmt,
                format!(
                    "{name} is {}: the target of a variable assignment must be a variable (LRM 10.6.2.1)",
                    what(&o)
                ),
            );
            return;
        }
        if let Some(m @ (Mode::In | Mode::Linkage)) = o.mode {
            self.stmt_issue(
                code::MODE,
                stmt,
                format!(
                    "{name} is {} of mode {}: it cannot be updated by a variable assignment (LRM 6.5.2)",
                    what(&o),
                    mode_word(m)
                ),
            );
            return;
        }
        if let Some(t) = self.fact_type(target)
            && self.class(&t) == Some(Class::Protected)
        {
            self.stmt_issue(
                code::ASSIGNMENT_TARGET,
                stmt,
                format!(
                    "{name} is of protected type {}: a variable assignment cannot assign it (LRM 10.6.2.1)",
                    self.ty_name(&t)
                ),
            );
        }
    }

    /// The objects the elements of an aggregate target name are updated as
    /// a target is: none may be of mode in or linkage (LRM 6.5.2), and a
    /// signal assignment in a procedure declared outside a process drives
    /// only signal parameters (LRM 10.5.2.2). An element of another class
    /// is reported by the rules of aggregate targets (DT0321).
    fn aggregate_target_elements(&mut self, owner: &Owner, target: ExprId, signal: bool) {
        let Expr::Aggregate(list) = self.src.expr(target).clone() else {
            return;
        };
        let (class, words) = if signal {
            (ObjClass::Signal, "a signal assignment")
        } else {
            (ObjClass::Variable, "a variable assignment")
        };
        for a in &list {
            let x = a.value;
            let Denotes::Object(o) = self.denotes(x) else {
                continue;
            };
            if o.class != class {
                continue;
            }
            let name = self.root_name(x);
            if let Some(m @ (Mode::In | Mode::Linkage)) = o.mode {
                self.expr_issue(
                    code::MODE,
                    x,
                    format!(
                        "{name} is {} of mode {}: it cannot be updated by {words} (LRM 6.5.2)",
                        what(&o),
                        mode_word(m)
                    ),
                );
                continue;
            }
            if signal
                && owner.kind == Kind::Procedure
                && !owner.in_process
                && o.origin != Origin::Parameter
                && o.origin != Origin::Implicit
            {
                self.expr_issue(
                    code::DRIVER,
                    x,
                    format!(
                        "{name} is not a parameter: a procedure declared outside a process drives only its signal parameters (LRM 10.5.2.2)"
                    ),
                );
            }
        }
    }

    // Wait and return.

    /// A wait statement: where it stands, and the signals of its
    /// sensitivity clause (LRM 10.2).
    pub(super) fn wait_statement(&mut self, owner: &Owner, stmt: StmtId, on: &[ExprId]) {
        if !owner.sequential() {
            return;
        }
        if let Some(why) = owner.no_wait() {
            self.stmt_issue(
                code::WAIT,
                stmt,
                format!("a wait statement cannot appear {why}"),
            );
            return;
        }
        for &e in on {
            self.sensitivity_name(e, "the sensitivity clause of a wait statement (LRM 10.2)");
        }
    }

    /// A return statement (LRM 10.13).
    pub(super) fn return_statement(&mut self, owner: &Owner, stmt: StmtId, value: Option<ExprId>) {
        let message = match (owner.kind, value) {
            (Kind::Process, _) => {
                "a return statement is allowed only within a function or procedure body (LRM 10.13)"
            }
            (Kind::Procedure, Some(_)) => {
                "a return statement in a procedure cannot have an expression (LRM 10.13)"
            }
            (Kind::Function, None) => {
                "a return statement in a function must have an expression (LRM 10.13)"
            }
            _ => return,
        };
        self.stmt_issue(code::RETURN, stmt, message.into());
    }

    // Sensitivity lists.

    /// The sensitivity list of a process (LRM 11.3).
    pub(super) fn process_sensitivity(&mut self, owner: &Owner, list: &[ExprId]) {
        if owner.kind != Kind::Process {
            return;
        }
        for &e in list {
            self.sensitivity_name(e, "a process sensitivity list (LRM 11.3)");
        }
    }

    /// A name of a sensitivity list: a static name (LRM 8.1) of a signal
    /// that may be read (LRM 10.2, 11.3, 6.5.2).
    fn sensitivity_name(&mut self, e: ExprId, place: &str) {
        if matches!(self.fact(e), Fact::Error) {
            return;
        }
        match self.denotes(e) {
            Denotes::Unknown | Denotes::Aggregate => {}
            Denotes::Object(o) if o.class == ObjClass::Signal => {
                if let Some(why) = self.not_static(e) {
                    let name = self.root_name(e);
                    self.expr_issue(
                        code::SENSITIVITY,
                        e,
                        format!(
                            "this name of signal {name} is not static, as {why}: only static signal names can appear in {place}"
                        ),
                    );
                    return;
                }
                let unreadable = match o.mode {
                    Some(Mode::Linkage) => true,
                    // A signal parameter of mode out cannot be read.
                    Some(Mode::Out) => o.origin == Origin::Parameter,
                    _ => false,
                };
                if unreadable {
                    let name = self.root_name(e);
                    self.expr_issue(
                        code::SENSITIVITY,
                        e,
                        format!(
                            "{name} is {} of mode {}, which cannot be read: it cannot appear in {place}",
                            what(&o),
                            mode_word(o.mode.unwrap_or(Mode::In))
                        ),
                    );
                }
            }
            Denotes::Object(o) => {
                let name = self.root_name(e);
                self.expr_issue(
                    code::SENSITIVITY,
                    e,
                    format!(
                        "{name} is {}, not a signal: only signal names can appear in {place}",
                        what(&o)
                    ),
                );
            }
            Denotes::Value | Denotes::Other => {
                self.expr_issue(
                    code::SENSITIVITY,
                    e,
                    format!("only signal names can appear in {place}"),
                );
            }
        }
    }

    // Procedure calls.

    /// A procedure call statement: the class of each actual (LRM
    /// 4.2.2.1) and the signals a procedure outside a process may pass to
    /// an out or inout formal (LRM 10.5.2.2). What the called procedure
    /// does through its own calls is judged from its summary (see
    /// [`super::effects`]).
    pub(super) fn procedure_statement(&mut self, owner: &Owner, _stmt: StmtId, e: ExprId) {
        let Fact::Typed(t) = self.fact(e) else {
            return;
        };
        let Via::Overload(Overload::Decl(k)) = &t.via else {
            return;
        };
        let k = k.clone();
        let args = match self.src.expr(e) {
            Expr::Apply { args, .. } => args.clone(),
            _ => Vec::new(),
        };
        let formals = self.formals(&k);
        if formals.is_empty() {
            return;
        }
        for (a, f) in self.associate_formals(&formals, &args) {
            let Actual::Expr(x) = a.actual else { continue };
            self.actual(owner, x, &formals[f]);
        }
    }

    /// The formal parameters of a subprogram declaration, with their class
    /// and mode (LRM 4.2.2.1).
    pub(super) fn formals(&mut self, k: &DeclKey) -> Vec<Formal> {
        let base = k.uninstantiated();
        let (file, ast, key) = super::split(base.arena);
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let Some(d) = table.find(&base) else {
            return Vec::new();
        };
        let tree = arena_tree(self.db, base.arena);
        tree.parameters(d)
            .into_iter()
            .map(|p| {
                let decl = tree.decl(p);
                match decl.kind {
                    DeclKind::InterfaceObject { class, mode, .. } => Some(Formal {
                        name: decl.name.clone(),
                        class: interface_class(class),
                        mode,
                    }),
                    _ => None,
                }
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default()
    }

    /// The formal of each association with a simple name or no formal
    /// part (LRM 6.5.7.1).
    fn associate_formals<'b>(
        &self,
        formals: &[Formal],
        args: &'b [Assoc],
    ) -> Vec<(&'b Assoc, usize)> {
        let mut out = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let f = match a.formal {
                None => Some(i),
                Some(f) => match self.src.expr(f) {
                    Expr::Name(n) => formals.iter().position(|x| x.name.as_ref() == Some(n)),
                    _ => None,
                },
            };
            if let Some(f) = f.filter(|&f| f < formals.len()) {
                out.push((a, f));
            }
        }
        out
    }

    /// An actual of a procedure call against its formal.
    fn actual(&mut self, owner: &Owner, x: ExprId, f: &Formal) {
        // Only a file object can be of a file type: the type stage rejects
        // any other object of one (LRM 6.4.2), so its class is no new
        // error here.
        if f.class == ObjClass::File
            && let Some(t) = self.fact_type(x)
            && self.class(&t) == Some(Class::File)
        {
            return;
        }
        let needed = match f.class {
            ObjClass::Constant => return,
            ObjClass::Signal => "a signal",
            ObjClass::Variable => "a variable",
            ObjClass::File => "a file",
        };
        let formal = f
            .name
            .as_ref()
            .map_or_else(String::new, |n| format!(" {n}"));
        let class = match f.class {
            ObjClass::Signal => "signal",
            ObjClass::Variable => "variable",
            _ => "file",
        };
        let message = match self.denotes(x) {
            Denotes::Unknown => return,
            // An aggregate is no name, even of objects of the formal's class
            // (LRM 8.1, 4.2.2.1).
            Denotes::Aggregate => format!(
                "an aggregate is not a name: the actual for {class} parameter{formal} must be a name of {needed} (LRM 4.2.2.1)"
            ),
            // An actual part of the form of a conversion function or a type
            // conversion whose operand is a variable name, for a variable
            // formal of mode in or inout: its actual designator is that
            // variable name (LRM 6.5.7.1, 4.2.2.1).
            Denotes::Value
                if f.class == ObjClass::Variable
                    && matches!(f.mode, Mode::In | Mode::Inout)
                    && matches!(self.fact(x), Fact::Typed(t) if matches!(t.via, Via::Overload(_) | Via::Conversion))
                    && self.conversion_of_variable(x, f) =>
            {
                return;
            }
            Denotes::Value | Denotes::Other => format!(
                "the actual for {class} parameter{formal} must be a name of {needed} (LRM 4.2.2.1)"
            ),
            Denotes::Object(o) if o.class != f.class => {
                let name = self.root_name(x);
                format!(
                    "{name} is {}: the actual for {class} parameter{formal} must be {needed} (LRM 4.2.2.1)",
                    what(&o)
                )
            }
            Denotes::Object(o) => {
                // The actual of a signal parameter is a static signal name
                // (LRM 4.2.2.3).
                if o.class == ObjClass::Signal
                    && let Some(why) = self.not_static(x)
                {
                    let name = self.root_name(x);
                    self.expr_issue(
                        code::ACTUAL,
                        x,
                        format!(
                            "this name of signal {name} is not static, as {why}: the actual for signal parameter{formal} must be a static signal name (LRM 4.2.2.3)"
                        ),
                    );
                    return;
                }
                if o.implicit_guard() && matches!(f.mode, Mode::Out | Mode::Inout) {
                    let name = self.root_name(x);
                    self.expr_issue(
                        code::GUARD_SOURCE,
                        x,
                        format!("{name} is the implicit signal GUARD of a block, which has no source, so it cannot be the actual for signal parameter{formal} of mode {} (LRM 11.2, 14.7.2)", mode_word(f.mode)),
                    );
                    return;
                }
                // Association with a formal of mode out or inout updates
                // the actual (LRM 6.5.2), which an object of mode in does
                // not allow.
                if matches!(f.mode, Mode::Out | Mode::Inout) && o.mode == Some(Mode::In) {
                    let name = self.root_name(x);
                    self.expr_issue(
                        code::MODE,
                        x,
                        format!(
                            "{name} is {} of mode in: it cannot be the actual for {class} parameter{formal} of mode {}, which updates it (LRM 6.5.2)",
                            what(&o),
                            mode_word(f.mode)
                        ),
                    );
                    return;
                }
                // A signal passed to an out or inout signal parameter from a
                // procedure outside a process (LRM 10.5.2.2).
                if o.class == ObjClass::Signal
                    && matches!(f.mode, Mode::Out | Mode::Inout)
                    && owner.kind == Kind::Procedure
                    && !owner.in_process
                    && o.origin != Origin::Parameter
                    && o.origin != Origin::Implicit
                {
                    let name = self.root_name(x);
                    self.expr_issue(
                        code::DRIVER,
                        x,
                        format!(
                            "{name} is not a parameter: a procedure declared outside a process passes only its signal parameters to an out or inout signal parameter (LRM 10.5.2.2)"
                        ),
                    );
                }
                return;
            }
        };
        self.expr_issue(code::ACTUAL, x, message);
    }

    // Case statements.

    /// The type of a case selector: discrete or a one-dimensional array of
    /// a character type, and for a matching case BIT, STD_ULOGIC or a
    /// one-dimensional array of either (LRM 10.9).
    ///
    /// The expression of a case generate statement follows the rule of a
    /// case statement that is not matching (LRM 11.8).
    pub(super) fn selector_type(&mut self, selector: ExprId, matching: bool, generate: bool) {
        let Some(t) = self.fact_type(selector) else {
            return;
        };
        let Some(class) = self.class(&t) else {
            return;
        };
        if matches!(class, Class::Interface | Class::Incomplete) || self.unknown(&t) {
            return;
        }
        let name = self.ty_name(&t);
        if matching {
            let fits = |d: Option<ty::TypeDef>| matches!(d, Some(d) if matches!(d.lang, Some(Lang::Bit | Lang::StdUlogic)));
            let def = self.def(&t);
            let ok = fits(def.clone())
                || match def {
                    Some(ty::TypeDef {
                        kind:
                            ty::TypeKind::Array {
                                indices, element, ..
                            },
                        ..
                    }) => indices.len() == 1 && fits(self.def(&element.base)),
                    _ => false,
                };
            if !ok {
                self.expr_issue(
                    code::SELECTOR,
                    selector,
                    format!(
                        "the expression of a matching case is of type {name}: it must be BIT, STD_ULOGIC or a one-dimensional array of either (LRM 10.9)"
                    ),
                );
            }
            return;
        }
        let ok = matches!(
            class,
            Class::Enumeration | Class::Integer | Class::UniversalInteger
        ) || self.char_array(&t).is_some();
        if !ok {
            let (what, clause) = if generate {
                ("case generate statement", "11.8")
            } else {
                ("case", "10.9")
            };
            self.expr_issue(
                code::SELECTOR,
                selector,
                format!(
                    "the expression of a {what} is of type {name}: it must be discrete, or a one-dimensional array of elements of a character type (LRM {clause})"
                ),
            );
        }
    }

    /// The selected forms of signal and variable assignments stand for
    /// case statements (LRM 10.5.4, 10.6.4).
    pub(super) fn selected_assignment(&mut self, kind: &StmtKind) {
        let selected = match kind {
            StmtKind::SignalAssign {
                value:
                    Waveforms::Selected {
                        selector, matching, ..
                    },
                ..
            } => Some((*selector, *matching)),
            StmtKind::VariableAssign {
                value:
                    hir::Values::Selected {
                        selector, matching, ..
                    },
                ..
            }
            | StmtKind::Force {
                value:
                    hir::Values::Selected {
                        selector, matching, ..
                    },
                ..
            } => Some((*selector, *matching)),
            _ => None,
        };
        if let Some((s, m)) = selected {
            self.selector_type(s, m, false);
        }
    }

    /// The rules of a whole body, after its statements.
    pub(super) fn body_rules(&mut self, owner: &Owner) {
        self.purity(owner);
        self.reads();
    }

    /// Why a signal name is not a static name (LRM 8.1), if it is
    /// certainly not one. A simple, selected or external name of a signal
    /// is static; an indexed name is static when its prefix is and each
    /// index expression is a static expression; a slice when its prefix is
    /// and its discrete range is static; an attribute name of a signal
    /// ('DELAYED, 'STABLE, 'QUIET, 'TRANSACTION) when its prefix is.
    /// Staticness that needs the static subtypes of constants and type
    /// marks is not judged here.
    pub(super) fn not_static(&mut self, e: ExprId) -> Option<String> {
        let mut e = e;
        loop {
            match self.src.expr(e).clone() {
                Expr::Apply { prefix, args } => {
                    if let Expr::Attribute { .. } = self.src.expr(prefix) {
                        // `s'DELAYED(T)`: the prefix alone decides.
                        e = prefix;
                        continue;
                    }
                    if !matches!(self.fact(e), Fact::Typed(t) if matches!(t.via, Via::Index | Via::Slice))
                    {
                        return None;
                    }
                    for a in &args {
                        if let Actual::Expr(x) = a.actual
                            && let Some(why) = self.not_static_expr(x)
                        {
                            return Some(why);
                        }
                    }
                    e = prefix;
                }
                Expr::Attribute {
                    prefix,
                    designator: Some(n),
                    ..
                } if SIGNAL_ATTRIBUTES.contains(&n.as_str()) => e = prefix,
                Expr::Selected {
                    prefix,
                    suffix: Some(_),
                    ..
                } if matches!(self.res.get(&e), Some(Res::Deferred(Defer::Field))) => e = prefix,
                _ => return None,
            }
        }
    }

    /// Why an expression is certainly not static (LRM 9.4): it has a
    /// primary or operator that is neither locally nor globally static. A
    /// variable, a signal or a file, an object elaborated anew at each
    /// execution (a parameter, a loop parameter or a declaration in a
    /// subprogram body, LRM 14.6), a call of an impure function or of one
    /// declared in a subprogram body, or one of the attributes 'EVENT,
    /// 'ACTIVE, 'LAST_EVENT, 'LAST_ACTIVE, 'LAST_VALUE, 'DRIVING,
    /// 'DRIVING_VALUE, or an attribute that is a signal (LRM 9.4.3). The
    /// prefix of any other attribute is not a primary of the expression.
    fn not_static_expr(&mut self, x: ExprId) -> Option<String> {
        const DYNAMIC_ATTRIBUTES: [&str; 7] = [
            "event",
            "active",
            "last_event",
            "last_active",
            "last_value",
            "driving",
            "driving_value",
        ];
        let mut stack = vec![x];
        while let Some(e) = stack.pop() {
            let expr = self.src.expr(e).clone();
            // A call, by name or operator, of a function that is not
            // globally static.
            if let Fact::Typed(t) = self.fact(e)
                && let Via::Overload(Overload::Decl(f)) = &t.via
            {
                let f = f.clone();
                if let Some(DeclKind::Subprogram {
                    function: true,
                    purity,
                    ..
                }) = kind_of(self.db, &f)
                {
                    if purity == Some(Purity::Impure) {
                        return Some(format!("{} is an impure function", f.name));
                    }
                    if dynamically_elaborated(self.db, &f, None) {
                        return Some(format!(
                            "{} is a function declared in a subprogram body",
                            f.name
                        ));
                    }
                }
            }
            match &expr {
                Expr::Name(_) => {
                    if let Some(why) = self.nonstatic_object(e) {
                        return Some(why);
                    }
                    continue;
                }
                Expr::Selected { prefix, .. } => {
                    match self.res.get(&e) {
                        Some(Res::Deferred(Defer::Field)) => stack.push(*prefix),
                        _ => {
                            if let Some(why) = self.nonstatic_object(e) {
                                return Some(why);
                            }
                        }
                    }
                    continue;
                }
                Expr::Attribute { designator, .. } => {
                    if let Some(n) = designator
                        && (DYNAMIC_ATTRIBUTES.contains(&n.as_str())
                            || SIGNAL_ATTRIBUTES.contains(&n.as_str()))
                    {
                        return Some(format!("'{} is not a static attribute", n));
                    }
                    continue;
                }
                _ => {}
            }
            super::engine::children(&expr, &mut stack);
        }
        None
    }

    /// Why the object a simple or expanded name denotes is not a static
    /// primary (LRM 9.4.3, 14.6).
    fn nonstatic_object(&mut self, e: ExprId) -> Option<String> {
        let Some(Res::Def(Def::Decl(k))) = self.res.get(&e).cloned() else {
            return None;
        };
        let Denotes::Object(o) = decl_denotes(self.db, self.project, &k) else {
            return None;
        };
        if matches!(
            o.class,
            ObjClass::Variable | ObjClass::Signal | ObjClass::File
        ) || matches!(o.origin, Origin::LoopParameter | Origin::Designated)
        {
            return Some(format!("{} is {}", k.name, what(&o)));
        }
        if dynamically_elaborated(self.db, &k, Some(&o)) {
            return Some(format!(
                "{} is {} elaborated at each call of its subprogram",
                k.name,
                what(&o)
            ));
        }
        None
    }

    /// Reading the value of an object whose mode forbids it (LRM 6.5.2): a
    /// signal parameter of mode out, or a port or signal parameter of mode
    /// linkage. A name is read where it is evaluated, where it is the
    /// actual for a formal of mode in or inout, and where it is the prefix
    /// of an attribute in [`READ_ATTRIBUTES`]; not where it is the target of
    /// an assignment, the prefix of another attribute, a name of a
    /// sensitivity list (judged by its own rule), an alias declaration's
    /// name, a formal part, or the actual for a formal of mode out, nor
    /// where the formals of a call are not known.
    fn reads(&mut self) {
        let super::engine::Src::Body(body) = self.src.clone() else {
            return;
        };
        let n = body.exprs.len();
        let mut skip = vec![false; n];
        let mut roots = Vec::new();
        for i in 0..n {
            match self.src.expr(ExprId(i as u32)) {
                Expr::Attribute {
                    prefix, designator, ..
                } if !reads_prefix(designator.as_ref()) => roots.push(*prefix),
                Expr::Apply { args, .. } => {
                    roots.extend(args.iter().filter_map(|a| a.formal));
                }
                _ => {}
            }
        }
        if let Some(hir::Sensitivity::List(list)) = &body.sensitivity {
            roots.extend(list.iter().copied());
        }
        for d in &body.decl_data {
            if let DeclData::Alias { target, .. } = d {
                roots.push(*target);
            }
        }
        for s in &body.stmts {
            match &s.kind {
                StmtKind::SignalAssign { target, .. }
                | StmtKind::Force { target, .. }
                | StmtKind::Release { target, .. }
                | StmtKind::VariableAssign { target, .. } => roots.push(*target),
                StmtKind::Wait { on, .. } => roots.extend(on.iter().copied()),
                StmtKind::Instance { .. } => roots.extend(self.conc_unread(&s.kind)),
                StmtKind::Block {
                    region,
                    port_map: Some(map),
                    ..
                } => {
                    let unit = match self.arena {
                        Arena::Body(b) => Arena::Unit(b.unit()),
                        a => a,
                    };
                    roots.extend(self.conc_unread_block(unit, *region, map));
                }
                StmtKind::Call(e) | StmtKind::InstanceOrCall(e) => {
                    let (unread, updated) = self.unread_actuals(*e);
                    roots.extend(unread);
                    for x in updated {
                        self.linkage_update(x);
                    }
                }
                _ => {}
            }
        }
        for r in roots {
            self.mark_name(r, &mut skip);
        }
        let mut seen: Vec<DeclKey> = Vec::new();
        for (i, &skipped) in skip.iter().enumerate() {
            let e = ExprId(i as u32);
            if skipped || matches!(self.fact(e), Fact::Error) {
                continue;
            }
            if !matches!(self.src.expr(e), Expr::Name(_) | Expr::Selected { .. }) {
                continue;
            }
            let Some(Res::Def(Def::Decl(k))) = self.res.get(&e).cloned() else {
                continue;
            };
            let Denotes::Object(o) = decl_denotes(self.db, self.project, &k) else {
                continue;
            };
            if o.class != ObjClass::Signal || seen.contains(&k) {
                continue;
            }
            let why = match o.mode {
                Some(Mode::Linkage) => {
                    "which can be read only as the actual for a formal of mode linkage"
                }
                Some(Mode::Out) if o.origin == Origin::Parameter => "which cannot be read",
                _ => continue,
            };
            let name = self.root_name(e);
            seen.push(k);
            self.expr_issue(
                code::READ,
                e,
                format!(
                    "{name} is {} of mode {}, {why} (LRM 6.5.2)",
                    what(&o),
                    mode_word(o.mode.unwrap_or(Mode::In))
                ),
            );
        }
    }

    /// The actuals of a procedure call that are not read, and those of
    /// them that are updated. Association with a formal of mode in or inout
    /// reads the actual, with one of mode out or inout updates it (LRM
    /// 6.5.2): an actual for a formal of mode out is updated and not read.
    /// When the formals are not known, no actual is taken as read.
    fn unread_actuals(&mut self, e: ExprId) -> (Vec<ExprId>, Vec<ExprId>) {
        let args = match self.src.expr(e) {
            Expr::Apply { args, .. } => args.clone(),
            _ => return (Vec::new(), Vec::new()),
        };
        let all = || {
            args.iter()
                .filter_map(|a| match a.actual {
                    Actual::Expr(x) => Some(x),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let k = match self.fact(e) {
            Fact::Typed(t) => match &t.via {
                Via::Overload(Overload::Decl(k)) => k.clone(),
                _ => return (all(), Vec::new()),
            },
            _ => return (all(), Vec::new()),
        };
        let formals = self.formals(&k);
        let mut read = Vec::new();
        let mut out = Vec::new();
        for (a, f) in self.associate_formals(&formals, &args) {
            let Actual::Expr(x) = a.actual else { continue };
            match formals[f].mode {
                Mode::Out => out.push(x),
                _ => read.push(x),
            }
        }
        let unread = all().into_iter().filter(|x| !read.contains(x)).collect();
        (unread, out)
    }

    /// Whether `x` is a type conversion, or a call of a function declared
    /// with one parameter, whose one positional operand is a name of a
    /// variable (LRM 6.5.7.1). An operand typing does not know counts as
    /// one. For a formal of mode inout, a conversion whose operand is not
    /// of the type of the formal is reported: the type of the formal must
    /// be that of the actual, the variable (LRM 6.5.7.1).
    fn conversion_of_variable(&mut self, x: ExprId, f: &Formal) -> bool {
        let Expr::Apply { args, .. } = self.src.expr(x).clone() else {
            return false;
        };
        let [a] = args.as_slice() else {
            return false;
        };
        let Actual::Expr(operand) = a.actual else {
            return false;
        };
        if a.formal.is_some() {
            return false;
        }
        if let Fact::Typed(t) = self.fact(x)
            && let Via::Overload(Overload::Decl(k)) = &t.via
        {
            let k = k.clone();
            if self.formals(&k).len() != 1 {
                return false;
            }
        }
        match self.denotes(operand) {
            Denotes::Object(o) if o.class == ObjClass::Variable => {}
            Denotes::Unknown => return true,
            _ => return false,
        }
        if f.mode == Mode::Inout
            && let (Some(formal), Some(actual)) = (self.fact_type(x), self.fact_type(operand))
            && formal != actual
            && !self.unknown(&formal)
            && !self.unknown(&actual)
        {
            let name = self.root_name(operand);
            let param = f
                .name
                .as_ref()
                .map_or_else(String::new, |n| format!(" {n}"));
            let message = format!(
                "{name} is of type {}, not {}: a formal of mode inout, such as variable parameter{param}, must be of the type of its actual (LRM 6.5.7.1)",
                self.ty_name(&actual),
                self.ty_name(&formal)
            );
            self.expr_issue(code::ACTUAL, x, message);
        }
        true
    }

    /// An object of mode linkage updated by association with a formal of
    /// mode out: it may be updated only as the actual for a formal of mode
    /// linkage (LRM 6.5.2), which no subprogram parameter is (LRM 4.2.2.1).
    fn linkage_update(&mut self, x: ExprId) {
        if matches!(self.fact(x), Fact::Error) {
            return;
        }
        if let Denotes::Object(o) = self.denotes(x)
            && o.mode == Some(Mode::Linkage)
        {
            let name = self.root_name(x);
            self.expr_issue(
                code::MODE,
                x,
                format!(
                    "{name} is {} of mode linkage, which can be updated only as the actual for a formal of mode linkage (LRM 6.5.2)",
                    what(&o)
                ),
            );
        }
    }

    /// Marks a name and the prefixes it names an object through, but not
    /// its index expressions; every name of an aggregate target.
    fn mark_name(&self, e: ExprId, skip: &mut [bool]) {
        let mut stack = vec![e];
        while let Some(mut e) = stack.pop() {
            loop {
                if let Some(slot) = skip.get_mut(e.0 as usize) {
                    *slot = true;
                }
                match self.src.expr(e) {
                    Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. } => e = *prefix,
                    Expr::Paren(x) => e = *x,
                    Expr::Aggregate(list) => {
                        stack.extend(list.iter().map(|el| el.value));
                        break;
                    }
                    _ => break,
                }
            }
        }
    }

    // Pure functions.

    /// A pure function references no signal, variable or file declared
    /// outside it, and calls no impure function (LRM 4.3). Each object is
    /// reported once, at its first reference; the procedures it calls are
    /// judged from their summaries (see [`super::effects`]). The prefix of
    /// an attribute in [`READ_ATTRIBUTES`] is a reference: the attribute
    /// reads it (LRM 6.5.2), and the rule holds for the explicit ancestor
    /// of an implicit signal (LRM 4.3). The prefix of another attribute,
    /// such as `s'LENGTH`, is not taken as a reference to the object: such
    /// an attribute's value is that of the object's subtype.
    fn purity(&mut self, owner: &Owner) {
        if !owner.pure {
            return;
        }
        let n = self.src.len();
        let mut attribute_prefix = vec![false; n];
        for i in 0..n {
            if let Expr::Attribute {
                prefix, designator, ..
            } = self.src.expr(ExprId(i as u32))
                && !reads_prefix(designator.as_ref())
            {
                // Every name along the prefix: an expanded name resolves at
                // its last selected name, a simple name at itself.
                let mut p = *prefix;
                while let Some(slot) = attribute_prefix.get_mut(p.0 as usize)
                    && !*slot
                {
                    *slot = true;
                    match self.src.expr(p) {
                        Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. } => p = *prefix,
                        _ => break,
                    }
                }
            }
        }
        let mut seen: Vec<DeclKey> = Vec::new();
        for (i, &skip) in attribute_prefix.iter().enumerate() {
            let e = ExprId(i as u32);
            if skip {
                continue;
            }
            let name = match self.src.expr(e) {
                Expr::Name(n) => n.clone(),
                Expr::Selected {
                    suffix: Some(n), ..
                } => n.clone(),
                _ => continue,
            };
            // An impure function called.
            if let Fact::Typed(t) = self.fact(e)
                && let Via::Overload(Overload::Decl(k)) = &t.via
            {
                let k = k.clone();
                if let Some(DeclKind::Subprogram {
                    function: true,
                    purity: Some(Purity::Impure),
                    ..
                }) = kind_of(self.db, &k)
                {
                    // A method of an object declared outside: the
                    // reference to the object is the error reported.
                    if self.prot_outside(e, owner) {
                        continue;
                    }
                    if !seen.contains(&k) {
                        seen.push(k);
                        self.expr_issue(
                            code::PURITY,
                            e,
                            format!(
                                "a pure function cannot call the impure function {name} (LRM 4.3)"
                            ),
                        );
                    }
                    continue;
                }
            }
            let Some(Res::Def(Def::Decl(k))) = self.res.get(&e).cloned() else {
                continue;
            };
            let Denotes::Object(o) = decl_denotes(self.db, self.project, &k) else {
                continue;
            };
            if o.class == ObjClass::Constant || o.origin == Origin::Designated {
                continue;
            }
            if seen.contains(&k) {
                continue;
            }
            // No explicitly declared file, wherever it is declared; a file
            // parameter is an interface object.
            if o.class == ObjClass::File && o.origin == Origin::Declared {
                seen.push(k);
                self.expr_issue(
                    code::PURITY,
                    e,
                    format!(
                        "{name} is a file: a pure function cannot reference an explicitly declared file object (LRM 4.3)"
                    ),
                );
                continue;
            }
            if k.arena == self.arena || owner.params.contains(&k) {
                continue;
            }
            seen.push(k);
            self.expr_issue(
                code::PURITY,
                e,
                format!(
                    "{name} is {} declared outside this pure function, which cannot reference it (LRM 4.3)",
                    what(&o)
                ),
            );
        }
    }
}

/// Whether a region lies within a protected type body.
fn in_protected_body(tree: &ItemTree, region: RegionId) -> bool {
    let mut r = Some(region);
    for _ in 0..256 {
        let Some(id) = r else { return false };
        let region = tree.region(id);
        if let RegionOwner::Decl(d) = region.owner
            && matches!(
                tree.decl(d).kind,
                DeclKind::Type(HirTypeKind::ProtectedBody)
            )
        {
            return true;
        }
        r = region.parent;
    }
    false
}

/// Whether a waveform has a null waveform element.
fn has_null(src: &super::engine::Src, w: &Waveforms) -> bool {
    let one = |w: &Waveform| match w {
        Waveform::Elements(list) => list
            .iter()
            .any(|(v, _)| matches!(src.expr(*v), Expr::Literal(hir::Literal::Null))),
        Waveform::Unaffected => false,
    };
    match w {
        Waveforms::Simple(x) => one(x),
        Waveforms::Conditional(list) => list.iter().any(|(x, _)| one(x)),
        Waveforms::Selected { alternatives, .. } => alternatives.iter().any(|(x, _)| one(x)),
    }
}

/// The declarations of an arena: a unit's item tree, or a body's local
/// declarations.
pub(super) enum Tree {
    Unit(std::sync::Arc<ItemTree>),
    Body(std::sync::Arc<Body>),
}

impl std::ops::Deref for Tree {
    type Target = ItemTree;
    fn deref(&self) -> &ItemTree {
        match self {
            Self::Unit(t) => t,
            Self::Body(b) => &b.locals,
        }
    }
}

pub(super) fn arena_tree(db: &dyn Db, arena: Arena) -> Tree {
    match arena {
        Arena::Unit(u) => Tree::Unit(hir::item_tree(db, u)),
        Arena::Body(b) => Tree::Body(hir::body(db, b)),
    }
}
