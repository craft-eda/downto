//! Calls of subprograms with a body (WS-9).
//!
//! A call is executed where it stands. The parameters are bound, the local
//! objects get their initial values, the statements of the body follow, and what
//! `return` leaves is joined like the jumps out of a loop ([`super::flow`]). The
//! variables of a subprogram have slots like those of the process, and so has the
//! result of a function. They get back what they had when the call ends, so none
//! of them is a store, and a recursion finds those of the call around it.
//!
//! The calls in the expressions of a statement come before the statement, each
//! after those in its arguments. A function has no effect but its result, so it
//! does not matter when it is called. Where the source evaluates a call only if
//! a value before it does not decide, it is left out if that is known to decide.
use super::flow::{Goal, Names};
use super::parts::{Assigned, Part};
use super::process::{Held, New, Run, Slot, Task};
use super::settled::Check;
use super::stored::STATE;
use super::{Body, Call, Callee, Class, Faults, Lower, Piece, edges, later};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, BinaryOp, Bounds, ExprId, ExprKind, Init, Known, Mode, ObjectId, ObjectKind, Operation,
    ParameterClass, Scheme, SpanId, StmtId, StmtKind, SubprogramKind, TypeKind, Unit, Value,
};
use crate::word::model::{self, Driven, Reason, StateId};
use crate::word::names::{Name, Shape, overlap, shown};

/// What a parameter or another object of a subprogram stands for in a call.
pub(super) struct Actual {
    /// What a read of it gives; none with a fault.
    pub value: Option<ExprId>,
    /// The signal that a parameter is associated with, seen as the parameter.
    pub signal: Option<Name>,
}

/// What each object stands for that is no variable.
pub(super) type Bound = FastMap<ObjectId, Actual>;

/// A step before the execution of a statement.
#[derive(Clone, Copy)]
pub(super) enum Step {
    Call(ExprId),
    /// Go on with the step `to` if the value `left` is `decides`.
    Skip {
        left: ExprId,
        decides: bool,
        to: usize,
    },
}

/// An operation that evaluates its right operand only where the left one does not
/// decide.
pub(super) struct Short {
    pub left: ExprId,
    pub right: ExprId,
    /// The value of the left operand that decides, and the result then.
    pub decides: bool,
    pub result: bool,
    pub ty: design::TypeId,
}

/// Steps in [`Calls::list`], from the first to the one behind the last.
#[derive(Clone, Copy)]
pub(super) struct Steps(u32, u32);

/// What is left to do for a call.
#[derive(Clone, Copy)]
pub(super) enum Do<'a> {
    /// Execute the calls before a statement or expression. A variable from
    /// before the run decides about those before the step with the number.
    Steps(Steps, usize),
    /// Elaborate the local objects of the innermost call.
    Locals(&'a [ObjectId]),
    /// Give one of them its value, whose calls are done.
    Local(ObjectId, ExprId),
    /// End the innermost call.
    Leave,
}

/// The calls of a unit.
#[derive(Default)]
pub(super) struct Calls {
    /// Whether each expression has a call of a subprogram with a body in it;
    /// empty where none has.
    exprs: Vec<bool>,
    /// Whether the unit calls a subprogram.
    any: bool,
    /// The subprogram that has each object.
    owner: FastMap<ObjectId, usize>,
    /// What comes before each statement and each other expression.
    steps: FastMap<StmtId, Option<Steps>>,
    alone: FastMap<ExprId, Option<Steps>>,
    list: Vec<Step>,
    /// The subprograms that each one calls itself.
    below: FastMap<usize, Vec<usize>>,
}

/// A call that is executed.
pub(super) struct Activation {
    /// The number of the subprogram.
    of: usize,
    /// The expression that has the result.
    result: Option<ExprId>,
    span: SpanId,
    /// The number of frames and loops around it.
    frames: usize,
    pub loops: usize,
    /// What its slots and objects had before, and what else is to be put back.
    slots: Vec<(usize, Slot)>,
    bound: Vec<(ObjectId, Option<Actual>)>,
    results: FastMap<ExprId, Option<ExprId>>,
    latest: Option<usize>,
    function: Option<usize>,
    shared: usize,
    outer: Option<SpanId>,
    /// Whether a variable from before the run decides about it.
    late: bool,
    /// The variables that get the values of parameters in the end.
    out: Vec<Out>,
}

struct Out {
    formal: ObjectId,
    target: ExprId,
    /// The index expressions of the target with their values at the call.
    indexes: Vec<(ExprId, Option<ExprId>)>,
}

/// A variable that is associated with a composite parameter: whether that is a
/// copy is not said (LRM 4.2.2.2).
pub(super) struct Shared {
    of: Driven,
    part: Vec<design::Selector>,
    /// The call that has the variable.
    of_call: Option<usize>,
    written: bool,
}

/// The state of the calls of an execution.
#[derive(Default)]
pub(super) struct Active {
    pub list: Vec<Activation>,
    /// The results of the calls before the statement of the innermost call.
    pub results: FastMap<ExprId, Option<ExprId>>,
    /// The last call of each subprogram, and the innermost one of a function.
    latest: FastMap<usize, usize>,
    function: Option<usize>,
    shared: Vec<Shared>,
    /// Whether an assertion is looked at.
    pub asserts: bool,
}

impl Active {
    /// Whether a variable from before the run decides about the innermost call,
    /// if none of the `frames` is in it.
    pub fn around(&self, frames: usize) -> Option<bool> {
        let a = self.list.last().filter(|a| a.frames == frames)?;
        Some(a.late)
    }
}

