//! Loops, and the jumps out of them (WS-9).
//!
//! A loop is executed iteration by iteration, with its parameter as a value.
//! `next` and `exit` jump to the end of an iteration or loop. Where it depends on
//! a condition whether a jump is taken, the statements after it are executed
//! in a frame of their own, from the slots that they have without the jump. So a
//! counter that is assigned after `exit when c;` keeps its value there. What the
//! jump left stands in the frame until the execution reaches the goal, where the
//! ways that lead to it are joined.
//!
//! The jumps of one loop are joined once, at its end, by the points at which
//! each slot changes. The work grows with the assignments that are executed, and
//! not with the number of jumps times that of the slots.
use super::calls::Do;
use super::edges::Truth;
use super::parts::{Assigned, Part};
use super::process::{Frame, Run, Slot, Task};
use super::{Faults, Lower, later};
use crate::base::FastSet;
use crate::design::{
    self, Bounds, DynamicRange, ExprId, ObjectId, Range, Scheme, Selector, SpanId, StmtId, TypeId,
    Value,
};
use crate::word::model::{Arm, Driven, ExprKind, Reason};
use crate::word::names::{End as NameEnd, Name, Shape, at, length};

/// Where the execution goes on. A loop is named by its place among those that
/// are executed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Goal {
    /// With the next statement.
    Fall,
    /// With the next iteration of the loop.
    Next(usize),
    /// After the loop.
    Exit(usize),
    /// After the call with this number.
    Return(usize),
}

/// One of the ways out of some statements.
pub(super) struct End {
    goal: Goal,
    /// Whether it is taken.
    when: Truth,
    /// The slots it leaves with another value than they had before, by atom.
    slots: Vec<(u32, Slot)>,
}

impl End {
    /// The only way, which leaves `slots`.
    pub fn falls(slots: &[(u32, Slot)]) -> Self {
        Self {
            goal: Goal::Fall,
            when: Truth::Known(true),
            slots: slots.to_vec(),
        }
    }

    /// Put `before` in front, which the statements before it leave on every
    /// way.
    pub fn over(&mut self, before: &[(u32, Slot)]) {
        let own = std::mem::take(&mut self.slots);
        let mut own = own.into_iter().peekable();
        for b in before {
            while let Some(s) = own.next_if(|s| s.0 < b.0) {
                self.slots.push(s);
            }
            self.slots.push(own.next_if(|s| s.0 == b.0).unwrap_or(*b));
        }
        self.slots.extend(own);
    }

    fn get(&self, atom: u32) -> Option<Slot> {
        let i = self.slots.binary_search_by_key(&atom, |s| s.0).ok()?;
        Some(self.slots[i].1)
    }
}

/// A jump that a condition decides about.
pub(super) struct Jump {
    goal: Goal,
    condition: ExprId,
    slots: Vec<(u32, Slot)>,
}

/// A loop that is executed.
pub(super) struct Loop<'a> {
    /// The parameter and its value.
    parameter: Option<(ObjectId, i64)>,
    pace: Pace,
    body: &'a [StmtId],
    span: SpanId,
    /// The number of frames around the loop, and around the iteration.
    base: usize,
    start: usize,
    /// [`Run::changes`] at the start of the iteration.
    changes: u64,
}

/// What decides about the next iteration.
#[derive(Clone, Copy)]
enum Pace {
    /// The range of the parameter and the steps to the next value.
    For(Range, i128),
    While(ExprId),
    Forever,
}

/// The names that a process with a loop assigns, each once.
#[derive(Default)]
pub(super) struct Written {
    seen: FastSet<(Driven, Vec<Selector>, bool)>,
    list: Vec<(Driven, Assigned)>,
}

/// The names of each object that a process assigns, with its shape.
pub(super) type Names = Vec<(Driven, Shape, Vec<Assigned>)>;

