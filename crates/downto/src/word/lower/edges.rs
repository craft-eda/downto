//! The edges in the conditions of a process, and which of them can occur in
//! one simulation cycle (WS-7).
//!
//! A run of a process is executed for one set of edges that occur in it. An
//! edge in a condition is then TRUE or FALSE, and what is left of the
//! condition is an expression without one. A new edge is taken not to occur
//! until a later run has it.
use super::process::Run;
use super::{Alone, Faults, Lower, Waits};
use crate::base::FastMap;
use crate::design::{
    self, BaseType, BinaryOp, Callee, ExprId, ObjectId, Operation, Segment, Selector, SpanId,
    UnaryOp, Value,
};
use crate::word::activity::is_edge;
use crate::word::model::{Driven, EdgeDirection, ExprKind, Reason};

/// A set of values of the type of a clock, by position number.
type Set = u16;

/// A scalar signal: the object and the part of it.
type Clock = (Driven, Vec<Selector>);

/// An edge that a condition names.
pub(super) struct Found {
    pub clock: Clock,
    /// Its name.
    pub name: ExprId,
    from: Set,
    to: Set,
    pub direction: EdgeDirection,
    pub span: SpanId,
    /// The signal GUARD whose condition has it, if not one of the process.
    pub guard: Option<ObjectId>,
}

impl Found {
    fn occurs(&self, last: u32, now: u32) -> bool {
        last != now && self.from >> last & 1 == 1 && self.to >> now & 1 == 1
    }

    /// The values before and after the event, in ascending order.
    pub fn values(&self) -> [Vec<i64>; 2] {
        [self.from, self.to].map(|s| (0..16).filter(|i| s >> i & 1 == 1).collect())
    }
}

/// The edges of a process.
#[derive(Default)]
pub(super) struct Edges {
    pub list: Vec<Found>,
    /// Those that occur in the run that is executed, one bit for each.
    pub now: u64,
    /// The signal that every evaluation of the condition has an event on.
    pub alone: Option<Clock>,
    /// Whether there is one more than `now` has bits.
    pub is_over: bool,
    /// The signals GUARD whose conditions are evaluated, the outermost first.
    guards: Vec<ObjectId>,
}

impl Edges {
    /// The signal that every evaluation has an event on. The condition of a
    /// guard is not evaluated for the process.
    fn alone(&self) -> Option<&Clock> {
        self.alone.as_ref().filter(|_| self.guards.is_empty())
    }

    /// For each clock the sets of its edges that one event on it, or none,
    /// can make occur.
    pub fn events(&self) -> Vec<Vec<u64>> {
        let mut out = Vec::new();
        for (i, first) in self.list.iter().enumerate() {
            if self.list[..i].iter().any(|e| e.clock == first.clock) {
                continue;
            }
            let of = |last, now| {
                let edges = self.list.iter().enumerate();
                let edges = edges.filter(|(_, e)| e.clock == first.clock && e.occurs(last, now));
                edges.fold(0, |set, (i, _)| set | 1 << i)
            };
            let all = (0..9).flat_map(|last| (0..9).map(move |now| (last, now)));
            let mut sets: Vec<u64> = all.map(|(last, now)| of(last, now)).collect();
            sets.sort_unstable();
            sets.dedup();
            out.push(sets);
        }
        out
    }
}

/// What is left of a condition in a run.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Truth {
    Known(bool),
    Value(ExprId),
}

/// A step in the evaluation of a condition.
enum Task {
    Enter(ExprId),
    /// Join as many operands of `and` or `or` as given.
    Join(BinaryOp, usize, ExprId),
    Not(ExprId),
    /// The condition of a guard is evaluated.
    Leave,
}

/// The values of a type of a clock that stand for the two logic levels, and
/// all of them.
struct Levels {
    low: Set,
    high: Set,
    all: Set,
}

const LOGIC: Levels = Levels {
    low: 1 << 2 | 1 << 6,
    high: 1 << 3 | 1 << 7,
    all: 0x1FF,
};
const TWO: Levels = Levels {
    low: 1,
    high: 2,
    all: 3,
};