impl Calls {
    pub fn new(unit: &Unit) -> Self {
        let mut out = Self::default();
        if unit.subprograms.is_empty() {
            return out;
        }
        out.any = true;
        for (i, s) in unit.subprograms.iter().enumerate() {
            let own = s.parameters.iter().map(|p| p.object);
            out.owner
                .extend(own.chain(s.locals.iter().copied()).map(|o| (o, i)));
        }
        let own = |k: &ExprKind| {
            matches!(k, ExprKind::Call(Call { callee: Callee::Subprogram(s), .. })
                if matches!(unit.subprograms[s.index()].body, Body::Statements(_)))
        };
        let mut exprs: Vec<bool> = unit.exprs.iter().map(|e| own(&e.kind)).collect();
        if exprs.contains(&true) {
            // Each stands after its operands.
            let mut below = Vec::new();
            for (i, e) in unit.exprs.iter().enumerate() {
                below.clear();
                super::operands(&e.kind, &mut below);
                exprs[i] = exprs[i] || below.iter().any(|b| exprs[b.index()]);
            }
            out.exprs = exprs;
        }
        out
    }

    pub fn has(&self, e: ExprId) -> bool {
        self.exprs.get(e.index()).copied().unwrap_or(false)
    }

    /// Keep the steps of a statement or expression.
    fn keep(&mut self, steps: Vec<Step>) -> Option<Steps> {
        let first = self.list.len();
        self.list.extend(steps.into_iter().map(|s| match s {
            Step::Skip { left, decides, to } => Step::Skip {
                left,
                decides,
                to: first + to,
            },
            s => s,
        }));
        (self.list.len() > first).then_some(Steps(first as u32, self.list.len() as u32))
    }
}

/// The driver that stands for the result of the function `s`.
fn result(s: usize) -> Driven {
    Driven::State(StateId(u32::MAX - s as u32))
}

/// The statements within another one.
fn inner<'a>(s: &'a StmtKind, todo: &mut Vec<&'a [StmtId]>) {
    match s {
        StmtKind::If {
            branches,
            otherwise,
        } => {
            todo.push(otherwise);
            todo.extend(branches.iter().rev().map(|b| b.body.as_slice()));
        }
        StmtKind::Case { alternatives, .. } => {
            todo.extend(alternatives.iter().rev().map(|a| a.body.as_slice()));
        }
        StmtKind::Loop { body, .. } => todo.push(body),
        _ => {}
    }
}

/// The expressions of a statement, those of the statements in it not included,
/// in the order of the source.
fn exprs_of(s: &StmtKind) -> Vec<ExprId> {
    let mut out = Vec::new();
    match s {
        StmtKind::Wait {
            on,
            also,
            until,
            timeout,
        } => {
            out.extend(on.iter().chain(also));
            out.extend(until.iter().chain(timeout));
        }
        StmtKind::Assert {
            condition,
            report,
            severity,
        } => {
            out.push(*condition);
            out.extend(report.iter().chain(severity));
        }
        StmtKind::Report { message, severity } => {
            out.push(*message);
            out.extend(severity);
        }
        StmtKind::SignalAssign {
            target, waveform, ..
        } => {
            out.push(*target);
            out.extend(waveform.iter().filter_map(|w| w.value));
        }
        StmtKind::VariableAssign { target, value } => out.extend([*target, *value]),
        StmtKind::Force { target, value, .. } => out.extend([*target, *value]),
        StmtKind::Release { target, .. } => out.push(*target),
        StmtKind::Call(c) => out.extend(c.arguments.iter().flatten()),
        StmtKind::If { branches, .. } => out.extend(branches.iter().map(|b| b.condition)),
        StmtKind::Case { selector, .. } => out.push(*selector),
        StmtKind::Loop { scheme, .. } => match scheme {
            Scheme::While(c) => out.push(*c),
            Scheme::For {
                range: Bounds::Dynamic(r),
                ..
            } => crate::word::expr::range_operands(r, &mut out),
            _ => {}
        },
        StmtKind::Next { condition, .. } | StmtKind::Exit { condition, .. } => {
            out.extend(condition);
        }
        StmtKind::Return { value } => out.extend(value),
        StmtKind::Null | StmtKind::Unknown(_) => {}
    }
    out
}

impl Run<'_> {
    /// The call that has the object `o` now; none for one of the process.
    fn call_of(&self, calls: &Calls, o: ObjectId) -> Option<usize> {
        let s = calls.owner.get(&o)?;
        self.calls.latest.get(s).copied()
    }
}

impl<'a> Lower<'a> {
    fn is_pure(&self, c: &Call) -> bool {
        let Callee::Subprogram(s) = c.callee else {
            return true;
        };
        let kind = &self.unit.subprograms[s.index()].kind;
        matches!(kind, SubprogramKind::Function { pure: true, .. })
    }

    /// Add the subprograms called in the expression `e`, and whether one of them
    /// is no pure function.
    fn called(&self, e: ExprId, out: &mut Vec<usize>) -> bool {
        let mut impure = false;
        let mut todo = vec![e];
        while let Some(e) = todo.pop() {
            if !self.calls.has(e) {
                continue;
            }
            let kind = &self.unit.exprs[e.index()].kind;
            if let ExprKind::Call(c) = kind {
                if let Callee::Subprogram(s) = c.callee {
                    out.push(s.index());
                }
                impure |= !self.is_pure(c);
            }
            super::operands(kind, &mut todo);
        }
        impure
    }

