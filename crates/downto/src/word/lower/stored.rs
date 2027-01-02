//! What a process stores without an edge, and in its variables (WS-5, WS-8).
//!
//! A variable that is read before it is assigned has its value from an earlier
//! run. The runs of a process name that value as a state, by the atom of the
//! variable, and only the states that an item reads get an item of their own.
//!
//! A state changes one cycle after its variable, and then runs the items that
//! read it, where the source does not run. The source runs without an edge at
//! some later event. Both are right only if such a run changes nothing, which
//! [`Lower::check_settled`] proves: it puts what each run leaves into the result of
//! a run without an edge, and compares case by case.
use super::process::{Held, Outcome, Run};
use super::register::{Facts, Kept};
use super::{Fault, Faults, Lower, later};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, ArrayValue, BaseType, BinaryOp, Callee, Choice, Elements, ExprId, Init, Known,
    ObjectKind, Operation, ProcessId, Segment, Selector, TypeId, TypeKind, UnaryOp, Unit, Value,
};
use crate::word::model::{Arm, Driven, ExprKind, Initial, ItemKind, Reason, StateId};
use crate::word::names::{name_in, shown};
use std::borrow::Cow;

/// The most cases that a proof tells apart, and that a value is split into.
const CASES: usize = 256;

/// What an expression reads, one bit for each.
pub(super) const STATE: u8 = 1;
const SIGNAL: u8 = 2;
pub(super) const HOLD: u8 = 4;
/// A signal that the process drives.
pub(super) const OWN: u8 = 8;

/// Why an expression has no value in a case.
enum Halt {
    /// The case leaves this condition open, which the second run has if so.
    Open(ExprId, bool),
    /// There is a fault, as after too many steps.
    Fault,
}

/// The values that a run leaves, for the run after it.
#[derive(Clone, Copy)]
struct After<'o> {
    outcome: &'o Outcome,
    /// The atom that `hold` is of.
    own: usize,
}

/// A step in the evaluation of an expression in one case, of the second run if
/// so.
enum Step {
    Enter(ExprId, bool),
    /// The operands have their values.
    Build(ExprId, bool),
    /// The condition of this arm has its value.
    Choose(ExprId, bool, usize),
    /// It has the value of the other one.
    Like((ExprId, bool), (ExprId, bool)),
}

/// The one value that a driver gets from states alone.
enum Leaf {
    None,
    One(ExprId),
    Many,
}

impl<'a> Lower<'a> {
    /// The type BOOLEAN, if the unit has it.
    pub(super) fn boolean(&self) -> Option<TypeId> {
        *self.boolean.get_or_init(|| boolean(self.unit))
    }

    /// Whether `ty` is BOOLEAN or a subtype of it.
    pub(super) fn is_boolean(&self, ty: TypeId) -> bool {
        let base = |t: TypeId| self.types.get(t).base;
        self.boolean().is_some_and(|b| base(b) == base(ty))
    }

    /// What the outcome leaves in the atom `i`.
    pub(super) fn left(&mut self, run: &mut Run<'a>, o: &Outcome, i: usize) -> ExprId {
        match o.slots[i].held {
            Held::Value(x) => x,
            _ => self.hold(run, i),
        }
    }

    /// What the expression `x` of the process reads.
    pub(super) fn reads_of(&self, run: &mut Run<'a>, x: ExprId) -> u8 {
        let mut below = Vec::new();
        let atoms = &run.atoms;
        let signal = |of: Driven| match (self.is_signal(of), atoms.has(of)) {
            (false, _) => 0,
            (true, false) => SIGNAL,
            (true, true) => SIGNAL | OWN,
        };
        // Each stands after those it uses.
        while run.first + run.reads.len() <= x.index() {
            let kind = &self.out.exprs[run.first + run.reads.len()].kind;
            let own = match kind {
                ExprKind::State(_) => STATE,
                ExprKind::Hold => HOLD,
                ExprKind::Design(design::ExprKind::Object(o)) => signal(Driven::Object(*o)),
                ExprKind::Design(design::ExprKind::Global(g)) => signal(Driven::Global(*g)),
                _ => 0,
            };
            below.clear();
            kind.operands(&mut below);
            let of = |x: &ExprId| run.reads[x.index() - run.first];
            let all = below.iter().map(of).fold(own, |a, b| a | b);
            run.reads.push(all);
        }
        run.reads[x.index() - run.first]
    }

    /// The states that the expressions below `from` read, without those that
    /// `seen` has.
    pub(super) fn states_below(
        &self,
        run: &mut Run<'a>,
        from: Vec<ExprId>,
        seen: &mut FastSet<ExprId>,
    ) -> Vec<usize> {
        let mut out = Vec::new();
        let mut todo = from;
        while let Some(x) = todo.pop() {
            if self.reads_of(run, x) & STATE == 0 || !seen.insert(x) {
                continue;
            }
            match &self.out.exprs[x.index()].kind {
                ExprKind::State(s) => out.push(s.index()),
                kind => kind.operands(&mut todo),
            }
        }
        out
    }

