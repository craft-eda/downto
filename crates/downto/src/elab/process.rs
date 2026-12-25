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
//! selected name of a record element when its prefix is. A class that the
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
use crate::resolve::{Arena, Def, Defer, Res, Site};
use crate::ty::Overload;
use std::sync::Arc;

/// The longest static prefix of a name in an arena; with `attribute`, the
/// implicit signal that attribute of the prefix denotes (LRM 10.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lsp {
    pub arena: Arena,
    pub expr: ExprId,
    pub attribute: Option<Name>,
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
    /// `all`, with the set the rules of 11.3 construct.
    All(Vec<Lsp>),
    /// The sensitivity clause of the final wait statement of an equivalent
    /// process (11.4 to 11.6); `guard` when it holds the signal GUARD of a
    /// guarded assignment.
    Implicit { names: Vec<Lsp>, guard: bool },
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
pub(super) fn shapes(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<Shapes> {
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
            body: None,
        });
    };
    let id = BodyId::Process(unit, ast);
    let body = hir::body(db, id);
    // The process body and the subprogram bodies declared in it, at any
    // depth: a signal assignment in a procedure declared in the process
    // affects a driver of the process (LRM 10.5.2.2, 14.7.2), and the
    // set `all` constructs takes in the subprograms the process is the
    // parent of (11.3).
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
    let mut all = Vec::new();
    let want_all = matches!(body.sensitivity, Some(Sensitivity::All));
    for (n, b) in bodies.iter().enumerate() {
        let mut an = Analyser::new(db, project, Arena::Body(*b));
        // Within a subprogram, the formal signal parameters of it and of
        // its parents are left out (11.3); its drivers are those of the
        // actuals the calls associate with them (4.2.2.3).
        an.skip_parameters = n > 0;
        let from = all.len();
        for st in an.body.clone().stmts.iter() {
            an.drivers(&st.kind, &mut drivers);
            if want_all {
                an.all_rule(&st.kind, &mut all);
            }
        }
        // The names in the order of the text: expressions are numbered as
        // they are written.
        all[from..].sort_by_key(|l| l.expr);
        db.note_steps("process shape", an.body.stmts.len());
    }
    let sensitivity = match &body.sensitivity {
        None => Sens::None,
        Some(Sensitivity::All) => Sens::All(dedup(all)),
        Some(Sensitivity::List(list)) => {
            let mut an = Analyser::new(db, project, Arena::Body(id));
            Sens::List(dedup(list.iter().filter_map(|e| an.listed(*e)).collect()))
        }
    };
    Arc::new(Shape {
        word: "process",
        postponed: false,
        sensitivity,
        drivers: dedup(drivers),
        body: Some(id),
    })
}

fn dedup(v: Vec<Lsp>) -> Vec<Lsp> {
    let mut seen = crate::base::FastSet::default();
    v.into_iter().filter(|l| seen.insert(l.clone())).collect()
}

/// The attributes whose name denotes an implicit signal (LRM 16.2.4).
const SIGNAL_ATTRIBUTES: [&str; 4] = ["delayed", "stable", "quiet", "transaction"];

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

struct Analyser<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    body: Arc<hir::Body>,
    facts: Arc<crate::infer::Inferred>,
    res: FastMap<ExprId, Res>,
    classes: Classes<'a>,
    /// Whether names of formal parameters are left out.
    skip_parameters: bool,
}

impl<'a> Analyser<'a> {
    fn new(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        let Arena::Body(b) = arena else {
            unreachable!("statements live in bodies")
        };
        let resolved = crate::ty::narrowed(db, project, arena);
        let mut res = FastMap::default();
        for u in &resolved.uses {
            if let Site::Expr(a, e) = &u.site
                && *a == arena
            {
                res.entry(*e).or_insert_with(|| u.res.clone());
            }
        }
        Self {
            db,
            project,
            arena,
            body: hir::body(db, b),
            facts: crate::infer::infer_arena(db, project, arena),
            res,
            classes: Classes::new(db, project, arena),
            skip_parameters: false,
        }
    }