impl Written {
    pub fn add(&mut self, n: &Name, part: &Part, span: SpanId) {
        let dynamic = n.end == Some(NameEnd::Dynamic);
        if self.seen.insert((n.of, n.part.clone(), dynamic)) {
            let part = part.clone();
            self.list.push((
                n.of,
                Assigned {
                    part,
                    dynamic,
                    span,
                },
            ));
        }
    }

    /// `names` with the parts that the execution has found in place of those
    /// that end at an index with a value; none if these are the same. A
    /// driver stays one for all of the static prefix (LRM 14.7.2).
    pub fn apart(self, names: &Names, is_signal: impl Fn(Driven) -> bool) -> Option<Names> {
        let Self { seen, list } = self;
        let mut out: Names = Vec::with_capacity(names.len());
        let mut found = false;
        for (of, shape, names) in names {
            let known: FastSet<(&[Selector], bool)> = names
                .iter()
                .map(|n| (n.part.part.as_slice(), n.dynamic))
                .collect();
            let is_new = |n: &(Driven, Vec<Selector>, bool)| {
                n.0 == *of && !known.contains(&(n.1.as_slice(), n.2))
            };
            // One that no statement assigns with an index without a value.
            let is_gone =
                |n: &Assigned| n.dynamic && !seen.contains(&(*of, n.part.part.clone(), true));
            if !names.iter().any(|n| n.dynamic)
                || !seen.iter().any(is_new) && !names.iter().any(is_gone)
            {
                out.push((*of, *shape, names.clone()));
                continue;
            }
            found = true;
            let own = names.iter().filter(|n| is_signal(*of) || !n.dynamic);
            let own = own.map(|n| Assigned {
                dynamic: false,
                ..n.clone()
            });
            let written = list.iter().filter(|w| w.0 == *of).map(|w| w.1.clone());
            let mut own: Vec<Assigned> = own.chain(written).collect();
            if let (true, Some(n)) = (own.is_empty(), names.first()) {
                // A variable that no executed statement assigns.
                own.push(Assigned {
                    part: Part::whole(),
                    dynamic: false,
                    span: n.span,
                });
            }
            out.push((*of, *shape, own));
        }
        found.then_some(out)
    }
}

/// The values of the bounds of a range that is not static in the design.
pub(super) fn fixed(r: &DynamicRange, of: impl Fn(ExprId) -> Option<i64>) -> Option<Range> {
    match *r {
        DynamicRange::Bounds {
            left,
            direction,
            right,
        } => Some(Range {
            left: of(left)?,
            direction,
            right: of(right)?,
        }),
        DynamicRange::Attribute { .. } => None,
    }
}

impl Run<'_> {
    /// The place of the loop `outward` loops around the innermost one.
    pub fn loop_at(&self, outward: u32) -> Option<usize> {
        self.loops.len().checked_sub(outward as usize + 1)
    }

    /// The value of the parameter of a loop.
    pub fn parameter(&self, o: ObjectId) -> Option<i64> {
        let mut list = self.loops.iter().rev().filter_map(|l| l.parameter);
        list.find(|p| p.0 == o).map(|p| p.1)
    }

    /// A loop without an iteration scheme that a condition can leave which is
    /// not static, if one is executed.
    pub fn endless(&self) -> Option<SpanId> {
        let jumps = || self.frames.iter().filter_map(|f| f.jump.as_ref());
        let is_left = |i: usize| {
            jumps().any(|j| match j.goal {
                Goal::Exit(l) => l <= i,
                Goal::Next(l) => l < i,
                Goal::Return(c) => self.calls.list.get(c).is_some_and(|c| c.loops <= i),
                Goal::Fall => false,
            })
        };
        let mut list = self.loops.iter().enumerate();
        let found = list.find(|(i, l)| matches!(l.pace, Pace::Forever) && is_left(*i));
        found.map(|(_, l)| l.span)
    }
}

/// What the jumps leave in an atom: what it had before each change, by the
/// number of the jump before it, and what a jump leaves apart from that.
struct Events {
    changes: Vec<(usize, Slot, u32)>,
    apart: Vec<(usize, Slot)>,
}