    /// The latch that keeps what it has where `x` does (WS-8). `hold` is what
    /// the atom `i` had before.
    pub(super) fn latch(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        x: ExprId,
        hold: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<ItemKind> {
        let tree = self.tree(run, x, faults)?;
        let kept = self.keeping(&tree, hold);
        let arm = match kept[&x] {
            Kept::Paths => self.tail(run, &tree, &kept, x, (x, 0), hold)?,
            all => {
                let span = run.atoms.list[i].span;
                let Some(boolean) = self.boolean() else {
                    let what = "a latch in a design unit without the type BOOLEAN";
                    later(faults, span, what);
                    return None;
                };
                let value = Value::Integer(i64::from(all != Kept::All));
                let kind = ExprKind::Design(design::ExprKind::Value(value));
                Arm {
                    condition: self.entry(&mut run.entries, boolean, kind, span),
                    value: x,
                }
            }
        };
        Some(ItemKind::Latch {
            enable: arm.condition,
            data: arm.value,
            initial: self.initial(run, i, faults)?,
        })
    }

    /// Put `hold` in place of the state of the atom `i` itself in what its
    /// item stores.
    pub(super) fn own_state(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        kind: &mut ItemKind,
        faults: &mut Faults<'_>,
    ) -> Option<()> {
        let own = self.hold(run, i);
        let e = &self.out.exprs[own.index()];
        let (ty, span) = (e.ty, e.span);
        let hold = self.entry(&mut run.entries, ty, ExprKind::Hold, span);
        let values: Vec<&mut ExprId> = match kind {
            ItemKind::Latch { data, .. } => vec![data],
            ItemKind::Register {
                asynchronous,
                clocks,
                ..
            } => {
                let values = asynchronous.iter_mut().map(|a| &mut a.value);
                values
                    .chain(clocks.iter_mut().map(|c| &mut c.data))
                    .collect()
            }
            _ => Vec::new(),
        };
        let mut to: FastMap<ExprId, ExprId> = [(own, hold)].into_iter().collect();
        for x in values {
            let mut seen = FastSet::default();
            let mut list = Vec::new();
            let mut todo = vec![*x];
            while let Some(x) = todo.pop() {
                let reads = self.reads_of(run, x) & STATE != 0;
                if reads && !to.contains_key(&x) && seen.insert(x) {
                    list.push(x);
                    self.out.exprs[x.index()].kind.operands(&mut todo);
                }
            }
            if !self.step(run, list.len(), span, faults) {
                return None;
            }
            list.sort_unstable();
            for x in list {
                let e = &self.out.exprs[x.index()];
                let (ty, span) = (e.ty, e.span);
                let kind = e.kind.renamed(&|x| to.get(&x).copied().unwrap_or(x));
                let new = self.entry(&mut run.entries, ty, kind, span);
                to.insert(x, new);
            }
            *x = to.get(x).copied().unwrap_or(*x);
        }
        Some(())
    }

    /// The value `x` with `hold` in place of each value that it chooses or
    /// updates and that `is` says.
    pub(super) fn holding(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        hold: ExprId,
        is: &dyn Fn(&Self, ExprId) -> bool,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let mut to: FastMap<ExprId, ExprId> = FastMap::default();
        for x in self.tree(run, x, faults)? {
            let new = match is(self, x) {
                true => hold,
                false => self.rebuilt(run, x, &to, |_, _, arms, last| (arms, last)),
            };
            to.insert(x, new);
        }
        to.get(&x).copied()
    }

    /// Put `hold` in place of the reads of its own signal that the atom `i`
    /// gets on paths of a run without an edge, where they are certain to have
    /// the value of its driver (WS-6).
    pub(super) fn own_reads(
        &mut self,
        run: &mut Run<'a>,
        id: ProcessId,
        i: usize,
        values: &mut [ExprId],
        hold: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<()> {
        let without = values[0];
        if self.reads_of(run, without) & OWN == 0 {
            return Some(());
        }
        let atoms = std::mem::take(&mut run.atoms);
        let atom = &atoms.list[i];
        let is = |lower: &Self, x: ExprId| {
            let n = name_in(lower.unit, &lower.types, &*lower.out.exprs, x);
            n.is_some_and(|n| n.of == atom.of && n.end.is_none() && n.part == atom.part.part)
        };
        let new = self.holding(run, without, hold, &is, faults);
        run.atoms = atoms;
        let new = new?;
        if new != without && self.is_own(run, id, i) {
            let all = values.iter_mut().filter(|x| **x == without);
            all.for_each(|x| *x = new);
        }
        Some(())
    }

    /// Whether the signal of the atom `i` has the value of the driver of the
    /// process `id` in each cycle: that is its only source, and nothing
    /// resolves or forces it to another value (LRM 14.7.3.2, 14.7.3.3).
    pub(super) fn is_own(&self, run: &mut Run<'a>, id: ProcessId, i: usize) -> bool {
        if let Some(own) = run.own.get(&i) {
            return *own;
        }
        let atom = &run.atoms.list[i];
        let own = self.is_only_source(id, atom.of, &atom.part);
        run.own.insert(i, own);
        own
    }

    /// The driver `i` gets a value from variables alone where nothing else
    /// decides about it, and has that value after every run: then it keeps
    /// it, as the variables do. `values` are what the runs `outcomes` leave,
    /// and get `hold` for that value. Gives its initial value.
    pub(super) fn mirrored(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        all: &[&Outcome],
        values: &mut [ExprId],
        hold: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Option<Initial>> {
        let mut new = values.to_vec();
        let mut leaf = self.state_leaf(run, new[0], faults)?;
        if let Leaf::None = leaf {
            // The choice can stand inside an operation.
            let mut split: FastMap<ExprId, ExprId> = FastMap::default();
            for x in &mut new {
                if let Some(y) = split.get(x) {
                    *x = *y;
                    continue;
                }
                let Some(y) = self.split(run, *x, faults)? else {
                    return Some(None);
                };
                split.insert(*x, y);
                *x = y;
            }
            leaf = self.state_leaf(run, new[0], faults)?;
        }
        let Leaf::One(leaf) = leaf else {
            return Some(None);
        };
        for o in all {
            let left = self.left(run, o, i);
            let after = After { outcome: o, own: i };
            if !self.is_equal_after(run, leaf, left, after, faults)? {
                return Some(None);
            }
        }
        let Some(initial) = self.initial_of(run, leaf, faults)? else {
            if new.iter().all(|x| *x == new[0]) {
                // It is a value like any other.
                return Some(None);
            }
            let span = self.out.exprs[leaf.index()].span;
            let what = "a register with a value computed from a variable whose value at the start \
                        needs this operation";
            later(faults, span, what);
            return None;
        };
        let mut known: FastMap<ExprId, ExprId> = FastMap::default();
        for (x, to) in new.iter().zip(values) {
            *to = match known.get(x) {
                Some(y) => *y,
                None => {
                    let y = self.holding(run, *x, hold, &|_, x| x == leaf, faults)?;
                    known.insert(*x, y);
                    y
                }
            };
        }
        Some(Some(initial))
    }

    /// The value that `x` chooses where that is one of states alone.
    fn state_leaf(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Leaf> {
        let mut found = Leaf::None;
        let mut seen = FastSet::default();
        let mut todo = vec![x];
        while let Some(x) = todo.pop() {
            if !seen.insert(x) {
                continue;
            }
            let e = &self.out.exprs[x.index()];
            if !self.step(run, 1, e.span, faults) {
                return None;
            }
            if self.reads_of(run, x) & (STATE | SIGNAL | HOLD) == STATE {
                found = match found {
                    Leaf::None => Leaf::One(x),
                    _ => Leaf::Many,
                };
            } else if let ExprKind::Select { arms, otherwise } = &e.kind {
                todo.extend(arms.iter().map(|a| a.value).chain([*otherwise]));
            }
        }
        Some(found)
    }

    /// The value `x` as a choice by the conditions on signals in it, each of
    /// them in front of what is computed; none if there are too many, or if
    /// one could be an error where the source does not evaluate it.
    fn split(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Option<ExprId>> {
        let e = &self.out.exprs[x.index()];
        let (ty, span) = (e.ty, e.span);
        // The choices around the case, with the value where the condition holds.
        let mut around: Vec<(ExprId, Option<ExprId>)> = Vec::new();
        let mut cases = 0;
        loop {
            let mut value = match self.in_case(run, x, &around, faults) {
                Ok(x) => x,
                Err(Halt::Fault) => return None,
                Err(Halt::Open(c, _)) => {
                    cases += 1;
                    if cases > CASES || !self.is_total(c) {
                        return Some(None);
                    }
                    around.push((c, None));
                    continue;
                }
            };
            loop {
                match around.pop() {
                    None => return Some(Some(value)),
                    Some((c, None)) => {
                        around.push((c, Some(value)));
                        break;
                    }
                    Some((condition, Some(then))) => {
                        let arms = vec![Arm {
                            condition,
                            value: then,
                        }];
                        value = self.chosen(run, ty, arms, value, span);
                    }
                }
            }
        }
    }

    /// The value `x` in the case that `around` leads to.
    fn in_case(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        around: &[(ExprId, Option<ExprId>)],
        faults: &mut Faults<'_>,
    ) -> Result<ExprId, Halt> {
        let facts = around.iter().map(|(c, then)| (*c, then.is_none()));
        let mut seen = FastMap::default();
        self.normal(run, (x, false), None, &facts.collect(), &mut seen, faults)
    }

    /// Prove that a run without an edge, after any run for the same signals,
    /// leaves the atom `i` as it is (WS-5).
    pub(super) fn check_settled(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        all: &[&Outcome],
        without: &Outcome,
        faults: &mut Faults<'_>,
    ) -> Option<()> {
        let x = self.left(run, without, i);
        if self.reads_of(run, x) & STATE == 0 || self.is_own_alone(run, i, x, faults)? {
            // The value depends on the signals alone where it does not stay.
            return Some(());
        }
        for o in all {
            let left = self.left(run, o, i);
            let after = After { outcome: o, own: i };
            if !self.is_equal_after(run, x, left, after, faults)? {
                let states = self.states_below(run, vec![x], &mut FastSet::default());
                let names = states.iter().map(|s| self.name_of(run, *s));
                let mut names: Vec<String> = names.collect();
                names.sort();
                let message = format!(
                    "{} can change in a second run for the same signals, as it depends on {} from \
                     the run before (LRM 6.4.2.4)",
                    self.name_of(run, i),
                    names.join(", ")
                );
                faults.add(Reason::Unsettled, self.out.exprs[x.index()].span, message);
                return Some(());
            }
        }
        Some(())
    }

    /// Whether the value `x` of the variable `i` reads that variable alone,
    /// and that only to keep it.
    fn is_own_alone(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        x: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<bool> {
        if run.signals[i] {
            return Some(false);
        }
        let own = self.hold(run, i);
        let mut below = Vec::new();
        for x in self.tree(run, x, faults)? {
            let kind = &self.out.exprs[x.index()].kind;
            below.clear();
            match kind {
                _ if x == own => continue,
                ExprKind::Select { arms, .. } => below.extend(arms.iter().map(|a| a.condition)),
                ExprKind::Update { base, .. } => {
                    kind.operands(&mut below);
                    below.retain(|x| x != base);
                }
                _ => below.push(x),
            }
            if below.iter().any(|x| self.reads_of(run, *x) & STATE != 0) {
                return Some(false);
            }
        }
        Some(true)
    }

    /// Whether `second`, of a run that comes after the one that `after` is
    /// of, has the value that `first` had in that one.
    fn is_equal_after(
        &mut self,
        run: &mut Run<'a>,
        second: ExprId,
        first: ExprId,
        after: After<'_>,
        faults: &mut Faults<'_>,
    ) -> Option<bool> {
        let mut todo = vec![Facts::default()];
        let mut cases = 0;
        while let Some(facts) = todo.pop() {
            let mut seen = FastMap::default();
            let mut of =
                |lower: &mut Self, run: &mut Run<'a>, x, later, faults: &mut Faults<'_>| {
                    lower.normal(run, (x, later), Some(after), &facts, &mut seen, faults)
                };
            // The first run evaluates its conditions in any case.
            let one = of(self, run, first, false, faults);
            let both = one.and_then(|a| Ok((a, of(self, run, second, true, faults)?)));
            match both {
                Ok((a, b)) if self.is_same(a, b) => {}
                Ok(_) => return Some(false),
                Err(Halt::Fault) => return None,
                Err(Halt::Open(c, later)) => {
                    cases += 1;
                    if cases > CASES || later && !self.is_total(c) {
                        return Some(false);
                    }
                    for b in [true, false] {
                        let mut facts = facts.clone();
                        facts.insert(c, b);
                        todo.push(facts);
                    }
                }
            }
        }
        Some(true)
    }

    /// Whether `b` is `a`, or repeats the updates that made it.
    fn is_same(&self, a: ExprId, b: ExprId) -> bool {
        let (mut x, mut y) = (a, b);
        loop {
            if y == a || x == y {
                return true;
            }
            let kind = |x: ExprId| &self.out.exprs[x.index()].kind;
            let (
                ExprKind::Update { base, part, value },
                ExprKind::Update {
                    base: below,
                    part: p,
                    value: v,
                },
            ) = (kind(x), kind(y))
            else {
                return false;
            };
            if (part, value) != (p, v) {
                return false;
            }
            (x, y) = (*base, *below);
        }
    }

    /// The value of `x` in the case that `facts` describe, without a choice
    /// by a condition that has signals. In a second run, which `x.1` says,
    /// each state and `hold` have the value that `after` left. Without `after`
    /// a choice by states alone stays.
    fn normal(
        &mut self,
        run: &mut Run<'a>,
        x: (ExprId, bool),
        after: Option<After<'_>>,
        facts: &Facts,
        seen: &mut FastMap<(ExprId, bool), ExprId>,
        faults: &mut Faults<'_>,
    ) -> Result<ExprId, Halt> {
        let mut todo = vec![Step::Enter(x.0, x.1)];
        let mut below = Vec::new();
        while let Some(step) = todo.pop() {
            match step {
                Step::Enter(e, later) => {
                    if seen.contains_key(&(e, later)) {
                        continue;
                    }
                    let span = self.out.exprs[e.index()].span;
                    if !self.step(run, 1, span, faults) {
                        return Err(Halt::Fault);
                    }
                    let atom = match (&self.out.exprs[e.index()].kind, after) {
                        (ExprKind::State(s), Some(a)) if later => Some((s.index(), a)),
                        (ExprKind::Hold, Some(a)) if later => Some((a.own, a)),
                        _ => None,
                    };
                    if let Some((atom, a)) = atom {
                        let left = self.left(run, a.outcome, atom);
                        todo.push(Step::Like((e, later), (left, false)));
                        todo.push(Step::Enter(left, false));
                        continue;
                    }
                    let kind = &self.out.exprs[e.index()].kind;
                    if let ExprKind::Select { arms, .. } = kind {
                        let first = arms[0].condition;
                        todo.push(Step::Choose(e, later, 0));
                        todo.push(Step::Enter(first, later));
                        continue;
                    }
                    below.clear();
                    kind.operands(&mut below);
                    if below.is_empty() {
                        seen.insert((e, later), e);
                        continue;
                    }
                    todo.push(Step::Build(e, later));
                    todo.extend(below.iter().rev().map(|x| Step::Enter(*x, later)));
                }
                Step::Like(e, other) => {
                    let value = seen[&other];
                    seen.insert(e, value);
                }
                Step::Choose(e, later, i) => {
                    let ExprKind::Select { arms, otherwise } = &self.out.exprs[e.index()].kind
                    else {
                        return Err(Halt::Fault);
                    };
                    let c = seen[&(arms[i].condition, later)];
                    let (value, next) = (arms[i].value, arms.get(i + 1).map(|a| a.condition));
                    let chosen = match (self.holds(run, c, facts), next) {
                        (Some(true), _) => value,
                        (Some(false), None) => *otherwise,
                        (Some(false), Some(next)) => {
                            todo.push(Step::Choose(e, later, i + 1));
                            todo.push(Step::Enter(next, later));
                            continue;
                        }
                        (None, _) if after.is_none() && self.reads_of(run, c) & SIGNAL == 0 => {
                            // The arms before this one are not chosen.
                            let ExprKind::Select { arms, otherwise } =
                                &self.out.exprs[e.index()].kind
                            else {
                                return Err(Halt::Fault);
                            };
                            let left = ExprKind::Select {
                                arms: arms[i..].to_vec(),
                                otherwise: *otherwise,
                            };
                            below.clear();
                            left.operands(&mut below);
                            let x = &self.out.exprs[e.index()];
                            let (ty, span) = (x.ty, x.span);
                            let rest = self.entry(&mut run.entries, ty, left, span);
                            if rest != e {
                                todo.push(Step::Like((e, later), (rest, later)));
                            }
                            todo.push(Step::Build(rest, later));
                            todo.extend(below.iter().rev().map(|x| Step::Enter(*x, later)));
                            continue;
                        }
                        (None, _) => return Err(Halt::Open(c, later)),
                    };
                    todo.push(Step::Like((e, later), (chosen, later)));
                    todo.push(Step::Enter(chosen, later));
                }
                Step::Build(e, later) => {
                    let x = &self.out.exprs[e.index()];
                    let (ty, span) = (x.ty, x.span);
                    let kind = x.kind.renamed(&|x| seen[&(x, later)]);
                    let value = match self.folded(&kind) {
                        Some(b) => {
                            let kind = design::ExprKind::Value(Value::Integer(i64::from(b)));
                            self.entry(&mut run.entries, ty, ExprKind::Design(kind), span)
                        }
                        None => match self.element(&kind) {
                            Some((_, x)) => x,
                            None => self.entry(&mut run.entries, ty, kind, span),
                        },
                    };
                    seen.insert((e, later), value);
                }
            }
        }
        Ok(seen[&x])
    }

    /// The value of a condition in a case.
    fn holds(&self, run: &Run<'_>, c: ExprId, facts: &Facts) -> Option<bool> {
        facts.get(&c).copied().or_else(|| self.decided(run, c))
    }

    /// The value of a comparison of two scalar literals, or whether a literal
    /// has one of the choices of an alternative.
    pub(super) fn folded(&self, kind: &ExprKind) -> Option<bool> {
        if let ExprKind::Case {
            matching,
            selector,
            alternatives,
        } = kind
        {
            let v = self.constant(*selector)?;
            let x = self.alternative(*matching, *selector, v, alternatives)?;
            return Some(*self.constant(x)? != Value::Integer(0));
        }
        let ExprKind::Design(design::ExprKind::Call(c)) = kind else {
            return None;
        };
        let value = |x: &Option<ExprId>| match self.out.exprs[(*x)?.index()].kind {
            ExprKind::Design(design::ExprKind::Value(Value::Integer(i))) => Some(i),
            _ => None,
        };
        match (&c.callee, c.arguments.as_slice()) {
            (Callee::Operation(Operation::Binary(op)), [a, b]) => {
                compared(*op, value(a)?, value(b)?)
            }
            _ => None,
        }
    }

    /// The element of an aggregate that an index or field names, and its choice.
    pub(super) fn element(&self, kind: &ExprKind) -> Option<(Choice, ExprId)> {
        let of = |x: ExprId| match &self.out.exprs[x.index()].kind {
            ExprKind::Design(k) => Some(k),
            _ => None,
        };
        let (prefix, choice) = match kind {
            ExprKind::Design(design::ExprKind::Field { prefix, field }) => {
                (*prefix, Choice::Field(*field))
            }
            ExprKind::Design(design::ExprKind::Index { prefix, indexes }) => {
                let [i] = indexes.as_slice() else { return None };
                let design::ExprKind::Value(i) = of(*i)? else {
                    return None;
                };
                (*prefix, Choice::Value(i.clone()))
            }
            _ => return None,
        };
        let design::ExprKind::Aggregate(list) = of(prefix)? else {
            return None;
        };
        // The index values of an aggregate are those of its subtype.
        let found = list.iter().find(|a| a.choices.contains(&choice))?;
        Some((choice, found.value))
    }

    /// The value of `x`, which reads states alone, at the start of the
    /// simulation. The inner none is one that this version does not compute.
    fn initial_of(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Option<Initial>> {
        let mut seen: FastSet<ExprId> = [x].into_iter().collect();
        let mut list = vec![x];
        let mut below = Vec::new();
        let mut next = 0;
        while let Some(x) = list.get(next) {
            next += 1;
            below.clear();
            self.out.exprs[x.index()].kind.operands(&mut below);
            list.extend(below.iter().filter(|x| seen.insert(**x)));
        }
        list.sort_unstable();
        if !self.step(run, list.len(), self.out.exprs[x.index()].span, faults) {
            return None;
        }
        let mut given = false;
        let mut values: FastMap<ExprId, Value> = FastMap::default();
        for x in list {
            let value = match &self.out.exprs[x.index()].kind {
                ExprKind::State(s) => {
                    let initial = self.initial(run, s.index(), faults)?;
                    given |= initial.given;
                    Some(initial.value)
                }
                kind => self.computed(kind, self.out.exprs[x.index()].ty, &|x| values.get(x)),
            };
            // A value that no chosen one needs can be missing.
            if let Some(v) = value {
                values.insert(x, v);
            }
        }
        let own = matches!(self.out.exprs[x.index()].kind, ExprKind::State(_));
        Some(values.remove(&x).map(|value| Initial {
            value,
            given: given || !own,
        }))
    }

    /// The value of an operation, where those of its operands are `values`.
    fn computed<'v>(
        &self,
        kind: &ExprKind,
        ty: TypeId,
        of: &dyn Fn(&ExprId) -> Option<&'v Value>,
    ) -> Option<Value> {
        let kind = match kind {
            ExprKind::Design(kind) => kind,
            ExprKind::Select { arms, otherwise } => {
                for a in arms {
                    if *of(&a.condition)? != Value::Integer(0) {
                        return of(&a.value).cloned();
                    }
                }
                return of(otherwise).cloned();
            }
            ExprKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                let v = of(selector)?;
                return of(&self.alternative(*matching, *selector, v, alternatives)?).cloned();
            }
            _ => return None,
        };
        self.computed_design(kind, ty, of)
    }

    /// The same for an operation of the design.
    pub(super) fn computed_design<'v>(
        &self,
        kind: &design::ExprKind,
        ty: TypeId,
        of: &dyn Fn(&ExprId) -> Option<&'v Value>,
    ) -> Option<Value> {
        let shaped = |v: &Value| {
            if let Value::Real(_) = v {
                return None;
            }
            let mut v = v.clone();
            if let Value::Array(a) = &mut v
                && a.ranges.len() == 1
            {
                a.ranges = vec![self.types.range(ty.into())?];
            }
            Some(v)
        };
        let constant = |kind: &ObjectKind, init: &Option<Init>| match (kind, init) {
            (ObjectKind::Constant, Some(Init::Value(Known::Known(v)))) => Some(v.clone()),
            _ => None,
        };
        let part = |prefix: &ExprId, s: Selector| {
            let whole = self.out.exprs[prefix.index()].ty.into();
            let v = self.part_of_value(&Cow::Borrowed(of(prefix)?), whole, &s)?;
            Some(v.into_owned())
        };
        match kind {
            design::ExprKind::Value(v) => Some(v.clone()),
            design::ExprKind::Object(o) => {
                let o = &self.unit.objects[o.index()];
                constant(&o.kind, &o.init)
            }
            design::ExprKind::Global(g) => {
                let g = &self.unit.globals[g.index()];
                constant(&g.kind, &g.init)
            }
            design::ExprKind::Convert(x) | design::ExprKind::Qualify(x) => shaped(of(x)?),
            design::ExprKind::Field { prefix, field } => part(prefix, Selector::Field(*field)),
            design::ExprKind::Slice {
                prefix,
                range: design::Bounds::Static(r),
            } => part(prefix, Selector::Slice(*r)),
            design::ExprKind::Index { prefix, indexes } => {
                let [i] = indexes.as_slice() else { return None };
                let Value::Integer(i) = of(i)? else {
                    return None;
                };
                part(prefix, Selector::Index(vec![*i]))
            }
            design::ExprKind::Aggregate(list) => self.gathered(list, ty, of),
            design::ExprKind::Call(c) => {
                let list: Option<Vec<ExprId>> = c.arguments.iter().copied().collect();
                match (&c.callee, list?.as_slice()) {
                    (Callee::Operation(o), [x]) if self.is_not(o) => {
                        self.negation(shaped(of(x)?)?, ty)
                    }
                    (Callee::Operation(Operation::Binary(op)), [a, b])
                        if matches!(of(a)?, Value::Array(_)) =>
                    {
                        let equal = super::same(of(a)?, of(b)?);
                        let value = match op {
                            BinaryOp::Eq => equal,
                            BinaryOp::Ne => !equal,
                            _ => return None,
                        };
                        Some(Value::Integer(i64::from(value)))
                    }
                    (Callee::Operation(Operation::Binary(op)), [a, b]) => {
                        let (Value::Integer(a), Value::Integer(b)) = (of(a)?, of(b)?) else {
                            return None;
                        };
                        let is_logic = !matches!(self.types.get(ty).kind,
                            TypeKind::Enumeration { ref literals, .. } if literals.len() == 2);
                        let is_integer =
                            matches!(self.types.get(ty).kind, TypeKind::Integer { .. });
                        let value = match op {
                            BinaryOp::Add if is_integer => a.checked_add(*b)?,
                            BinaryOp::Sub if is_integer => a.checked_sub(*b)?,
                            BinaryOp::And if !is_logic => a & b,
                            BinaryOp::Or if !is_logic => a | b,
                            BinaryOp::Xor if !is_logic => a ^ b,
                            _ => i64::from(compared(*op, *a, *b)?),
                        };
                        Some(Value::Integer(value))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The value of an aggregate for a record or an array of one dimension.
    fn gathered<'v>(
        &self,
        list: &[design::Association],
        ty: TypeId,
        of: &dyn Fn(&ExprId) -> Option<&'v Value>,
    ) -> Option<Value> {
        let mut parts: Vec<Value> = Vec::with_capacity(list.len());
        let element = match &self.types.get(ty).kind {
            TypeKind::Record { fields } => {
                for f in 0..fields.len() as u32 {
                    let is = |c: &Choice| matches!(c, Choice::Field(g) if *g == f);
                    let found = list.iter().find(|a| a.choices.iter().any(is))?;
                    parts.push(of(&found.value)?.clone());
                }
                return Some(Value::Record(parts));
            }
            TypeKind::Array { element, .. } => *element,
            _ => return None,
        };
        let range = self.types.range(ty.into())?;
        let mut next = 0;
        for a in list {
            // Those that a read of a variable makes stand from left to right.
            let v = of(&a.value)?;
            let start = match (a.choices.as_slice(), v) {
                ([Choice::Value(Value::Integer(i))], _) => {
                    parts.push(v.clone());
                    crate::word::names::position(&range, *i)
                }
                ([Choice::Range(r)], Value::Array(a)) => {
                    match &a.elements {
                        Elements::Positions(v) => {
                            parts.extend(v.iter().map(|i| Value::Integer(i64::from(*i))));
                        }
                        Elements::Integers(v) => parts.extend(v.iter().map(|i| Value::Integer(*i))),
                        Elements::Values(v) => parts.extend(v.iter().cloned()),
                        Elements::Reals(_) => return None,
                    }
                    crate::word::names::position(&range, r.left)
                }
                _ => None,
            };
            if start != Some(next) {
                return None;
            }
            next = parts.len() as i128;
        }
        if next != crate::word::names::length(&range) {
            return None;
        }
        let integer = |v: &Value| match v {
            Value::Integer(i) => Some(*i),
            _ => None,
        };
        let elements = match &self.types.get(element).kind {
            TypeKind::Enumeration { literals, .. } if literals.len() <= 256 => {
                let list = parts.iter().map(|v| u8::try_from(integer(v)?).ok());
                Elements::Positions(list.collect::<Option<_>>()?)
            }
            TypeKind::Enumeration { .. } | TypeKind::Integer { .. } => {
                Elements::Integers(parts.iter().map(integer).collect::<Option<_>>()?)
            }
            _ => Elements::Values(parts),
        };
        Some(Value::Array(ArrayValue {
            ranges: vec![range],
            elements,
        }))
    }

    /// Whether the operation is `not`, predefined or of the logic package.
    fn is_not(&self, o: &Operation) -> bool {
        let is =
            |s: &Segment, n: &str| matches!(s, Segment::Name { name, .. } if name.as_str() == n);
        match o {
            Operation::Unary(UnaryOp::Not) => true,
            Operation::Package { declaration, .. } => {
                let d = &self.unit.declarations[declaration.index()];
                d.library.as_str() == "ieee"
                    && matches!(d.path.as_slice(), [p, f, ..]
                        if is(p, "std_logic_1164") && is(f, "\"not\""))
            }
            _ => false,
        }
    }

    /// `not` of a value of BOOLEAN, BIT or the logic type (LRM 9.2.2, 16.7), or
    /// of an array of such.
    fn negation(&self, v: Value, ty: TypeId) -> Option<Value> {
        /// By position number, from `'U'` to `'-'`.
        const LOGIC: [u8; 9] = [0, 1, 3, 2, 1, 1, 3, 2, 1];
        let element = match &self.types.get(ty).kind {
            TypeKind::Array { element, .. } => *element,
            _ => ty,
        };
        let of = self.types.get(element);
        let is_logic = matches!(of.base, BaseType::Declared(d) if Some(d) == self.logic);
        let is_two = matches!(&of.kind,
            TypeKind::Enumeration { literals, .. } if literals.len() == 2);
        let one = |i: u8| match (is_logic, is_two) {
            (true, _) => LOGIC.get(usize::from(i)).copied(),
            (_, true) => 1u8.checked_sub(i),
            _ => None,
        };
        Some(match v {
            Value::Integer(i) => Value::Integer(i64::from(one(u8::try_from(i).ok()?)?)),
            Value::Array(mut a) => {
                let Elements::Positions(list) = &a.elements else {
                    return None;
                };
                let list = list.iter().map(|i| one(*i)).collect::<Option<_>>()?;
                a.elements = Elements::Positions(list);
                Value::Array(a)
            }
            _ => return None,
        })
    }

    /// Whether what a run without an edge leaves in the driver `i`, which is
    /// `x`, depends on a variable that an edge changes and on something else.
    pub(super) fn mixes(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        outcomes: &[Outcome],
        whole: bool,
        faults: &mut Faults<'_>,
    ) -> Option<bool> {
        let from = match whole {
            true => vec![x],
            false => {
                // The values alone, and not what chooses among them.
                let tree = self.tree(run, x, faults)?;
                let kind = |x: &ExprId| &self.out.exprs[x.index()].kind;
                let mut list = Vec::new();
                for x in &tree {
                    match kind(x) {
                        ExprKind::Select { .. } => {}
                        ExprKind::Update { value, .. } => list.push(*value),
                        _ => list.push(*x),
                    }
                }
                list
            }
        };
        let states = self.states_below(run, from, &mut FastSet::default());
        let held = |o: &Outcome, i: usize| match o.slots[i].held {
            Held::Value(x) => Some(x),
            _ => None,
        };
        let changes = |i: &usize| {
            let own = held(&outcomes[0], *i);
            outcomes.iter().any(|o| held(o, *i) != own)
        };
        Some(states.iter().any(changes))
    }

    /// The value that a variable has when no statement of the process assigns
    /// the part `part` of it: the one it starts with.
    pub(super) fn never_assigned(
        &mut self,
        run: &mut Run<'a>,
        of: Driven,
        part: &[Selector],
        shape: crate::word::names::Shape,
        span: design::SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let initial = self.initial_part_of(run, of, part, shape, span, faults)?;
        let ty = self.types.of(shape);
        let kind = ExprKind::Design(design::ExprKind::Value(initial.value));
        Some(self.entry(&mut run.entries, ty, kind, span))
    }

    /// The fault of a read of a variable that no item can store.
    pub(super) fn not_stored(&self, of: Driven, part: &[Selector], span: design::SpanId) -> Fault {
        Fault {
            reason: Reason::Type,
            span,
            message: format!(
                "{} has a physical or floating-point value from an earlier run",
                shown(self.unit, of, part)
            ),
            unknown: None,
        }
    }
}

/// The type BOOLEAN, if the unit has it.
fn boolean(unit: &Unit) -> Option<TypeId> {
    let is = |s: &Segment, n: &str| matches!(s, Segment::Name { name, .. } if name.as_str() == n);
    let at = unit.types.iter().position(|t| match t.base {
        BaseType::Declared(d) => {
            let d = &unit.declarations[d.index()];
            d.library.as_str() == "std"
                && matches!(d.path.as_slice(), [p, t] if is(p, "standard") && is(t, "boolean"))
        }
        _ => false,
    })?;
    Some(TypeId(at as u32))
}

/// The comparison of two scalar values by their position numbers.
fn compared(op: BinaryOp, a: i64, b: i64) -> Option<bool> {
    Some(match op {
        BinaryOp::Eq => a == b,
        BinaryOp::Ne => a != b,
        BinaryOp::Lt => a < b,
        BinaryOp::Le => a <= b,
        BinaryOp::Gt => a > b,
        BinaryOp::Ge => a >= b,
        _ => return None,
    })
}

/// The number of a state while the process is executed: that of its atom.
pub(super) fn state(atom: usize) -> ExprKind {
    ExprKind::State(StateId(atom as u32))
}