    fn expr(&self, e: ExprId) -> &Expr {
        self.body.expr(e)
    }

    fn via(&self, e: ExprId) -> Option<&Via> {
        match self.facts.facts.get(e.0 as usize) {
            Some(Fact::Typed(t)) => Some(&t.via),
            _ => None,
        }
    }

    /// Whether `label : name ;` is a procedure call.
    fn is_call(&self, e: ExprId) -> bool {
        matches!(self.via(e), Some(Via::Overload(_)))
    }

    /// The signal a name denotes at its root, if it is one: the root name
    /// and the object.
    fn signal_root(&self, e: ExprId) -> Option<crate::infer::Denotes> {
        let mut e = e;
        loop {
            self.db.note_steps("signal root", 1);
            match self.expr(e) {
                Expr::Paren(x) => e = *x,
                Expr::Apply { prefix, .. }
                    if matches!(self.via(e), Some(Via::Index | Via::Slice)) =>
                {
                    e = *prefix
                }
                Expr::Selected { prefix, .. }
                    if matches!(self.res.get(&e), Some(Res::Deferred(Defer::Field))) =>
                {
                    e = *prefix
                }
                // The object of an external signal name (LRM 8.7), which
                // elaboration binds.
                Expr::External {
                    class: crate::hir::ExternalClass::Signal,
                    ..
                } => {
                    return Some(crate::infer::external_denotes(
                        crate::hir::ExternalClass::Signal,
                    ));
                }
                Expr::Name(_) | Expr::Selected { .. } => {
                    let Some(Res::Def(Def::Decl(k))) = self.res.get(&e) else {
                        return None;
                    };
                    let d = decl_denotes(self.db, self.project, k);
                    return match &d {
                        Denotes::Object(o) if o.class == ObjClass::Signal => Some(d),
                        _ => None,
                    };
                }
                _ => return None,
            }
        }
    }

    /// The longest static prefix of `e`, a name whose root is a signal
    /// (LRM 8.1); None for any other expression and, with
    /// `skip_parameters`, for a formal parameter.
    fn lsp(&mut self, e: ExprId) -> Option<ExprId> {
        match self.root(e) {
            Root::Signal => self.static_prefix(e),
            Root::Skipped | Root::Other => None,
        }
    }

    /// What is at the root of the name `e`, and of every prefix of it.
    fn root(&self, e: ExprId) -> Root {
        match self.signal_root(e) {
            Some(Denotes::Object(o)) => {
                if self.skip_parameters && o.origin == Origin::Parameter {
                    Root::Skipped
                } else {
                    Root::Signal
                }
            }
            Some(_) => Root::Skipped,
            None => Root::Other,
        }
    }

