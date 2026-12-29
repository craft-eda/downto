//! The static shape of each process statement and of each concurrent
//! statement equivalent to a process (LRM 11.3 to 11.6): its kind, its
//! sensitivity set as the longest static prefixes of the names it is
//! sensitive to (10.2, 11.3), and the longest static prefixes of the
//! targets that define its drivers (14.7.2, 4.2.2.3).
//!
//! The shapes depend on the syntax, name resolution, typing and static
//! classes of one design unit's statements only. One query per process body
//! and one per concurrent body keep them, so an edit of one process body
//! recomputes the shape of that process alone; elaboration evaluates the
//! static index values of each prefix in the environment of each block.
//!
//! The longest static prefix of a name (8.1) is the name itself when it is
//! static; otherwise the longest of its prefixes that is. An index name is
//! static when its prefix is and every index expression is a static
//! expression (9.4), a slice name when its discrete range is static, a
//! selected name of a record element when its prefix is, and the name of an
//! implicit signal, as `s'delayed(1 ns)`, when its prefix is. A class that the
//! static stage leaves unknown counts as static here: elaboration then
//! evaluates the expression, and a value it cannot compute ends the prefix
//! there.
use crate::base::Name;
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual, BodyId, BodyKey, Choice, DeclData, DeclKind, Expr, ExprId, Mode, Scheme,
    Sensitivity, StmtId, StmtKind, SubprogramForm, Waveform, Waveforms,
};
use crate::index::{FileAstId, UnitSource};
use crate::infer::{Classes, Denotes, Fact, ObjClass, Origin, StaticClass, Via, decl_denotes};
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey, Def, Defer, Res};
use crate::ty::Overload;
use std::sync::Arc;

/// The longest static prefix of a name in an arena, which can be, or be a
/// part of, the implicit signal an attribute name denotes (LRM 8.1, 10.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lsp {
    pub arena: Arena,
    pub expr: ExprId,
}

/// The sensitivity of a process.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum Sens {
    /// No sensitivity list: the process waits in its own wait statements,
    /// or, for an equivalent process, in a final wait statement without a
    /// sensitivity clause.
    #[default]
    None,
    /// An explicit sensitivity list (LRM 11.3).
    List(Vec<Lsp>),
    /// `all`, with the set the rules of 11.3 construct, and the first place
    /// where what it has besides is not known.
    All {
        names: Vec<Lsp>,
        unknown: Option<Lsp>,
    },
    /// The sensitivity clause of the final wait statement of an equivalent
    /// process (11.4 to 11.6); `guard` when it holds the signal GUARD of a
    /// guarded assignment. `unknown` is an actual with the name of a signal
    /// whose formal is not known, where the clause depends on its mode.
    Implicit {
        names: Vec<Lsp>,
        guard: bool,
        unknown: Option<Lsp>,
    },
}

/// The shape of one process or equivalent process.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shape {
    /// `process`, `assignment`, `call` or `assertion`.
    pub word: &'static str,
    pub postponed: bool,
    pub sensitivity: Sens,
    /// The longest static prefixes of the signals the process drives.
    pub drivers: Vec<Lsp>,
    /// The first actual with the name of a signal whose formal is not known,
    /// so that the process can drive it too.
    pub unknown_driver: Option<Lsp>,
    /// The body of a process statement, whose declarative part is
    /// elaborated with the process.
    pub body: Option<BodyId>,
}

/// The shapes of the process-like statements of a concurrent body, by
/// statement.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Shapes {
    pub stmts: Vec<Option<Arc<Shape>>>,
}

impl Shapes {
    pub fn get(&self, s: StmtId) -> Option<&Arc<Shape>> {
        self.stmts.get(s.0 as usize).and_then(Option::as_ref)
    }
}