impl<'a> Lower<'a> {
    /// The choice by `arms` in order between TRUE and FALSE.
    fn truth(
        &mut self,
        run: &mut Run<'a>,
        mut arms: Vec<(ExprId, Truth)>,
        last: Truth,
        span: SpanId,
    ) -> Truth {
        while arms.last().is_some_and(|a| a.1 == last) {
            arms.pop();
        }
        match arms.as_slice() {
            [] => return last,
            [(c, Truth::Known(true))] if last == Truth::Known(false) => return Truth::Value(*c),
            _ => {}
        }
        let ty = self.out.exprs[arms[0].0.index()].ty;
        let mut entry = |lower: &mut Self, t: Truth| match t {
            Truth::Value(x) => x,
            Truth::Known(b) => {
                let kind = design::ExprKind::Value(Value::Integer(i64::from(b)));
                lower.entry(&mut run.entries, ty, ExprKind::Design(kind), span)
            }
        };
        let otherwise = entry(self, last);
        let arms = arms.into_iter().map(|(condition, t)| Arm {
            condition,
            value: entry(self, t),
        });
        let arms = arms.collect();
        Truth::Value(self.chosen(run, ty, arms, otherwise, span))
    }

    /// Execute `next` or `exit`, which goes on at `goal` where the condition
    /// holds.
    pub(super) fn jump(
        &mut self,
        run: &mut Run<'a>,
        goal: Option<Goal>,
        condition: Option<ExprId>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) {
        let Some(goal) = goal else {
            return later(faults, span, "a statement of this form");
        };
        let when = match condition {
            None => Some(Truth::Known(true)),
            Some(c) => self.condition(run, c, faults),
        };
        match when {
            None | Some(Truth::Known(false)) => {}
            Some(when) => {
                let end = |goal, when| End {
                    goal,
                    when,
                    slots: Vec::new(),
                };
                let ends = vec![end(goal, when), end(Goal::Fall, Truth::Known(true))];
                self.leave(run, ends, span);
            }
        }
    }

    /// Go on after some statements with these ways out, of which one is taken.
    /// The last one is executed next, in a frame for each of the others.
    fn leave(&mut self, run: &mut Run<'a>, ends: Vec<End>, span: SpanId) {
        let mut list = ends.into_iter().peekable();
        while let Some(e) = list.next() {
            let when = match list.peek() {
                None => Truth::Known(true),
                Some(_) => self.settled(run, e.when),
            };
            match when {
                Truth::Known(false) => {}
                Truth::Known(true) => {
                    e.slots.iter().for_each(|(i, s)| run.set(*i as usize, *s));
                    run.dead = (e.goal != Goal::Fall).then_some(e.goal);
                    return;
                }
                Truth::Value(condition) => {
                    run.facts.insert(condition, false);
                    run.branches += 1;
                    let jump = Jump {
                        goal: e.goal,
                        condition,
                        slots: e.slots,
                    };
                    run.frames.push(Frame::of_jump(span, run.branches, jump));
                }
            }
        }
    }

