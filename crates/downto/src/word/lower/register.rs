//! The registers of a process (WS-7): what a run without an edge and a run for
//! each set of edges leave in a driver, as asynchronous branches and clock
//! branches.
//!
//! A value that a run leaves is a tree of selections and updates over other
//! expressions, with `hold` where the run assigns nothing. The branches are
//! taken from the trees of the runs with one edge. Then the register they make
//! is compared with the tree of every run, so that the order of the branches
//! and the priority of the asynchronous ones are proven and not assumed.
use super::process::{Held, Outcome, Run};
use super::{Faults, Lower, later};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, ArrayValue, BinaryOp, Bounds, Callee, Elements, ExprId, IndexRange, Init, Known,
    Operation, Range, Selector, TypeId, TypeKind, UnaryOp, Value,
};
use crate::word::model::{Arm, Clock, Driven, Edge, ExprKind, Initial, ItemKind, Reason};
use crate::word::names::{Shape, length, position, shown};
use std::borrow::Cow;
use std::cell::Cell;

/// How much of a value is `hold`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kept {
    Nothing,
    /// On some paths.
    Paths,
    All,
    /// In some elements.
    Elements,
}

type Facts = FastMap<ExprId, bool>;

/// What an arm of a choice asks for again.
struct Inner {
    /// The arms below it that do.
    arms: Vec<Arm>,
    /// The operands of its condition for which none does.
    left: Vec<ExprId>,
    /// The choice that is left, and its next arm.
    rest: (ExprId, usize),
}

/// The asynchronous branches of a register.
struct Asynchronous {
    arms: Vec<Arm>,
    /// Whether the last one stands for all that is left of the run, with a
    /// condition put together for it.
    tail: bool,
}

impl<'a> Lower<'a> {
    /// The register that the atom `i` is, which not every run of `outcomes`
    /// leaves with the same value.
    pub(super) fn register(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        outcomes: &[Outcome],
        faults: &mut Faults<'_>,
    ) -> Option<ItemKind> {
        let hold = self.hold(run, i);
        let values = outcomes.iter().map(|o| match o.slots[i].held {
            Held::Value(x) => x,
            _ => hold,
        });
        let mut values: Vec<ExprId> = values.collect();
        let mut plain: FastMap<ExprId, ExprId> = FastMap::default();
        for x in &mut values {
            *x = match plain.get(x) {
                Some(y) => *y,
                None => {
                    let y = self.plain(run, *x, faults)?;
                    plain.insert(*x, y);
                    y
                }
            };
        }
        let asynchronous = self.asynchronous(run, i, values[0], hold, faults)?;
        // Each value once: many runs leave the same.
        let mut looked: FastSet<ExprId> = [values[0]].into_iter().collect();
        for (o, x) in outcomes.iter().zip(&values) {
            if looked.insert(*x)
                && !self.overrides_nothing(run, i, &asynchronous, values[0], *x, hold, faults)?
            {
                let message = format!(
                    "an edge gives {} another value than the asynchronous branch does whose \
                     condition holds",
                    self.name_of(run, i)
                );
                faults.add(Reason::Clock, self.place_of_edge(run, o.edges, i), message);
                return None;
            }
        }
        // The data where no asynchronous branch decides.
        let facts: Facts = match asynchronous.tail {
            true => {
                let list = asynchronous.arms.split_last().map_or(&[][..], |a| a.1);
                list.iter().map(|a| (a.condition, false)).collect()
            }
            false => {
                let list = asynchronous.arms.iter();
                list.map(|a| (a.condition, false)).collect()
            }
        };
        let mut reduced: FastMap<ExprId, ExprId> = FastMap::default();
        let without = self.reduced(run, values[0], &facts, faults)?;
        reduced.insert(values[0], hold);
        let mut data = Vec::with_capacity(values.len());
        for x in &values {
            let d = match reduced.get(x) {
                Some(d) => *d,
                None => {
                    let d = self.reduced(run, *x, &facts, faults)?;
                    let d = if d == without { hold } else { d };
                    reduced.insert(*x, d);
                    d
                }
            };
            data.push(d);
        }
        if data.iter().all(|d| *d == hold) {
            self.keeps_value(run, i, &outcomes[0].slots[i], faults);
            return None;
        }
        let order = self.clocks(run, i, outcomes, &data, hold, faults)?;
        let clocks = order.into_iter().map(|(e, data)| {
            let e = &run.edges.list[e];
            let [from, to] = e.values();
            Clock {
                edge: Edge {
                    clock: e.name,
                    direction: e.direction,
                    from,
                    to,
                },
                data,
                driven: false,
                span: e.span,
            }
        });
        let clocks = clocks.collect();
        let initial = self.initial(run, i, faults)?;
        Some(ItemKind::Register {
            asynchronous: asynchronous.arms,
            clocks,
            initial,
        })
    }