/// The shapes of the statements of the concurrent body of `unit` that are
/// processes or equivalent to processes.
pub(crate) fn shapes(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<Shapes> {
    shapes_query(db, project, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub fn shapes_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
) -> Arc<Shapes> {
    db.note_execution("process_shapes");
    let unit = UnitSource {
        file,
        ast: unit_ast,
    };
    let id = BodyId::Concurrent(unit);
    let body = hir::body(db, id);
    let mut out = Shapes {
        stmts: vec![None; body.stmts.len()],
    };
    let mut an: Option<Analyser> = None;
    for (i, st) in body.stmts.iter().enumerate() {
        let shape = match &st.kind {
            StmtKind::Process { ast } => {
                let (f, a, k) = crate::infer::split(Arena::Body(BodyId::Process(unit, *ast)));
                let Some(k) = k else { continue };
                let mut s = (*process_shape_query(db, project, f, a, k)).clone();
                s.postponed = st.postponed;
                s
            }
            StmtKind::SignalAssign { .. } | StmtKind::Assert { .. } | StmtKind::Call(_) => {
                let an = an.get_or_insert_with(|| Analyser::new(db, project, Arena::Body(id)));
                an.concurrent(&st.kind, st.postponed)
            }
            StmtKind::InstanceOrCall(e) => {
                let an = an.get_or_insert_with(|| Analyser::new(db, project, Arena::Body(id)));
                // A component instantiation, which elaboration tells.
                if !an.is_call(*e) {
                    continue;
                }
                an.concurrent(&StmtKind::Call(*e), st.postponed)
            }
            _ => continue,
        };
        db.note_steps("process shape", 1);
        out.stmts[i] = Some(Arc::new(shape));
    }
    Arc::new(out)
}

/// The shape of the process statement whose body is `key`.
#[salsa::tracked(returns(clone))]
pub fn process_shape_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Arc<Shape> {
    db.note_execution("process_shape");
    let unit = UnitSource {
        file,
        ast: unit_ast,
    };
    let BodyKey::Process(ast) = key else {
        return Arc::new(Shape {
            word: "process",
            postponed: false,
            sensitivity: Sens::None,
            drivers: Vec::new(),
            unknown_driver: None,
            body: None,
        });
    };
    let id = BodyId::Process(unit, ast);
    let body = hir::body(db, id);
    // The process body and the subprogram bodies declared in it, at any
    // depth: a signal assignment in a procedure declared in the process
    // affects a driver of the process (LRM 10.5.2.2, 14.7.2).
    let mut bodies = vec![id];
    let mut i = 0;
    while i < bodies.len() && bodies.len() < 4096 {
        let b = bodies[i];
        i += 1;
        let inner = hir::body(db, b);
        for (d, decl) in inner.locals.decls.iter().enumerate() {
            let (
                DeclKind::Subprogram {
                    form: SubprogramForm::Body,
                    ..
                },
                hir::Src::Ast(a),
            ) = (&decl.kind, &decl.src)
            else {
                continue;
            };
            let nested = BodyId::Subprogram(unit, *a);
            let scope = hir::body_scope(db, nested);
            if scope.parent == Some(b) && scope.decl == Some(hir::DeclId(d as u32)) {
                bodies.push(nested);
            }
        }
    }
    let mut drivers = Vec::new();
    let mut an = Analyser::new(db, project, Arena::Body(id));
    let own = body.stmts.iter();
    own.for_each(|st| an.drivers(&st.kind, &mut drivers));
    let mut unknown_driver = an.unknown_driver.take();
    db.note_steps("process shape", body.stmts.len());
    for b in &bodies[1..] {
        let mut an = Analyser::new(db, project, Arena::Body(*b));
        // The drivers of a subprogram are those of the actuals the calls
        // associate with its formal signal parameters (4.2.2.3).
        an.skip_parameters = true;
        for st in an.body.clone().stmts.iter() {
            an.drivers(&st.kind, &mut drivers);
        }
        unknown_driver = unknown_driver.or(an.unknown_driver.take());
        db.note_steps("process shape", an.body.stmts.len());
    }
    let sensitivity = match &body.sensitivity {
        None => Sens::None,
        Some(Sensitivity::All) => {
            let mut own = Vec::new();
            for st in body.stmts.iter() {
                an.all_rule(&st.kind, &mut own);
            }
            in_order(&mut own);
            let mut names = Vec::with_capacity(own.len());
            names.extend(own.into_iter().map(|(_, l)| {
                let object = an.object(&l);
                (l, object)
            }));
            // The process is a parent of the subprograms it calls (4.3).
            let reads = super::reads::own_calls(&an);
            let unknown = super::reads::called(db, project, &reads.calls, &mut names);
            Sens::All {
                names: super::reads::once(names).into_iter().map(|n| n.0).collect(),
                unknown: reads.unknown.or(an.unknown).or(unknown),
            }
        }
        Some(Sensitivity::List(list)) => {
            Sens::List(dedup(list.iter().filter_map(|e| an.lsp(*e)).collect()))
        }
    };
    Arc::new(Shape {
        word: "process",
        postponed: false,
        sensitivity,
        drivers: dedup(drivers),
        unknown_driver,
        body: Some(id),
    })
}

/// The rule of LRM 10.2 for the statements of one body.
pub(crate) struct Rule<'a>(Analyser<'a>);

impl<'a> Rule<'a> {
    pub(crate) fn new(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        Self(Analyser::new(db, project, arena))
    }

    /// The set the rule constructs from the condition `e` of a wait
    /// statement without a sensitivity clause.
    pub(crate) fn condition(&mut self, e: ExprId) -> Vec<Lsp> {
        let mut names = Vec::new();
        self.0.rule(e, &mut names);
        in_order(&mut names);
        dedup(names.into_iter().map(|n| n.1).collect())
    }
}

/// A name of a signal that a rule adds to a set: the expression at its root,
/// and its longest static prefix.
pub(super) type Found = (ExprId, Lsp);

/// Put names in the order of the text, each where it begins. Expressions are
/// numbered as they are written, operands before what applies to them, so
/// the first of a name is the one at its root.
pub(super) fn in_order(names: &mut [Found]) {
    names.sort_by_key(|n| n.0);
}

fn dedup(v: Vec<Lsp>) -> Vec<Lsp> {
    let mut seen = crate::base::FastSet::default();
    v.into_iter().filter(|l| seen.insert(l.clone())).collect()
}

/// The attributes whose name denotes an implicit signal (LRM 16.2.4).
const SIGNAL_ATTRIBUTES: [&str; 4] = ["delayed", "stable", "quiet", "transaction"];

/// A name taken apart.
struct Chain {
    /// The name, then each prefix of it, down to the one at its root.
    links: Vec<ExprId>,
    root: Root,
}

impl Chain {
    /// The expression at the root: no element, slice, record element or
    /// implicit signal of a prefix.
    fn end(&self) -> ExprId {
        *self.links.last().expect("a chain holds its name")
    }
}

/// What is at the root of a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Root {
    /// A signal.
    Signal,
    /// A signal that is left out, as a formal parameter is where
    /// [`Analyser::skip_parameters`] says so.
    Skipped,
    /// Something else.
    Other,
}

