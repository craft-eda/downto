//! Subprograms, one for each call shape (LRM 4.2, 4.3, 14.6). A call takes
//! the number of its callee at once, and the body of the callee waits until
//! the place that declares it has no statement left to lower: neither a chain
//! of calls nor recursion reaches the native stack.
use super::actual::Named;
use super::*;
use crate::eval::value::{ArrayVal, Bounds as Dims};
use crate::hir::{BodyId, Expr as HirExpr, ExprId as Hir, SubprogramForm};
use crate::infer::Via;
use crate::ty::{Overload, Subst};
use std::collections::VecDeque;

/// The callees that the bodies of callees can have of one declaration, each
/// with the subtypes and values of its call: calls beyond them share the one
/// that takes nothing from the call. A function that calls itself with other
/// values each time has no end otherwise.
const SHAPES: u32 = 256;

const NO_VALUE: &str = "has no value for a call of this shape";

pub(super) const ELSEWHERE: &str =
    "is declared around an instance of the design entity, which is not followed";

/// What the generics of the unit denote in an elaboration of the design
/// entity around it. An entity that instantiates itself declares it too, and
/// has another one of its own.
#[derive(Default)]
pub(super) struct Outside {
    subprograms: FastSet<DeclKey>,
    packages: FastSet<Container>,
}

/// What a callee is lowered for: a declaration in one of the places that
/// elaborate it, with what it takes from the call (DS-10).
#[derive(PartialEq, Eq, Hash)]
struct Shape {
    key: DeclKey,
    within: Option<Scope>,
    /// The subtypes of the parameters whose declarations leave an index range
    /// open, as far as the arguments give them.
    subs: Vec<(u32, Sub)>,
    /// The values of the arguments that shape the body.
    values: Vec<(u32, eval::Value)>,
}

/// A subprogram as every call of it finds it.
struct Callable {
    key: DeclKey,
    span: DeclKey,
    source: Origin,
    /// The package instance it is seen through.
    site: Option<Arc<Instance>>,
    /// The entry of `Build::contexts` for the place that declares it.
    level: usize,
    within: Option<Scope>,
    formals: Vec<Parameter>,
    /// Whether the value of each parameter shapes the body.
    shaping: Rc<[bool]>,
}

enum Origin {
    Body(BodyId),
    Foreign(Arc<str>),
    Missing,
}

/// A parameter as the body declares it.
struct Parameter {
    key: DeclKey,
    class: ParameterClass,
    mode: Option<Mode>,
    /// The subtype indication and what it is evaluated to.
    written: Hir,
    sub: Result<Sub, Stop>,
}

/// A callee whose body is not lowered yet.
struct Due {
    id: SubprogramId,
    callable: Rc<Callable>,
    shape: Rc<Shape>,
}

/// A block, process or callee that is being lowered.
pub(super) struct Context<'a> {
    scope: Scope,
    region: RegionId,
    /// The body of a process or callee.
    arena: Option<Arena>,
    queue: VecDeque<Due>,
    /// Whether what it declares can be read by the bodies of its subprograms.
    kept: bool,
    /// The package instance that has the body.
    through: Option<(Arc<Instance>, Rc<Subst<'a>>)>,
    outer: Option<Outer>,
}

/// The state around the body of a callee.
struct Outer {
    replay: elab::Outer,
    body: BodyId,
    marks: Marks,
}

/// What a return statement gives (LRM 10.13).
#[derive(Default)]
pub(super) enum Returns {
    /// It is in no subprogram.
    #[default]
    Wrong,
    Nothing,
    Value(Known<TypeId>, Option<Sub>),
}

/// The callees of a unit.
#[derive(Default)]
pub(super) struct Callees {
    pub list: Vec<Subprogram>,
    table: FastMap<Rc<Shape>, SubprogramId>,
    shapes: Vec<Rc<Shape>>,
    /// How many there are of each declaration.
    count: FastMap<(DeclKey, Option<Scope>), u32>,
    found: FastMap<(DeclKey, Option<Scope>), Rc<Callable>>,
    /// The expressions of each body.
    exprs: Vec<std::ops::Range<usize>>,
    /// The statements of each body.
    stmts: Vec<std::ops::Range<usize>>,
    /// The value of each parameter of a composite type that has one.
    values: FastMap<ObjectId, Value>,
    /// The attributes FOREIGN by the region that specifies them.
    foreign: FastMap<Arena, Rc<Specs>>,
    pub returns: Returns,
}

/// The specifications of an attribute FOREIGN in a region.
type Specs = FastMap<Arc<[RegionSeg]>, Vec<DeclId>>;

/// Where a subprogram is declared, seen from what is being lowered.
enum Declared {
    Library,
    At(usize),
    /// In another design entity, or in a body that is not being lowered.
    Elsewhere,
}

impl<'a> Build<'a> {
    /// Begin with a block or process: `arena` is the body of a process.
    pub(super) fn begin(&mut self, scope: Scope, arena: Option<Arena>) {
        self.contexts.push(Context {
            scope,
            region: self.region,
            arena,
            queue: VecDeque::new(),
            kept: arena.is_none(),
            through: None,
            outer: None,
        });
    }

    /// Lower the bodies that wait for the block or process begun last, and
    /// end with it.
    pub(super) fn end(&mut self) -> R<()> {
        let floor = self.contexts.len();
        let region = self.region;
        loop {
            let Some(top) = self.contexts.last_mut() else {
                return broken("a subprogram is declared nowhere");
            };
            if let Some(due) = top.queue.pop_front() {
                self.region = top.region;
                let arena = top
                    .arena
                    .filter(|_| !std::mem::replace(&mut top.kept, true));
                if let Some(arena) = arena {
                    self.replay()?.keep(arena);
                }
                self.enter_body(due)?;
            } else if self.contexts.len() > floor {
                self.leave_body()?;
            } else {
                self.contexts.pop();
                self.region = region;
                return Ok(());
            }
        }
    }

    /// Whether the body of a callee is being lowered.
    pub(super) fn is_inside(&self) -> bool {
        matches!(self.body, BodyId::Subprogram(..))
    }