    /// Join the ways out of the branches of a statement, one for each of
    /// `conditions` and one for the rest, and go on after it. False if that takes
    /// too many steps.
    pub(super) fn settle(
        &mut self,
        run: &mut Run<'a>,
        conditions: &[Option<ExprId>],
        branches: Vec<Vec<End>>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        let goals = goals(branches.iter().flatten().map(|e| e.goal));
        let mut ends = Vec::with_capacity(goals.len());
        for goal in goals {
            let of = |b: &'_ Vec<End>| b.iter().position(|e| e.goal == goal);
            let mut arms = Vec::new();
            let mut last = Truth::Known(false);
            // Those that lead there, with their conditions.
            let mut list: Vec<&End> = Vec::new();
            let mut by = Vec::new();
            for (i, b) in branches.iter().enumerate() {
                let end = of(b).map(|k| &b[k]);
                let when = end.map_or(Truth::Known(false), |e| e.when);
                match conditions.get(i) {
                    Some(c) => {
                        arms.extend(c.map(|c| (c, when)));
                        by.extend(end.map(|_| *c));
                    }
                    None => last = when,
                }
                list.extend(end);
            }
            by.truncate(list.len() - 1);
            let mut atoms: Vec<u32> = list.iter().flat_map(|e| &e.slots).map(|s| s.0).collect();
            atoms.sort_unstable();
            atoms.dedup();
            let steps = atoms.len().saturating_mul(list.len()) + branches.len();
            if !self.step(run, steps, span, faults) {
                return false;
            }
            let when = self.truth(run, arms, last, span);
            let mut slots = Vec::with_capacity(atoms.len());
            for atom in atoms {
                let i = atom as usize;
                let values = list.iter().map(|e| e.get(atom).unwrap_or(run.slots[i]));
                let values: Vec<Slot> = values.collect();
                let slot = match values.as_slice() {
                    [one] => *one,
                    all => self.join(run, i, &by, all, span, faults),
                };
                slots.push((atom, slot));
            }
            ends.push(End { goal, when, slots });
        }
        self.leave(run, ends, span);
        true
    }