pub(super) struct Analyser<'a> {
    pub(super) db: &'a dyn Db,
    pub(super) project: Project,
    pub(super) arena: Arena,
    pub(super) body: Arc<hir::Body>,
    pub(super) facts: Arc<crate::infer::Inferred>,
    pub(super) res: FastMap<ExprId, Res>,
    classes: Classes<'a>,
    /// Whether names of formal parameters are left out.
    pub(super) skip_parameters: bool,
    /// The first actual with the name of a signal that is associated with a
    /// formal that is not known, so that the rule of 11.3 for a call does not
    /// tell whether it adds the signal.
    pub(super) unknown: Option<Lsp>,
    /// Such an actual for the drivers of a call (4.2.2.3).
    unknown_driver: Option<Lsp>,
}

/// What an expression applied to others is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Applied {
    Index,
    Slice,
    /// A call, a conversion or an attribute with an expression.
    Other,
}

impl<'a> Analyser<'a> {
    pub(super) fn new(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        let Arena::Body(b) = arena else {
            unreachable!("statements live in bodies")
        };
        Self {
            db,
            project,
            arena,
            body: hir::body(db, b),
            facts: crate::infer::infer_arena(db, project, arena),
            res: crate::infer::resolution(db, project, arena),
            classes: Classes::new(db, project, arena),
            skip_parameters: false,
            unknown: None,
            unknown_driver: None,
        }
    }

    pub(super) fn expr(&self, e: ExprId) -> &Expr {
        self.body.expr(e)
    }

    fn via(&self, e: ExprId) -> Option<&Via> {
        match self.facts.fact(e) {
            Some(Fact::Typed(t)) => Some(&t.via),
            _ => None,
        }
    }

    /// What `prefix(args)`, the expression `e`, is. Where typing leaves it
    /// open, it is an indexed name or a slice name by its form, which is so
    /// where the root of the prefix turns out to be a signal and makes no
    /// difference where it is something else.
    fn applied(&self, e: ExprId, prefix: ExprId, args: &[hir::Assoc]) -> Applied {
        match self.via(e) {
            Some(Via::Index) => Applied::Index,
            Some(Via::Slice) => Applied::Slice,
            Some(_) => Applied::Other,
            None if matches!(self.expr(prefix), Expr::Attribute { .. }) => Applied::Other,
            None => match args {
                [
                    hir::Assoc {
                        formal: None,
                        actual: Actual::Expr(x),
                    },
                ] if self.is_range(*x) => Applied::Slice,
                _ => Applied::Index,
            },
        }
    }

    /// Whether the expression `e` is a discrete range by its form.
    fn is_range(&self, e: ExprId) -> bool {
        match self.expr(e) {
            Expr::Range { .. } | Expr::Subtype(_) => true,
            Expr::Name(_) | Expr::Selected { .. } => match self.res.get(&e) {
                Some(Res::Def(Def::Decl(k))) => {
                    let kind = crate::resolve::decl_kind_query(
                        self.db,
                        k.arena.unit().file,
                        k.uninstantiated(),
                    );
                    matches!(
                        kind,
                        Some(DeclKind::Type(_) | DeclKind::Subtype | DeclKind::InterfaceType)
                    )
                }
                _ => false,
            },
            Expr::Apply { prefix, .. } => {
                matches!(self.expr(*prefix), Expr::Attribute { .. }) && self.is_range(*prefix)
            }
            Expr::Attribute {
                designator: Some(n),
                ..
            } => matches!(
                n.as_str(),
                "range" | "reverse_range" | "base" | "subtype" | "element"
            ),
            _ => false,
        }
    }

    /// Whether `label : name ;` is a procedure call.
    fn is_call(&self, e: ExprId) -> bool {
        matches!(self.via(e), Some(Via::Overload(_)))
    }

    /// The prefix of the attribute name `e` that denotes an implicit signal,
    /// with the expression after the attribute, if there is one.
    fn implicit_signal(&self, e: ExprId) -> Option<ExprId> {
        let a = match self.expr(e) {
            Expr::Apply { prefix, .. } => *prefix,
            _ => e,
        };
        match self.expr(a) {
            Expr::Attribute {
                prefix,
                designator: Some(n),
                ..
            } if SIGNAL_ATTRIBUTES.contains(&n.as_str())
                && matches!(self.res.get(&a), Some(Res::PredefinedAttribute)) =>
            {
                Some(*prefix)
            }
            _ => None,
        }
    }