    /// The subprograms with a body that `body` calls itself.
    fn called_in(&self, body: &'a [StmtId], out: &mut Vec<usize>) {
        let mut todo = vec![body];
        while let Some(list) = todo.pop() {
            for s in list {
                let s = &self.unit.stmts[s.index()].kind;
                if let StmtKind::Call(c) = s
                    && let Callee::Subprogram(s) = c.callee
                {
                    out.push(s.index());
                }
                for e in exprs_of(s) {
                    self.called(e, out);
                }
                inner(s, &mut todo);
            }
        }
        let is_body = |s: &usize| matches!(self.unit.subprograms[*s].body, Body::Statements(_));
        out.retain(is_body);
        out.sort_unstable();
        out.dedup();
    }

    /// The subprograms that `body` can call, those that they call included.
    pub(super) fn reached(&mut self, body: &'a [StmtId]) -> Vec<usize> {
        if !self.calls.any {
            return Vec::new();
        }
        let mut out = Vec::new();
        self.called_in(body, &mut out);
        let mut seen: FastSet<usize> = out.iter().copied().collect();
        let mut next = 0;
        while let Some(&s) = out.get(next) {
            next += 1;
            let below = match self.calls.below.get(&s) {
                Some(b) => b.clone(),
                None => {
                    let sub = &self.unit.subprograms[s];
                    let mut list = Vec::new();
                    if let Body::Statements(body) = &sub.body {
                        self.called_in(body, &mut list);
                    }
                    for o in &sub.locals {
                        if let Some(Init::Expr(e)) = self.unit.objects[o.index()].init {
                            self.called(e, &mut list);
                        }
                    }
                    self.calls.below.insert(s, list.clone());
                    list
                }
            };
            out.extend(below.iter().copied().filter(|b| seen.insert(*b)));
        }
        out.sort_unstable();
        out
    }

    /// Whether `body` has a call in an expression, or what depends on an index
    /// range that is not static in the design.
    pub(super) fn has_call(&self, body: &'a [StmtId]) -> bool {
        if self.calls.exprs.is_empty() && self.measures.is_empty() {
            return false;
        }
        let is_found = |e: ExprId| self.calls.has(e) || self.measures.get(e.index()) == Some(&true);
        let mut todo = vec![body];
        while let Some(list) = todo.pop() {
            for s in list {
                let s = &self.unit.stmts[s.index()].kind;
                if exprs_of(s).iter().any(|e| is_found(*e)) {
                    return true;
                }
                inner(s, &mut todo);
            }
        }
        false
    }

    /// The first wait statement in the subprograms `list`.
    pub(super) fn waits_in(&self, list: &[usize]) -> Option<SpanId> {
        for s in list {
            let Body::Statements(body) = &self.unit.subprograms[*s].body else {
                continue;
            };
            let mut todo = vec![body.as_slice()];
            while let Some(list) = todo.pop() {
                for s in list {
                    let s = &self.unit.stmts[s.index()];
                    if let StmtKind::Wait { .. } = s.kind {
                        return Some(s.span);
                    }
                    inner(&s.kind, &mut todo);
                }
            }
        }
        None
    }

    /// Whether the object is a parameter that is a signal.
    pub(super) fn is_signal_parameter(&self, o: ObjectId) -> bool {
        let Some(s) = self.calls.owner.get(&o) else {
            return false;
        };
        let mut list = self.unit.subprograms[*s].parameters.iter();
        list.any(|p| p.object == o && p.class == ParameterClass::Signal)
    }

    /// The variables of the subprograms `list` as parts that are assigned, and
    /// the results of the functions among them.
    pub(super) fn own_objects(&self, list: &[usize], names: &mut Names) {
        let mut add = |of: Driven, ty: Known<design::TypeId>, span: SpanId| {
            let Known::Known(ty) = ty else { return };
            names.push((
                of,
                ty.into(),
                vec![Assigned {
                    part: Part::whole(),
                    dynamic: false,
                    span,
                }],
            ));
        };
        for &s in list {
            let sub = &self.unit.subprograms[s];
            let is_copied = |p: &&design::Parameter| {
                p.class == ParameterClass::Variable && p.mode != Some(Mode::In)
            };
            let formals = sub.parameters.iter().filter(is_copied).map(|p| p.object);
            let locals = sub.locals.iter().copied().filter(|o| {
                let kind = &self.unit.objects[o.index()].kind;
                matches!(kind, ObjectKind::Variable { .. })
            });
            for o in formals.chain(locals) {
                let of = &self.unit.objects[o.index()];
                add(Driven::Object(o), of.ty, of.span);
            }
            if let SubprogramKind::Function { result: ty, .. } = sub.kind {
                add(result(s), ty, sub.span);
            }
        }
    }

    /// What comes before the statement `s`, if it has calls.
    pub(super) fn before(&mut self, s: StmtId) -> Option<Steps> {
        if self.calls.exprs.is_empty() {
            return None;
        }
        if let Some(steps) = self.calls.steps.get(&s) {
            return *steps;
        }
        let kind = &self.unit.stmts[s.index()].kind;
        let mut list = exprs_of(kind);
        list.retain(|e| self.calls.has(*e));
        let mut steps = Vec::new();
        match kind {
            // It is evaluated before each iteration.
            StmtKind::Loop {
                scheme: Scheme::While(_),
                ..
            } => {}
            StmtKind::If { branches, .. } => {
                let mut skips = Vec::new();
                for (i, b) in branches.iter().enumerate() {
                    self.schedule(b.condition, &mut steps);
                    let more = branches[i + 1..].iter();
                    if !more.clone().any(|b| self.calls.has(b.condition)) {
                        break;
                    }
                    if !self.has_edge(b.condition) {
                        skips.push(steps.len());
                        steps.push(Step::Skip {
                            left: b.condition,
                            decides: true,
                            to: 0,
                        });
                    }
                }
                let end = steps.len();
                for i in skips {
                    if let Step::Skip { to, .. } = &mut steps[i] {
                        *to = end;
                    }
                }
            }
            StmtKind::Assert { .. } | StmtKind::Report { .. } => {
                // A pure function has no effect there.
                list.retain(|e| self.called(*e, &mut Vec::new()));
                list.iter().for_each(|e| self.schedule(*e, &mut steps));
            }
            _ => list.iter().for_each(|e| self.schedule(*e, &mut steps)),
        }
        let steps = self.calls.keep(steps);
        self.calls.steps.insert(s, steps);
        steps
    }

