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
use super::reads::Read;
use crate::base::FastSet;
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual, BodyId, BodyKey, Choice, DeclData, DeclKind, Expr, ExprId, Mode, Scheme,
    Sensitivity, StmtId, StmtKind, SubprogramForm, Waveform, Waveforms,
};
use crate::index::{FileAstId, UnitSource};
use crate::infer::{Denotes, Fact, ObjClass, Origin, Statics, Via, decl_denotes};
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey, Def, Defer, Instance, Res};
use std::sync::Arc;

/// The longest static prefix of a name in an arena, which can be, or be a
/// part of, the implicit signal an attribute name denotes (LRM 8.1, 10.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lsp {
    pub arena: Arena,
    pub expr: ExprId,
    /// Whether it is in a subprogram body and names a declaration of that or
    /// of a body around it, which only their elaboration gives a value.
    pub local: bool,
    /// The package instance the subprogram is of, where the name differs
    /// between the instances of its package.
    pub site: Option<Arc<Instance>>,
}

/// What a process waits for besides the set of the text: the signals in the
/// index expressions that LRM 10.2 leaves out, `i` in `mem(i).data` (decision
/// 0073). None of the names is in the set of the text.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Also {
    pub names: Vec<Lsp>,
    /// The first place where these are not known.
    pub unknown: Option<Lsp>,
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
        also: Also,
    },
    /// The sensitivity clause of the final wait statement of an equivalent
    /// process (11.4 to 11.6); `guard` when it holds the signal GUARD of a
    /// guarded assignment. `unknown` is an actual with the name of a signal
    /// whose formal is not known, where the clause depends on its mode.
    Implicit {
        names: Vec<Lsp>,
        guard: bool,
        unknown: Option<Lsp>,
        also: Also,
    },
}

impl Lsp {
    /// The place `expr` in `arena` where something is not known.
    pub(super) fn at(arena: Arena, expr: ExprId) -> Self {
        Self {
            arena,
            expr,
            local: false,
            site: None,
        }
    }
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
    /// so that the process can drive it too, or the first target whose longest
    /// static prefix is not known.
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
            _ => {
                let an = an.get_or_insert_with(|| Analyser::new(db, project, Arena::Body(id)));
                let Some(s) = an.equivalent(st) else { continue };
                s
            }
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
            names.extend(own.into_iter().map(|f| Read {
                object: an.object(&f.name),
                name: f.name,
                also: f.also,
            }));
            // The process is a parent of the subprograms it calls (4.3).
            let calls = crate::validate::body_calls(db, project, id);
            let called = super::reads::called(db, project, calls, Arena::Body(id), &mut names);
            let open = calls.unknown.map(|(arena, expr)| Lsp::at(arena, expr));
            let (names, also) = an.apart(names);
            Sens::All {
                names,
                unknown: open.or(an.unknown).or(called.unknown),
                also: Also {
                    names: also,
                    unknown: an.unknown_also.or(called.unknown_also),
                },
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
    /// For the body `arena`, in the package instance `site` it is of.
    pub(crate) fn new(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        site: Option<Arc<Instance>>,
    ) -> Self {
        Self(Analyser::of_instance(db, project, arena, site))
    }

    /// The shape of the process that the concurrent statement `st` is
    /// equivalent to, if it is to one.
    pub(crate) fn equivalent(&mut self, st: &hir::Stmt) -> Option<Shape> {
        self.0.equivalent(st)
    }

    /// The set the rule constructs from the condition `e` of a wait
    /// statement without a sensitivity clause, a name in it that has more
    /// that is not known, and what is waited for besides.
    pub(crate) fn condition(&mut self, e: ExprId) -> (Vec<Lsp>, Option<Lsp>, Also) {
        let mut names = Vec::new();
        self.0.rule(e, &mut names);
        let (names, also) = self.0.set(names);
        let also = Also {
            names: also,
            unknown: self.0.undecided_also.take(),
        };
        (names, self.0.undecided.take(), also)
    }
}

/// A name of a signal that a rule adds to a set.
pub(super) struct Found {
    /// The expression at its root.
    root: ExprId,
    /// Its longest static prefix.
    pub(super) name: Lsp,
    /// Whether the text leaves it out (see [`Also`]).
    pub(super) also: bool,
}

/// An expression that the rule is applied to.
#[derive(Clone, Copy)]
struct Step {
    expr: ExprId,
    /// Whether the text leaves it out.
    also: bool,
    /// Whether it is in the prefix of an attribute that reads no signal. What
    /// the text leaves out there is not waited for.
    unread: bool,
}

/// Put names in the order of the text, each where it begins. Expressions are
/// numbered as they are written, operands before what applies to them, so
/// the first of a name is the one at its root.
pub(super) fn in_order(names: &mut [Found]) {
    names.sort_by_key(|n| n.root);
}

fn dedup(v: Vec<Lsp>) -> Vec<Lsp> {
    let mut seen = FastSet::default();
    v.into_iter().filter(|l| seen.insert(l.clone())).collect()
}

/// The attributes whose name denotes an implicit signal (LRM 16.2.4).
const SIGNAL_ATTRIBUTES: [&str; 4] = ["delayed", "stable", "quiet", "transaction"];

/// The other attributes whose value reads the signal of their prefix (LRM
/// 6.5.2). The rest looks at a type, a subtype, an index range, a name or the
/// driver of the process itself (16.2.2 to 16.2.5), or is the value of an
/// attribute specification (7.2).
const READING_ATTRIBUTES: [&str; 5] =
    ["event", "active", "last_event", "last_active", "last_value"];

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

/// The object of a name, or a step from it to a part of it.
#[derive(PartialEq, Eq, Hash)]
enum Link {
    /// The object, or an index that is the name of a declaration.
    Name(DeclKey),
    Field(String),
    Literal(String),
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
    statics: Statics<'a>,
    /// The first name of a signal whose longest static prefix is not known.
    pub(super) undecided: Option<Lsp>,
    /// The same for a name that the text leaves out.
    undecided_also: Option<Lsp>,
    /// Whether names of formal parameters are left out.
    pub(super) skip_parameters: bool,
    /// The first actual with the name of a signal that is associated with a
    /// formal that is not known, so that the rule of 11.3 for a call does not
    /// tell whether it adds the signal.
    pub(super) unknown: Option<Lsp>,
    /// The first place where what the text leaves out is not known.
    pub(super) unknown_also: Option<Lsp>,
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
        Self::of_instance(db, project, arena, None)
    }