    /// The prefix of the name `e` that denotes a part of the object the
    /// prefix denotes, the object it designates or an implicit signal of it.
    fn prefix(&self, e: ExprId) -> Option<ExprId> {
        match self.expr(e) {
            Expr::Paren(x) => Some(*x),
            Expr::Apply { prefix, args } if self.applied(e, *prefix, args) != Applied::Other => {
                Some(*prefix)
            }
            Expr::Selected {
                prefix, all: true, ..
            } => Some(*prefix),
            Expr::Selected { prefix, .. }
                if matches!(self.res.get(&e), Some(Res::Deferred(Defer::Field))) =>
            {
                Some(*prefix)
            }
            Expr::Apply { .. } | Expr::Attribute { .. } => self.implicit_signal(e),
            _ => None,
        }
    }

    /// The name `e` with all its prefixes, and what is at the root of it.
    fn chain(&self, e: ExprId) -> Chain {
        let mut links = vec![e];
        let mut x = e;
        while let Some(p) = self.prefix(x) {
            links.push(p);
            x = p;
        }
        self.db.note_steps("signal root", links.len());
        let root = match self.signal(x) {
            Some(Origin::Parameter) if self.skip_parameters => Root::Skipped,
            Some(_) => Root::Signal,
            None => Root::Other,
        };
        Chain { links, root }
    }

    /// Whether `e`, at the root of a name, is a signal, and where it is
    /// declared.
    fn signal(&self, e: ExprId) -> Option<Origin> {
        let d = match self.expr(e) {
            // The object of an external signal name (LRM 8.7), which
            // elaboration binds.
            Expr::External {
                class: crate::hir::ExternalClass::Signal,
                ..
            } => crate::infer::external_denotes(crate::hir::ExternalClass::Signal),
            Expr::Name(_) | Expr::Selected { .. } => {
                let Some(Res::Def(Def::Decl(k))) = self.res.get(&e) else {
                    return None;
                };
                decl_denotes(self.db, self.project, k)
            }
            _ => return None,
        };
        match d {
            Denotes::Object(o) if o.class == ObjClass::Signal => Some(o.origin),
            _ => None,
        }
    }

    /// The longest static prefix of `e`, a name whose root is a signal
    /// (LRM 8.1); None for any other expression and, with
    /// `skip_parameters`, for a formal parameter.
    pub(super) fn lsp(&mut self, e: ExprId) -> Option<Lsp> {
        let chain = self.chain(e);
        (chain.root == Root::Signal).then(|| self.static_prefix(&chain))
    }

    /// The longest static prefix of a name whose root is a signal.
    fn static_prefix(&mut self, chain: &Chain) -> Lsp {
        // From the root outwards, the longest prefix all of whose index
        // expressions and discrete ranges are static.
        let mut best = chain.end();
        for &step in chain.links.iter().rev().skip(1) {
            let ok = match self.expr(step).clone() {
                // The expression after the attribute of an implicit signal
                // is static (LRM 16.2.4) and no part of the rule for static
                // names (8.1).
                Expr::Apply { .. } if self.implicit_signal(step).is_some() => true,
                Expr::Apply { prefix, args } => {
                    let slice = self.applied(step, prefix, &args) == Applied::Slice;
                    args.iter().all(|a| match a.actual {
                        Actual::Expr(x) => {
                            let c = if slice {
                                self.classes.range(x)
                            } else {
                                self.classes.expr(x)
                            };
                            match c {
                                StaticClass::None => false,
                                StaticClass::Local => true,
                                _ => !self.is_of_a_call(x),
                            }
                        }
                        _ => false,
                    })
                }
                _ => true,
            };
            if !ok {
                break;
            }
            best = step;
        }
        Lsp {
            arena: self.arena,
            expr: best,
        }
    }

    /// Whether the static expression `e` has an attribute of an object that a
    /// call elaborates: a parameter or an object that a subprogram declares
    /// (LRM 14.6). Its value differs between calls, as the length of a
    /// parameter does, so no name that holds in all of them has it.
    fn is_of_a_call(&self, e: ExprId) -> bool {
        let mut todo = vec![e];
        while let Some(e) = todo.pop() {
            let e = self.expr(e);
            if let Expr::Attribute { prefix, .. } = e
                && let Some(Res::Def(Def::Decl(k))) = self.res.get(&self.chain(*prefix).end())
                && crate::infer::is_object_of_a_call(self.db, k)
            {
                return true;
            }
            hir::expr_children(e, &mut todo);
        }
        false
    }

    /// The object that `name` names as a whole.
    pub(super) fn object(&self, name: &Lsp) -> Option<DeclKey> {
        match self.res.get(&name.expr) {
            Some(Res::Def(Def::Decl(k))) => Some(k.clone()),
            _ => None,
        }
    }