    /// The same for an expression that is evaluated alone.
    pub(super) fn before_value(&mut self, e: ExprId) -> Option<Steps> {
        if !self.calls.has(e) {
            return None;
        }
        if let Some(steps) = self.calls.alone.get(&e) {
            return *steps;
        }
        let mut steps = Vec::new();
        self.schedule(e, &mut steps);
        let steps = self.calls.keep(steps);
        self.calls.alone.insert(e, steps);
        steps
    }

    /// Whether the left operand of `e` can decide that the right one is not
    /// evaluated. That holds for `and`, `or`, `nand` and `nor` of BOOLEAN and BIT
    /// (LRM 9.2.2).
    pub(super) fn short(&self, e: ExprId) -> Option<Short> {
        let x = &self.unit.exprs[e.index()];
        let ExprKind::Call(c) = &x.kind else {
            return None;
        };
        let (Callee::Operation(Operation::Binary(op)), [Some(left), Some(right)]) =
            (&c.callee, c.arguments.as_slice())
        else {
            return None;
        };
        let (decides, result) = match op {
            BinaryOp::And => (false, false),
            BinaryOp::Or => (true, true),
            BinaryOp::Nand => (false, true),
            BinaryOp::Nor => (true, false),
            _ => return None,
        };
        let ty = *x.ty.known()?;
        matches!(self.types.get(ty).kind, TypeKind::Enumeration { .. }).then_some(Short {
            left: *left,
            right: *right,
            decides,
            result,
            ty,
        })
    }

    /// Add the calls in `e` to `out`, each after those it needs.
    fn schedule(&self, e: ExprId, out: &mut Vec<Step>) {
        enum Task {
            Enter(ExprId),
            Call(ExprId),
            /// Between the operands of a [`Short`].
            Skip(ExprId, bool),
            Land(usize),
        }
        let mut todo = vec![Task::Enter(e)];
        let mut below = Vec::new();
        while let Some(task) = todo.pop() {
            let e = match task {
                Task::Enter(e) => e,
                Task::Call(e) => {
                    out.push(Step::Call(e));
                    continue;
                }
                Task::Skip(left, decides) => {
                    // What is under it stands above its landing.
                    let at = todo.len() - 2;
                    todo[at] = Task::Land(out.len());
                    out.push(Step::Skip {
                        left,
                        decides,
                        to: 0,
                    });
                    continue;
                }
                Task::Land(at) => {
                    let end = out.len();
                    if let Some(Step::Skip { to, .. }) = out.get_mut(at) {
                        *to = end;
                    }
                    continue;
                }
            };
            if !self.calls.has(e) {
                continue;
            }
            if let Some(s) = self.short(e)
                && self.calls.has(s.right)
                && !self.has_edge(s.left)
            {
                todo.extend([
                    Task::Land(usize::MAX),
                    Task::Enter(s.right),
                    Task::Skip(s.left, s.decides),
                    Task::Enter(s.left),
                ]);
                continue;
            }
            let kind = &self.unit.exprs[e.index()].kind;
            if let ExprKind::Call(Call {
                callee: Callee::Subprogram(s),
                ..
            }) = kind
                && let Body::Statements(_) = self.unit.subprograms[s.index()].body
            {
                todo.push(Task::Call(e));
            }
            below.clear();
            super::operands(kind, &mut below);
            todo.extend(below.iter().rev().map(|b| Task::Enter(*b)));
        }
    }

    /// Execute the `steps`. False if that takes too many steps.
    fn next_step(
        &mut self,
        run: &mut Run<'a>,
        Steps(at, end): Steps,
        mut late: usize,
        todo: &mut Vec<Task<'a>>,
        faults: &mut Faults<'_>,
    ) -> bool {
        let mut at = at as usize;
        while at < end as usize {
            run.under = u32::from(at < late);
            let step = self.calls.list[at];
            at += 1;
            match step {
                Step::Skip { left, decides, to } => {
                    let x = self.evaluate(run, left, faults);
                    let decided = x.and_then(|x| self.decided(run, x));
                    if decided == Some(decides) {
                        at = to;
                    } else if x.is_some_and(|x| self.reads_of(run, x) & STATE != 0) {
                        late = late.max(to);
                    }
                }
                Step::Call(e) => {
                    let x = &self.unit.exprs[e.index()];
                    let ExprKind::Call(c) = &x.kind else {
                        continue;
                    };
                    let count = todo.len();
                    todo.push(Task::Call(Do::Steps(Steps(at as u32, end), late)));
                    let result = self.call(run, c, Some(e), x.span, todo, faults);
                    run.under = 0;
                    match result {
                        None => return false,
                        Some(true) => return true,
                        Some(false) => {
                            todo.truncate(count);
                            run.calls.results.insert(e, None);
                        }
                    }
                }
            }
        }
        run.under = 0;
        true
    }

    /// Go on with a call. False if that takes too many steps.
    #[cold]
    pub(super) fn go_on(
        &mut self,
        run: &mut Run<'a>,
        what: Do<'a>,
        todo: &mut Vec<Task<'a>>,
        faults: &mut Faults<'_>,
    ) -> bool {
        match what {
            Do::Steps(steps, late) => self.next_step(run, steps, late, todo, faults),
            Do::Locals(list) => self.local(run, list, todo, faults),
            Do::Local(o, e) => self.local_value(run, o, e, faults),
            Do::Leave => self.end_call(run, faults),
        }
    }