pub(super) const MISUSED: &str =
    "an edge of a signal is used in another way than as a condition of a register";

/// Which expressions of a unit have an edge or an attribute for one in them.
pub(super) fn with_edges(unit: &design::Unit, guards: &FastMap<ObjectId, ExprId>) -> Vec<bool> {
    let own = |k: &design::ExprKind| match k {
        design::ExprKind::Call(c) => {
            matches!(&c.callee, Callee::Operation(o) if is_edge(unit, o))
        }
        design::ExprKind::Attribute { attribute, .. } => {
            matches!(attribute.as_str(), "event" | "stable" | "last_value")
        }
        _ => false,
    };
    let mut out: Vec<bool> = unit.exprs.iter().map(|e| own(&e.kind)).collect();
    if !out.contains(&true) {
        return Vec::new();
    }
    // Each stands after its operands, and can name a guard with an edge.
    let mut below = Vec::new();
    let mut known = 0;
    loop {
        for (i, e) in unit.exprs.iter().enumerate() {
            below.clear();
            super::operands(&e.kind, &mut below);
            if let (false, design::ExprKind::Object(o)) = (guards.is_empty(), &e.kind) {
                below.extend(guards.get(o));
            }
            out[i] = out[i] || below.iter().any(|b| out[b.index()]);
        }
        let count = guards.values().filter(|c| out[c.index()]).count();
        if count == known {
            return out;
        }
        known = count;
    }
}

impl<'a> Lower<'a> {
    /// The signal that a process waits for, if it is a scalar one for clocks
    /// and the only one: it has an event in each run but the first.
    pub(super) fn alone(&self, waits: &Waits<'_>) -> Option<Clock> {
        let (first, more) = waits.on.split_first()?;
        let clock = self.scalar(*first)?;
        let same = more
            .iter()
            .all(|e| self.scalar(*e).as_ref() == Some(&clock));
        same.then_some(clock)
    }

    pub(super) fn has_edge(&self, e: ExprId) -> bool {
        self.edges.get(e.index()).copied().unwrap_or(false)
    }