    /// The target of the alias that `name` is as a whole, with its arena,
    /// where a process or subprogram declares the alias.
    pub(super) fn local_alias(&self, name: &Lsp) -> Option<(Arena, ExprId)> {
        let Some(Res::Def(Def::Decl(k))) = self.res.get(&name.expr) else {
            return None;
        };
        let Arena::Body(b) = k.arena else { return None };
        let (file, ast, key) = crate::infer::split(k.arena);
        let d = crate::resolve::table_query(self.db, file, ast, key).find(k)?;
        match hir::body(self.db, b).decl_data.get(d.0 as usize)? {
            DeclData::Alias { target, .. } => Some((k.arena, *target)),
            _ => None,
        }
    }

    /// Whether `name`, in a body that instances of a generic package or
    /// subprogram share, denotes the same signal in all of them: it is
    /// declared outside such packages, and each index of the name is a
    /// literal.
    pub(super) fn is_same_in_instances(&self, name: &Lsp) -> bool {
        let chain = self.chain(name.expr);
        let literal = |a: &hir::Assoc| matches!(a.actual, Actual::Expr(x) if matches!(self.expr(x), Expr::Literal(_)));
        let literals = chain.links.iter().all(|x| match self.expr(*x) {
            Expr::Apply { args, .. } => args.iter().all(literal),
            _ => true,
        });
        let (db, project) = (self.db, self.project);
        literals
            && matches!(self.res.get(&chain.end()), Some(Res::Def(Def::Decl(k)))
                if !crate::eval::by_uninstantiated(db, project, k, &|_| false))
    }

    /// The rule of LRM 10.2 that constructs a sensitivity set from an
    /// expression.
    ///
    /// A name of a signal gives its longest static prefix, and by its own
    /// form: an indexed name also what the rule gives for every expression in
    /// it, those of its prefixes included, and a slice name for those of its
    /// discrete range only. A selected name, and an attribute name that
    /// denotes an implicit signal, give nothing else, whatever expressions
    /// their prefixes hold. The rule has no form for a name of another
    /// object or of the result of a function call, nor for an external name,
    /// and takes only the actual of a call of an attribute. Beyond the text,
    /// the set takes what the rule gives for each expression in such a name
    /// and for the prefix of such an attribute, and the signal of an
    /// external name (decision 0061).
    fn rule(&mut self, e: ExprId, out: &mut Vec<Found>) {
        let mut stack = vec![e];
        // The expressions the rule goes on with, in the order of the text.
        let mut next: Vec<ExprId> = Vec::new();
        while let Some(e) = stack.pop() {
            self.db.note_steps("sensitivity rule", 1);
            match self.expr(e).clone() {
                Expr::Name(_)
                | Expr::Selected { .. }
                | Expr::External { .. }
                | Expr::Attribute { .. }
                | Expr::Apply { .. } => self.name_rule(e, &mut next, out),
                Expr::Aggregate(elements) => next.extend(elements.iter().map(|el| el.value)),
                Expr::Qualified { operand, .. } | Expr::Unary { operand, .. } => next.push(operand),
                Expr::Paren(x) => next.push(x),
                Expr::Binary { lhs, rhs, .. } => next.extend([lhs, rhs]),
                // A discrete range, of a slice or a loop.
                Expr::Range { left, right, .. } => next.extend([left, right]),
                Expr::Subtype(hir::SubtypeIndication {
                    constraint: Some(hir::Constraint::Range(r)),
                    ..
                }) => next.push(r),
                // The forms the rule adds nothing for (10.2).
                Expr::Missing
                | Expr::Literal(_)
                | Expr::Physical { .. }
                | Expr::Allocator(_)
                | Expr::Subtype(_) => {}
            }
            stack.extend(next.drain(..).rev());
        }
    }

    /// [`Self::rule`] for the name or call `e`: what it adds to the set, and
    /// in `next` the expressions the rule is applied to in turn.
    fn name_rule(&mut self, e: ExprId, next: &mut Vec<ExprId>, out: &mut Vec<Found>) {
        let chain = self.chain(e);
        if chain.root == Root::Signal {
            let l = self.static_prefix(&chain);
            out.push((chain.end(), l));
        }
        let applied = match self.expr(e) {
            Expr::Apply { prefix, args } => self.applied(e, *prefix, args),
            _ => Applied::Other,
        };
        let links = match (chain.root, applied) {
            (Root::Other, _) | (_, Applied::Index) => chain.links.as_slice(),
            (_, Applied::Slice) => &chain.links[..1],
            _ => &[],
        };
        if chain.root == Root::Other {
            // The actuals of a call, a conversion or an attribute that is a
            // function (LRM 8.6), and the prefix of an attribute.
            let end = chain.end();
            let a = match self.expr(end) {
                Expr::Apply { prefix, .. } => *prefix,
                _ => end,
            };
            if let Expr::Attribute { prefix, .. } = self.expr(a) {
                next.push(*prefix);
            }
        }
        for &x in links.iter().rev() {
            self.db.note_steps("sensitivity rule", 1);
            if let Expr::Apply { args, .. } = self.expr(x) {
                next.extend(args.iter().filter_map(|a| match a.actual {
                    Actual::Expr(x) | Actual::Inertial(x) => Some(x),
                    _ => None,
                }));
            }
        }
    }