    /// The variable, or the part of it, that the actual `e` denotes, with the
    /// values that its indexes have now: behind aliases, conversions and
    /// qualified expressions too, as each can give the variable itself to a
    /// parameter (LRM 4.2.2.2, 6.6.2). None where it is a value of its own.
    fn denoted(
        &mut self,
        run: &mut Run<'a>,
        mut e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<(Driven, Vec<design::Selector>)> {
        let kind = |e: ExprId| &self.unit.exprs[e.index()].kind;
        while let ExprKind::Convert(x) | ExprKind::Qualify(x) = kind(e) {
            e = *x;
        }
        let mut root = e;
        let o = loop {
            root = match kind(root) {
                ExprKind::Object(o) => break *o,
                ExprKind::Index { prefix, .. }
                | ExprKind::Slice { prefix, .. }
                | ExprKind::Field { prefix, .. } => *prefix,
                ExprKind::Convert(x) | ExprKind::Qualify(x) => *x,
                _ => return None,
            };
        };
        if !self.is_variable(o) {
            return None;
        }
        self.evaluate_indexes(run, e, faults);
        let part = self.name_now(run, e).map(|n| n.part);
        Some((Driven::Object(o), part.unwrap_or_default()))
    }

    /// Begin a call: what is left to do is added to `todo`. False where it has
    /// a fault, and none if it takes too many steps.
    pub(super) fn call(
        &mut self,
        run: &mut Run<'a>,
        c: &'a Call,
        of: Option<ExprId>,
        span: SpanId,
        todo: &mut Vec<Task<'a>>,
        faults: &mut Faults<'_>,
    ) -> Option<bool> {
        let s = match &c.callee {
            Callee::Subprogram(s) => s.index(),
            Callee::Unknown(u) => {
                faults.unknown(*u, span);
                return Some(false);
            }
            Callee::Operation(_) => {
                let message = "a predefined procedure has an effect outside the process";
                faults.add(Reason::SideEffect, span, message);
                return Some(false);
            }
        };
        if c.object.is_some() {
            faults.add(Reason::SideEffect, span, "a protected object is used");
            return Some(false);
        }
        let sub = &self.unit.subprograms[s];
        let Body::Statements(body) = &sub.body else {
            self.check_call(c, span, false, faults);
            return Some(false);
        };
        // No reason comes before this one, so nothing is won by going on.
        let is_refused = run.written.is_none()
            && (faults.first.as_ref()).is_some_and(|f| f.reason == Reason::Unknown);
        if is_refused {
            return Some(false);
        }
        let own = self.slots_of(run, s);
        let steps = 1 + sub.parameters.len() + sub.locals.len() + own.len();
        if !self.step(run, steps, span, faults) {
            return None;
        }
        let is_function = matches!(sub.kind, SubprogramKind::Function { .. });
        let mut bound = Vec::new();
        let mut out = Vec::new();
        // The values that variables among the parameters begin with.
        let mut values = Vec::new();
        let mut shared: Vec<(Shared, bool, SpanId)> = Vec::new();
        for (p, x) in sub.parameters.iter().zip(&c.arguments) {
            let Some(x) = *x else {
                later(faults, span, "a call with a parameter that is left open");
                return Some(false);
            };
            let place = self.unit.exprs[x.index()].span;
            let object = &self.unit.objects[p.object.index()];
            let ty = self.own_type(object, place, faults);
            let is_composite = ty.is_some_and(|t| {
                let kind = &self.types.get(t).kind;
                matches!(kind, TypeKind::Array { .. } | TypeKind::Record { .. })
            });
            // A function assigns nothing but what is its own.
            if !is_function && let Some((of, part)) = self.denoted(run, x, faults) {
                let of_call = match of {
                    Driven::Object(o) => run.call_of(&self.calls, o),
                    _ => None,
                };
                let of = Shared {
                    of,
                    part,
                    of_call,
                    written: p.mode != Some(Mode::In),
                };
                shared.push((of, is_composite, place));
            }
            match (p.class, p.mode) {
                (ParameterClass::File, _) => {
                    faults.add(Reason::SideEffect, place, "a file is a parameter");
                    return Some(false);
                }
                (ParameterClass::Constant, _) | (ParameterClass::Variable, Some(Mode::In)) => {
                    let value = self.evaluate(run, x, faults);
                    let value = (value.zip(ty)).map(|(v, t)| self.associated(run, v, t, place));
                    bound.push((
                        p.object,
                        Actual {
                            value,
                            signal: None,
                        },
                    ));
                }
                (ParameterClass::Signal, _) => {
                    let value = self.evaluate(run, x, faults);
                    let name = self.name_now(run, x);
                    let is_whole = |n: &Name| n.end.is_none() && n.shape.is_some();
                    let name = name.filter(|n| is_whole(n) && self.is_signal(n.of));
                    let (Some(mut name), Some(ty)) = (name, ty) else {
                        later(
                            faults,
                            place,
                            "a signal parameter with an actual of this form",
                        );
                        return Some(false);
                    };
                    let value = value.map(|v| self.associated(run, v, ty, place));
                    if !self.is_open(ty) && !self.is_open_inside(ty) {
                        name.view = ty.into();
                    }
                    bound.push((
                        p.object,
                        Actual {
                            value,
                            signal: Some(name),
                        },
                    ));
                }
                (ParameterClass::Variable, mode) => {
                    let mut indexes = Vec::new();
                    if !self.links(x, &mut indexes) || !self.is_view(x) {
                        later(
                            faults,
                            place,
                            "a variable parameter with an actual of this form",
                        );
                        return Some(false);
                    }
                    let value = match mode {
                        Some(Mode::Out) => None,
                        _ => Some(self.evaluate(run, x, faults)),
                    };
                    values.push((p.object, value, place));
                    let indexes = indexes.into_iter().map(|i| (i, run.value(i))).collect();
                    out.push(Out {
                        formal: p.object,
                        target: x,
                        indexes,
                    });
                }
            }
            if ty.is_none() {
                return Some(false);
            }
        }
        if let Some(place) = self.shared_twice(&shared) {
            let message = "two parameters are associated with the same variable, so that the result \
                           depends on how they are passed (LRM 4.2.2.2)";
            faults.add(Reason::Unknown, place, message);
            return Some(false);
        }
        // From here on the names in the body have their meaning.
        let number = run.calls.list.len();
        let late = run.is_late();
        let calls = &mut run.calls;
        let activation = Activation {
            of: s,
            result: of,
            span,
            frames: run.frames.len(),
            loops: run.loops.len(),
            slots: own.iter().map(|i| (*i, run.slots[*i])).collect(),
            bound: Vec::new(),
            results: std::mem::take(&mut calls.results),
            latest: calls.latest.insert(s, number),
            function: calls.function,
            shared: calls.shared.len(),
            outer: run.entries.call.replace(span),
            late,
            out,
        };
        calls.list.push(activation);
        run.under = 0;
        if is_function {
            calls.function = Some(number);
        }
        let composite = shared.into_iter().filter(|s| s.1);
        calls.shared.extend(composite.map(|s| s.0));
        for (o, actual) in bound {
            self.bind(run, o, actual);
        }
        for i in own {
            let slot = Slot {
                held: Held::Mixed,
                delay: None,
                origin: None,
            };
            run.set(i, slot);
        }
        run.values.forget(self.unit.exprs.len());
        for (o, value, place) in values {
            let is_done = match value {
                None => self.begin(run, o, place, faults),
                Some(v) => self.give(run, o, v, place, faults),
            };
            if !is_done {
                return None;
            }
        }
        todo.push(Task::Call(Do::Leave));
        todo.push(Task::List(body.iter()));
        todo.push(Task::Call(Do::Locals(&sub.locals)));
        Some(true)
    }

    /// The subtype of an object of a subprogram; none with a fault.
    fn own_type(
        &self,
        o: &design::Object,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<design::TypeId> {
        let t = match o.ty {
            Known::Known(t) => t,
            Known::Unknown(u) => {
                faults.unknown(u, span);
                return None;
            }
        };
        match self.classes[t.index()] {
            Class::Discrete => Some(t),
            Class::Access => {
                let message = "an access value, a file or a protected object is used";
                faults.add(Reason::SideEffect, span, message);
                None
            }
            Class::Dynamic => {
                later(faults, span, "a subtype with a range that is not static");
                None
            }
            Class::Unknown(u) => {
                faults.unknown(u, span);
                None
            }
        }
    }

    /// Whether an index range of the array itself is left open.
    pub(super) fn is_open(&self, t: design::TypeId) -> bool {
        matches!(&self.types.get(t).kind, TypeKind::Array { indexes, .. }
            if indexes.iter().any(|i| !matches!(i.range, design::IndexRange::Static(_))))
    }

    /// Whether the name `e` of a variable gives its elements as they are: a
    /// conversion between types of numbers changes them.
    fn is_view(&self, mut e: ExprId) -> bool {
        let base = |e: ExprId| {
            let t = self.types.get(*self.unit.exprs[e.index()].ty.known()?);
            Some(match &t.kind {
                TypeKind::Array { element, .. } => self.types.get(*element).base,
                _ => t.base,
            })
        };
        loop {
            e = match &self.unit.exprs[e.index()].kind {
                ExprKind::Convert(x) if base(e) != base(*x) => return false,
                ExprKind::Convert(x)
                | ExprKind::Index { prefix: x, .. }
                | ExprKind::Slice { prefix: x, .. }
                | ExprKind::Field { prefix: x, .. } => *x,
                _ => return true,
            };
        }
    }

    /// The place of a variable that two parameters share so that the way they
    /// are passed or copied back matters.
    fn shared_twice(&self, list: &[(Shared, bool, SpanId)]) -> Option<SpanId> {
        for (i, (a, a_whole, _)) in list.iter().enumerate() {
            for (b, b_whole, place) in &list[i + 1..] {
                let matters =
                    a.written && b.written || (a.written || b.written) && *a_whole && *b_whole;
                if matters && a.of == b.of && a.of_call == b.of_call && overlap(&a.part, &b.part) {
                    return Some(*place);
                }
            }
        }
        None
    }

    /// The value `x` as that of a constant with the subtype `t`. Where that
    /// leaves the index range open it is the one of the value (LRM 5.3.2.2).
    fn associated(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        t: design::TypeId,
        span: SpanId,
    ) -> ExprId {
        self.note(run, Check::Binds(x, t));
        let x = self.fitted(&mut run.entries, x, t, span);
        self.ranged(&mut run.entries, x, span)
    }

    /// Give the object `o` its meaning in the innermost call.
    fn bind(&mut self, run: &mut Run<'a>, o: ObjectId, actual: Actual) {
        let before = self.bound.insert(o, actual);
        if let Some(a) = run.calls.list.last_mut() {
            a.bound.push((o, before));
        }
    }

    /// The atoms of the variables and the result of the subprogram `s`.
    fn slots_of(&self, run: &Run<'_>, s: usize) -> Vec<usize> {
        let sub = &self.unit.subprograms[s];
        let own = sub.parameters.iter().map(|p| p.object);
        let own = own.chain(sub.locals.iter().copied()).map(Driven::Object);
        let own = own.chain([result(s)]);
        own.flat_map(|of| run.atoms.over(of, &Part::whole()))
            .collect()
    }

    /// Give a variable the value it has without another one. False if that
    /// takes too many steps.
    fn begin(
        &mut self,
        run: &mut Run<'a>,
        o: ObjectId,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        let of = Driven::Object(o);
        for i in run.atoms.over(of, &Part::whole()) {
            let atom = &run.atoms.list[i];
            let (part, shape) = (atom.part.part.clone(), atom.shape);
            let value = self.never_assigned(run, of, &part, shape, span, faults);
            let slot = Slot {
                held: value.map_or(Held::Fault, Held::Value),
                delay: None,
                origin: None,
            };
            run.set(i, slot);
        }
        self.step(run, 0, span, faults)
    }

    /// Give a variable a value. False if that takes too many steps.
    fn give(
        &mut self,
        run: &mut Run<'a>,
        o: ObjectId,
        value: Option<ExprId>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        let Some(ty) = self.unit.objects[o.index()].ty.known().copied() else {
            return true;
        };
        let value = value.map(|v| self.associated(run, v, ty, span));
        let new = New {
            data: value,
            is_off: false,
            delay: None,
            origin: None,
            span,
        };
        self.write(run, &whole(o, ty.into()), &new, faults)
    }

    /// Elaborate the next local object of a call (LRM 14.6). False if that
    /// takes too many steps.
    fn local(
        &mut self,
        run: &mut Run<'a>,
        mut list: &'a [ObjectId],
        todo: &mut Vec<Task<'a>>,
        faults: &mut Faults<'_>,
    ) -> bool {
        while let Some((&o, rest)) = list.split_first() {
            list = rest;
            let object = &self.unit.objects[o.index()];
            if let ObjectKind::File { .. } = object.kind {
                faults.add(Reason::SideEffect, object.span, "a file is declared");
                continue;
            }
            match object.init {
                Some(Init::Expr(e)) => {
                    todo.push(Task::Call(Do::Locals(list)));
                    todo.push(Task::Call(Do::Local(o, e)));
                    if let Some(steps) = self.before_value(e) {
                        run.calls.results.clear();
                        todo.push(Task::Call(Do::Steps(steps, 0)));
                    }
                    return true;
                }
                _ if matches!(object.kind, ObjectKind::Variable { .. })
                    && self.own_type(object, object.span, faults).is_some()
                    && !self.begin(run, o, object.span, faults) =>
                {
                    return false;
                }
                _ => {}
            }
        }
        true
    }

    /// Give a local object the value of `e`. False if that takes too many
    /// steps.
    fn local_value(
        &mut self,
        run: &mut Run<'a>,
        o: ObjectId,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> bool {
        run.values.forget(self.unit.exprs.len());
        let object = &self.unit.objects[o.index()];
        let value = self.evaluate(run, e, faults);
        let ty = self.own_type(object, object.span, faults);
        let place = self.unit.exprs[e.index()].span;
        if let ObjectKind::Variable { .. } = object.kind {
            return match ty {
                Some(_) => self.give(run, o, value, place, faults),
                None => true,
            };
        }
        let value = (value.zip(ty)).map(|(v, t)| self.associated(run, v, t, place));
        let actual = Actual {
            value,
            signal: None,
        };
        self.bind(run, o, actual);
        true
    }

    /// Execute a return statement.
    pub(super) fn leave_call(
        &mut self,
        run: &mut Run<'a>,
        value: Option<ExprId>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) {
        let Some(number) = run.calls.list.len().checked_sub(1) else {
            return later(faults, span, "a statement of this form");
        };
        let s = run.calls.list[number].of;
        if let (Some(e), SubprogramKind::Function { result: ty, .. }) =
            (value, self.unit.subprograms[s].kind)
        {
            let x = self.returned(run, e, faults);
            let place = self.unit.exprs[e.index()].span;
            let x = x.zip(ty.known().copied());
            if let Some((x, t)) = x {
                self.note(run, Check::Binds(x, t));
            }
            let x = x.map(|(x, t)| self.fitted(&mut run.entries, x, t, place));
            for i in run.atoms.over(result(s), &Part::whole()) {
                let slot = Slot {
                    held: x.map_or(Held::Fault, Held::Value),
                    delay: None,
                    origin: None,
                };
                run.set(i, slot);
            }
        }
        self.jump(run, Some(Goal::Return(number)), None, span, faults);
    }

    /// The value that a function returns: one of type BOOLEAN can be an edge.
    fn returned(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let x = &self.unit.exprs[e.index()];
        let ty = x.ty.known().copied();
        if !self.has_edge(e) || ty.is_none() || self.boolean() != ty.map(|t| self.whole_type(t)) {
            return self.evaluate(run, e, faults);
        }
        Some(match self.condition(run, e, faults)? {
            edges::Truth::Value(x) => x,
            edges::Truth::Known(b) => {
                let kind = ExprKind::Value(Value::Integer(i64::from(b)));
                let kind = model::ExprKind::Design(kind);
                self.entry(&mut run.entries, ty?, kind, x.span)
            }
        })
    }

    /// BOOLEAN for each subtype of it.
    fn whole_type(&self, t: design::TypeId) -> design::TypeId {
        match self.boolean() {
            Some(b) if self.types.get(b).base == self.types.get(t).base => b,
            _ => t,
        }
    }

    /// End the innermost call. False if that takes too many steps.
    fn end_call(&mut self, run: &mut Run<'a>, faults: &mut Faults<'_>) -> bool {
        let Some(number) = run.calls.list.len().checked_sub(1) else {
            return true;
        };
        let a = &run.calls.list[number];
        let (s, frames, span) = (a.of, a.frames, a.span);
        if !self.arrive(run, frames, Goal::Return(number), span, faults) {
            return false;
        }
        let sub = &self.unit.subprograms[s];
        let mut value = None;
        if let SubprogramKind::Function { .. } = sub.kind {
            let mut own = run.atoms.over(result(s), &Part::whole());
            value = match own.next().map(|i| run.slots[i].held) {
                Some(Held::Value(x)) => Some(x),
                Some(Held::Fault) => None,
                _ => {
                    let message = "the function can end without a return statement, which is an \
                                   error (LRM 10.13)";
                    faults.add(Reason::Unknown, sub.span, message);
                    None
                }
            };
        }
        let Some(a) = run.calls.list.pop() else {
            return true;
        };
        let mut left = Vec::with_capacity(a.out.len());
        for o in a.out {
            let ty = self.unit.objects[o.formal.index()].ty.known().copied();
            let of = Driven::Object(o.formal);
            let x = ty.and_then(|t| self.fetch(run, of, &Part::whole(), t.into(), span, faults));
            left.push((o.target, o.indexes, x));
        }
        if !self.step(run, a.slots.len(), span, faults) {
            return false;
        }
        for (i, slot) in a.slots {
            run.set(i, slot);
        }
        for (o, before) in a.bound.into_iter().rev() {
            match before {
                Some(b) => self.bound.insert(o, b),
                None => self.bound.remove(&o),
            };
        }
        let calls = &mut run.calls;
        calls.results = a.results;
        calls.function = a.function;
        calls.shared.truncate(a.shared);
        match a.latest {
            Some(n) => calls.latest.insert(s, n),
            None => calls.latest.remove(&s),
        };
        if let Some(e) = a.result {
            calls.results.insert(e, value);
        }
        run.entries.call = a.outer;
        for (target, indexes, x) in left {
            run.values.forget(self.unit.exprs.len());
            for (i, v) in indexes {
                run.put(i, v);
            }
            if !self.store(run, target, x, None, false, span, faults) {
                return false;
            }
        }
        run.values.forget(self.unit.exprs.len());
        true
    }

    /// Look at the assignment to the name `n` for an effect of a function that
    /// is more than its result, and for a variable that a parameter stands for
    /// too.
    pub(super) fn check_effect(
        &self,
        run: &Run<'_>,
        n: &Name,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) {
        if run.calls.list.is_empty() {
            return;
        }
        let of_call = match n.of {
            Driven::Object(o) => run.call_of(&self.calls, o),
            _ => None,
        };
        if let Some(f) = run.calls.function
            && of_call.is_none_or(|c| c < f)
        {
            let message = format!(
                "a function assigns to {}, which is not its own",
                shown(self.unit, n.of, &n.part)
            );
            faults.add(Reason::SideEffect, span, message);
        }
        self.check_shared(run, n, true, span, faults);
    }

    /// Look at a name that is assigned, or read, for a variable that a
    /// composite parameter is associated with.
    pub(super) fn check_shared(
        &self,
        run: &Run<'_>,
        n: &Name,
        written: bool,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) {
        if run.calls.shared.is_empty() {
            return;
        }
        let of_call = match n.of {
            Driven::Object(o) => run.call_of(&self.calls, o),
            _ => None,
        };
        let mut list = run.calls.shared.iter();
        let is_same = |s: &Shared| {
            (written || s.written)
                && s.of == n.of
                && s.of_call == of_call
                && overlap(&s.part, &n.part)
        };
        if list.any(is_same) {
            let message = format!(
                "{} is also a parameter of the call, so that the result depends on how that is \
                 passed (LRM 4.2.2.2)",
                shown(self.unit, n.of, &n.part)
            );
            faults.add(Reason::Unknown, span, message);
        }
    }

    /// The fault of a call without a result.
    pub(super) fn no_result(&self, e: ExprId, faults: &mut Faults<'_>) {
        later(
            faults,
            self.unit.exprs[e.index()].span,
            "a call in this place",
        );
    }

    /// The same as [`super::name`] for an expression in a call.
    pub(super) fn name(&self, e: ExprId) -> Option<Name> {
        let formals = Formals {
            design: &self.unit.exprs,
            bound: &self.bound,
        };
        match self.bound.is_empty() {
            true => super::name(self.unit, &self.types, e),
            false => super::name_in(self.unit, &self.types, &formals, e),
        }
    }
}

/// The expressions of the design, with the actuals of signal parameters.
struct Formals<'a> {
    design: &'a [design::Expr],
    bound: &'a Bound,
}

impl super::Exprs for Formals<'_> {
    fn kind(&self, e: ExprId) -> Option<&ExprKind> {
        super::Exprs::kind(self.design, e)
    }

    fn ty(&self, e: ExprId) -> Known<design::TypeId> {
        super::Exprs::ty(self.design, e)
    }

    fn actual(&self, o: ObjectId) -> Option<&Name> {
        self.bound.get(&o)?.signal.as_ref()
    }
}

/// The whole of an object with the subtype `shape`, as a target.
fn whole(o: ObjectId, shape: Shape) -> Piece {
    Piece {
        name: Name {
            of: Driven::Object(o),
            part: Vec::new(),
            order: Vec::new(),
            end: None,
            dynamic: Vec::new(),
            shape: Some(shape),
            view: shape,
            rest: Vec::new(),
        },
        path: Vec::new(),
    }
}