    /// End the frames of jumps from the one with the number `from` on. The slots
    /// get what they had before it. Gives the ways out of the statements since
    /// then, one for each goal, where one that leads to `here` falls through.
    /// None if that takes too many steps.
    pub(super) fn region(
        &mut self,
        run: &mut Run<'a>,
        from: usize,
        here: Option<Goal>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<Vec<End>> {
        let to = |g: Goal| if Some(g) == here { Goal::Fall } else { g };
        let last = to(run.dead.take().unwrap_or(Goal::Fall));
        let (jumps, events) = self.unwind(run, from);
        // The ways in order: each jump, and what is after all of them.
        let ways: Vec<Goal> = jumps.iter().map(|j| to(j.goal)).chain([last]).collect();
        let goals = goals(ways.iter().copied());
        let looked: usize = events
            .iter()
            .map(|e| e.1.changes.len() + e.1.apart.len())
            .sum();
        let steps = (events.len() + goals.len()).saturating_mul(ways.len());
        if !self.step(run, steps.saturating_add(looked), span, faults) {
            return None;
        }
        // By atom, what each way leaves.
        let mut left: Vec<(u32, Vec<Slot>)> = Vec::with_capacity(events.len());
        for (atom, e, now) in &events {
            let mut changes = e.changes.iter().peekable();
            let mut apart = e.apart.iter().peekable();
            let mut list = Vec::with_capacity(ways.len());
            for k in 0..jumps.len() {
                while changes.next_if(|c| c.0 < k).is_some() {}
                let own = apart.next_if(|a| a.0 == k).map(|a| a.1);
                list.push(own.or(changes.peek().map(|c| c.1)).unwrap_or(*now));
            }
            list.push(*now);
            left.push((*atom, list));
        }
        let mut ends = Vec::with_capacity(goals.len());
        for goal in goals {
            let arms = jumps.iter().zip(&ways);
            let arms = arms.map(|(j, g)| (j.condition, Truth::Known(*g == goal)));
            let when = self.truth(run, arms.collect(), Truth::Known(last == goal), span);
            let own: Vec<usize> = (0..ways.len()).filter(|k| ways[*k] == goal).collect();
            let by = own[..own.len() - 1].iter();
            let by: Vec<_> = by.map(|k| Some(jumps[*k].condition)).collect();
            let mut slots = Vec::with_capacity(left.len());
            for (atom, list) in &left {
                let values: Vec<Slot> = own.iter().map(|k| list[*k]).collect();
                let slot = match values.iter().all(|v| v.is_like(&values[0])) {
                    true => values[values.len() - 1],
                    false => self.join(run, *atom as usize, &by, &values, span, faults),
                };
                slots.push((*atom, slot));
            }
            ends.push(End { goal, when, slots });
        }
        Some(ends)
    }

    /// Take the frames of jumps from the one with the number `from` on, and give
    /// each slot what it had before them. Gives the jumps, and for each atom that
    /// has changed since or that a jump leaves apart what happened to it and what
    /// it had now.
    fn unwind(&mut self, run: &mut Run<'a>, from: usize) -> (Vec<Jump>, Vec<(u32, Events, Slot)>) {
        let mut jumps = Vec::new();
        let mut changes = Vec::new();
        let mut apart = Vec::new();
        for (k, f) in run.frames.drain(from..).enumerate() {
            changes.extend(f.changed.into_iter().map(|(a, s, b)| (a, k, s, b)));
            if let Some(j) = f.jump {
                run.facts.remove(&j.condition);
                apart.extend(j.slots.iter().map(|(a, s)| (*a, k, *s)));
                jumps.push(j);
            }
        }
        changes.sort_unstable_by_key(|c| (c.0, c.1));
        apart.sort_unstable_by_key(|a| (a.0, a.1));
        let mut atoms: Vec<u32> = changes.iter().map(|c| c.0).collect();
        atoms.extend(apart.iter().map(|a| a.0));
        atoms.sort_unstable();
        atoms.dedup();
        let mut changes = changes.into_iter().peekable();
        let mut apart = apart.into_iter().peekable();
        let mut out = Vec::with_capacity(atoms.len());
        for atom in atoms {
            let mut e = Events {
                changes: Vec::new(),
                apart: Vec::new(),
            };
            while let Some((_, k, slot, branch)) = changes.next_if(|c| c.0 == atom) {
                e.changes.push((k, slot, branch));
            }
            while let Some((_, k, slot)) = apart.next_if(|a| a.0 == atom) {
                e.apart.push((k, slot));
            }
            let i = atom as usize;
            let now = run.slots[i];
            if let Some((_, slot, branch)) = e.changes.first() {
                run.slots[i] = *slot;
                run.changed_in[i] = *branch;
            }
            out.push((atom, e, now));
        }
        (jumps, out)
    }

    /// Join the jumps from the frame with the number `from` on, which all lead
    /// to where the execution is now. False if that takes too many steps.
    fn collapse(
        &mut self,
        run: &mut Run<'a>,
        from: usize,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        run.dead = None;
        let (jumps, events) = self.unwind(run, from);
        let looked: usize = events
            .iter()
            .map(|e| e.1.changes.len() + 2 * e.1.apart.len())
            .sum();
        if !self.step(run, looked.saturating_add(jumps.len()), span, faults) {
            return false;
        }
        // Whether one of the jumps up to each is taken.
        let mut any = vec![jumps[0].condition];
        for (atom, e, now) in events {
            // The numbers of the jumps after which the atom has the same value,
            // up to the last one with another value than now.
            let mut list: Vec<(usize, usize, Slot)> = Vec::new();
            let mut add = |from: usize, to: usize, slot: Slot| {
                if from >= to {
                    return;
                }
                match list.last_mut() {
                    Some(last) if last.2.is_like(&slot) => last.1 = to,
                    _ => list.push((from, to, slot)),
                }
            };
            let mut next = 0;
            let mut apart = e.apart.iter().peekable();
            let changes = e.changes.iter().map(|c| (c.0 + 1, c.1));
            for (end, slot) in changes.chain([(jumps.len(), now)]) {
                while let Some((k, own)) = apart.next_if(|a| a.0 < end) {
                    add(next, *k, slot);
                    add(*k, k + 1, *own);
                    next = k + 1;
                }
                add(next, end, slot);
                next = next.max(end);
            }
            while list.last().is_some_and(|l| l.2.is_like(&now)) {
                list.pop();
            }
            if list.is_empty() {
                run.set(atom as usize, now);
                continue;
            }
            let mut by = Vec::with_capacity(list.len());
            for (from, to, _) in &list {
                if to - from == 1 {
                    by.push(Some(jumps[*from].condition));
                    continue;
                }
                while any.len() < *to {
                    let arms = [any[any.len() - 1], jumps[any.len()].condition];
                    let arms = arms.map(|c| (c, Truth::Known(true)));
                    match self.truth(run, arms.to_vec(), Truth::Known(false), span) {
                        Truth::Value(x) => any.push(x),
                        Truth::Known(_) => unreachable!("two conditions are left"),
                    }
                }
                by.push(Some(any[to - 1]));
            }
            let slots: Vec<Slot> = list.iter().map(|l| l.2).chain([now]).collect();
            let slot = self.join(run, atom as usize, &by, &slots, span, faults);
            run.set(atom as usize, slot);
        }
        true
    }

    /// Begin a loop. False if that takes too many steps.
    pub(super) fn enter(
        &mut self,
        run: &mut Run<'a>,
        scheme: &'a Scheme,
        body: &'a [StmtId],
        span: SpanId,
        todo: &mut Vec<Task<'a>>,
        faults: &mut Faults<'_>,
    ) -> bool {
        let mut parameter = None;
        let pace = match scheme {
            Scheme::Forever => Pace::Forever,
            Scheme::While(c) => Pace::While(*c),
            Scheme::For {
                parameter: p,
                range,
            } => {
                let range = match range {
                    Bounds::Static(r) => Some(*r),
                    Bounds::Dynamic(r) => {
                        let mut bounds = Vec::new();
                        crate::word::expr::range_operands(r, &mut bounds);
                        for e in &bounds {
                            self.evaluate(run, *e, faults);
                        }
                        fixed(r, |e| self.integer(run.value(e)?))
                    }
                };
                let Some(range) = range else {
                    let message = "the loop has a range that is not static";
                    faults.add(Reason::Loop, span, message);
                    return true;
                };
                parameter = Some((*p, range.left));
                Pace::For(range, 0)
            }
        };
        run.loops.push(Loop {
            parameter,
            pace,
            body,
            span,
            base: run.frames.len(),
            start: run.frames.len(),
            changes: u64::MAX,
        });
        self.advance(run, todo, false, faults)
    }

    fn integer(&self, x: ExprId) -> Option<i64> {
        match self.out.exprs[x.index()].kind {
            ExprKind::Design(design::ExprKind::Value(Value::Integer(i))) => Some(i),
            _ => None,
        }
    }

    /// Begin the next iteration of the innermost loop, or go on after it. False
    /// if that takes too many steps. The calls in the condition of a loop come
    /// before, and then it `is_ready`.
    #[inline]
    pub(super) fn advance(
        &mut self,
        run: &mut Run<'a>,
        todo: &mut Vec<Task<'a>>,
        is_ready: bool,
        faults: &mut Faults<'_>,
    ) -> bool {
        let Some(l) = run.loops.last_mut() else {
            return true;
        };
        let (span, body) = (l.span, l.body);
        let is_same = !is_ready && l.changes == run.changes && l.start == run.frames.len();
        l.changes = run.changes;
        l.start = run.frames.len();
        // No reason comes before this one, so nothing is won by going on.
        let is_refused = run.written.is_none()
            && (faults.first.as_ref()).is_some_and(|f| f.reason == Reason::Unknown);
        let goes_on = match l.pace {
            Pace::For(..) if is_refused => false,
            Pace::For(range, steps) => match at(&range, steps) {
                Some(i) if steps < length(&range) => {
                    l.parameter = l.parameter.map(|p| (p.0, i));
                    l.pace = Pace::For(range, steps + 1);
                    true
                }
                _ => false,
            },
            // An iteration that changes nothing is repeated for ever.
            Pace::While(_) | Pace::Forever if is_same => {
                faults.add(Reason::Loop, span, NOT_LEFT);
                false
            }
            // Nothing is won by going on, and there can be no end.
            Pace::While(_) | Pace::Forever if faults.first.is_some() => false,
            Pace::Forever => true,
            Pace::While(c) if !is_ready && self.calls.has(c) => {
                todo.push(Task::Advance);
                if let Some(steps) = self.before_value(c) {
                    run.calls.results.clear();
                    todo.push(Task::Call(Do::Steps(steps)));
                }
                return true;
            }
            Pace::While(c) => {
                run.values.forget(self.unit.exprs.len());
                match self.condition(run, c, faults) {
                    Some(Truth::Known(b)) => b,
                    Some(Truth::Value(_)) => {
                        let message = "the condition of the loop is not static, so the number of \
                                       its iterations is not known";
                        faults.add(Reason::Loop, span, message);
                        false
                    }
                    None => false,
                }
            }
        };
        if !self.step(run, 1, span, faults) {
            return false;
        }
        if !goes_on {
            return self.finish(run, faults);
        }
        todo.push(Task::Iterate);
        todo.push(Task::List(body.iter()));
        true
    }

    /// End an iteration of the innermost loop. False if that takes too many
    /// steps.
    pub(super) fn iterate(
        &mut self,
        run: &mut Run<'a>,
        todo: &mut Vec<Task<'a>>,
        faults: &mut Faults<'_>,
    ) -> bool {
        let Some(l) = run.loops.last() else {
            return true;
        };
        let (start, span) = (l.start, l.span);
        let here = Goal::Next(run.loops.len() - 1);
        if !self.arrive(run, start, here, span, faults) {
            return false;
        }
        match run.dead {
            None => self.advance(run, todo, false, faults),
            Some(_) => self.finish(run, faults),
        }
    }

    /// Go on after the innermost loop. False if that takes too many steps.
    fn finish(&mut self, run: &mut Run<'a>, faults: &mut Faults<'_>) -> bool {
        let Some(l) = run.loops.last() else {
            return true;
        };
        let (base, span) = (l.base, l.span);
        let here = Goal::Exit(run.loops.len() - 1);
        let is_done = self.arrive(run, base, here, span, faults);
        run.loops.pop();
        is_done
    }

    /// Join the jumps from the frame with the number `from` on that lead to
    /// `here`, which the execution has reached if it goes on with the next
    /// statement. False if that takes too many steps.
    pub(super) fn arrive(
        &mut self,
        run: &mut Run<'a>,
        from: usize,
        here: Goal,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        let is_here = |f: &Frame<'_>| f.jump.as_ref().is_some_and(|j| j.goal == here);
        let falls = run.dead.is_none_or(|g| g == here);
        let Some(first) = run.frames[from..].iter().position(is_here) else {
            if falls {
                run.dead = None;
            }
            return true;
        };
        let first = from + first;
        if falls && run.frames[first..].iter().all(is_here) {
            return self.collapse(run, first, span, faults);
        }
        let Some(ends) = self.region(run, first, Some(here), span, faults) else {
            return false;
        };
        self.leave(run, ends, span);
        true
    }

    /// The range of a slice with bounds that have values now, and its subtype.
    pub(super) fn fixed_slice(&mut self, kind: &mut design::ExprKind, ty: TypeId) -> TypeId {
        let design::ExprKind::Slice { range, .. } = kind else {
            return ty;
        };
        let Bounds::Dynamic(r) = range else { return ty };
        let Some(r) = fixed(r, |e| self.integer(e)) else {
            return ty;
        };
        *range = Bounds::Static(r);
        self.types.of(Shape { ty, range: Some(r) })
    }
}

pub(super) const NOT_LEFT: &str = "the loop has no end that static values decide about";

/// Each goal once, that of the statements after it last.
fn goals(all: impl Iterator<Item = Goal>) -> Vec<Goal> {
    let mut out: Vec<Goal> = Vec::new();
    for g in all {
        if !out.contains(&g) {
            out.push(g);
        }
    }
    out.sort_by_key(|g| *g == Goal::Fall);
    out
}