    /// The rule applied to the index expressions and discrete ranges of a
    /// target, and of aggregate targets' names (LRM 11.3).
    fn target_rule(&mut self, e: ExprId, out: &mut Vec<Found>) {
        let mut stack = vec![e];
        while let Some(e) = stack.pop() {
            match self.expr(e).clone() {
                Expr::Aggregate(elements) => stack.extend(elements.iter().rev().map(|el| el.value)),
                Expr::Paren(x) => stack.push(x),
                Expr::Apply { prefix, args } => {
                    for a in args {
                        if let Actual::Expr(x) = a.actual {
                            self.rule(x, out);
                        }
                    }
                    stack.push(prefix);
                }
                Expr::Selected { prefix, .. } => stack.push(prefix),
                // A name without an expression in it, and what is no target.
                Expr::Missing
                | Expr::Name(_)
                | Expr::External { .. }
                | Expr::Literal(_)
                | Expr::Physical { .. }
                | Expr::Attribute { .. }
                | Expr::Qualified { .. }
                | Expr::Allocator(_)
                | Expr::Unary { .. }
                | Expr::Binary { .. }
                | Expr::Range { .. }
                | Expr::Subtype(_) => {}
            }
        }
    }

    fn waveform_rule(&mut self, w: &Waveform, out: &mut Vec<Found>) {
        if let Waveform::Elements(els) = w {
            // A time expression after a value is left out (11.6 e).
            for (v, _) in els {
                self.rule(*v, out);
            }
        }
    }

    fn choices_rule(&mut self, choices: &[Choice], out: &mut Vec<Found>) {
        for c in choices {
            if let Choice::Expr(x) = c {
                self.rule(*x, out);
            }
        }
    }

    fn waveforms_rule(&mut self, value: &Waveforms, out: &mut Vec<Found>) {
        match value {
            Waveforms::Simple(w) => self.waveform_rule(w, out),
            Waveforms::Conditional(list) => {
                for (w, c) in list {
                    self.waveform_rule(w, out);
                    if let Some(c) = c {
                        self.rule(*c, out);
                    }
                }
            }
            Waveforms::Selected {
                selector,
                alternatives,
                ..
            } => {
                self.rule(*selector, out);
                for (w, choices) in alternatives {
                    self.waveform_rule(w, out);
                    self.choices_rule(choices, out);
                }
            }
        }
    }

    fn values_rule(&mut self, value: &hir::Values, out: &mut Vec<Found>) {
        match value {
            hir::Values::Simple(v) => self.rule(*v, out),
            hir::Values::Conditional(list) => {
                for (v, c) in list {
                    self.rule(*v, out);
                    if let Some(c) = c {
                        self.rule(*c, out);
                    }
                }
            }
            hir::Values::Selected {
                selector,
                alternatives,
                ..
            } => {
                self.rule(*selector, out);
                for (v, choices) in alternatives {
                    self.rule(*v, out);
                    self.choices_rule(choices, out);
                }
            }
        }
    }

    /// The set the rules of LRM 11.3 construct from one statement of a
    /// process whose sensitivity list is `all`; statements nested in it are
    /// visited on their own.
    pub(super) fn all_rule(&mut self, kind: &StmtKind, out: &mut Vec<Found>) {
        match kind {
            StmtKind::Assert {
                condition,
                report,
                severity,
            } => {
                self.rule(*condition, out);
                for x in [report, severity].into_iter().flatten() {
                    self.rule(*x, out);
                }
            }
            StmtKind::Report { message, severity } => {
                self.rule(*message, out);
                if let Some(s) = severity {
                    self.rule(*s, out);
                }
            }
            StmtKind::Next { condition, .. } | StmtKind::Exit { condition, .. } => {
                if let Some(c) = condition {
                    self.rule(*c, out);
                }
            }
            StmtKind::Return(Some(v)) => self.rule(*v, out),
            StmtKind::SignalAssign {
                target,
                delay,
                value,
                ..
            } => {
                self.target_rule(*target, out);
                if let Some(hir::Delay::Inertial { reject: Some(r) }) = delay {
                    self.rule(*r, out);
                }
                self.waveforms_rule(value, out);
                // The time expressions of the waveform are expressions of
                // the assignment too (11.3).
                for_each_time(value, |t| self.rule(t, out));
            }
            StmtKind::Force { target, value, .. } | StmtKind::VariableAssign { target, value } => {
                self.target_rule(*target, out);
                self.values_rule(value, out);
            }
            StmtKind::Release { target, .. } => self.target_rule(*target, out),
            StmtKind::If { branches } => {
                for (c, _) in branches {
                    if let Some(c) = c {
                        self.rule(*c, out);
                    }
                }
            }
            StmtKind::Case { selector, .. } => self.rule(*selector, out),
            StmtKind::Loop { scheme, .. } => match scheme {
                Scheme::While(c) => self.rule(*c, out),
                Scheme::For { parameter, .. } => {
                    if let Some(DeclData::Parameter(r)) =
                        self.body.decl_data.get(parameter.0 as usize).cloned()
                    {
                        self.rule(r, out);
                    }
                }
                Scheme::Forever => {}
            },
            StmtKind::Call(e) | StmtKind::InstanceOrCall(e) => {
                for (x, mode) in self.actuals(*e) {
                    match mode {
                        Some(Mode::In | Mode::Inout) => self.rule(x, out),
                        Some(Mode::Out | Mode::Buffer | Mode::Linkage) => {}
                        None => {
                            let mut found = Vec::new();
                            self.rule(x, &mut found);
                            self.unknown = self.unknown.take().or(found.pop().map(|f| f.1));
                        }
                    }
                }
            }
            StmtKind::Return(None) | StmtKind::Null => {}
            // No wait statement is in a process with a sensitivity list or a
            // subprogram it is a parent of, and the rest are concurrent.
            StmtKind::Wait { .. }
            | StmtKind::Process { .. }
            | StmtKind::Block { .. }
            | StmtKind::Instance { .. }
            | StmtKind::ForGenerate { .. }
            | StmtKind::IfGenerate { .. }
            | StmtKind::CaseGenerate { .. }
            | StmtKind::Psl => {}
        }
    }