    fn name_of(&self, run: &Run<'_>, i: usize) -> String {
        let a = &run.atoms.list[i];
        shown(self.unit, a.of, &a.part.part)
    }

    /// The place of the first of `edges` in the text.
    fn place_of_edge(&self, run: &Run<'_>, edges: u64, i: usize) -> design::SpanId {
        let list = run.edges.list.iter().enumerate();
        let list = list
            .filter(|(k, _)| edges >> k & 1 == 1)
            .map(|(_, e)| e.span);
        let first = list.min_by_key(|s| self.of.span(*s));
        first.unwrap_or(run.atoms.list[i].span)
    }

    /// The edges that matter to an atom, in the order in which they decide,
    /// each with its data. `data` is what each run leaves where no
    /// asynchronous branch decides.
    fn clocks(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        outcomes: &[Outcome],
        data: &[ExprId],
        hold: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Vec<(usize, ExprId)>> {
        let count = run.edges.list.len();
        let span = run.atoms.list[i].span;
        if !self.step(run, outcomes.len().saturating_mul(count), span, faults) {
            return None;
        }
        let known: FastMap<u64, ExprId> = outcomes
            .iter()
            .map(|o| o.edges)
            .zip(data.iter().copied())
            .collect();
        let runs = || outcomes.iter().map(|o| o.edges).zip(data);
        let mut left: Vec<(usize, u64, ExprId)> = Vec::new();
        for j in 0..count {
            let bit = 1u64 << j;
            let with = || runs().filter(|(set, _)| set & bit != 0);
            let matters =
                with().any(|(set, d)| known.get(&(set & !bit)).is_some_and(|other| other != d));
            // The runs with fewer edges come first.
            if let (true, Some((set, d))) = (matters, with().next()) {
                left.push((j, set, *d));
            }
        }
        left.sort_by_key(|(j, ..)| (self.of.span(run.edges.list[*j].span), *j));
        if !self.step(run, left.len().saturating_pow(2), span, faults) {
            return None;
        }
        let mut order: Vec<(usize, ExprId)> = Vec::with_capacity(left.len());
        while !left.is_empty() {
            // One that no other one decides before when both occur.
            let is_first = |(j, set, d): &(usize, u64, ExprId)| {
                left.iter().all(|(k, other, e)| {
                    let both = known.get(&(set | other));
                    j == k || d == e || both != Some(e)
                })
            };
            let next = left.iter().position(is_first).unwrap_or(0);
            let (j, _, d) = left.remove(next);
            order.push((j, d));
        }
        // The proof: every run leaves what the branches say.
        for (set, d) in runs() {
            let decides = order.iter().find(|(j, _)| set >> j & 1 == 1);
            if decides.map_or(hold, |o| o.1) != *d {
                let message = format!(
                    "{} gets a value from edges that occur in one cycle that no order of clock \
                     branches gives",
                    self.name_of(run, i)
                );
                faults.add(Reason::Clock, self.place_of_edge(run, set, i), message);
                return None;
            }
        }
        Some(order)
    }

    /// The value and those it chooses from or updates, each after those below
    /// it.
    fn tree(&self, run: &mut Run<'_>, x: ExprId, faults: &mut Faults<'_>) -> Option<Vec<ExprId>> {
        let mut seen: FastSet<ExprId> = [x].into_iter().collect();
        let mut out = vec![x];
        let mut next = 0;
        while let Some(&x) = out.get(next) {
            next += 1;
            let mut add = |x: ExprId| {
                if seen.insert(x) {
                    out.push(x);
                }
            };
            match &self.out.exprs[x.index()].kind {
                ExprKind::Select { arms, otherwise } => {
                    arms.iter().for_each(|a| add(a.value));
                    add(*otherwise);
                }
                ExprKind::Update { base, .. } => add(*base),
                _ => {}
            }
        }
        out.sort_unstable();
        let span = self.out.exprs[x.index()].span;
        self.step(run, out.len(), span, faults).then_some(out)
    }

    /// The value `x` where no arm asks again for what the choice below it asks
    /// for: `if a or b then` around `if a then ... else ... end if;` is a choice
    /// with an arm for `a` and one for `b`.
    fn plain(&mut self, run: &mut Run<'a>, x: ExprId, faults: &mut Faults<'_>) -> Option<ExprId> {
        let tree = self.tree(run, x, faults)?;
        // A condition can be shared, so what is looked at counts.
        let work = Cell::new(0);
        let is_guard = |a: &Arm| self.inner(a, &work).is_some();
        let has_guard = |x: &ExprId| match &self.out.exprs[x.index()].kind {
            ExprKind::Select { arms, .. } => arms.iter().any(is_guard),
            _ => false,
        };
        let guarded = tree.iter().any(has_guard);
        let mut to: FastMap<ExprId, ExprId> = FastMap::default();
        for &x in tree.iter().filter(|_| guarded) {
            let new = self.rebuilt(run, x, &to, |lower, run, arms, last| {
                let mut out = Vec::with_capacity(arms.len());
                for a in arms {
                    match lower.inner(&a, &work) {
                        Some(inner) => lower.unfold(run, &a, inner, &mut out),
                        None => out.push(a),
                    }
                }
                (out, last)
            });
            to.insert(x, new);
        }
        let span = self.out.exprs[x.index()].span;
        if !self.step(run, work.get(), span, faults) {
            return None;
        }
        Some(to.get(&x).copied().unwrap_or(x))
    }

    /// The first arms of the choice that the arm `a` gives, as far as they ask
    /// for operands of its condition alone; none if there are none.
    fn inner(&self, a: &Arm, work: &Cell<usize>) -> Option<Inner> {
        let ExprKind::Select { .. } = &self.out.exprs[a.value.index()].kind else {
            return None;
        };
        let all = self.alternatives(a.condition);
        work.set(work.get() + all.len());
        let of: FastSet<ExprId> = all.iter().copied().collect();
        let mut asked: FastSet<ExprId> = FastSet::default();
        let (mut arms, mut rest) = (Vec::new(), (a.value, 0));
        while asked.len() < of.len()
            && let ExprKind::Select {
                arms: list,
                otherwise,
            } = &self.out.exprs[rest.0.index()].kind
        {
            let Some(next) = list.get(rest.1) else {
                rest = (*otherwise, 0);
                continue;
            };
            let own = self.alternatives(next.condition);
            work.set(work.get() + own.len());
            if !own.iter().all(|x| of.contains(x)) {
                break;
            }
            asked.extend(own);
            arms.push(*next);
            rest.1 += 1;
        }
        let left = all.into_iter().filter(|x| !asked.contains(x));
        (!arms.is_empty()).then(|| Inner {
            arms,
            left: left.collect(),
            rest,
        })
    }

    /// Add to `out` what the arm `a` stands for. One of the arms in `inner` is
    /// chosen where an operand they ask for holds. Where none does, `a` is chosen
    /// if one of the others holds, and then gives the rest of its choice. The
    /// source has evaluated each of these conditions by then.
    fn unfold(&mut self, run: &mut Run<'a>, a: &Arm, inner: Inner, out: &mut Vec<Arm>) {
        out.extend(inner.arms);
        let e = &self.out.exprs[a.condition.index()];
        let (ty, span) = (e.ty, e.span);
        let condition = inner.left.into_iter().reduce(|a, b| {
            let kind = super::edges::both(BinaryOp::Or, a, b);
            self.entry(&mut run.entries, ty, kind, span)
        });
        let Some(condition) = condition else { return };
        let (at, next) = inner.rest;
        let e = &self.out.exprs[at.index()];
        let value = match &e.kind {
            ExprKind::Select { arms, otherwise } if next > 0 => {
                let (arms, last, ty, span) = (arms[next..].to_vec(), *otherwise, e.ty, e.span);
                self.chosen(run, ty, arms, last, span)
            }
            _ => at,
        };
        out.push(Arm { condition, value });
    }

    /// The operands of a chain of `or` for BOOLEAN from the left, or the
    /// condition alone.
    fn alternatives(&self, c: ExprId) -> Vec<ExprId> {
        let mut out = Vec::new();
        let mut todo = vec![c];
        while let Some(x) = todo.pop() {
            match &self.out.exprs[x.index()].kind {
                ExprKind::Design(design::ExprKind::Call(c))
                    if c.callee == Callee::Operation(Operation::Binary(BinaryOp::Or)) =>
                {
                    todo.extend(c.arguments.iter().flatten().rev());
                }
                _ => out.push(x),
            }
        }
        out
    }

    /// The value `x` over those that `to` has for the ones below it, where
    /// `choose` gives the arms and the last value of a choice.
    fn rebuilt(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        to: &FastMap<ExprId, ExprId>,
        choose: impl FnOnce(&mut Self, &mut Run<'a>, Vec<Arm>, ExprId) -> (Vec<Arm>, ExprId),
    ) -> ExprId {
        let e = &self.out.exprs[x.index()];
        let (ty, span) = (e.ty, e.span);
        match &e.kind {
            ExprKind::Select { arms, otherwise } => {
                let arms = arms.iter().map(|a| Arm {
                    condition: a.condition,
                    value: to[&a.value],
                });
                let (arms, last) = (arms.collect(), to[otherwise]);
                let (arms, last) = choose(self, run, arms, last);
                self.chosen(run, ty, arms, last, span)
            }
            ExprKind::Update { base, part, value } if to[base] != *base => {
                let kind = ExprKind::Update {
                    base: to[base],
                    part: part.clone(),
                    value: *value,
                };
                self.entry(&mut run.entries, ty, kind, span)
            }
            _ => x,
        }
    }

    /// The value `x` where the conditions in `facts` are as these say.
    fn reduced(
        &mut self,
        run: &mut Run<'a>,
        x: ExprId,
        facts: &Facts,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let mut to: FastMap<ExprId, ExprId> = FastMap::default();
        for x in self.tree(run, x, faults)? {
            let new = self.rebuilt(run, x, &to, |_, _, arms, mut last| {
                let mut left = Vec::with_capacity(arms.len());
                for a in arms {
                    match facts.get(&a.condition) {
                        Some(false) => {}
                        Some(true) => {
                            last = a.value;
                            break;
                        }
                        None => left.push(a),
                    }
                }
                (left, last)
            });
            to.insert(x, new);
        }
        to.get(&x).copied()
    }

    /// The choice among `arms`, without those at the end that choose what
    /// `otherwise` is.
    fn chosen(
        &mut self,
        run: &mut Run<'a>,
        ty: TypeId,
        mut arms: Vec<Arm>,
        otherwise: ExprId,
        span: design::SpanId,
    ) -> ExprId {
        while arms.last().is_some_and(|a| a.value == otherwise) {
            arms.pop();
        }
        match arms.is_empty() {
            true => otherwise,
            false => {
                let kind = ExprKind::Select { arms, otherwise };
                self.entry(&mut run.entries, ty, kind, span)
            }
        }
    }

    /// The asynchronous branches that `x`, the value after a run without an
    /// edge, stands for.
    fn asynchronous(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        x: ExprId,
        hold: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<Asynchronous> {
        let tree = self.tree(run, x, faults)?;
        let mut kept: FastMap<ExprId, Kept> = FastMap::default();
        for &x in &tree {
            let k = match &self.out.exprs[x.index()].kind {
                ExprKind::Hold => Kept::All,
                ExprKind::Select { arms, otherwise } => {
                    let below = arms.iter().map(|a| kept[&a.value]);
                    below.fold(kept[otherwise], |a, b| match (a, b) {
                        (Kept::Elements, _) | (_, Kept::Elements) => Kept::Elements,
                        (a, b) if a == b => a,
                        _ => Kept::Paths,
                    })
                }
                ExprKind::Update { base, .. } => match kept[base] {
                    Kept::Nothing => Kept::Nothing,
                    _ => Kept::Elements,
                },
                _ => Kept::Nothing,
            };
            kept.insert(x, k);
        }
        match kept[&x] {
            Kept::All => {
                return Some(Asynchronous {
                    arms: Vec::new(),
                    tail: false,
                });
            }
            Kept::Nothing => {
                let message = format!(
                    "{} is assigned without an edge on every path, and another value with one",
                    self.name_of(run, i)
                );
                faults.add(Reason::Clock, self.out.exprs[x.index()].span, message);
                return None;
            }
            Kept::Elements => {
                let span = self.out.exprs[x.index()].span;
                let message = format!(
                    "{} can keep a part of its value without an edge, which is not lowered by \
                     this version of the stage",
                    self.name_of(run, i)
                );
                faults.add(Reason::Unknown, span, message);
                return None;
            }
            Kept::Paths => {}
        }
        // The branches in front that assign on every path.
        let mut out = Vec::new();
        let mut at = x;
        let rest = loop {
            let ExprKind::Select { arms, otherwise } = &self.out.exprs[at.index()].kind else {
                break None;
            };
            let ahead = arms.iter().take_while(|a| kept[&a.value] == Kept::Nothing);
            let ahead = ahead.count();
            out.extend_from_slice(&arms[..ahead]);
            let mut left = arms[ahead..].iter().map(|a| a.value).chain([*otherwise]);
            if left.all(|x| kept[&x] == Kept::All) {
                break None;
            }
            if ahead < arms.len() {
                break Some((at, ahead));
            }
            at = *otherwise;
        };
        let Some((at, ahead)) = rest else {
            return Some(Asynchronous {
                arms: out,
                tail: false,
            });
        };
        let arm = self.tail(run, &tree, &kept, x, (at, ahead), hold);
        out.extend(arm);
        Some(Asynchronous {
            arms: out,
            tail: true,
        })
    }

    /// One branch for what the value `at` chooses from its arm `ahead` on: the
    /// condition that it assigns, and the value then.
    fn tail(
        &mut self,
        run: &mut Run<'a>,
        tree: &[ExprId],
        kept: &FastMap<ExprId, Kept>,
        x: ExprId,
        (at, ahead): (ExprId, usize),
        hold: ExprId,
    ) -> Option<Arm> {
        let ExprKind::Select { arms, .. } = &self.out.exprs[x.index()].kind else {
            return None;
        };
        let boolean = self.out.exprs[arms.first()?.condition.index()].ty;
        let span = self.out.exprs[at.index()].span;
        let mut truth = |lower: &mut Self, b: bool| {
            let kind = ExprKind::Design(design::ExprKind::Value(Value::Integer(i64::from(b))));
            lower.entry(&mut run.entries, boolean, kind, span)
        };
        let (never, always) = (truth(self, false), truth(self, true));
        // For each value, whether it is assigned and what it is then.
        let mut to: FastMap<ExprId, (ExprId, ExprId)> = FastMap::default();
        for &y in tree.iter().filter(|y| **y <= at) {
            let e = &self.out.exprs[y.index()];
            let (ty, span) = (e.ty, e.span);
            let new = match (kept[&y], &e.kind) {
                (Kept::Nothing, _) => (always, y),
                (Kept::All, _) => (never, hold),
                (_, ExprKind::Select { arms, otherwise }) => {
                    let from = if y == at { ahead } else { 0 };
                    let arms = arms[from..].to_vec();
                    let last = to[otherwise];
                    let holds = arms.iter().map(|a| Arm {
                        condition: a.condition,
                        value: to[&a.value].0,
                    });
                    let holds = holds.collect();
                    // Where the value is assigned, no arm that keeps it is
                    // chosen.
                    let mut values: Vec<Arm> = (arms.iter())
                        .filter(|a| to[&a.value].1 != hold)
                        .map(|a| Arm {
                            condition: a.condition,
                            value: to[&a.value].1,
                        })
                        .collect();
                    let mut other = last.1;
                    if other == hold {
                        other = values.pop().map_or(hold, |a| a.value);
                    }
                    let condition = self.chosen(run, boolean, holds, last.0, span);
                    let condition = match &self.out.exprs[condition.index()].kind {
                        ExprKind::Select { arms, otherwise } => match arms.as_slice() {
                            [a] if a.value == always && *otherwise == never => a.condition,
                            _ => condition,
                        },
                        _ => condition,
                    };
                    (condition, self.chosen(run, ty, values, other, span))
                }
                // Elements that are kept are refused.
                _ => (never, hold),
            };
            to.insert(y, new);
        }
        let (condition, value) = *to.get(&at)?;
        Some(Arm { condition, value })
    }

    /// Whether a run with an edge that leaves `with` leaves what the run
    /// without one does wherever that one, which leaves `without`, assigns.
    #[allow(clippy::too_many_arguments)]
    fn overrides_nothing(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        asynchronous: &Asynchronous,
        without: ExprId,
        with: ExprId,
        hold: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<bool> {
        if self.is_same_where_assigned(run, i, without, with, hold, faults)? {
            return Some(true);
        }
        // The two are not made alike. Put what each branch says into the other
        // one, if an evaluation of its condition is no error where the run
        // with an edge does not reach it.
        let arms = &asynchronous.arms;
        if asynchronous.tail || !arms.iter().all(|a| self.is_total(a.condition)) {
            return Some(false);
        }
        let mut facts = Facts::default();
        for a in arms {
            facts.insert(a.condition, true);
            let same = self.reduced(run, with, &facts, faults)?
                == self.reduced(run, a.value, &facts, faults)?;
            if !same {
                return Some(false);
            }
            facts.insert(a.condition, false);
        }
        Some(true)
    }

    /// The same for two values that choose by the same conditions in the same
    /// order.
    fn is_same_where_assigned(
        &self,
        run: &mut Run<'a>,
        i: usize,
        without: ExprId,
        with: ExprId,
        hold: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<bool> {
        let span = run.atoms.list[i].span;
        let mut seen = FastSet::default();
        // Each value with the number of its next arm.
        let mut todo = vec![((without, 0), (with, 0))];
        while let Some((a, b)) = todo.pop() {
            if a.0 == hold || a == b || !seen.insert((a, b)) {
                continue;
            }
            if !self.step(run, 1, span, faults) {
                return None;
            }
            let kind = |x: ExprId| &self.out.exprs[x.index()].kind;
            let (
                ExprKind::Select {
                    arms: x,
                    otherwise: p,
                },
                ExprKind::Select {
                    arms: y,
                    otherwise: q,
                },
            ) = (kind(a.0), kind(b.0))
            else {
                // One of them can be at its end.
                let next = |(x, n): (ExprId, usize)| match kind(x) {
                    ExprKind::Select { arms, otherwise } if n == arms.len() => (*otherwise, 0),
                    _ => (x, n),
                };
                if (next(a), next(b)) == (a, b) {
                    return Some(false);
                }
                todo.push((next(a), next(b)));
                continue;
            };
            match (x.get(a.1), y.get(b.1)) {
                (None, None) => todo.push(((*p, 0), (*q, 0))),
                (None, _) => todo.push(((*p, 0), b)),
                (_, None) => todo.push((a, (*q, 0))),
                (Some(x), Some(y)) if x.condition == y.condition => {
                    todo.push(((a.0, a.1 + 1), (b.0, b.1 + 1)));
                    todo.push(((x.value, 0), (y.value, 0)));
                }
                _ => return Some(false),
            }
        }
        Some(true)
    }

    /// Whether an evaluation of the condition is an error in no execution.
    fn is_total(&self, x: ExprId) -> bool {
        let mut todo = vec![x];
        let mut seen = FastSet::default();
        while let Some(x) = todo.pop() {
            if !seen.insert(x) {
                continue;
            }
            let e = &self.out.exprs[x.index()];
            let ExprKind::Design(kind) = &e.kind else {
                return false;
            };
            let total = match kind {
                design::ExprKind::Value(_)
                | design::ExprKind::Object(_)
                | design::ExprKind::Global(_) => true,
                design::ExprKind::Index { .. }
                | design::ExprKind::Slice { .. }
                | design::ExprKind::Field { .. } => {
                    let n =
                        crate::word::names::name_in(self.unit, &self.types, &*self.out.exprs, x);
                    if n.is_some_and(|n| n.end.is_none()) {
                        continue;
                    }
                    false
                }
                design::ExprKind::Call(c) => match &c.callee {
                    Callee::Operation(Operation::Unary(UnaryOp::Not)) => true,
                    Callee::Operation(Operation::Binary(op)) => match op {
                        BinaryOp::Eq
                        | BinaryOp::Ne
                        | BinaryOp::Lt
                        | BinaryOp::Le
                        | BinaryOp::Gt
                        | BinaryOp::Ge => true,
                        BinaryOp::And | BinaryOp::Or => {
                            // Those of arrays ask for equal lengths.
                            !matches!(self.types.get(e.ty).kind, TypeKind::Array { .. })
                        }
                        _ => false,
                    },
                    _ => false,
                },
                _ => false,
            };
            if !total {
                return false;
            }
            super::operands(kind, &mut todo);
        }
        true
    }

    /// The value of the driver of the atom `i` at the start (LRM 14.7.2): the
    /// default value of the signal.
    fn initial(&self, run: &mut Run<'a>, i: usize, faults: &mut Faults<'_>) -> Option<Initial> {
        let atom = &run.atoms.list[i];
        let (span, target) = (atom.span, atom.shape);
        if self.is_numeric(target.ty) {
            let message = "a register would store a physical or floating-point value";
            faults.add(Reason::Type, span, message);
            return None;
        }
        let (init, ty) = match atom.of {
            Driven::Object(o) => {
                let o = &self.unit.objects[o.index()];
                (&o.init, o.ty)
            }
            Driven::Global(g) => {
                let g = &self.unit.globals[g.index()];
                (&g.init, g.ty)
            }
            Driven::State(_) => return None,
        };
        let value = match init {
            None => return self.leftmost(run, target, span, faults),
            Some(Init::Value(Known::Known(v))) => v,
            Some(Init::Value(Known::Unknown(u))) => {
                faults.unknown(*u, span);
                return None;
            }
            Some(Init::Expr(_)) => {
                later(
                    faults,
                    span,
                    "a signal with a default value that is not static",
                );
                return None;
            }
        };
        let mut shape = Shape::from(*ty.known()?);
        let mut v = Some(Cow::Borrowed(value));
        for s in &atom.part.part {
            v = v.and_then(|v| self.initial_part(&v, shape, s));
            shape = self.types.part(shape, s).unwrap_or(shape);
        }
        let Some(v) = v else {
            later(faults, span, "a part of a default value of this form");
            return None;
        };
        let mut value = v.into_owned();
        // The index values are those of the signal.
        if let (Value::Array(a), Some(range)) = (&mut value, self.types.range(target)) {
            a.ranges = vec![range];
        }
        Some(Initial { value, given: true })
    }

    /// The part `s` of a value, also of an array of several dimensions.
    fn initial_part<'v>(
        &self,
        v: &Cow<'v, Value>,
        of: Shape,
        s: &Selector,
    ) -> Option<Cow<'v, Value>> {
        let (Selector::Index(list), Value::Array(a)) = (s, &**v) else {
            return self.part_of_value(v, of, s);
        };
        if list.len() == 1 {
            return self.part_of_value(v, of, s);
        }
        let TypeKind::Array { indexes, .. } = &self.types.get(of.ty).kind else {
            return None;
        };
        let mut at = 0;
        for (i, index) in list.iter().zip(indexes) {
            let IndexRange::Static(r) = index.range else {
                return None;
            };
            at = at * length(&r) + position(&r, *i)?;
        }
        let at = usize::try_from(at).ok()?;
        Some(Cow::Owned(match &a.elements {
            Elements::Positions(v) => Value::Integer(i64::from(*v.get(at)?)),
            Elements::Integers(v) => Value::Integer(*v.get(at)?),
            Elements::Reals(v) => Value::Real(*v.get(at)?),
            Elements::Values(v) => v.get(at)?.clone(),
        }))
    }

    /// The value with the leftmost value of each scalar subtype (LRM 6.4.2.3).
    fn leftmost(
        &self,
        run: &mut Run<'a>,
        of: Shape,
        span: design::SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<Initial> {
        // The subtypes in it, each before those that have it as an element.
        let mut list = vec![of.ty];
        let mut seen: FastSet<TypeId> = [of.ty].into_iter().collect();
        let mut next = 0;
        while let Some(&t) = list.get(next) {
            next += 1;
            let mut add = |t: TypeId| {
                if seen.insert(t) {
                    list.push(t);
                }
            };
            match &self.types.get(t).kind {
                TypeKind::Array { element, .. } => add(*element),
                TypeKind::Record { fields } => fields.iter().for_each(|f| add(f.ty)),
                _ => {}
            }
        }
        list.sort_unstable();
        // Each with the number of its scalar elements.
        let mut values: FastMap<TypeId, (Value, usize)> = FastMap::default();
        for t in list {
            let value = match &self.types.get(t).kind {
                TypeKind::Enumeration {
                    range: Bounds::Static(r),
                    ..
                }
                | TypeKind::Integer {
                    range: Bounds::Static(r),
                } => Some((Value::Integer(r.left), 1)),
                TypeKind::Record { fields } => {
                    let list = fields.iter().map(|f| values.get(&f.ty));
                    let list: Option<Vec<&(Value, usize)>> = list.collect();
                    let size = list.iter().flatten().fold(0, |n, v| v.1.saturating_add(n));
                    if !self.step(run, fields.len() + size / 64, span, faults) {
                        return None;
                    }
                    let list = list.map(|l| l.into_iter().map(|v| v.0.clone()).collect());
                    list.map(|l| (Value::Record(l), size))
                }
                TypeKind::Array { indexes, element } => {
                    let ranges = indexes.iter().map(|i| match i.range {
                        _ if t == of.ty && of.range.is_some() => of.range,
                        IndexRange::Static(r) => Some(r),
                        _ => None,
                    });
                    let ranges: Option<Vec<Range>> = ranges.collect();
                    match ranges.zip(values.get(element)) {
                        Some((ranges, v)) => {
                            let v = v.clone();
                            Some(self.filled(run, ranges, *element, v, span, faults)?)
                        }
                        None => None,
                    }
                }
                _ => None,
            };
            if let Some(v) = value {
                values.insert(t, v);
            }
        }
        match values.remove(&of.ty) {
            Some((value, _)) => Some(Initial {
                value,
                given: false,
            }),
            None => {
                later(
                    faults,
                    span,
                    "a signal without a default value of this subtype",
                );
                None
            }
        }
    }

    /// The array with the value `v`, which has `size` scalar elements, in each element.
    fn filled(
        &self,
        run: &mut Run<'a>,
        ranges: Vec<Range>,
        element: TypeId,
        (v, size): (Value, usize),
        span: design::SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<(Value, usize)> {
        let count = ranges
            .iter()
            .try_fold(1i128, |n, r| n.checked_mul(length(r)));
        let count = count.and_then(|n| usize::try_from(n).ok());
        let count = count.unwrap_or(usize::MAX);
        let size = size.saturating_mul(count);
        let own = match v {
            Value::Integer(_) => 0,
            _ => count,
        };
        let steps = own.saturating_add(size / 64);
        if !self.step(run, steps, span, faults) {
            return None;
        }
        let elements = match (&self.types.get(element).kind, v) {
            (TypeKind::Enumeration { literals, .. }, Value::Integer(i))
                if literals.len() <= 256 =>
            {
                Elements::Positions(vec![u8::try_from(i).ok()?; count])
            }
            (_, Value::Integer(i)) => Elements::Integers(vec![i; count]),
            (_, v) => Elements::Values(vec![v; count]),
        };
        Some((Value::Array(ArrayValue { ranges, elements }), size))
    }
}