    /// The longest static prefix of `e`, a name whose root is a signal.
    fn static_prefix(&mut self, e: ExprId) -> Option<ExprId> {
        // The chain from the name to its root.
        let mut chain = vec![e];
        let mut x = e;
        loop {
            let next = match self.expr(x) {
                Expr::Paren(p) => *p,
                Expr::Apply { prefix, .. }
                    if matches!(self.via(x), Some(Via::Index | Via::Slice)) =>
                {
                    *prefix
                }
                Expr::Selected { prefix, .. }
                    if matches!(self.res.get(&x), Some(Res::Deferred(Defer::Field))) =>
                {
                    *prefix
                }
                _ => break,
            };
            chain.push(next);
            x = next;
        }
        // From the root outwards, the longest prefix all of whose index
        // expressions and discrete ranges are static.
        let mut best = *chain.last()?;
        for &step in chain.iter().rev().skip(1) {
            let ok = match self.expr(step).clone() {
                Expr::Apply { args, .. } => {
                    let slice = matches!(self.via(step), Some(Via::Slice));
                    args.iter().all(|a| match a.actual {
                        Actual::Expr(x) => {
                            let c = if slice {
                                self.classes.range(x)
                            } else {
                                self.classes.expr(x)
                            };
                            c != StaticClass::None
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
        Some(best)
    }

    fn at(&self, expr: ExprId, attribute: Option<Name>) -> Lsp {
        Lsp {
            arena: self.arena,
            expr,
            attribute,
        }
    }

    /// A name of a sensitivity list: a signal or an implicit signal of an
    /// attribute (LRM 10.2, 11.3).
    fn listed(&mut self, e: ExprId) -> Option<Lsp> {
        let (prefix, designator) = match self.expr(e).clone() {
            Expr::Attribute {
                prefix, designator, ..
            } => (prefix, designator),
            Expr::Apply { prefix: p, .. } => match self.expr(p).clone() {
                Expr::Attribute {
                    prefix, designator, ..
                } => (prefix, designator),
                _ => return self.lsp(e).map(|l| self.at(l, None)),
            },
            _ => return self.lsp(e).map(|l| self.at(l, None)),
        };
        match designator {
            Some(n) if SIGNAL_ATTRIBUTES.contains(&n.as_str()) => {
                self.lsp(prefix).map(|l| self.at(l, Some(n)))
            }
            _ => None,
        }
    }

    /// The rule of LRM 10.2 that constructs a sensitivity set from an
    /// expression.
    fn rule(&mut self, e: ExprId, out: &mut Vec<Lsp>) {
        // Each expression with what is at its root, where the name it is the
        // prefix of told: walking to the root again from each prefix would
        // take work that grows with the square of the links.
        let mut stack = vec![(e, None)];
        while let Some((e, root)) = stack.pop() {
            self.db.note_steps("sensitivity rule", 1);
            let expr = self.expr(e).clone();
            match &expr {
                Expr::Name(_) | Expr::Selected { .. } | Expr::External { .. } => {
                    let root = root.unwrap_or_else(|| self.root(e));
                    if root == Root::Signal {
                        if let Some(l) = self.static_prefix(e) {
                            out.push(self.at(l, None));
                        }
                    } else if let Expr::Selected { prefix, .. } = &expr
                        && matches!(self.res.get(&e), Some(Res::Deferred(Defer::Field)))
                    {
                        // A field of a function result.
                        stack.push((*prefix, Some(root)));
                    }
                }
                Expr::Attribute {
                    prefix, designator, ..
                } => match designator {
                    Some(n) if SIGNAL_ATTRIBUTES.contains(&n.as_str()) => {
                        if let Some(l) = self.lsp(*prefix) {
                            out.push(self.at(l, Some(n.clone())));
                        }
                    }
                    _ => stack.push((*prefix, None)),
                },
                Expr::Apply { prefix, args } => {
                    match self.via(e) {
                        Some(Via::Index | Via::Slice) => {
                            match root.unwrap_or_else(|| self.root(e)) {
                                Root::Signal => {
                                    if let Some(l) = self.static_prefix(e) {
                                        out.push(self.at(l, None));
                                    }
                                }
                                Root::Skipped => {}
                                Root::Other => stack.push((*prefix, Some(Root::Other))),
                            }
                        }
                        _ => {
                            // A call, a conversion or an attribute with an
                            // argument: the prefix of an attribute as an
                            // attribute name, the actuals as expressions.
                            if let Expr::Attribute { .. } = self.expr(*prefix) {
                                stack.push((*prefix, None));
                            }
                        }
                    }
                    for a in args {
                        if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                            stack.push((x, None));
                        }
                    }
                }
                Expr::Aggregate(elements) => {
                    for el in elements {
                        stack.push((el.value, None));
                    }
                }
                Expr::Qualified { operand, .. } => stack.push((*operand, None)),
                Expr::Paren(x) => stack.push((*x, None)),
                Expr::Unary { operand, .. } => stack.push((*operand, None)),
                Expr::Binary { lhs, rhs, .. } => {
                    stack.push((*rhs, None));
                    stack.push((*lhs, None));
                }
                Expr::Range { left, right, .. } => {
                    stack.push((*right, None));
                    stack.push((*left, None));
                }
                _ => {}
            }
        }
    }

    /// The rule applied to the index expressions and discrete ranges of a
    /// target, and of aggregate targets' names (LRM 11.3).
    fn target_rule(&mut self, e: ExprId, out: &mut Vec<Lsp>) {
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
                _ => {}
            }
        }
    }

    fn waveform_rule(&mut self, w: &Waveform, out: &mut Vec<Lsp>) {
        if let Waveform::Elements(els) = w {
            // A time expression after a value is left out (11.6 e).
            for (v, _) in els {
                self.rule(*v, out);
            }
        }
    }

    fn choices_rule(&mut self, choices: &[Choice], out: &mut Vec<Lsp>) {
        for c in choices {
            if let Choice::Expr(x) = c {
                self.rule(*x, out);
            }
        }
    }

    fn waveforms_rule(&mut self, value: &Waveforms, out: &mut Vec<Lsp>) {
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

    fn values_rule(&mut self, value: &hir::Values, out: &mut Vec<Lsp>) {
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
    fn all_rule(&mut self, kind: &StmtKind, out: &mut Vec<Lsp>) {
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
                    if matches!(mode, Some(Mode::In | Mode::Inout)) {
                        self.rule(x, out);
                    }
                }
            }
            _ => {}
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
        let formals = self.formals(e);
        // The formals by name, for named association.
        let by_name: crate::ir::FastMap<&Name, usize> = formals
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Some((p.0.as_ref()?, i)))
            .collect();
        let mut out = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let Actual::Expr(x) = a.actual else { continue };
            let f = match a.formal {
                None => formals.get(i),
                Some(f) => {
                    let mut f = f;
                    // A formal part with a conversion names its formal
                    // inside.
                    while let Expr::Apply { args, .. } = self.expr(f) {
                        match args.first().map(|a| &a.actual) {
                            Some(Actual::Expr(x)) => f = *x,
                            _ => break,
                        }
                    }
                    match self.expr(f) {
                        Expr::Name(n) => by_name.get(&n).and_then(|&i| formals.get(i)),
                        _ => None,
                    }
                }
            };
            out.push((x, f.map(|p| (p.1, p.2))));
        }
        out
    }

    /// The formals of the procedure a call names: name, mode, and whether
    /// of class signal.
    fn formals(&self, e: ExprId) -> Vec<(Option<Name>, Mode, bool)> {
        let Some(Via::Overload(Overload::Decl(k))) = self.via(e) else {
            return Vec::new();
        };
        let base = k.uninstantiated();
        let (file, ast, key) = crate::infer::split(base.arena);
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let Some(d) = table.find(&base) else {
            return Vec::new();
        };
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
        tree.parameters(d)
            .into_iter()
            .map(|p| {
                let decl = tree.decl(p);
                match decl.kind {
                    DeclKind::InterfaceObject { class, mode, .. } => {
                        (decl.name.clone(), mode, class == hir::ObjectClass::Signal)
                    }
                    _ => (decl.name.clone(), Mode::In, false),
                }
            })
            .collect()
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
                if let Some(l) = self.lsp(e) {
                    out.push(self.at(l, None));
                }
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
            if matches!(formal, Some((Mode::Out | Mode::Inout, true))) {
                self.target(x, out);
            }
        }
    }

    /// The shape of a concurrent statement equivalent to a process.
    fn concurrent(&mut self, kind: &StmtKind, postponed: bool) -> Shape {
        let mut drivers = Vec::new();
        let mut names = Vec::new();
        let mut guard = false;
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
                for (x, mode) in &actuals {
                    if matches!(mode, Some(Mode::In | Mode::Inout) | None) {
                        self.rule(*x, &mut any);
                    }
                }
                if !any.is_empty() {
                    for (x, _) in &actuals {
                        self.rule(*x, &mut names);
                    }
                }
                "call"
            }
            _ => "process",
        };
        Shape {
            word,
            postponed,
            sensitivity: Sens::Implicit {
                names: dedup(names),
                guard,
            },
            drivers: dedup(drivers),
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