    /// The actuals of a procedure call with the mode of the formal each is
    /// associated with, None when the formal is not known.
    fn actuals(&self, e: ExprId) -> Vec<(ExprId, Option<Mode>)> {
        self.actuals_of(e)
            .into_iter()
            .map(|(x, f)| (x, f.map(|f| f.0)))
            .collect()
    }

    /// The actuals of a procedure call with the mode of the formal each is
    /// associated with and whether it is of class signal.
    fn actuals_of(&self, e: ExprId) -> Vec<(ExprId, Option<(Mode, bool)>)> {
        let Expr::Apply { args, .. } = self.expr(e).clone() else {
            return Vec::new();
        };
        let formals = self.formals(e).unwrap_or_default();
        // The formals by name, for named association.
        let by_name: FastMap<&Name, usize> = formals
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Some((p.0.as_ref()?, i)))
            .collect();
        let mut out = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let Actual::Expr(x) = a.actual else { continue };
            let i = match a.formal {
                None => Some(i),
                Some(f) => self.formal(f, &by_name),
            };
            let f = i.and_then(|i| formals.get(i));
            out.push((x, f.map(|p| (p.1, p.2))));
        }
        out
    }

    /// The formal in the formal part `f`: the formal itself, an element or a
    /// slice of it, or any of them in a conversion (LRM 6.5.7.1).
    fn formal(&self, f: ExprId, by_name: &FastMap<&Name, usize>) -> Option<usize> {
        let mut converted = f;
        loop {
            let mut root = converted;
            while let Expr::Apply { prefix, .. } | Expr::Selected { prefix, .. } = self.expr(root) {
                root = *prefix;
            }
            if let Expr::Name(n) = self.expr(root)
                && let Some(i) = by_name.get(n)
            {
                return Some(*i);
            }
            match self.expr(converted) {
                Expr::Apply { args, .. } => match args.as_slice() {
                    [
                        hir::Assoc {
                            actual: Actual::Expr(x),
                            ..
                        },
                    ] => converted = *x,
                    _ => return None,
                },
                _ => return None,
            }
        }
    }

    /// The formals of the procedure a call names: name, mode, and whether
    /// of class signal. None where typing leaves open what is called and name
    /// resolution finds more than one subprogram, or none.
    fn formals(&self, e: ExprId) -> Option<Vec<(Option<Name>, Mode, bool)>> {
        let signal = |class| class == hir::ObjectClass::Signal;
        let named = |k: &DeclKey| super::reads::called_subprogram(self.db, self.project, k);
        let called = match (self.via(e), self.expr(e)) {
            (Some(Via::Overload(Overload::Decl(k))), _) => named(k)?,
            (Some(Via::Overload(o)), _) => o.clone(),
            (None, Expr::Apply { prefix, .. }) => match self.res.get(prefix)? {
                Res::Def(Def::Decl(k)) => named(k)?,
                _ => return None,
            },
            _ => return None,
        };
        let base = match called {
            Overload::Decl(k) => k,
            Overload::Implicit(t, i) => {
                let ops = crate::ty::implicit_ops(self.db, self.project, &t);
                let params = ops.get(i as usize)?.params.iter();
                let one =
                    |p: &crate::ty::OpParam| (Some(Name::new(p.name)), p.mode, signal(p.class));
                return Some(params.map(one).collect());
            }
        };
        let (file, ast, key) = crate::infer::split(base.arena);
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let d = table.find(&base)?;
        let owned;
        let arena_body;
        let tree: &hir::ItemTree = match base.arena {
            Arena::Unit(u) => {
                owned = hir::item_tree(self.db, u);
                &owned
            }
            Arena::Body(b) => {
                arena_body = hir::body(self.db, b);
                &arena_body.locals
            }
        };
        let one = |p| {
            let decl = tree.decl(p);
            match decl.kind {
                DeclKind::InterfaceObject { class, mode, .. } => {
                    (decl.name.clone(), mode, signal(class))
                }
                _ => (decl.name.clone(), Mode::In, false),
            }
        };
        Some(tree.parameters(d).into_iter().map(one).collect())
    }

    /// The longest static prefixes of the signals a target names: of the
    /// name, or of each name of an aggregate target (LRM 10.5.2.1).
    fn target(&mut self, e: ExprId, out: &mut Vec<Lsp>) {
        match self.expr(e).clone() {
            Expr::Aggregate(elements) => {
                for el in elements {
                    self.target(el.value, out);
                }
            }
            Expr::Paren(x) => self.target(x, out),
            _ => {
                out.extend(self.lsp(e));
            }
        }
    }

    /// The drivers one statement defines: those of the target of a signal
    /// assignment other than one whose waveforms are all `unaffected` (LRM
    /// 14.7.2, 11.6), and those of the actuals of formal signal parameters
    /// of mode out or inout of a procedure call (4.2.2.3). A force or
    /// release involves no driver (10.5.2.1).
    fn drivers(&mut self, kind: &StmtKind, out: &mut Vec<Lsp>) {
        match kind {
            StmtKind::SignalAssign { target, value, .. } => {
                if !unaffected(value) {
                    self.target(*target, out);
                }
            }
            StmtKind::Call(e) => self.call_drivers(*e, out),
            StmtKind::InstanceOrCall(e) if self.is_call(*e) => self.call_drivers(*e, out),
            _ => {}
        }
    }

    fn call_drivers(&mut self, e: ExprId, out: &mut Vec<Lsp>) {
        for (x, formal) in self.actuals_of(e) {
            match formal {
                Some((Mode::Out | Mode::Inout, true)) => self.target(x, out),
                Some(_) => {}
                None => {
                    let mut found = Vec::new();
                    self.target(x, &mut found);
                    self.unknown_driver = self.unknown_driver.take().or(found.into_iter().next());
                }
            }
        }
    }

    /// The shape of a concurrent statement equivalent to a process.
    fn concurrent(&mut self, kind: &StmtKind, postponed: bool) -> Shape {
        let mut drivers = Vec::new();
        let mut names = Vec::new();
        let mut guard = false;
        let mut unknown = None;
        let word = match kind {
            StmtKind::SignalAssign {
                target,
                guarded,
                value,
                ..
            } => {
                self.drivers(kind, &mut drivers);
                // Every expression but the time expressions (11.6 e),
                // those of the target's index names among them.
                self.target_rule(*target, &mut names);
                self.waveforms_rule(value, &mut names);
                guard = *guarded;
                "assignment"
            }
            StmtKind::Assert { condition, .. } => {
                self.rule(*condition, &mut names);
                "assertion"
            }
            StmtKind::Call(e) => {
                self.call_drivers(*e, &mut drivers);
                // The sensitivity clause takes every actual part when one
                // actual of a formal of mode in or inout names a signal
                // (11.4).
                let actuals = self.actuals(*e);
                let mut any = Vec::new();
                let mut open = Vec::new();
                for (x, mode) in &actuals {
                    match mode {
                        Some(Mode::In | Mode::Inout) => self.rule(*x, &mut any),
                        Some(Mode::Out | Mode::Buffer | Mode::Linkage) => {}
                        None => self.rule(*x, &mut open),
                    }
                }
                if !any.is_empty() {
                    for (x, _) in &actuals {
                        self.rule(*x, &mut names);
                    }
                } else {
                    // One whose mode is not known leaves open whether there
                    // is a clause.
                    unknown = open.into_iter().next().map(|n| n.1);
                }
                "call"
            }
            _ => "process",
        };
        in_order(&mut names);
        Shape {
            word,
            postponed,
            sensitivity: Sens::Implicit {
                names: dedup(names.into_iter().map(|n| n.1).collect()),
                guard,
                unknown,
            },
            drivers: dedup(drivers),
            unknown_driver: self.unknown_driver.take(),
            body: None,
        }
    }
}

/// Whether every waveform of an assignment is `unaffected`.
fn unaffected(value: &Waveforms) -> bool {
    match value {
        Waveforms::Simple(w) => matches!(w, Waveform::Unaffected),
        Waveforms::Conditional(list) => list.iter().all(|(w, _)| matches!(w, Waveform::Unaffected)),
        Waveforms::Selected { alternatives, .. } => alternatives
            .iter()
            .all(|(w, _)| matches!(w, Waveform::Unaffected)),
    }
}

fn for_each_time(value: &Waveforms, mut f: impl FnMut(ExprId)) {
    let mut each = |w: &Waveform| {
        if let Waveform::Elements(els) = w {
            for (_, t) in els {
                if let Some(t) = t {
                    f(*t);
                }
            }
        }
    };
    match value {
        Waveforms::Simple(w) => each(w),
        Waveforms::Conditional(list) => list.iter().for_each(|(w, _)| each(w)),
        Waveforms::Selected { alternatives, .. } => alternatives.iter().for_each(|(w, _)| each(w)),
    }
}