    /// What the condition `e` is in the run; none with a fault.
    pub(super) fn condition(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Truth> {
        let mut todo = vec![Task::Enter(e)];
        let mut done: Vec<Option<Truth>> = Vec::new();
        while let Some(task) = todo.pop() {
            let truth = match task {
                Task::Enter(e) => {
                    let alone = run.edges.alone().is_some();
                    if !alone && !self.has_edge(e) {
                        done.push(self.leaf_condition(run, e, faults));
                        continue;
                    }
                    if self.has_edge(e)
                        && let Some(c) = self.guard(e)
                    {
                        if self.enter_guard(run, e, faults) {
                            todo.extend([Task::Leave, Task::Enter(c)]);
                        } else {
                            done.push(None);
                        }
                        continue;
                    }
                    if let Some((op, list)) = self.chain(e) {
                        let edges = match op {
                            BinaryOp::And => self.joined_edges(run, &list, faults),
                            _ => Some((Vec::new(), list)),
                        };
                        let Some((edges, rest)) = edges else {
                            done.push(None);
                            continue;
                        };
                        todo.push(Task::Join(op, edges.len() + rest.len(), e));
                        done.extend(edges.into_iter().map(|b| Some(Truth::Known(b))));
                        todo.extend(rest.into_iter().rev().map(Task::Enter));
                        continue;
                    }
                    if let Some(edge) = self.function(run, e, faults) {
                        edge.map(Truth::Known)
                    } else if let (true, Some((clock, to))) = (alone, self.level(e))
                        && run.edges.alone() == Some(&clock.0)
                    {
                        let edge = self.edge(run, clock, None, to, self.place_of(e), faults);
                        edge.map(Truth::Known)
                    } else if let (None, Some(x)) = (self.event(e), self.negated(e)) {
                        todo.extend([Task::Not(e), Task::Enter(x)]);
                        continue;
                    } else if self.has_edge(e) {
                        if self.event(e).is_some() {
                            let message = "an event is used without the level that the signal has \
                                           after it, which gives an edge its direction";
                            faults.add(Reason::Clock, self.place_of(e), message);
                        } else {
                            self.check(e, None, Alone::Nothing, faults);
                            if faults.first.is_none() {
                                faults.add(Reason::Clock, self.place_of(e), MISUSED);
                            }
                        }
                        None
                    } else {
                        self.leaf_condition(run, e, faults)
                    }
                }
                Task::Leave => {
                    run.edges.guards.pop();
                    continue;
                }
                Task::Join(op, count, e) => {
                    let parts = done.split_off(done.len() - count);
                    let parts: Option<Vec<Truth>> = parts.into_iter().collect();
                    parts.map(|parts| {
                        let joined = self.fold(run, op, parts, e);
                        self.settled(run, joined)
                    })
                }
                Task::Not(e) => done.pop().flatten().map(|x| match x {
                    Truth::Known(b) => Truth::Known(!b),
                    Truth::Value(x) => {
                        let e = &self.unit.exprs[e.index()];
                        let kind = super::renamed(&e.kind, &|_| x);
                        let ty = self.out.exprs[x.index()].ty;
                        let kind = ExprKind::Design(kind);
                        let x = self.entry(&mut run.entries, ty, kind, e.span);
                        self.settled(run, Truth::Value(x))
                    }
                }),
            };
            done.push(truth);
        }
        done.pop().flatten()
    }

    /// Begin with the condition of the signal GUARD that `e` names, which has an
    /// edge. False with a fault.
    fn enter_guard(&self, run: &mut Run<'a>, e: ExprId, faults: &mut Faults<'_>) -> bool {
        let span = self.place_of(e);
        if !run.is_assignment {
            // Another process can wait for less than what it reads.
            let what = "a guard condition with an edge that a process reads";
            super::later(faults, span, what);
            return false;
        }
        if !self.step(run, 1, span, faults) {
            return false;
        }
        if let design::ExprKind::Object(o) = self.unit.exprs[e.index()].kind {
            run.edges.guards.push(o);
        }
        true
    }

    fn place_of(&self, e: ExprId) -> SpanId {
        self.unit.exprs[e.index()].span
    }

    /// A condition without an edge.
    fn leaf_condition(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Truth> {
        let x = self.evaluate(run, e, faults)?;
        if let (Some(g), false) = (run.edges.guards.first(), run.has_call) {
            // An event on a signal of it matters only where GUARD changes, as
            // the assignment waits for all else that it reads.
            run.guards.insert(x, *g);
        }
        Some(self.settled(run, Truth::Value(x)))
    }

    /// The same, or whether it holds where that is known.
    pub(super) fn settled(&self, run: &Run<'_>, t: Truth) -> Truth {
        match t {
            Truth::Value(x) => match self.decided(run, x) {
                Some(b) => Truth::Known(b),
                None => t,
            },
            t => t,
        }
    }

    /// The operands of `and` or `or` in the form of [`Truth`], joined.
    fn fold(&mut self, run: &mut Run<'a>, op: BinaryOp, parts: Vec<Truth>, e: ExprId) -> Truth {
        let decides = op == BinaryOp::Or;
        let mut left = Vec::new();
        for p in parts {
            match p {
                Truth::Known(b) if b == decides => return Truth::Known(decides),
                Truth::Known(_) => {}
                Truth::Value(x) => left.push(x),
            }
        }
        let span = self.place_of(e);
        let joined = left.into_iter().reduce(|a, b| {
            let ty = self.out.exprs[a.index()].ty;
            self.entry(&mut run.entries, ty, both(op, a, b), span)
        });
        joined.map_or(Truth::Known(!decides), Truth::Value)
    }

    /// The operands of a chain of `and` or `or` for BOOLEAN, from the left.
    fn chain(&self, e: ExprId) -> Option<(BinaryOp, Vec<ExprId>)> {
        let of = |e: ExprId| match &self.unit.exprs[e.index()].kind {
            design::ExprKind::Call(c) => match (&c.callee, c.arguments.as_slice()) {
                (
                    Callee::Operation(Operation::Binary(op @ (BinaryOp::And | BinaryOp::Or))),
                    [Some(a), Some(b)],
                ) => Some((*op, *a, *b)),
                _ => None,
            },
            _ => None,
        };
        let (op, ..) = of(e)?;
        let mut out = Vec::new();
        let mut todo = vec![e];
        while let Some(e) = todo.pop() {
            match of(e) {
                Some((o, a, b)) if o == op => todo.extend([b, a]),
                _ => out.push(e),
            }
        }
        Some((op, out))
    }

    /// The edges that the operands `list` of `and` form with each other,
    /// with whether each occurs, and the operands that are left. None with a
    /// fault.
    fn joined_edges(
        &mut self,
        run: &mut Run<'a>,
        list: &[ExprId],
        faults: &mut Faults<'_>,
    ) -> Option<(Vec<bool>, Vec<ExprId>)> {
        let events: Vec<Option<ExprId>> = list.iter().map(|e| self.event(*e)).collect();
        if !run.edges.guards.is_empty() {
            let is_kept = |e: &&ExprId| self.event(**e).is_some() && self.negated(**e).is_none();
            let kept = list.iter().find(is_kept);
            let last = || list.iter().find(|e| self.last(**e).is_some());
            if let Some(e) = kept.or_else(last) {
                faults.add(Reason::Clock, self.place_of(*e), KEPT);
                return None;
            }
        }
        let mut levels: Vec<_> = list.iter().map(|e| self.level(*e)).collect();
        let mut before: Vec<_> = list.iter().map(|e| self.last(*e)).collect();
        // An event on the only signal waited for has occurred.
        let mut clocks: Vec<(Clock, ExprId, SpanId)> = Vec::new();
        if let Some(alone) = run.edges.alone()
            && let Some(((_, name), _)) = levels.iter().flatten().find(|l| l.0.0 == *alone)
        {
            clocks.push((alone.clone(), *name, self.place_of(*name)));
        }
        for (e, name) in list.iter().zip(&events) {
            let Some(name) = name else { continue };
            let Some(clock) = self.scalar(*name) else {
                faults.add(Reason::Clock, self.place_of(*e), NO_CLOCK);
                return None;
            };
            match clocks.iter_mut().find(|c| c.0 == clock) {
                Some(c) => c.1 = *name,
                None => clocks.push((clock, *name, self.place_of(*e))),
            }
        }
        let mut edges = Vec::new();
        for (clock, name, span) in clocks {
            let taken = |list: &mut Vec<Option<(Named, Set)>>| {
                let of = list
                    .iter_mut()
                    .find(|l| l.as_ref().is_some_and(|l| l.0.0 == clock));
                of.and_then(Option::take).map(|l| l.1)
            };
            let Some(to) = taken(&mut levels) else {
                let message = "an event is used without the level that the signal has after it, \
                               which gives an edge its direction";
                faults.add(Reason::Clock, span, message);
                return None;
            };
            let from = taken(&mut before);
            edges.push(self.edge(run, (clock, name), from, to, span, faults)?);
        }
        // What is still there is no part of an edge, but for what has been one.
        let rest = list.iter().zip(events).zip(levels.iter().zip(&before));
        let rest = rest.filter(|((e, event), (level, last))| {
            let was_level = level.is_none() && self.level(**e).is_some();
            let was_last = last.is_none() && self.last(**e).is_some();
            event.is_none() && !was_level && !was_last
        });
        let rest = rest.map(|((e, _), _)| *e).collect();
        Some((edges, rest))
    }

    /// Whether the edge of `clock` to the values `to` occurs in the run, from
    /// the values `from` or, without these, from every other one.
    fn edge(
        &mut self,
        run: &mut Run<'a>,
        clock: Named,
        from: Option<Set>,
        to: Set,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<bool> {
        let (clock, name) = clock;
        let guard = run.edges.guards.first().copied();
        self.check(name, None, Alone::Nothing, faults);
        if run
            .edges
            .list
            .iter()
            .any(|e| e.guard.is_some() != guard.is_some())
        {
            faults.add(Reason::Clock, span, BOTH);
            return None;
        }
        let levels = self.levels(name)?;
        let direction = if to & !levels.high == 0 {
            EdgeDirection::Rising
        } else if to & !levels.low == 0 {
            EdgeDirection::Falling
        } else {
            let message = "the level after an event is not that of '0' or '1', so the edge has no \
                           direction (LRM 16.8.2.4.2)";
            faults.add(Reason::Clock, span, message);
            return None;
        };
        let mut from = from.unwrap_or(levels.all);
        if to.count_ones() == 1 {
            // An event changes the value.
            from &= !to;
        }
        if from == 0 {
            return Some(false);
        }
        let same = |e: &Found| e.clock == clock && e.from == from && e.to == to;
        let at = match run.edges.list.iter().position(same) {
            Some(i) => {
                // The place is that of the first one in the text.
                let found = &mut run.edges.list[i];
                if self.of.span(span) < self.of.span(found.span) {
                    found.span = span;
                }
                i
            }
            None if run.edges.list.len() == 64 => {
                run.edges.is_over = true;
                let message = "the process has more than 64 edges";
                faults.add(Reason::Limit, span, message);
                return None;
            }
            None => {
                let name = self.evaluate(run, name, faults)?;
                run.edges.list.push(Found {
                    clock,
                    name,
                    from,
                    to,
                    direction,
                    span,
                    guard,
                });
                run.edges.list.len() - 1
            }
        };
        Some(run.edges.now >> at & 1 == 1)
    }

    /// Whether the edge that a call of an edge function is occurs. None for
    /// another expression, and within for one with a fault.
    fn function(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Option<bool>> {
        let x = &self.unit.exprs[e.index()];
        let design::ExprKind::Call(c) = &x.kind else {
            return None;
        };
        let (Callee::Operation(o), [Some(name)]) = (&c.callee, c.arguments.as_slice()) else {
            return None;
        };
        if !is_edge(self.unit, o) {
            return None;
        }
        if !run.edges.guards.is_empty() {
            faults.add(Reason::Clock, x.span, KEPT);
            return Some(None);
        }
        let rises = match o {
            Operation::Predefined(n) => n.as_str() == "rising_edge",
            Operation::Package { declaration, .. } => {
                let path = &self.unit.declarations[declaration.index()].path;
                matches!(path.last(), Some(Segment::Name { name, .. })
                    if name.as_str() == "rising_edge")
            }
            _ => return None,
        };
        let (Some(clock), Some(levels)) = (self.scalar(*name), self.levels(*name)) else {
            faults.add(Reason::Clock, x.span, NO_CLOCK);
            return Some(None);
        };
        // LRM 5.2.6 and the body in the logic package (LRM 16.7).
        let (from, to) = match rises {
            true => (levels.low, levels.high),
            false => (levels.high, levels.low),
        };
        Some(self.edge(run, (clock, *name), Some(from), to, x.span, faults))
    }

    /// The scalar signal of a type for clocks that the name `e` denotes.
    fn scalar(&self, e: ExprId) -> Option<Clock> {
        self.levels(e)?;
        let n = self.name(e)?;
        // GUARD is replaced by its condition, which is no clock.
        if matches!(n.of, Driven::Object(o) if self.guards.contains_key(&o)) {
            return None;
        }
        (n.end.is_none() && self.is_signal(n.of)).then_some((n.of, n.part))
    }

    /// The levels of the type of `e`, if it is one for clocks.
    fn levels(&self, e: ExprId) -> Option<&'static Levels> {
        let ty = *self.unit.exprs[e.index()].ty.known()?;
        let BaseType::Declared(d) = self.types.get(ty).base else {
            return None;
        };
        if Some(d) == self.logic {
            return Some(&LOGIC);
        }
        let d = &self.unit.declarations[d.index()];
        let is = |s: &Segment, list: &[&str]| matches!(s, Segment::Name { name, .. } if list.contains(&name.as_str()));
        let two = d.library.as_str() == "std"
            && matches!(d.path.as_slice(), [p, t]
                if is(p, &["standard"]) && is(t, &["bit", "boolean"]));
        two.then_some(&TWO)
    }

    /// The signal on which `e` asks for an event: `c'event` or
    /// `not c'stable`, which is the same in a cycle in which the process runs
    /// (LRM 14.7.4).
    fn event(&self, e: ExprId) -> Option<ExprId> {
        let of = |e: ExprId| match &self.unit.exprs[e.index()].kind {
            design::ExprKind::Attribute {
                prefix,
                attribute,
                argument,
            } => Some((*prefix, attribute.as_str(), *argument)),
            _ => None,
        };
        if let Some((prefix, "event", _)) = of(e) {
            return Some(prefix);
        }
        match of(self.negated(e)?)? {
            (prefix, "stable", argument) if self.is_zero(argument) => Some(prefix),
            _ => None,
        }
    }

    /// The operand of `not` for BOOLEAN.
    fn negated(&self, e: ExprId) -> Option<ExprId> {
        match &self.unit.exprs[e.index()].kind {
            design::ExprKind::Call(c) => match (&c.callee, c.arguments.as_slice()) {
                (Callee::Operation(Operation::Unary(UnaryOp::Not)), [Some(x)]) => Some(*x),
                _ => None,
            },
            _ => None,
        }
    }

    /// The signal and the value it is compared with, where `e` is such a
    /// comparison: `c = '1'`, or `c` and `not c` for BOOLEAN.
    fn level(&self, e: ExprId) -> Option<(Named, Set)> {
        let named = |e: ExprId| Some((self.scalar(e)?, e));
        let of = &self.unit.exprs[e.index()];
        match &of.kind {
            design::ExprKind::Call(_) => match self.negated(e) {
                Some(x) => Some((named(x)?, TWO.low)),
                None => {
                    let (x, value) = self.compared(e)?;
                    Some((named(x)?, value))
                }
            },
            design::ExprKind::Value(_) => None,
            _ => Some((named(e)?, TWO.high)),
        }
    }

    /// The signal and the value its last one is compared with, where `e` is
    /// such a comparison (LRM 16.2.4).
    fn last(&self, e: ExprId) -> Option<(Named, Set)> {
        let (x, value) = self.compared(e)?;
        match &self.unit.exprs[x.index()].kind {
            design::ExprKind::Attribute {
                prefix, attribute, ..
            } if attribute.as_str() == "last_value" => {
                Some(((self.scalar(*prefix)?, *prefix), value))
            }
            _ => None,
        }
    }

    /// The operand that the predefined `=` compares with a static value.
    fn compared(&self, e: ExprId) -> Option<(ExprId, Set)> {
        let design::ExprKind::Call(c) = &self.unit.exprs[e.index()].kind else {
            return None;
        };
        let (Callee::Operation(Operation::Binary(BinaryOp::Eq)), [Some(a), Some(b)]) =
            (&c.callee, c.arguments.as_slice())
        else {
            return None;
        };
        let value = |e: ExprId| match self.unit.exprs[e.index()].kind {
            design::ExprKind::Value(Value::Integer(i)) => {
                (0..9).contains(&i).then(|| 1 << i as u32)
            }
            _ => None,
        };
        match (value(*a), value(*b)) {
            (None, Some(v)) => Some((*a, v)),
            (Some(v), None) => Some((*b, v)),
            _ => None,
        }
    }
}

/// A clock with the expression that names it.
type Named = (Clock, ExprId);

const KEPT: &str = "the guard condition has an edge by an event, a last value or an edge function, \
                    so that GUARD keeps the value of the edge until a signal of the condition is \
                    next active (LRM 14.7.4, 16.2.4)";

const BOTH: &str = "the assignment has an edge of its own, and its guard has one, after which GUARD can \
                    stay TRUE, so that another edge of the guard does not run it (LRM 11.6, 14.7.4)";

const NO_CLOCK: &str = "an edge is of something else than a scalar signal of type BIT, BOOLEAN or \
                        STD_ULOGIC with a static name";

/// The operands of `and` or `or`, as one operation for BOOLEAN.
pub(super) fn both(op: BinaryOp, a: ExprId, b: ExprId) -> ExprKind {
    ExprKind::Design(design::ExprKind::Call(design::Call {
        callee: Callee::Operation(Operation::Binary(op)),
        object: None,
        arguments: vec![Some(a), Some(b)],
    }))
}