    /// The package instance the declarations of the body `arena` belong to,
    /// which it names as its uninstantiated package does.
    pub(super) fn through(&self, arena: Arena) -> Option<&(Arc<Instance>, Rc<Subst<'a>>)> {
        if !matches!(arena, Arena::Body(_)) {
            return None;
        }
        let of = self
            .contexts
            .iter()
            .rev()
            .find(|c| c.arena == Some(arena))?;
        of.through.as_ref()
    }

    pub(super) fn instance_of(&self, arena: Arena) -> Option<&Arc<Instance>> {
        self.through(arena).map(|t| &t.0)
    }

    /// What the declarations of the uninstantiated package are in the
    /// instance `site`.
    fn subst(&self, site: &Container) -> Option<Rc<Subst<'a>>> {
        if let Some(s) = self.substs.borrow().get(site) {
            return s.clone();
        }
        let s = Subst::of_instance(self.db, self.project, site).map(Rc::new);
        self.substs.borrow_mut().insert(site.clone(), s.clone());
        s
    }

    /// What typing says of the declaration `k`, as the instance has it that
    /// the body around `k` is of.
    pub(super) fn decl_type(&self, k: &DeclKey) -> DeclTy {
        // Typing sees no declaration of a package body through an instance.
        let s = match &k.instance {
            Some(i) if self.in_body(k, i.depth as usize) => self.subst(&i.container),
            Some(_) => None,
            None => self.through(k.arena).map(|t| t.1.clone()),
        };
        match s {
            Some(s) => {
                let mut t = ty::decl_type(self.db, self.project, &k.uninstantiated());
                s.decl_ty(&mut t);
                t
            }
            None => ty::decl_type(self.db, self.project, k),
        }
    }

    fn declared_at(&self, k: &DeclKey) -> Declared {
        let mut outer = k;
        while let Some(i) = &outer.instance {
            match &i.container {
                Container::Decl(c) => outer = c,
                Container::Unit(_) => return Declared::Library,
            }
        }
        if let Arena::Body(b @ (BodyId::Process(..) | BodyId::Subprogram(..))) = outer.arena {
            let arena = Some(Arena::Body(b));
            let at = self.contexts.iter().rposition(|c| c.arena == arena);
            return at.map_or(Declared::Elsewhere, Declared::At);
        }
        if eval::library_key(self.db, outer) {
            return Declared::Library;
        }
        let unit = outer.arena.unit();
        if unit != self.arch && Some(unit) != self.entity {
            return Declared::Elsewhere;
        }
        let blocks = outer.region.iter();
        let depth = blocks.filter(|s| matches!(s, RegionSeg::Ast(_))).count();
        match self.contexts.get(depth) {
            Some(Context { arena: None, .. }) => Declared::At(depth),
            _ => Declared::Elsewhere,
        }
    }

    /// The callee of a call of the subprogram `k` with the arguments
    /// `operands`, those of the parameters that `given` has.
    pub(super) fn declared_callee(
        &mut self,
        k: &DeclKey,
        given: &[bool],
        operands: &[Named],
        span: SpanId,
    ) -> R<Callee> {
        let callable = match self.callable(k)? {
            Ok(c) => c,
            Err(why) => return Ok(self.not_lowered(k, why, span)),
        };
        let of = (callable.key.clone(), callable.within);
        let count = self.subprograms.count.get(&of).copied().unwrap_or(0);
        let mut shape = Shape {
            key: callable.key.clone(),
            within: callable.within,
            subs: Vec::new(),
            values: Vec::new(),
        };
        // A call that is never executed gives no subtypes and values that
        // the body could rely on.
        if !(self.is_inside() && (self.dead > 0 || count >= SHAPES)) {
            let mut list = operands.iter();
            let arguments = given.iter().map(|g| g.then(|| list.next()).flatten());
            for ((i, p), n) in (0..).zip(&callable.formals).zip(arguments) {
                let (Ok(sub), Some(n)) = (&p.sub, n) else {
                    continue;
                };
                let sub = match n.ty {
                    Known::Known(t) if !closed(sub) => {
                        let filled = self.filled(sub, t);
                        if filled != *sub {
                            shape.subs.push((i, filled.clone()));
                        }
                        filled
                    }
                    _ => sub.clone(),
                };
                if p.class == ParameterClass::Constant
                    && callable.shaping.get(i as usize) == Some(&true)
                    && let Some(v) = self.argument_value(n.expr)
                    && let Some(v) = evaluated(v, &sub)
                {
                    shape.values.push((i, v));
                }
            }
        }
        if let Some(&id) = self.subprograms.table.get(&shape) {
            return Ok(Callee::Subprogram(id));
        }
        let shape = Rc::new(shape);
        let declaration = self.declaration(&callable.key)?;
        let span = self.span(&callable.span);
        let id = SubprogramId(self.subprograms.list.len() as u32);
        let s = &mut self.subprograms;
        s.list.push(Subprogram {
            declaration,
            within: callable.within,
            kind: SubprogramKind::Procedure,
            parameters: Vec::new(),
            locals: Vec::new(),
            body: Body::Statements(Vec::new()),
            span,
        });
        s.table.insert(shape.clone(), id);
        s.shapes.push(shape.clone());
        s.exprs.push(0..0);
        s.stmts.push(0..0);
        s.count.insert(of, count + 1);
        self.log.push(Logged::Subprogram(callable.level));
        self.contexts[callable.level].queue.push_back(Due {
            id,
            callable,
            shape,
        });
        Ok(Callee::Subprogram(id))
    }

    /// The callee of a call of the subprogram `k`, which is not lowered: one
    /// reason for each subprogram.
    pub(super) fn not_lowered(&mut self, k: &DeclKey, why: &'static str, span: SpanId) -> Callee {
        if let Some(&u) = self.callees.get(k) {
            return Callee::Unknown(u);
        }
        let gap = Gap::Unsupported(why);
        let u = self.unknown(gap, format!("subprogram {}", k.name), span);
        self.callees.insert(k.clone(), u);
        self.log.push(Logged::Callee(k.clone()));
        Callee::Unknown(u)
    }

    /// Note what the generics of the unit denote that the unit would take for
    /// what it declares itself.
    pub(super) fn note_outside(&mut self) {
        let own = |mut k: &DeclKey| {
            while let Some(i) = &k.instance {
                match &i.container {
                    Container::Decl(c) => k = c,
                    Container::Unit(_) => return false,
                }
            }
            let unit = k.arena.unit();
            unit == self.arch || Some(unit) == self.entity
        };
        let scoped = self.scope.iter().flat_map(|s| s.subprograms());
        let subprograms = self.denotes.values().chain(scoped);
        self.outside = Outside {
            subprograms: subprograms
                .filter_map(|s| match s {
                    SubActual::Declared(k) if own(k) => Some(k.clone()),
                    _ => None,
                })
                .collect(),
            packages: (self.packages.values())
                .filter(|c| matches!(c, Container::Decl(k) if own(k)))
                .cloned()
                .collect(),
        };
    }

    /// Whether `o` is the subprogram `callee` of another elaboration of the
    /// design entity, through a generic.
    pub(super) fn is_outside(&self, o: &Overload, callee: Option<&SubActual>) -> bool {
        match (o, callee) {
            (Overload::Decl(k), Some(SubActual::Declared(c))) => {
                k != c && self.outside.subprograms.contains(c)
            }
            _ => false,
        }
    }

    /// Take out the callee that came last, which waits at `level`.
    pub(super) fn forget_callee(&mut self, level: usize) {
        if let Some(c) = self.contexts.get_mut(level) {
            c.queue.pop_back();
        }
        let s = &mut self.subprograms;
        s.list.pop();
        s.exprs.pop();
        s.stmts.pop();
        if let Some(shape) = s.shapes.pop() {
            s.table.remove(&shape);
            if let Some(n) = s.count.get_mut(&(shape.key.clone(), shape.within)) {
                *n -= 1;
            }
        }
    }

    /// The value of an argument, if it has one.
    fn argument_value(&self, x: ExprId) -> Option<&Value> {
        match &self.exprs[x.index()].kind {
            ExprKind::Value(v) => Some(v),
            ExprKind::Object(o) => match (&self.objects[o.index()], self.subprograms.values.get(o))
            {
                (_, Some(v)) => Some(v),
                (
                    Object {
                        kind: ObjectKind::Constant,
                        init: Some(Init::Value(Known::Known(v))),
                        ..
                    },
                    None,
                ) => Some(v),
                _ => None,
            },
            ExprKind::Global(g) => match &self.globals[g.index()] {
                Global {
                    kind: ObjectKind::Constant,
                    init: Some(Init::Value(Known::Known(v))),
                    ..
                } => Some(v),
                _ => None,
            },
            _ => None,
        }
    }

    /// The subtype `s` with the index ranges it leaves open as `t` has them.
    fn filled(&self, s: &Sub, t: TypeId) -> Sub {
        match (s, &self.types[t.index()].kind) {
            (Sub::Array(a), TypeKind::Array { indexes, element }) => {
                let given = || {
                    let one = |i: &Index| match i.range {
                        IndexRange::Static(r) => Some(dims(&r)),
                        _ => None,
                    };
                    indexes.iter().map(one).collect::<Option<Vec<_>>>()
                };
                Sub::Array(Arc::new(ArraySub {
                    bounds: a.bounds.clone().or_else(given),
                    element: self.filled(&a.element, *element),
                    ..(**a).clone()
                }))
            }
            (Sub::Record(r), TypeKind::Record { fields }) => {
                let both = r.fields.iter().zip(fields);
                Sub::Record(Arc::new(eval::subtype::RecordSub {
                    fields: both
                        .map(|((n, s), f)| (n.clone(), self.filled(s, f.ty)))
                        .collect(),
                    ..(**r).clone()
                }))
            }
            _ => s.clone(),
        }
    }

    /// The subprogram `k`, or why no call of it is lowered.
    fn callable(&mut self, k: &DeclKey) -> R<Result<Rc<Callable>, &'static str>> {
        let Some(k) = self.canonical(k) else {
            return Ok(Err(ELSEWHERE));
        };
        let (level, within) = match self.declared_at(&k) {
            Declared::Library => (0, None),
            Declared::At(i) => (i, Some(self.contexts[i].scope)),
            Declared::Elsewhere => {
                return Ok(Err(ELSEWHERE));
            }
        };
        let of = (k, within);
        if let Some(c) = self.subprograms.found.get(&of) {
            return Ok(Ok(c.clone()));
        }
        let k = &of.0;
        let own = k.uninstantiated();
        match ty::decl_kind(self.db, &own) {
            Some(DeclKind::Subprogram {
                form: SubprogramForm::Instance,
                ..
            }) => {
                return Ok(Err(
                    "is an instance of a generic subprogram, which is not lowered",
                ));
            }
            Some(DeclKind::Subprogram { generic: false, .. }) => {}
            _ => return Ok(Err("is a generic subprogram, which is not lowered")),
        }
        if crate::ir::in_protected(self.db, &own) {
            return Ok(Err("is a method of a protected type, which is not lowered"));
        }
        if eval::in_uninstantiated(self.db, self.project, k) {
            return Ok(Err("is of an uninstantiated package, which is not lowered"));
        }
        let source = match self.foreign(k)? {
            Some(v) => Origin::Foreign(v),
            None => match crate::ir::subprogram_body_query(self.db, self.project, own.clone()) {
                Some(b) => Origin::Body(b),
                None => Origin::Missing,
            },
        };
        let (keys, shaping, span) = match &source {
            Origin::Body(b) => (
                self.parameter_keys(*b)?,
                self.shaping(*b)?,
                self.specification(*b)?,
            ),
            _ => {
                let source = self.source(own.arena);
                let list = source.table.find(&own).map(|d| {
                    let list = (source.tree()).interface_decls(d, hir::ListKind::Parameter);
                    list.into_iter()
                        .filter_map(|p| source.table.key(p).cloned())
                        .collect()
                });
                (list.unwrap_or_default(), Rc::from([]), own.clone())
            }
        };
        let seen = |key: DeclKey| DeclKey {
            instance: k.instance.clone(),
            ..key
        };
        let mut formals = Vec::with_capacity(keys.len());
        for key in keys {
            let source = self.source(key.arena);
            let Some(d) = source.table.find(&key) else {
                return broken(format!("parameter {} is not declared", key.name));
            };
            let (
                DeclKind::InterfaceObject { class, mode, .. },
                Some(
                    DeclData::Object {
                        subtype: written, ..
                    }
                    | DeclData::File {
                        subtype: written, ..
                    },
                ),
            ) = (&source.tree().decl(d).kind, source.data().get(d.0 as usize))
            else {
                return broken(format!("{} is no parameter", key.name));
            };
            let class = match class {
                hir::ObjectClass::Constant => ParameterClass::Constant,
                hir::ObjectClass::Signal => ParameterClass::Signal,
                hir::ObjectClass::Variable => ParameterClass::Variable,
                hir::ObjectClass::File => ParameterClass::File,
            };
            let key = seen(key);
            let written = *written;
            let sub = self.evaluate(&key, |ev| ev.indication(written))?;
            formals.push(Parameter {
                key,
                class,
                mode: (class != ParameterClass::File).then(|| (*mode).into()),
                written,
                sub: sub.unwrap_or(Err(Stop::NotStatic(Why::Instance))),
            });
        }
        let c = Rc::new(Callable {
            key: k.clone(),
            span: seen(span),
            source,
            site: k.instance.clone(),
            level,
            within,
            formals,
            shaping,
        });
        self.subprograms.found.insert(of, c.clone());
        Ok(Ok(c))
    }

    /// The one key of the subprogram `k`: its first declaration, as the
    /// package instance has it that a generic package denotes. None for one
    /// of another elaboration of the design entity.
    fn canonical(&mut self, k: &DeclKey) -> Option<DeclKey> {
        let mut k = k.clone();
        if let Some(i) = &k.instance
            && let Container::Decl(c) = &i.container
            && let Some(site) = self.packages.get(c)
        {
            if self.outside.packages.contains(site) {
                return None;
            }
            k.instance = Some(Arc::new(Instance::new(site.clone(), i.depth)));
        }
        let table = table(self.db, k.arena);
        let own = k.uninstantiated();
        // The specification of a body that completes a declaration has the
        // number after that one.
        if table.find(&own).is_some() {
            let first = self.declared_first(&own);
            k = DeclKey {
                instance: k.instance,
                ..first
            };
        }
        Some(k)
    }

    /// The declaration of the body `b` in the arena around it.
    pub(super) fn specification(&mut self, b: BodyId) -> R<DeclKey> {
        let scope = hir::body_scope(self.db, b);
        let arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let key = (scope.decl).and_then(|d| table(self.db, arena).key(d).cloned());
        match key {
            Some(k) => Ok(k),
            None => broken("a subprogram body has no name"),
        }
    }

    /// The value of the attribute FOREIGN of the subprogram `k`, which the
    /// declarative part specifies that declares it (LRM 7.2, 20.1).
    fn foreign(&mut self, k: &DeclKey) -> R<Option<Arc<str>>> {
        let own = k.uninstantiated();
        let source = self.source(own.arena);
        let specs = match self.subprograms.foreign.get(&own.arena) {
            Some(s) => s.clone(),
            None => {
                let mut specs = Specs::default();
                for (i, d) in source.tree().decls.iter().enumerate() {
                    let d_id = DeclId(i as u32);
                    if let (DeclKind::AttributeSpec { .. }, Some(k)) =
                        (&d.kind, source.table.key(d_id))
                        && k.name.as_str() == "foreign"
                    {
                        specs.entry(k.region.clone()).or_default().push(d_id);
                    }
                }
                let specs = Rc::new(specs);
                self.subprograms.foreign.insert(own.arena, specs.clone());
                specs
            }
        };
        for &d in specs.get(&own.region).into_iter().flatten() {
            let decl = source.tree().decl(d);
            let (
                DeclKind::AttributeSpec {
                    class: Some(class),
                    entities,
                    ..
                },
                Some(DeclData::AttributeSpec { signatures, value }),
            ) = (&decl.kind, source.data().get(d.0 as usize))
            else {
                continue;
            };
            let Some(DeclKind::Subprogram { function, .. }) = ty::decl_kind(self.db, &own) else {
                continue;
            };
            let of_class = match class {
                hir::EntityClass::Function => function,
                hir::EntityClass::Procedure => !function,
                _ => false,
            };
            if !of_class || !self.is_standard_foreign(own.arena, source.tree().region_of_decl(d)) {
                continue;
            }
            let named = match entities {
                hir::Entities::All | hir::Entities::Others => true,
                hir::Entities::List(list) => {
                    let mut named = false;
                    for (i, (name, _)) in list.iter().enumerate() {
                        named |= name.as_ref() == Some(&own.name)
                            && match signatures.get(i) {
                                Some(Some(s)) => self.has_signature(&own, s)?,
                                _ => true,
                            };
                    }
                    named
                }
            };
            if !named {
                continue;
            }
            let value = *value;
            let v = self.evaluate(k, |ev| ev.expr_in(value, None))?;
            let text = match v {
                Some(Ok(v)) => v.array().map(|a| {
                    let one = |v: eval::Value| v.int().and_then(|i| u8::try_from(i).ok());
                    let text: String = a.data.iter().filter_map(one).map(char::from).collect();
                    Arc::from(text)
                }),
                _ => None,
            };
            // A value that is not known is that of an error.
            return Ok(Some(text.unwrap_or_else(|| Arc::from(""))));
        }
        Ok(None)
    }

    /// Whether FOREIGN names the attribute of package STANDARD there.
    fn is_standard_foreign(&self, arena: Arena, region: hir::RegionId) -> bool {
        let scope = resolve::ScopeId { arena, region };
        let name = Name::new("foreign");
        let seen =
            resolve::resolve_name_query(self.db, self.project, scope, resolve::Pos::END, name);
        seen.candidates().iter().any(
            |d| matches!(d, resolve::Def::Decl(k) if self.library_of(k) == Some("std.standard")),
        )
    }

    /// Whether the subprogram `k` has the parameter and result types of the
    /// signature `s` (LRM 4.5.3).
    fn has_signature(&mut self, k: &DeclKey, s: &hir::Signature) -> R<bool> {
        let DeclTy::Subprogram(p) = self.decl_type(k) else {
            return Ok(false);
        };
        let own = p.signature();
        let (db, project) = (self.db, self.project);
        let written: Vec<Hir> = s.params.iter().chain(&s.result).copied().collect();
        let types = self.evaluate(k, |ev| {
            let base = |x: &Hir| match ty::decl_type(db, project, &ev.seen_decl(*x)?) {
                DeclTy::Type(t) => Some(t.ty),
                DeclTy::Subtype(s) | DeclTy::Alias(AliasTy::Type { subtype: s, .. }) => {
                    Some(s.base)
                }
                _ => None,
            };
            written.iter().map(base).collect::<Option<Vec<Ty>>>()
        })?;
        let expected: Vec<Ty> = own.params.into_iter().chain(own.result).collect();
        Ok(types.flatten() == Some(expected))
    }

    /// Lower the parameters, declarations and statements of a callee
    /// (LRM 14.6). It stays open for the subprograms it declares.
    fn enter_body(&mut self, due: Due) -> R<()> {
        self.db.note_steps("design subprogram", 1);
        let Due {
            id,
            callable: c,
            shape,
        } = due;
        let own = c.key.uninstantiated();
        self.label = self.subprograms.list[id.index()].span;
        self.named_statement = None;
        self.statement = None;
        self.around = None;
        let source = self.source(own.arena);
        let kind = source.table.find(&own).map(|d| &source.tree().decl(d).kind);
        let Some(&DeclKind::Subprogram {
            function, purity, ..
        }) = kind
        else {
            return broken(format!("{} is no subprogram", own.name));
        };
        let of_level = &self.contexts[self.contexts.len() - 1];
        let through = match (&c.site, &of_level.through) {
            (Some(i), _) => self.subst(&i.container).map(|s| (i.clone(), s)),
            (None, t) => t.clone(),
        };
        let first_expr = self.exprs.len();
        let first_stmt = self.stmts.len();
        // The types a body names can depend on the call.
        let marks = std::mem::take(&mut self.own_marks);
        let arena = match &c.source {
            Origin::Body(b) => Some(Arena::Body(*b)),
            _ => None,
        };
        let around = self.body;
        self.running = true;
        self.dead = 0;
        self.known_here.clear();
        // The subtypes of the parameters are elaborated around the body.
        let parameters = self.parameters(&c, &shape)?;
        let mut bound = Vec::with_capacity(2 * parameters.len());
        for (i, p) in (0..).zip(&c.formals) {
            let sub = match shape.subs.iter().find(|s| s.0 == i) {
                Some((_, s)) => Ok(s.clone()),
                None => p.sub.clone(),
            };
            let value = shape.values.iter().find(|v| v.0 == i);
            let v = match (value, sub) {
                (Some((_, v)), Ok(sub)) => DeclVal::Constant(Ok(eval::Const {
                    value: v.clone(),
                    sub,
                    global: false,
                })),
                (_, sub) => DeclVal::Object(sub),
            };
            if p.key.instance.is_some() {
                bound.push((p.key.uninstantiated(), v.clone()));
            }
            bound.push((p.key.clone(), v));
        }
        let entered = match arena {
            None => None,
            Some(arena) => {
                let site = through.as_ref().map(|(i, s)| (&i.container, s.clone()));
                match c.site.is_some() && site.is_none() {
                    true => None,
                    false => self.replay()?.enter_subprogram(arena, site, bound),
                }
            }
        };
        let result = match (function, self.decl_type(&self.declared_key(&c))) {
            (true, DeclTy::Subprogram(p)) => p.result,
            _ => None,
        };
        let kind = match (function, &result) {
            (true, Some(r)) => {
                let what = format!("the result of function {}", own.name);
                SubprogramKind::Function {
                    pure: purity != Some(hir::Purity::Impure),
                    result: self.marked(r, &what, self.label)?,
                }
            }
            (true, None) => {
                let gap = self.stopped(&c.key, Stop::NotStatic(Why::Typing), false);
                let what = format!("the subtype of the result of function {}", own.name);
                SubprogramKind::Function {
                    pure: purity != Some(hir::Purity::Impure),
                    result: Known::Unknown(self.unknown(gap, what, self.label)),
                }
            }
            (false, _) => SubprogramKind::Procedure,
        };
        let first = self.objects.len() as u32;
        let mut locals = Vec::new();
        let body = match (&c.source, entered) {
            (Origin::Body(b), Some(replay)) => {
                self.body = *b;
                self.contexts.push(Context {
                    scope: Scope::Subprogram(id),
                    region: self.region,
                    arena,
                    queue: VecDeque::new(),
                    kept: false,
                    through,
                    outer: Some(Outer {
                        replay,
                        body: around,
                        marks,
                    }),
                });
                self.declare_all(Arena::Body(*b), hir::ItemTree::ROOT, &[])?;
                locals = (first..self.objects.len() as u32).map(ObjectId).collect();
                self.label = self.subprograms.list[id.index()].span;
                self.subprograms.returns = match &kind {
                    SubprogramKind::Procedure => Returns::Nothing,
                    SubprogramKind::Function { result: ty, .. } => {
                        let sub = match &result {
                            Some(r) => self.sub_of(r)?.ok(),
                            None => None,
                        };
                        Returns::Value(*ty, sub)
                    }
                };
                let body = hir::body(self.db, *b);
                let list = self.sequence(&body, &body.top)?;
                self.subprograms.returns = Returns::Wrong;
                Body::Statements(list)
            }
            (source, _) => {
                self.own_marks = marks;
                match source {
                    Origin::Foreign(v) => Body::Foreign(v.clone()),
                    Origin::Missing => {
                        let gap = self.stopped(&own, Stop::NotStatic(Why::Typing), false);
                        let what = format!("the body of subprogram {}", own.name);
                        Body::Unknown(self.unknown(gap, what, self.label))
                    }
                    Origin::Body(_) => {
                        let gap =
                            Gap::Unsupported("is of a package instance, which is not followed");
                        let what = format!("the body of subprogram {}", own.name);
                        Body::Unknown(self.unknown(gap, what, self.label))
                    }
                }
            }
        };
        self.running = false;
        self.dead = 0;
        let s = &mut self.subprograms.list[id.index()];
        s.kind = kind;
        s.parameters = parameters;
        s.locals = locals;
        s.body = body;
        self.subprograms.exprs[id.index()] = first_expr..self.exprs.len();
        self.subprograms.stmts[id.index()] = first_stmt..self.stmts.len();
        Ok(())
    }

    /// The declaration that has the profile of a callee.
    fn declared_key(&self, c: &Callable) -> DeclKey {
        match c.source {
            Origin::Body(_) => c.span.clone(),
            _ => c.key.clone(),
        }
    }

    /// The parameters of a callee, objects that its body names.
    fn parameters(&mut self, c: &Callable, shape: &Shape) -> R<Vec<model::Parameter>> {
        let mut out = Vec::with_capacity(c.formals.len());
        for (i, p) in (0..).zip(&c.formals) {
            let span = self.span(&p.key);
            let what = format!("parameter {}", p.key.name);
            let sub = match shape.subs.iter().find(|s| s.0 == i) {
                Some((_, s)) => Ok(s.clone()),
                None => p.sub.clone(),
            };
            let ty = match (sub, self.indication(&p.key)) {
                (Ok(s), Some(d)) => {
                    let mut holder = Holder::new(&what, span);
                    holder.free = true;
                    self.subtype(&s, &d, &mut holder)?
                }
                (Err(stop), _) => match self.dynamic(&p.key, p.written, &what, span)? {
                    Some(t) => t,
                    None => {
                        let gap = self.stopped(&p.key, stop, true);
                        Known::Unknown(self.unknown(gap, format!("the subtype of {what}"), span))
                    }
                },
                (Ok(_), None) => return broken(format!("{what} has a subtype and no type")),
            };
            let given = shape.values.iter().find(|v| v.0 == i);
            let given = given.and_then(|(_, v)| value(v));
            let object = self.object(
                &p.key,
                Object {
                    name: p.key.name.clone(),
                    kind: ObjectKind::Parameter,
                    ty,
                    init: None,
                    region: self.region,
                    package: None,
                    span,
                },
            );
            self.named.insert(p.key.uninstantiated(), object);
            if let Some(v @ (Value::Array(_) | Value::Record(_))) = &given {
                self.subprograms.values.insert(object, v.clone());
            }
            out.push(model::Parameter {
                object,
                class: p.class,
                mode: p.mode,
                value: given,
            });
        }
        Ok(out)
    }

    fn leave_body(&mut self) -> R<()> {
        let Some(Context {
            arena: Some(arena),
            outer: Some(outer),
            ..
        }) = self.contexts.pop()
        else {
            return broken("what is left is no subprogram");
        };
        self.replay()?.leave_subprogram(arena, outer.replay);
        self.body = outer.body;
        self.own_marks = outer.marks;
        Ok(())
    }

    /// The subtype that the indication `x` of the declaration `key` of a
    /// callee gives, where an index range or range of it is known only when
    /// it is called: with the expressions of its bounds. None where evaluation
    /// stopped for another reason.
    pub(super) fn dynamic(
        &mut self,
        key: &DeclKey,
        x: Hir,
        what: &str,
        span: SpanId,
    ) -> R<Option<Known<TypeId>>> {
        let arena = key.arena;
        if key.instance.is_some() || arena != self.statement_arena() || !self.is_inside() {
            return Ok(None);
        }
        let ev = self.replay()?.ev(arena);
        let (mark, constraint) = match ev.expr_of(x) {
            HirExpr::Subtype(s) => (s.mark, s.constraint.clone()),
            _ => (x, None),
        };
        let named = ev.seen_decl(mark);
        let own = named.as_ref().and_then(|k| self.dynamics.get(k).copied());
        let first = self.mark();
        let of = match (own, self.mark_of(arena, mark)?) {
            (Some(t), _) => Known::Known(t),
            (None, Ok((s, d))) => self.shown(&s, &d, what, span)?,
            (None, Err(_)) => return Ok(None),
        };
        let (Known::Known(t), Some(c)) = (of, &constraint) else {
            return Ok(Some(of));
        };
        let ty = self.unbounded(t);
        self.drop_last(&first, t);
        match self.constrained(arena, ty, c, what)? {
            Some(t) => Ok(Some(Known::Known(t))),
            None => {
                self.undo(&first);
                Ok(None)
            }
        }
    }

    /// The type `ty` with the constraint `c` (LRM 6.3), or None where a bound
    /// has neither a value nor an expression.
    fn constrained(
        &mut self,
        arena: Arena,
        mut ty: Type,
        c: &hir::Constraint,
        what: &str,
    ) -> R<Option<TypeId>> {
        let mut moving = false;
        match (c, &mut ty.kind) {
            (
                hir::Constraint::Array { index, element },
                TypeKind::Array {
                    indexes,
                    element: of,
                },
            ) => {
                if let Some(list) = index {
                    if list.len() != indexes.len() {
                        return Ok(None);
                    }
                    for (i, x) in indexes.iter_mut().zip(list) {
                        i.range = match self.bounds(arena, *x, what)? {
                            Some(Bounds::Static(r)) => IndexRange::Static(r),
                            Some(Bounds::Dynamic(r)) => IndexRange::Dynamic(r),
                            None => return Ok(None),
                        };
                    }
                }
                if let Some(c) = element {
                    let part = self.unbounded(*of);
                    match self.constrained(arena, part, c, what)? {
                        Some(part) => {
                            *of = part;
                            moving = true;
                        }
                        None => return Ok(None),
                    }
                }
            }
            (hir::Constraint::Record(list), TypeKind::Record { fields }) => {
                for (name, c) in list {
                    let field = fields.iter_mut().find(|f| Some(&f.name) == name.as_ref());
                    let (Some(field), Some(c)) = (field, c) else {
                        return Ok(None);
                    };
                    let part = self.unbounded(field.ty);
                    match self.constrained(arena, part, c, what)? {
                        Some(part) => {
                            field.ty = part;
                            moving = true;
                        }
                        None => return Ok(None),
                    }
                }
            }
            (
                hir::Constraint::Range(x),
                TypeKind::Integer { range }
                | TypeKind::Enumeration { range, .. }
                | TypeKind::Physical { range, .. },
            ) => match self.bounds(arena, *x, what)? {
                Some(b) => *range = b,
                None => return Ok(None),
            },
            (hir::Constraint::Range(x), TypeKind::Floating { range }) => {
                match self.bounds(arena, *x, what)? {
                    Some(Bounds::Dynamic(r)) => *range = Bounds::Dynamic(r),
                    _ => return Ok(None),
                }
            }
            _ => return Ok(None),
        }
        let t = self.intern(ty);
        if moving {
            self.moving.insert(t);
        }
        Ok(Some(t))
    }

    /// The range `x` with values, or with the expressions that give it.
    fn bounds(&mut self, arena: Arena, x: Hir, what: &str) -> R<Option<Bounds>> {
        Ok(match self.loop_range(arena, x)? {
            Ok(r) => Some(self.bounds_of(r, &format!("the range of {what}"))?),
            Err(_) => None,
        })
    }

    /// Take note of the alias `key` of a callee, which views its object with
    /// the subtype `x`.
    pub(super) fn local_alias(&mut self, key: &DeclKey, x: Hir) -> R<()> {
        self.dynamics.remove(key);
        let ev = self.replay()?.ev(key.arena);
        let known = ev.indication(x).is_ok();
        ev.take_issues();
        if known || !matches!(self.decl_type(key), DeclTy::Alias(AliasTy::Object(_))) {
            return Ok(());
        }
        let span = self.label;
        let what = format!("alias {}", key.name);
        if let Some(Known::Known(t)) = self.dynamic(key, x, &what, span)? {
            self.dynamics.insert(key.clone(), t);
        }
        Ok(())
    }

    /// Take note of the subtype declaration `key` of a callee.
    pub(super) fn local_subtype(&mut self, key: &DeclKey, x: Hir) -> R<()> {
        self.dynamics.remove(key);
        let ev = self.replay()?.ev(key.arena);
        let known = matches!(ev.decl_value(key), DeclVal::Subtype(Ok(_)));
        ev.take_issues();
        if known {
            return Ok(());
        }
        let span = self.label;
        let what = format!("subtype {}", key.name);
        let Some(Known::Known(t)) = self.dynamic(key, x, &what, span)? else {
            return Ok(());
        };
        // The entry of the mark takes the place of that of the indication,
        // which nothing else has unless it is that of another mark.
        let last = t.index() + 1 == self.types.len() && self.types[t.index()].mark.is_none();
        let old = if last { self.types.pop() } else { None };
        let t = match old {
            Some(ty) => {
                self.interned.remove(&ty);
                self.differ.clear();
                let mark = Some(self.declaration(key)?);
                self.intern(Type { mark, ..ty })
            }
            None => t,
        };
        self.dynamics.insert(key.clone(), t);
        Ok(())
    }

    /// The subtype `t` for the value of an expression: an index range whose
    /// bounds are expressions is that of the declaration that has them, and
    /// open here, also in the elements.
    pub(super) fn opened(&mut self, t: TypeId) -> Type {
        let mut ty = self.unbounded(t);
        if self.moving.contains(&t) {
            let parts = match &mut ty.kind {
                TypeKind::Array { element, .. } => vec![element],
                TypeKind::Record { fields } => fields.iter_mut().map(|f| &mut f.ty).collect(),
                _ => Vec::new(),
            };
            for part in parts {
                let open = self.opened(*part);
                *part = match open == self.types[part.index()] {
                    true => *part,
                    false => self.intern(open),
                };
            }
        }
        ty
    }

    /// The subtype `t` without the index ranges whose bounds are expressions.
    fn unbounded(&self, t: TypeId) -> Type {
        let mut ty = self.types[t.index()].clone();
        ty.mark = None;
        if let TypeKind::Array { indexes, .. } = &mut ty.kind {
            for i in indexes {
                if let IndexRange::Dynamic(_) = i.range {
                    i.range = IndexRange::Open;
                }
            }
        }
        ty
    }

    /// Whether evaluation can know the value of `x` in the body being
    /// lowered: that of a static expression (LRM 9.4), or, in a callee, of
    /// one that reads nothing but constants with a value and what the
    /// subtypes of its objects give.
    pub(super) fn can_know(&mut self, arena: Arena, x: Hir) -> R<bool> {
        use crate::infer::StaticClass;
        if self.class(arena, x) != StaticClass::None {
            return Ok(true);
        }
        if !self.is_inside() {
            return Ok(false);
        }
        let mut todo = vec![(x, false)];
        while let Some((x, ready)) = todo.pop() {
            if self.known_here.contains_key(&(arena, x)) {
                continue;
            }
            self.db.note_steps("design known", 1);
            let known = match self.leaf(arena, x)? {
                Ok(known) => known,
                Err(parts) if ready => {
                    let known = |x: &Hir| self.known_here.get(&(arena, *x)) == Some(&true);
                    parts.iter().all(known)
                }
                Err(parts) => {
                    todo.push((x, true));
                    todo.extend(parts.into_iter().map(|x| (x, false)));
                    continue;
                }
            };
            self.known_here.insert((arena, x), known);
        }
        Ok(self.known_here.get(&(arena, x)) == Some(&true))
    }

    /// Whether `x` has a value here, or the parts that decide it.
    fn leaf(&mut self, arena: Arena, x: Hir) -> R<Result<bool, Vec<Hir>>> {
        use crate::infer::StaticClass;
        if self.class(arena, x) != StaticClass::None {
            return Ok(Ok(true));
        }
        let ev = self.replay()?.ev(arena);
        let (e, via) = (ev.expr_of(x), ev.seen_via(x));
        let mut parts = Vec::new();
        match (&e, via) {
            (HirExpr::Name(_) | HirExpr::Selected { .. }, Some(Via::Value)) => {
                let known = match ev.seen_decl(x) {
                    Some(k) => matches!(ev.decl_value(&k), DeclVal::Constant(Ok(_))),
                    None => false,
                };
                ev.take_issues();
                return Ok(Ok(known));
            }
            (
                HirExpr::Attribute {
                    prefix,
                    designator: Some(n),
                    ..
                },
                _,
            ) if super::expr::ARRAY_ATTRIBUTES.contains(&n.as_str()) => {
                let sub = ev.name_sub(*prefix);
                ev.take_issues();
                match sub {
                    Ok(Some(s)) => return Ok(Ok(closed(&s))),
                    _ => parts.push(*prefix),
                }
            }
            // The function an attribute of a type is.
            (HirExpr::Apply { prefix, args }, Some(Via::Attribute(_))) => {
                if matches!(ev.expr_of(*prefix), HirExpr::Attribute { prefix, .. } if ev.is_typed(prefix))
                {
                    parts.push(*prefix);
                }
                for a in args {
                    match a.actual {
                        hir::Actual::Expr(x) => parts.push(x),
                        _ => return Ok(Ok(false)),
                    }
                }
            }
            (HirExpr::Apply { args, .. }, Some(Via::Overload(_) | Via::Conversion)) => {
                for a in args {
                    match a.actual {
                        hir::Actual::Expr(x) => parts.push(x),
                        _ => return Ok(Ok(false)),
                    }
                }
            }
            (HirExpr::Qualified { operand, .. }, _) => parts.push(*operand),
            (HirExpr::Selected { prefix, .. }, Some(Via::Element(_))) => parts.push(*prefix),
            (HirExpr::Name(_) | HirExpr::Selected { .. }, Some(Via::Overload(_))) => {}
            (
                HirExpr::Paren(_)
                | HirExpr::Unary { .. }
                | HirExpr::Binary { .. }
                | HirExpr::Range { .. }
                | HirExpr::Aggregate(_)
                | HirExpr::Apply { .. },
                _,
            ) => hir::expr_children(&e, &mut parts),
            _ => return Ok(Ok(false)),
        }
        Ok(Err(parts))
    }

    /// Number the callees so that each stands after those it calls, unless
    /// they call each other.
    pub(super) fn number_callees(&mut self) {
        let s = &self.subprograms;
        let count = s.list.len();
        let calls: Vec<Vec<usize>> = (0..count)
            .map(|i| {
                let exprs = self.exprs[s.exprs[i].clone()].iter().map(|e| &e.kind);
                let calls = exprs.filter_map(|k| match k {
                    ExprKind::Call(c) => Some(c),
                    _ => None,
                });
                let stmts = self.stmts[s.stmts[i].clone()].iter().map(|s| &s.kind);
                let calls = calls.chain(stmts.filter_map(|k| match k {
                    StmtKind::Call(c) => Some(c),
                    _ => None,
                }));
                calls
                    .filter_map(|c| match c.callee {
                        Callee::Subprogram(id) => Some(id.index()),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        let mut order = Vec::with_capacity(count);
        let mut met = vec![false; count];
        for i in 0..count {
            if std::mem::replace(&mut met[i], true) {
                continue;
            }
            let mut stack = vec![(i, 0)];
            while let Some((i, next)) = stack.last_mut() {
                match calls[*i].get(*next) {
                    Some(&c) => {
                        *next += 1;
                        if !std::mem::replace(&mut met[c], true) {
                            stack.push((c, 0));
                        }
                    }
                    None => {
                        order.push(*i);
                        stack.pop();
                    }
                }
            }
        }
        let mut new = vec![SubprogramId(0); count];
        for (at, i) in order.iter().enumerate() {
            new[*i] = SubprogramId(at as u32);
        }
        let renumber = |c: &mut Call| {
            if let Callee::Subprogram(id) = &mut c.callee {
                *id = new[id.index()];
            }
        };
        for e in &mut self.exprs {
            if let ExprKind::Call(c) = &mut e.kind {
                renumber(c);
            }
        }
        for s in &mut self.stmts {
            if let StmtKind::Call(c) = &mut s.kind {
                renumber(c);
            }
        }
        let mut list: Vec<Option<Subprogram>> =
            (self.subprograms.list.drain(..)).map(Some).collect();
        let list = order.iter().filter_map(|i| list[*i].take());
        self.subprograms.list = list
            .map(|mut s| {
                if let Some(Scope::Subprogram(id)) = &mut s.within {
                    *id = new[id.index()];
                }
                s
            })
            .collect();
    }

    /// Why something at which evaluation stopped in a callee is not known: an
    /// error there is one of the call, not of the source.
    pub(super) fn no_value(&self, stop: Stop) -> Option<&'static str> {
        (self.is_inside() && stop == Stop::Failed).then_some(NO_VALUE)
    }
}

fn dims(r: &Range) -> Dims {
    let dir = match r.direction {
        Direction::To => Dir::To,
        Direction::Downto => Dir::Downto,
    };
    Dims::new(r.left, dir, r.right)
}

/// The value `v` as evaluation has one of the subtype `s`, which a parameter
/// takes it as (LRM 4.2.2.2). None for one that does not belong to `s`.
fn evaluated(v: &Value, s: &Sub) -> Option<eval::Value> {
    Some(match (v, s) {
        (Value::Integer(i), Sub::Scalar(s)) => {
            Some(eval::Value::Int(*i)).filter(|v| s.range.contains(v))?
        }
        (Value::Real(r), Sub::Scalar(s)) => {
            let v = eval::Value::Real(eval::value::Real::new(r.get()));
            Some(v).filter(|v| s.range.contains(v))?
        }
        (Value::Array(a), Sub::Array(s)) => {
            let own = || a.ranges.iter().map(dims).collect();
            let dims: Vec<Dims> = s.bounds.clone().unwrap_or_else(own);
            let lengths = dims.iter().map(Dims::len);
            if !lengths.eq(a.ranges.iter().map(|r| self::dims(r).len())) {
                return None;
            }
            let data = match &a.elements {
                Elements::Positions(b) => ArrayData::Bytes(b.clone()),
                Elements::Integers(v) => ArrayData::Ints(v.clone()),
                Elements::Reals(v) => {
                    ArrayData::Reals(v.iter().map(|r| eval::value::Real::new(r.get())).collect())
                }
                Elements::Values(v) => {
                    let each = v.iter().map(|v| evaluated(v, &s.element));
                    ArrayData::Boxed(each.collect::<Option<_>>()?)
                }
            };
            eval::Value::Array(Arc::new(ArrayVal { dims, data }))
        }
        (Value::Record(v), Sub::Record(r)) => {
            let each = v.iter().zip(&r.fields).map(|(v, (_, s))| evaluated(v, s));
            eval::Value::Record(Arc::new(each.collect::<Option<_>>()?))
        }
        _ => return None,
    })
}