    /// One for the package instance `site`, which the arena is of.
    pub(super) fn of_instance(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        site: Option<Arc<Instance>>,
    ) -> Self {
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
            statics: Statics::new(db, project, arena, site, crate::validate::is_generic),
            undecided: None,
            undecided_also: None,
            skip_parameters: false,
            unknown: None,
            unknown_also: None,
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

    /// Whether the attribute name `e` is one of [`READING_ATTRIBUTES`].
    fn is_reading(&self, e: ExprId) -> bool {
        matches!(self.expr(e), Expr::Attribute { designator: Some(n), .. }
            if READING_ATTRIBUTES.contains(&n.as_str()))
            && matches!(self.res.get(&e), Some(Res::PredefinedAttribute))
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
    /// (LRM 8.1); None for any other expression, with `skip_parameters` for a
    /// formal parameter, and where [`Self::undecided`] has it.
    pub(super) fn lsp(&mut self, e: ExprId) -> Option<Lsp> {
        let chain = self.chain(e);
        if chain.root != Root::Signal {
            return None;
        }
        self.static_prefix(&chain)
    }

    /// The longest static prefix of a name whose root is a signal. None where
    /// it is not known whether an index of the name is static, for which
    /// `undecided` has the name.
    fn static_prefix(&mut self, chain: &Chain) -> Option<Lsp> {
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
                    let mut ok = Some(true);
                    for a in &args {
                        let one = match a.actual {
                            Actual::Expr(x) => self.statics.is_static(x, slice),
                            _ => Some(false),
                        };
                        // One that is not static ends the prefix, whatever
                        // the others are.
                        ok = match (ok, one) {
                            (Some(false), _) | (_, Some(false)) => Some(false),
                            (None, _) | (_, None) => None,
                            _ => Some(true),
                        };
                    }
                    let Some(ok) = ok else {
                        let name = Lsp::at(self.arena, chain.links[0]);
                        self.undecided.get_or_insert(name);
                        return None;
                    };
                    ok
                }
                _ => true,
            };
            if !ok {
                break;
            }
            best = step;
        }
        Some(Lsp {
            arena: self.arena,
            expr: best,
            local: self.is_local(best),
            site: None,
        })
    }

    /// Whether what is not known here can be known of the package instance
    /// that the body is of.
    pub(super) fn is_shared(&mut self) -> bool {
        self.statics.is_shared()
    }

    /// Whether the name `e` is in a subprogram and names a declaration of a
    /// body.
    fn is_local(&self, e: ExprId) -> bool {
        matches!(self.arena, Arena::Body(BodyId::Subprogram(..)))
            && self.names_any(e, |k| {
                matches!(
                    k.arena,
                    Arena::Body(BodyId::Subprogram(..) | BodyId::Process(..))
                )
            })
    }

    /// Whether `f` holds for a declaration that `e` or an expression in it
    /// names.
    fn names_any(&self, e: ExprId, f: impl Fn(&DeclKey) -> bool) -> bool {
        let mut todo = vec![e];
        while let Some(e) = todo.pop() {
            self.db.note_steps("static name", 1);
            if let Some(Res::Def(Def::Decl(k))) = self.res.get(&e)
                && f(k)
            {
                return true;
            }
            match self.expr(e) {
                Expr::Subtype(s) => {
                    todo.push(s.mark);
                    if let Some(hir::Constraint::Range(r)) = s.constraint {
                        todo.push(r);
                    }
                }
                e => hir::expr_children(e, &mut todo),
            }
        }
        false
    }

    /// The name at the root of `name`.
    pub(super) fn root_of(&self, name: &Lsp) -> Lsp {
        Lsp::at(name.arena, self.chain(name.expr).end())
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
    /// their prefixes hold. What the rule gives for the index expressions that
    /// are so left out is marked as [`Found::also`], but for the prefix of an
    /// attribute that reads no signal (decision 0073). The rule
    /// has no form for a name of another object or of the result of a function
    /// call, nor for an external name, and takes only the actual of a call of
    /// an attribute. Beyond the text, the set takes what the rule gives for
    /// each expression in such a name and for the prefix of such an attribute,
    /// and the signal of an external name (decision 0061).
    fn rule(&mut self, e: ExprId, out: &mut Vec<Found>) {
        let mut stack = vec![Step {
            expr: e,
            also: false,
            unread: false,
        }];
        // The expressions the rule goes on with, in the order of the text.
        let mut next: Vec<Step> = Vec::new();
        while let Some(step) = stack.pop() {
            self.db.note_steps("sensitivity rule", 1);
            let of = |expr: ExprId| Step { expr, ..step };
            match self.expr(step.expr).clone() {
                Expr::Name(_)
                | Expr::Selected { .. }
                | Expr::External { .. }
                | Expr::Attribute { .. }
                | Expr::Apply { .. } => self.name_rule(step, &mut next, out),
                Expr::Aggregate(elements) => {
                    next.extend(elements.iter().map(|el| of(el.value)));
                }
                Expr::Qualified { operand, .. } | Expr::Unary { operand, .. } => {
                    next.push(of(operand));
                }
                Expr::Paren(x) => next.push(of(x)),
                Expr::Binary { lhs, rhs, .. } => next.extend([of(lhs), of(rhs)]),
                // A discrete range, of a slice or a loop.
                Expr::Range { left, right, .. } => next.extend([of(left), of(right)]),
                Expr::Subtype(hir::SubtypeIndication {
                    constraint: Some(hir::Constraint::Range(r)),
                    ..
                }) => next.push(of(r)),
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

    /// [`Self::rule`] for the name or call of `step`: what it adds to the set,
    /// and in `next` the expressions the rule is applied to in turn.
    fn name_rule(&mut self, step: Step, next: &mut Vec<Step>, out: &mut Vec<Found>) {
        let e = step.expr;
        let chain = self.chain(e);
        if chain.root == Root::Signal {
            let before = self.undecided.take();
            let l = self.static_prefix(&chain);
            if step.also {
                let open = self.undecided.take();
                self.undecided_also = self.undecided_also.take().or(open);
            }
            self.undecided = before.or(self.undecided.take());
            out.extend(l.map(|name| Found {
                root: chain.end(),
                name,
                also: step.also,
            }));
        }
        let applied = match self.expr(e) {
            Expr::Apply { prefix, args } => self.applied(e, *prefix, args),
            _ => Applied::Other,
        };
        // How many of the links have expressions that the text takes.
        let taken = match (chain.root, applied) {
            (Root::Other, _) | (_, Applied::Index) => chain.links.len(),
            (_, Applied::Slice) => 1,
            _ => 0,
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
                let unread = step.unread || !self.is_reading(a);
                if !(unread && step.also) {
                    next.push(Step {
                        expr: *prefix,
                        also: step.also,
                        unread,
                    });
                }
            }
        }
        for (i, &x) in chain.links.iter().enumerate().rev() {
            let is_left_out = i >= taken;
            // The expression after an attribute that is a signal is static.
            if is_left_out && (step.unread || self.implicit_signal(x).is_some()) {
                continue;
            }
            self.db.note_steps("sensitivity rule", 1);
            if let Expr::Apply { args, .. } = self.expr(x) {
                next.extend(args.iter().filter_map(|a| match a.actual {
                    Actual::Expr(expr) | Actual::Inertial(expr) => Some(Step {
                        expr,
                        also: step.also || is_left_out,
                        unread: step.unread,
                    }),
                    _ => None,
                }));
            }
        }
    }

    /// The names that a rule has found, each once and in the order of the
    /// text: those of the set, and those that the text leaves out.
    fn set(&self, mut names: Vec<Found>) -> (Vec<Lsp>, Vec<Lsp>) {
        in_order(&mut names);
        let (also, names): (Vec<Found>, Vec<Found>) = names.into_iter().partition(|n| n.also);
        let names = dedup(names.into_iter().map(|n| n.name).collect());
        let also = dedup(also.into_iter().map(|n| n.name).collect());
        let also = self.without(also, &names);
        (names, also)
    }

    /// [`Self::set`] for what a process and its subprograms read.
    fn apart(&self, names: Vec<Read>) -> (Vec<Lsp>, Vec<Lsp>) {
        let names = super::reads::once(names);
        let (also, names): (Vec<Read>, Vec<Read>) = names.into_iter().partition(|n| n.also);
        let names: Vec<Lsp> = names.into_iter().map(|n| n.name).collect();
        let also = also.into_iter().map(|n| n.name).collect();
        let also = self.without(also, &names);
        (names, also)
    }

    /// Those of `also` that `names` do not have, by themselves or as a part of
    /// one. Two names for the same part can look different, as with a constant
    /// as an index; both stay then, and the stages that know the values of the
    /// indexes look again.
    fn without(&self, mut also: Vec<Lsp>, names: &[Lsp]) -> Vec<Lsp> {
        if also.is_empty() {
            return also;
        }
        // Each part has a number, and one without has no name yet.
        let mut numbers: FastMap<(usize, Link), usize> = FastMap::default();
        let mut named = vec![false];
        let mut has = |n: &Lsp| {
            let Some(links) = self.parts(n) else {
                return false;
            };
            let mut at = 0;
            for l in links {
                at = *numbers.entry((at, l)).or_insert(named.len());
                if at == named.len() {
                    named.push(false);
                } else if named[at] {
                    return true;
                }
            }
            named[at] = true;
            false
        };
        for n in names {
            has(n);
        }
        also.retain(|n| !has(n));
        also
    }

    /// The object that `name` is of and the way to the part that it names, if
    /// it is in this arena and its indexes are literals or names.
    fn parts(&self, name: &Lsp) -> Option<Vec<Link>> {
        if name.arena != self.arena {
            return None;
        }
        let chain = self.chain(name.expr);
        let Some(Res::Def(Def::Decl(object))) = self.res.get(&chain.end()) else {
            return None;
        };
        let mut links = vec![Link::Name(object.clone())];
        for &x in chain.links.iter().rev().skip(1) {
            match self.expr(x) {
                Expr::Paren(_) => {}
                Expr::Selected {
                    suffix: Some(n), ..
                } => links.push(Link::Field(n.to_string())),
                Expr::Apply { prefix, args }
                    if self.applied(x, *prefix, args) == Applied::Index =>
                {
                    for a in args {
                        let Actual::Expr(i) = a.actual else {
                            return None;
                        };
                        links.push(match (self.expr(i), self.res.get(&i)) {
                            (Expr::Literal(l), _) => Link::Literal(format!("{l:?}")),
                            (_, Some(Res::Def(Def::Decl(k)))) => Link::Name(k.clone()),
                            _ => return None,
                        });
                    }
                }
                _ => return None,
            }
        }
        Some(links)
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
        self.all_rule_of(kind, out);
        self.unknown = self.unknown.take().or(self.undecided.take());
        self.unknown_also = self.unknown_also.take().or(self.undecided_also.take());
    }

    fn all_rule_of(&mut self, kind: &StmtKind, out: &mut Vec<Found>) {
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
                            found.retain(|f| !f.also);
                            self.unknown = self.unknown.take().or(found.pop().map(|f| f.name));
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
        crate::validate::actuals_of(
            self.db,
            self.project,
            &self.body.exprs,
            &self.facts,
            &self.res,
            e,
        )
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
        self.unknown_driver = self.unknown_driver.take().or(self.undecided.take());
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

    /// The shape of the process that `st` is equivalent to (LRM 11.4 to 11.6).
    /// None for a component instantiation, which elaboration tells from a call,
    /// and for the statements of other forms.
    fn equivalent(&mut self, st: &hir::Stmt) -> Option<Shape> {
        match &st.kind {
            StmtKind::SignalAssign { .. } | StmtKind::Assert { .. } | StmtKind::Call(_) => {
                Some(self.concurrent(&st.kind, st.postponed))
            }
            StmtKind::InstanceOrCall(e) if self.is_call(*e) => {
                Some(self.concurrent(&StmtKind::Call(*e), st.postponed))
            }
            _ => None,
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
                    unknown = open.into_iter().find(|n| !n.also).map(|n| n.name);
                }
                "call"
            }
            _ => "process",
        };
        let (names, also) = self.set(names);
        Shape {
            word,
            postponed,
            sensitivity: Sens::Implicit {
                names,
                guard,
                unknown,
                also: Also {
                    names: also,
                    unknown: self.undecided_also.take(),
                },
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
