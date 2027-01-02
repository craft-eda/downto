//! Combinational processes that read a variable before they assign it (WS-5).
//!
//! Such a process gives its drivers what the run before left in the variable. If
//! it runs again and again for the same signals, each variable that a run
//! assigns on every path gets a value of the signals alone, one after the
//! other, and then nothing changes any more. [`Lower::settle_drivers`] finds that
//! value: in what a run leaves, the value of each variable from before the run
//! stands as a state, and in its place comes what the run leaves in that
//! variable, and so on. Each expression is rewritten once, whoever uses it, so
//! the work is linear in what the process computes. It ends where a variable
//! comes back to itself, which is one that counts, toggles or keeps its value:
//! such a driver has no settled value.
//!
//! The source computes that value too, in a later run. By then a signal can have
//! changed, so a further run for the same signals can evaluate an operation for
//! operands that no run of the source has, or give a variable a value that is none
//! of its subtype. The value of the item can show neither. So the run notes what
//! it looks at with a variable from before it, or because of one
//! ([`Lower::note`]), and [`Lower::first_error`] refuses each that could be an
//! error for some values of the subtypes of the operands.
use super::process::{Held, Outcome, Run, Slot};
use super::stored::{HOLD, OWN, STATE};
use super::{Entries, Fault, Faults, Lower, Waits};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, BinaryOp, Bounds, Callee, Choice, Direction, ExprId, IndexRange, ObjectId, Operation,
    ProcessId, Range, Selector, SpanId, TypeId, TypeKind, UnaryOp, Value,
};
use crate::word::expr::range_operands;
use crate::word::model::{Driven, EarlyRead, ExprKind, Item, Mechanism, Reason, Step};
use crate::word::names::{Difference, Shape, length, name, position, shown};

/// How deep the operands of an operation are looked at for the values that it
/// can have.
const DEPTH: u32 = 4;

/// The reads of variables that have a value from before the run.
#[derive(Default)]
pub(super) struct Early {
    /// The values of a variable that are on some path, or in some elements,
    /// what it had before.
    pub kept: FastSet<(u32, ExprId)>,
    /// The first read of each, in the order of the source.
    pub reads: FastMap<usize, SpanId>,
}

impl Run<'_> {
    /// Note that the variable `atom` has the value `to`, which is that of one of
    /// `slots` on some path or in some elements.
    pub fn keep_early(&mut self, atom: usize, slots: &[Slot], to: Held) {
        let Held::Value(x) = to else { return };
        let of = atom as u32;
        let kept = &self.early.kept;
        let is_kept = |s: &Slot| match s.held {
            Held::Before => true,
            Held::Value(x) => !kept.is_empty() && kept.contains(&(of, x)),
            _ => false,
        };
        if !self.signals[atom] && slots.iter().any(is_kept) {
            self.early.kept.insert((of, x));
        }
    }
}

/// What can be an error for another value of a variable.
#[derive(Clone, Copy)]
pub(super) enum Check {
    /// The operation of the expression.
    Operation(ExprId),
    /// The value is one of the subtype.
    Fits(ExprId, TypeId),
    /// So it is, and an object or a result has it, which takes over its index
    /// range where the subtype leaves that open.
    Binds(ExprId, TypeId),
    /// The value tells a length that has to be the one of another value.
    Length(ExprId),
}

impl Check {
    /// What is looked at.
    fn of(self) -> ExprId {
        let (Self::Operation(x) | Self::Fits(x, _) | Self::Binds(x, _) | Self::Length(x)) = self;
        x
    }
}

/// An expression, or the part of its value that these choices lead to.
type Place = (ExprId, Vec<Choice>);

/// A step of the search for the variables that a value depends on.
enum Look {
    Enter(Place),
    /// What is below it is known.
    Leave(Place, Vec<Place>),
}

/// A step of the rewriting.
enum Task {
    Enter(ExprId),
    /// The operands have their values.
    Build(ExprId),
    /// The variable has its value, which the state is.
    Like(ExprId, ExprId),
}

/// The settled value of each expression; none for one that leads back to itself.
type Settled = FastMap<ExprId, Option<ExprId>>;

/// The least and the greatest value of a discrete expression.
type Span = (i128, i128);

impl<'a> Lower<'a> {
    /// The items for what the runs `outcomes` leave, as [`Lower::results`] gives
    /// them. Where these have none because a process without an edge reads a
    /// variable from the run before, they are those of its settled values, if it
    /// has some.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn results_or_settled(
        &mut self,
        run: &mut Run<'a>,
        id: ProcessId,
        waits: &Waits<'a>,
        start: &Option<Outcome>,
        mut outcomes: Vec<Outcome>,
        first: usize,
        faults: &mut Faults<'_>,
    ) -> (Vec<Item>, Vec<usize>) {
        let mut own = Faults {
            of: faults.of,
            first: None,
        };
        let results = self.results(run, id, waits, start, &outcomes, first, &mut own);
        let Some(fault) = own.first else {
            return results;
        };
        // A process that waits for nothing runs once.
        let runs_again = || {
            let names = waits.on.iter();
            let mut names = names.map(|e| name(self.unit, &self.types, *e));
            names.any(|n| n.is_none_or(|n| !n.is_null()))
        };
        let is_combinational =
            run.edges.list.is_empty() && start.is_none() && waits.condition.is_none();
        let can = fault.reason == Reason::Unsettled
            && faults.first.is_none()
            && is_combinational
            && runs_again();
        let settled = match can {
            true => self.settle_drivers(run, &mut outcomes[0]),
            false => Ok(false),
        };
        match settled {
            Ok(true) => self.results(run, id, waits, start, &outcomes, first, faults),
            other => {
                let f = other.err().unwrap_or(fault);
                faults.put(f.reason, f.span, f.unknown, || f.message);
                Default::default()
            }
        }
    }

    /// Give each driver in `o`, the outcome of a run without an edge, its settled
    /// value if it has one that is another. Whether there is one, or why such a
    /// value has no item.
    fn settle_drivers(&mut self, run: &mut Run<'a>, o: &mut Outcome) -> Result<bool, Fault> {
        let mut to = Settled::default();
        let mut from = Vec::new();
        let mut atoms = FastSet::default();
        let mut known = FastMap::default();
        let drivers: Vec<usize> = (0..run.signals.len()).filter(|i| run.signals[*i]).collect();
        for i in drivers {
            let Held::Value(x) = o.slots[i].held else {
                continue;
            };
            if self.reads_of(run, x) & STATE == 0 {
                continue;
            }
            self.settled_value(run, o, x, &mut to)?;
            let Some(new) = to[&x] else { continue };
            // What the driver or a variable keeps could be from before the
            // process has settled.
            let reads = self.reads_of(run, new);
            if reads & (STATE | HOLD) != 0 {
                continue;
            }
            // Each run of the source gives a driver this value that depends on no
            // variable.
            let depends = self.depends(run, o, x, &to, &mut known, &mut atoms)?;
            if depends && reads & OWN != 0 {
                return Err(self.reads_own(run, i, new));
            }
            if depends && let Some(f) = self.rejects(run, o, i) {
                return Err(f);
            }
            from.push((i, new, depends));
        }
        if from.iter().any(|f| f.2) {
            self.first_error(run, o)?;
        }
        for (i, new, depends) in &from {
            o.slots[*i].held = Held::Value(*new);
            if *depends {
                run.settled.insert(*i);
            }
        }
        run.found = self.early_reads(run, o, atoms);
        Ok(!from.is_empty())
    }

    /// The fault of the driver `i` if it has a pulse rejection limit: its value in
    /// a run can remove a transaction that is still to come, which the one of a
    /// further run does not bring back (LRM 10.5.2.2). Without a limit, and with a
    /// transport delay, each run leaves what the last one alone does.
    fn rejects(&self, run: &Run<'a>, o: &Outcome, i: usize) -> Option<Fault> {
        let slot = &o.slots[i];
        let d = slot.delay.flatten()?;
        if let Mechanism::Transport | Mechanism::Inertial { reject: 0 } = d.mechanism {
            return None;
        }
        let places = self.places(run.origins(), [slot.origin].into_iter());
        Some(Fault {
            reason: Reason::Delay,
            span: places.first().copied().unwrap_or(run.atoms.list[i].span),
            message: format!(
                "{} has a pulse rejection limit and depends on a variable from the run before, so \
                 that the value of one run can remove another that is still to come, and further \
                 runs for the same signals do not bring it back (LRM 10.5.2.2)",
                self.name_of(run, i)
            ),
            unknown: None,
        })
    }

    /// Whether the settled value of `x` depends on a variable from before the run.
    /// The parts of each that it depends on, and of those they depend on, are added
    /// to `atoms`. What the rewriting leaves out does not count: a branch that is
    /// not taken, a condition between equal values and an element that is not read.
    fn depends(
        &mut self,
        run: &mut Run<'a>,
        o: &Outcome,
        x: ExprId,
        to: &Settled,
        known: &mut FastMap<Place, bool>,
        atoms: &mut FastSet<usize>,
    ) -> Result<bool, Fault> {
        let first = (x, Vec::new());
        let mut left = vec![first.clone()];
        while let Some(place) = left.pop() {
            let mut todo = vec![Look::Enter(place)];
            while let Some(look) = todo.pop() {
                match look {
                    Look::Enter(p) => {
                        if known.contains_key(&p) {
                            continue;
                        }
                        self.count_step(run, p.0)?;
                        if self.reads_of(run, p.0) & STATE == 0 {
                            known.insert(p, false);
                        } else if let ExprKind::State(s) = self.out.exprs[p.0.index()].kind {
                            atoms.insert(s.index());
                            left.push((self.left(run, o, s.index()), p.1.clone()));
                            known.insert(p, true);
                        } else {
                            let below = self.needed(run, &p, to);
                            todo.push(Look::Leave(p, below.clone()));
                            todo.extend(below.into_iter().map(Look::Enter));
                        }
                    }
                    Look::Leave(p, below) => {
                        let any = below.iter().any(|p| known[p]);
                        known.insert(p, any);
                    }
                }
            }
        }
        Ok(known[&first])
    }

    /// The operands of the place that decide about its settled value.
    fn needed(&self, run: &Run<'a>, (x, way): &Place, to: &Settled) -> Vec<Place> {
        let settled = |x: ExprId| to.get(&x).copied().flatten().unwrap_or(x);
        let whole = |x: ExprId| (x, Vec::new());
        let kind = &self.out.exprs[x.index()].kind;
        let mut out = Vec::new();
        match kind {
            ExprKind::Select { arms, otherwise } => {
                out.push((*otherwise, way.clone()));
                // The value of all that is behind the arm, if it is one.
                let mut rest = Some(settled(*otherwise));
                for a in arms.iter().rev() {
                    let value = settled(a.value);
                    let holds = self.decided(run, settled(a.condition));
                    if holds == Some(true) {
                        out.clear();
                    }
                    if rest != Some(value) {
                        out.push(whole(a.condition));
                        if holds != Some(false) {
                            rest = holds.map(|_| value);
                        }
                    }
                    if holds != Some(false) {
                        out.push((a.value, way.clone()));
                    }
                }
                return out;
            }
            ExprKind::Design(design::ExprKind::Aggregate(list)) => {
                if let Some((first, rest)) = way.split_first()
                    && let Some(a) = list.iter().find(|a| a.choices.contains(first))
                {
                    return vec![(a.value, rest.to_vec())];
                }
            }
            ExprKind::Design(
                design::ExprKind::Index { prefix, .. } | design::ExprKind::Field { prefix, .. },
            ) => {
                if let Some((choice, _)) = self.element(&kind.renamed(&settled)) {
                    let way = [choice].into_iter().chain(way.iter().cloned());
                    out.push((*prefix, way.collect()));
                    if let ExprKind::Design(design::ExprKind::Index { indexes, .. }) = kind {
                        out.extend(indexes.iter().map(|x| whole(*x)));
                    }
                    return out;
                }
            }
            ExprKind::Design(design::ExprKind::Call(c)) => {
                if let Some(x) = self.deciding(c, self.out.exprs[x.index()].ty, &settled) {
                    return vec![whole(x)];
                }
            }
            _ => {}
        }
        let mut below = Vec::new();
        kind.operands(&mut below);
        out.extend(below.into_iter().map(whole));
        out
    }

    /// Put the settled values of `x` and of all that is below it into `to`.
    fn settled_value(
        &mut self,
        run: &mut Run<'a>,
        o: &Outcome,
        x: ExprId,
        to: &mut Settled,
    ) -> Result<(), Fault> {
        let mut open: FastSet<ExprId> = FastSet::default();
        let mut below = Vec::new();
        let mut todo = vec![Task::Enter(x)];
        while let Some(task) = todo.pop() {
            match task {
                Task::Enter(x) => {
                    if to.contains_key(&x) {
                        continue;
                    }
                    self.count_step(run, x)?;
                    if self.reads_of(run, x) & STATE == 0 {
                        to.insert(x, Some(x));
                        continue;
                    }
                    if let ExprKind::State(s) = self.out.exprs[x.index()].kind {
                        let left = self.left(run, o, s.index());
                        todo.push(Task::Like(x, left));
                        // It is left as it was, or it leads back to itself: then
                        // all on the way there has no value.
                        if left != x && open.insert(x) {
                            todo.push(Task::Enter(left));
                        }
                        continue;
                    }
                    below.clear();
                    self.out.exprs[x.index()].kind.operands(&mut below);
                    todo.push(Task::Build(x));
                    todo.extend(below.iter().rev().map(|x| Task::Enter(*x)));
                }
                Task::Like(x, left) => {
                    let value = to.get(&left).copied().flatten();
                    let value = value.map(|v| {
                        let e = &self.out.exprs[x.index()];
                        self.fitted(&mut run.entries, v, e.ty, e.span)
                    });
                    // The one that is still open is decided last.
                    to.entry(x).or_insert(value);
                }
                Task::Build(x) => {
                    let value = self.rewritten(run, x, to);
                    to.insert(x, value);
                }
            }
        }
        Ok(())
    }

    fn count_step(&self, run: &mut Run<'_>, x: ExprId) -> Result<(), Fault> {
        let mut own = Faults {
            of: self.of,
            first: None,
        };
        let is_left = self.step(run, 1, self.out.exprs[x.index()].span, &mut own);
        match own.first {
            Some(f) if !is_left => Err(f),
            _ => Ok(()),
        }
    }

    /// The expression `x` over the settled values of its operands.
    fn rewritten(&mut self, run: &mut Run<'a>, x: ExprId, to: &Settled) -> Option<ExprId> {
        let e = &self.out.exprs[x.index()];
        let mut below = Vec::new();
        e.kind.operands(&mut below);
        let of = |x: &ExprId| to.get(x).copied().flatten();
        if below.iter().any(|x| of(x).is_none()) {
            return None;
        }
        let (ty, span) = (e.ty, e.span);
        let kind = e.kind.renamed(&|x| of(&x).unwrap_or(x));
        if let Some(b) = self.folded(&kind) {
            let kind = design::ExprKind::Value(Value::Integer(i64::from(b)));
            return Some(self.entry(&mut run.entries, ty, ExprKind::Design(kind), span));
        }
        if let Some((_, x)) = self.element(&kind) {
            return Some(x);
        }
        Some(match kind {
            ExprKind::Select { arms, otherwise } => {
                let mut last = otherwise;
                let mut left = Vec::with_capacity(arms.len());
                for a in arms {
                    match self.decided(run, a.condition) {
                        Some(false) => {}
                        Some(true) => {
                            last = a.value;
                            break;
                        }
                        None => left.push(a),
                    }
                }
                self.chosen(run, ty, left, last, span)
            }
            ExprKind::Design(kind) => {
                let same = kind.clone();
                match self.computed_entry(run, ty, kind, span) {
                    Some(x) => x,
                    None => self.entry(&mut run.entries, ty, ExprKind::Design(same), span),
                }
            }
            kind => self.entry(&mut run.entries, ty, kind, span),
        })
    }

    /// The fault of a driver whose settled value `x` reads a signal that the
    /// process drives: the run changes that signal, so the next one is not for
    /// the same signals.
    fn reads_own(&self, run: &mut Run<'a>, i: usize, x: ExprId) -> Fault {
        let mut at = x;
        let mut below = Vec::new();
        loop {
            below.clear();
            self.out.exprs[at.index()].kind.operands(&mut below);
            let next = below.iter().find(|x| self.reads_of(run, **x) & OWN != 0);
            let Some(next) = next else { break };
            at = *next;
        }
        let of = match &self.out.exprs[at.index()].kind {
            ExprKind::Design(design::ExprKind::Object(o)) => {
                shown(self.unit, Driven::Object(*o), &[])
            }
            ExprKind::Design(design::ExprKind::Global(g)) => {
                shown(self.unit, Driven::Global(*g), &[])
            }
            _ => String::new(),
        };
        Fault {
            reason: Reason::Unsettled,
            span: self.out.exprs[at.index()].span,
            message: format!(
                "{} depends on a variable from the run before, and after another run on {of}, \
                 which the process drives itself (LRM 6.4.2.4)",
                self.name_of(run, i)
            ),
            unknown: None,
        }
    }

    /// Note what the run evaluates now, if a variable from before the run has a part
    /// in it or decides that it is evaluated. An assertion has no result.
    #[inline]
    pub(super) fn note(&self, run: &mut Run<'a>, check: Check) {
        let x = check.of();
        if run.edges.now != 0 || run.calls.asserts {
            return;
        }
        let late = run.is_late();
        if self.reads_of(run, x) & STATE != 0 || late {
            run.checks.push((check, late));
        }
    }

    /// Look at all that a run evaluates for values that no run of the source can
    /// have, for what could be an error. What depends on no variable from before
    /// the run is the same in each run for the same signals.
    fn first_error(&mut self, run: &mut Run<'a>, o: &Outcome) -> Result<(), Fault> {
        for (check, late) in std::mem::take(&mut run.checks) {
            let x = check.of();
            self.count_step(run, x)?;
            // What a check looks at stands before it.
            self.reads_of(run, x);
            let (first, reads) = (run.first, &run.reads);
            let is_new = |x: ExprId| late || reads[x.index() - first] & STATE != 0;
            let is_safe = match check {
                Check::Operation(x) => self.is_safe(&run.entries, o, x, &is_new),
                Check::Fits(x, ty) => self.fits(&run.entries, o, x, ty),
                Check::Binds(x, ty) => {
                    self.fits(&run.entries, o, x, ty)
                        && (!self.is_open(ty) || self.index_range(&run.entries, x, 0).is_some())
                }
                Check::Length(_) => false,
            };
            if !is_safe {
                return Err(self.can_be_error(x));
            }
        }
        Ok(())
    }

    fn can_be_error(&self, x: ExprId) -> Fault {
        Fault {
            reason: Reason::Unsettled,
            span: self.out.exprs[x.index()].span,
            message: "a variable has its value from the run before here, and with the one after \
                      another run for the same signals an operation can be an error that the \
                      process does not have (LRM 6.4.2.4)"
                .into(),
            unknown: None,
        }
    }

    /// Whether the operation of `x` is an error for no values that its operands
    /// can have. Only those for which `is_new` says so can have others than in
    /// the source.
    ///
    /// An operation can be an error by the values of its operands and by their
    /// index ranges. A value with an index range that is not static has to be as
    /// in the source where an index or a slice goes into it. Elsewhere its length
    /// is enough ([`Lower::is_firm`]). What is not listed here is not safe.
    fn is_safe(
        &self,
        entries: &Entries,
        o: &Outcome,
        x: ExprId,
        is_new: &dyn Fn(ExprId) -> bool,
    ) -> bool {
        use design::ExprKind as Kind;
        let e = &self.out.exprs[x.index()];
        let is_in = |x: ExprId, r: &Range| !is_new(x) || self.is_within(o, x, r);
        let firm = |x: &ExprId| !is_new(*x) || self.is_firm(entries, *x);
        let kind = match &e.kind {
            // The run evaluates the operands before it joins them.
            ExprKind::State(_) | ExprKind::Hold | ExprKind::Select { .. } => return true,
            ExprKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                return !is_new(*selector) || self.takes_all(*matching, *selector, alternatives);
            }
            ExprKind::Update { base, part, .. } => {
                return self.is_safe_place(*base, part, is_new(x), &is_in);
            }
            ExprKind::Design(kind) => kind,
        };
        match kind {
            Kind::Value(_) | Kind::Object(_) | Kind::Global(_) | Kind::Field { .. } => true,
            Kind::Index { prefix, indexes } => {
                let ranges: Option<Vec<Range>> = (0..indexes.len() as u32)
                    .map(|d| self.index_range(entries, *prefix, d))
                    .collect();
                match ranges {
                    Some(r) => indexes.iter().zip(&r).all(|(x, r)| is_in(*x, r)),
                    None => !is_new(x),
                }
            }
            Kind::Slice { prefix, range } => match self.index_range(entries, *prefix, 0) {
                Some(of) => is_slice(range, &of, &is_in),
                None => !is_new(x),
            },
            Kind::Aggregate(list) => self.is_safe_aggregate(entries, o, x, list, is_new),
            Kind::Convert(y) | Kind::Qualify(y) => !is_new(*y) || self.fits(entries, o, *y, e.ty),
            Kind::Call(c) => {
                let list: Option<Vec<ExprId>> = c.arguments.iter().copied().collect();
                let (Callee::Operation(of), Some(list), None) = (&c.callee, list, c.object) else {
                    return false;
                };
                list.iter().all(firm) && self.is_safe_call(entries, o, x, of, &list, is_new)
            }
            Kind::Dereference(_)
            | Kind::Attribute { .. }
            | Kind::Allocate(_)
            | Kind::Unknown(_) => false,
        }
    }

    /// Whether the value `x` is no array, or one whose length is the same in each
    /// run, with elements that all have static index ranges.
    fn is_firm(&self, entries: &Entries, x: ExprId) -> bool {
        let ty = self.out.exprs[x.index()].ty;
        let TypeKind::Array { indexes, .. } = &self.types.get(ty).kind else {
            return !self.is_open_inside(ty);
        };
        let is_static = |i: &design::Index| matches!(i.range, IndexRange::Static(_));
        !self.is_open_inside(ty)
            && (indexes.iter().all(is_static) || self.count_of(entries, x).is_some())
    }

    /// Whether the place that `part` leads to in `base` is there. The value for it
    /// has been looked at with the subtype of the target. `is_new` tells whether
    /// anything in the assignment can be another value than in the source.
    fn is_safe_place(
        &self,
        base: ExprId,
        part: &[Step],
        is_new: bool,
        is_in: &dyn Fn(ExprId, &Range) -> bool,
    ) -> bool {
        let mut shape = Shape::from(self.out.exprs[base.index()].ty);
        // Whether the index range is that of a slice with bounds that move.
        let mut moves = false;
        for s in part {
            let by = match s {
                Step::Field(f) => Selector::Field(*f),
                Step::Slice(r) => match self.types.range(shape).filter(|_| !moves) {
                    Some(of) if !is_slice(r, &of, is_in) => return false,
                    None if is_new => return false,
                    _ => match r {
                        Bounds::Static(r) => {
                            moves = false;
                            Selector::Slice(*r)
                        }
                        Bounds::Dynamic(_) => {
                            moves = true;
                            continue;
                        }
                    },
                },
                Step::Index(list) => {
                    let TypeKind::Array { indexes, .. } = &self.types.get(shape.ty).kind else {
                        return false;
                    };
                    let ranges: Option<Vec<Range>> = match indexes.as_slice() {
                        _ if moves => None,
                        [_] => self.types.range(shape).map(|r| vec![r]),
                        all => (all.iter())
                            .map(|i| match i.range {
                                IndexRange::Static(r) => Some(r),
                                _ => None,
                            })
                            .collect(),
                    };
                    match ranges {
                        Some(r) if !list.iter().zip(&r).all(|(x, r)| is_in(*x, r)) => return false,
                        None if is_new => return false,
                        _ => {}
                    }
                    moves = false;
                    Selector::Index(Vec::new())
                }
            };
            let Some(next) = self.types.part(shape, &by) else {
                return false;
            };
            shape = next;
        }
        true
    }

    /// Whether the aggregate `x` has a value for each element, and each is one of
    /// the subtype of the element (LRM 9.3.3).
    fn is_safe_aggregate(
        &self,
        entries: &Entries,
        o: &Outcome,
        x: ExprId,
        list: &[design::Association],
        is_new: &dyn Fn(ExprId) -> bool,
    ) -> bool {
        let ty = self.out.exprs[x.index()].ty;
        if !is_new(x) {
            return true;
        }
        if self.is_open_inside(ty) {
            return false;
        }
        let fits = |x: ExprId, ty: TypeId| !is_new(x) || self.fits(entries, o, x, ty);
        let (indexes, element) = match &self.types.get(ty).kind {
            TypeKind::Record { fields } => {
                let fits = |f: usize, x: ExprId| fields.get(f).is_some_and(|f| fits(x, f.ty));
                return list.iter().enumerate().all(|(i, a)| {
                    // One without a choice is by its position.
                    let by_name = |c: &Choice| match c {
                        Choice::Field(f) => fits(*f as usize, a.value),
                        Choice::Others => (0..fields.len()).all(|f| fits(f, a.value)),
                        Choice::Value(_)
                        | Choice::Range(_)
                        | Choice::Expr(_)
                        | Choice::Dynamic(_) => false,
                    };
                    match a.choices.as_slice() {
                        [] => fits(i, a.value),
                        list => list.iter().all(by_name),
                    }
                });
            }
            TypeKind::Array { indexes, element } => (indexes, *element),
            _ => return false,
        };
        let [index] = indexes.as_slice() else {
            return false;
        };
        let own = match index.range {
            IndexRange::Static(r) => Some(r),
            IndexRange::Open => None,
            IndexRange::Dynamic(_) | IndexRange::Unknown(_) => return false,
        };
        let place = own.or(self.discrete(index.ty));
        // The number of elements without `others`; none where it is that of a
        // value that is as in the source.
        let (mut count, mut others) = (Some(0i128), false);
        for a in list {
            // A value of the type itself has several elements.
            let is_part =
                self.types.get(self.out.exprs[a.value.index()].ty).base == self.types.get(ty).base;
            let n = match is_part {
                true => self.count_of(entries, a.value),
                false => Some(1),
            };
            if is_part && n.is_none() && is_new(a.value) || !is_part && !fits(a.value, element) {
                return false;
            }
            let mut add = |n: Option<i128>| count = count.zip(n).map(|(a, b)| a + b);
            if a.choices.is_empty() {
                add(n);
            }
            for c in &a.choices {
                let is_there = |i: i64| place.is_some_and(|r| position(&r, i).is_some());
                match c {
                    Choice::Value(Value::Integer(i)) if !is_part => {
                        if !is_there(*i) {
                            return false;
                        }
                        add(Some(1));
                    }
                    Choice::Range(r) => {
                        let is_null = length(r) == 0;
                        if !is_null && !(is_there(r.left) && is_there(r.right))
                            || is_part && n.is_some_and(|n| n != length(r))
                        {
                            return false;
                        }
                        add(Some(length(r)));
                    }
                    Choice::Others if !is_part => others = true,
                    // A single one, so the aggregate has this index value alone.
                    Choice::Expr(x) if !is_part && !is_new(*x) => add(Some(1)),
                    Choice::Expr(_)
                    | Choice::Dynamic(_)
                    | Choice::Value(_)
                    | Choice::Field(_)
                    | Choice::Others => return false,
                }
            }
        }
        match (own, count) {
            (Some(r), Some(n)) if others => n <= length(&r),
            (Some(r), Some(n)) => n == length(&r),
            (None, _) => !others,
            (Some(_), None) => true,
        }
    }

    /// The same for the operation `of` with the operands `list`. The length of
    /// each array among them is the one in the source.
    fn is_safe_call(
        &self,
        entries: &Entries,
        o: &Outcome,
        x: ExprId,
        of: &Operation,
        list: &[ExprId],
        is_new: &dyn Fn(ExprId) -> bool,
    ) -> bool {
        use BinaryOp as B;
        use UnaryOp as U;
        let ty = self.out.exprs[x.index()].ty;
        let is_array = |ty: TypeId| matches!(self.types.get(ty).kind, TypeKind::Array { .. });
        let of_array = |x: &ExprId| is_array(self.out.exprs[x.index()].ty);
        // The source can have left such an operation out.
        let same_lengths = || {
            let arrays = list.iter().filter(|x| of_array(x));
            let mut lengths = arrays.map(|x| self.count_of(entries, *x));
            match lengths.next() {
                None => true,
                Some(first) => first.is_some() && lengths.all(|n| n == first),
            }
        };
        let is_in_type = || {
            let own = self.type_span(x);
            (self.result_of(o, x, 0).zip(own)).is_some_and(|(v, t)| v.0 >= t.0 && v.1 <= t.1)
        };
        match (of, list) {
            (Operation::Unary(op), [_]) => match op {
                U::Minus | U::Abs => is_in_type(),
                U::Condition | U::Plus | U::Not => true,
                U::And | U::Or | U::Nand | U::Nor | U::Xor | U::Xnor => true,
            },
            (Operation::Binary(op), [_, _]) => match op {
                B::And | B::Or | B::Nand | B::Nor | B::Xor | B::Xnor => same_lengths(),
                B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge => true,
                B::Sll | B::Srl | B::Sla | B::Sra | B::Rol | B::Ror => true,
                B::Concat => self.is_safe_concat(entries, o, x, list, is_new),
                B::Add | B::Sub | B::Mul | B::Div | B::Mod | B::Rem => is_in_type(),
                B::MatchEq | B::MatchNe | B::MatchLt | B::MatchLe | B::MatchGt | B::MatchGe => {
                    false
                }
                B::Pow => false,
            },
            (Operation::Predefined(name), [_, _]) => {
                matches!(name.as_str(), "minimum" | "maximum") && !is_array(ty)
            }
            (Operation::Attribute { attribute, .. }, [_]) => attribute.as_str() == "pos",
            (
                Operation::Package {
                    declaration,
                    parameters,
                    ..
                },
                _,
            ) => {
                let Some((package, name)) = self.packaged(*declaration) else {
                    return false;
                };
                // A number is one of the subtype of its parameter.
                let least = |p: &design::DeclarationId| {
                    let path = self.unit.declarations[p.index()].path.last();
                    match path {
                        Some(design::Segment::Name { name, .. }) => match name.as_str() {
                            "natural" => Some(0),
                            "integer" => Some(i128::from(i32::MIN)),
                            _ => None,
                        },
                        _ => None,
                    }
                };
                let is_number = |x: &ExprId| {
                    let ty = self.out.exprs[x.index()].ty;
                    matches!(self.types.get(ty).kind, TypeKind::Integer { .. })
                };
                let numbers = list.iter().enumerate().filter(|(_, x)| is_number(x));
                let are_numbers = || {
                    numbers.clone().all(|(i, x)| {
                        let least = parameters.get(i).and_then(least);
                        !is_new(*x)
                            || (least.zip(self.values_of(o, *x, 0)))
                                .is_some_and(|(least, (low, _))| low >= least)
                    })
                };
                let name = name.trim_matches('"');
                match package {
                    "std_logic_1164" => match name {
                        "and" | "or" | "nand" | "nor" | "xor" | "xnor" => same_lengths(),
                        "not" | "??" | "to_bit" | "to_bitvector" | "to_stdulogic"
                        | "to_stdlogicvector" | "to_stdulogicvector" | "to_x01" | "to_x01z"
                        | "to_ux01" | "is_x" => true,
                        "sll" | "srl" | "rol" | "ror" => are_numbers(),
                        _ => false,
                    },
                    "numeric_std"
                    | "numeric_bit"
                    | "numeric_std_unsigned"
                    | "numeric_bit_unsigned" => match name {
                        "and" | "or" | "nand" | "nor" | "xor" | "xnor" => same_lengths(),
                        "not" | "to_01" | "to_x01" | "to_x01z" | "to_ux01" | "is_x" => true,
                        "+" | "-" | "*" | "=" | "/=" | "<" | "<=" | ">" | ">=" | "minimum"
                        | "maximum" | "abs" | "shift_left" | "shift_right" | "rotate_left"
                        | "rotate_right" | "sll" | "srl" | "sla" | "sra" | "rol" | "ror" => {
                            are_numbers()
                        }
                        // Their length has to be a static one.
                        "resize" | "to_unsigned" | "to_signed" => {
                            let size = list.get(1).filter(|x| is_number(x));
                            are_numbers() && size.is_none_or(|x| self.constant(*x).is_some())
                        }
                        "to_integer" => is_in_type(),
                        _ => false,
                    },
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// Whether the concatenation `x` of `list` has elements of its element subtype
    /// alone, and no bound outside its index subtype (LRM 9.2.5). The elements of
    /// an operand of its type are some already.
    fn is_safe_concat(
        &self,
        entries: &Entries,
        o: &Outcome,
        x: ExprId,
        list: &[ExprId],
        is_new: &dyn Fn(ExprId) -> bool,
    ) -> bool {
        let ty = self.out.exprs[x.index()].ty;
        let TypeKind::Array { indexes, element } = &self.types.get(ty).kind else {
            return false;
        };
        let ([index], Some(count)) = (indexes.as_slice(), self.extent(entries, x).length()) else {
            return false;
        };
        // It begins at the left bound of the index subtype.
        let has_bounds =
            count == 0 || (self.discrete(index.ty)).is_some_and(|all| count <= length(&all));
        // No conversion gives an array the index range of the element subtype.
        let has_range = |y: ExprId| match &self.types.get(*element).kind {
            TypeKind::Array { indexes, .. } => (indexes.iter().zip(0..)).all(|(i, d)| {
                matches!(i.range, IndexRange::Static(r)
                    if self.index_range(entries, y, d) == Some(r))
            }),
            _ => true,
        };
        let is_element = |y: ExprId| self.fits(entries, o, y, *element) && has_range(y);
        has_bounds
            && (list.iter()).all(|y| !is_new(*y) || self.is_part_of(*y, ty) || is_element(*y))
    }

    /// Whether the value `x` is one of the subtype `ty`, whose index ranges it
    /// has.
    fn fits(&self, entries: &Entries, o: &Outcome, x: ExprId, ty: TypeId) -> bool {
        let own = self.out.exprs[x.index()].ty;
        // All values of a composite type have elements of the same subtypes, but
        // for their index ranges.
        let is_same = || {
            self.types.get(own).base == self.types.get(ty).base
                && self.types.difference(ty, own) != Difference::Inner
        };
        if self.is_open_inside(ty) {
            return false;
        }
        match &self.types.get(ty).kind {
            TypeKind::Integer { range } | TypeKind::Enumeration { range, .. } => match range {
                Bounds::Static(r) => self.is_within(o, x, r),
                Bounds::Dynamic(_) => false,
            },
            TypeKind::Array { indexes, .. } => {
                let TypeKind::Array { indexes: of, .. } = &self.types.get(own).kind else {
                    return false;
                };
                if !is_same() && !self.is_like(own, ty) {
                    return false;
                }
                let is_one = indexes.len() == 1;
                // The bounds are values of its index subtype (LRM 9.3.6). Without a
                // conversion those of a null range need not be (LRM 5.2.1).
                let is_index = |r: &Range, to: TypeId| {
                    length(r) == 0 && is_same()
                        || (self.discrete(to)).is_some_and(|of| {
                            position(&of, r.left).is_some() && position(&of, r.right).is_some()
                        })
                };
                indexes.len() == of.len()
                    && (indexes.iter().zip(of).zip(0..)).all(|((to, of), d)| match to.range {
                        IndexRange::Static(r) => {
                            let own = || self.index_range(entries, x, d);
                            let count = match is_one {
                                true => self.count_of(entries, x),
                                false => own().map(|r| length(&r)),
                            };
                            count == Some(length(&r)) && is_index(&r, to.ty)
                        }
                        IndexRange::Open => to.ty == of.ty && self.is_firm(entries, x),
                        IndexRange::Dynamic(_) | IndexRange::Unknown(_) => false,
                    })
            }
            TypeKind::Record { .. } => is_same(),
            _ => false,
        }
    }

    /// Whether the array subtypes `a` and `b` of two types have the same subtype
    /// of their elements.
    fn is_like(&self, a: TypeId, b: TypeId) -> bool {
        let (TypeKind::Array { element: x, .. }, TypeKind::Array { element: y, .. }) =
            (&self.types.get(a).kind, &self.types.get(b).kind)
        else {
            return false;
        };
        let (x, y) = (self.types.get(*x), self.types.get(*y));
        // A conversion from STD_ULOGIC to STD_LOGIC keeps the values.
        x == y || x.base == y.base && x.kind == y.kind
    }

    /// Whether each value that `x` can have is one of the range `r`.
    fn is_within(&self, o: &Outcome, x: ExprId, r: &Range) -> bool {
        let (low, high) = ends(r);
        (self.values_of(o, x, 0)).is_some_and(|(a, b)| a >= low && b <= high)
    }

    /// The range of the discrete subtype `ty`, if it is static.
    fn discrete(&self, ty: TypeId) -> Option<Range> {
        match &self.types.get(ty).kind {
            TypeKind::Integer { range } | TypeKind::Enumeration { range, .. } => match range {
                Bounds::Static(r) => Some(*r),
                Bounds::Dynamic(_) => None,
            },
            _ => None,
        }
    }

    /// The least and the greatest value of the subtype of a discrete expression.
    fn type_span(&self, x: ExprId) -> Option<Span> {
        self.discrete(self.out.exprs[x.index()].ty)
            .map(|r| ends(&r))
    }

    /// The least and the greatest value that the discrete expression `x` can
    /// have where its evaluation is no error, as far as its operands show it.
    fn values_of(&self, o: &Outcome, x: ExprId, depth: u32) -> Option<Span> {
        if let Some(Value::Integer(i)) = self.constant(x) {
            return Some((i128::from(*i), i128::from(*i)));
        }
        let own = self.type_span(x);
        if depth >= DEPTH {
            return own;
        }
        let found = match self.out.exprs[x.index()].kind {
            ExprKind::State(s) => match o.slots[s.index()].held {
                Held::Value(x) => self.values_of(o, x, depth + 1),
                _ => None,
            },
            _ => self.result_of(o, x, depth),
        };
        match (found, own) {
            (Some(a), Some(b)) => Some((a.0.max(b.0), a.1.min(b.1))).filter(|v| v.0 <= v.1),
            (a, b) => b.or(a),
        }
    }

    /// The least and the greatest result of the operation of `x`, whether that is
    /// a value of its type or not. None where it is not known, or where the
    /// operation has none for some operands.
    fn result_of(&self, o: &Outcome, x: ExprId, depth: u32) -> Option<Span> {
        let ExprKind::Design(design::ExprKind::Call(call)) = &self.out.exprs[x.index()].kind else {
            return None;
        };
        let Callee::Operation(op) = &call.callee else {
            return None;
        };
        let of = |x: &ExprId| self.values_of(o, *x, depth + 1);
        let list: Vec<ExprId> = call.arguments.iter().flatten().copied().collect();
        match (op, list.as_slice()) {
            (Operation::Unary(UnaryOp::Minus), [a]) => {
                let a = of(a)?;
                Some((-a.1, -a.0))
            }
            (Operation::Unary(UnaryOp::Abs), [a]) => {
                let a = of(a)?;
                let low = if a.0 <= 0 && a.1 >= 0 {
                    0
                } else {
                    a.0.abs().min(a.1.abs())
                };
                Some((low, a.0.abs().max(a.1.abs())))
            }
            (Operation::Binary(BinaryOp::Add), [a, b]) => {
                let (a, b) = (of(a)?, of(b)?);
                Some((a.0 + b.0, a.1 + b.1))
            }
            (Operation::Binary(BinaryOp::Sub), [a, b]) => {
                let (a, b) = (of(a)?, of(b)?);
                Some((a.0 - b.1, a.1 - b.0))
            }
            (Operation::Binary(BinaryOp::Mul), [a, b]) => {
                let (a, b) = (of(a)?, of(b)?);
                let all = [a.0 * b.0, a.0 * b.1, a.1 * b.0, a.1 * b.1];
                Some((*all.iter().min()?, *all.iter().max()?))
            }
            // By a number that is above 0 (LRM 9.2.7).
            (Operation::Binary(op @ (BinaryOp::Div | BinaryOp::Mod | BinaryOp::Rem)), [a, b]) => {
                let (a, b) = (of(a)?, of(b)?);
                if b.0 < 1 {
                    return None;
                }
                // What is left is nearer to 0 than both operands.
                let most = b.1 - 1;
                Some(match op {
                    BinaryOp::Div => ((a.0 / b.0).min(a.0 / b.1), (a.1 / b.0).max(a.1 / b.1)),
                    BinaryOp::Mod if a.0 < 0 => (0, most),
                    _ => (a.0.clamp(-most, 0), a.1.clamp(0, most)),
                })
            }
            (
                Operation::Package {
                    declaration,
                    parameters,
                    ..
                },
                [a],
            ) if self
                .packaged(*declaration)
                .is_some_and(|p| p.1 == "to_integer") =>
            {
                let ty = self.out.exprs[a.index()].ty;
                let n = length(&self.types.range(ty.into())?);
                let name = parameters.first().and_then(|p| self.packaged(*p));
                let is_signed = matches!(name, Some((_, "signed" | "unresolved_signed")));
                let n = u32::try_from(n).ok().filter(|n| *n < 64)?;
                match (is_signed, n) {
                    (_, 0) => Some((0, 0)),
                    (true, n) => Some((-(1 << (n - 1)), (1 << (n - 1)) - 1)),
                    (false, n) => Some((0, (1 << n) - 1)),
                }
            }
            _ => None,
        }
    }

    /// The variables that `atoms` are parts of, in the order of their first
    /// reads, each with the first place that assigns it.
    fn early_reads(&self, run: &Run<'a>, o: &Outcome, atoms: FastSet<usize>) -> Vec<EarlyRead> {
        let at = |s: SpanId| self.of.span(s);
        let mut found: FastMap<ObjectId, EarlyRead> = FastMap::default();
        for i in atoms {
            let atom = &run.atoms.list[i];
            let Driven::Object(variable) = atom.of else {
                continue;
            };
            let read = run.early.reads.get(&i).copied().unwrap_or(atom.span);
            let places = self.places(run.origins(), [o.slots[i].origin].into_iter());
            let assigned = places.first().copied().unwrap_or(atom.span);
            let new = EarlyRead {
                variable,
                read,
                assigned,
            };
            found
                .entry(variable)
                .and_modify(|e| {
                    e.read = std::cmp::min_by_key(e.read, read, |s| at(*s));
                    e.assigned = std::cmp::min_by_key(e.assigned, assigned, |s| at(*s));
                })
                .or_insert(new);
        }
        let mut out: Vec<EarlyRead> = found.into_values().collect();
        out.sort_by_key(|e| (at(e.read), e.variable));
        out
    }

    /// Note a read at `span` of the atom `i`, which has the value `x` then, if
    /// that is from before the run.
    pub(super) fn read_early(&self, run: &mut Run<'a>, i: usize, x: ExprId, span: SpanId) {
        let is_before = matches!(run.slots[i].held, Held::Before);
        // An assertion has no result.
        if run.calls.asserts || !(is_before || run.early.kept.contains(&(i as u32, x))) {
            return;
        }
        let at = |s: SpanId| self.of.span(s);
        let first = run.early.reads.entry(i).or_insert(span);
        if at(span) < at(*first) {
            *first = span;
        }
    }
}

/// Whether a slice is null or has its bounds in the index range `of` of its prefix
/// (LRM 8.5), where `is_in` tells it of a value.
fn is_slice(r: &Bounds, of: &Range, is_in: &dyn Fn(ExprId, &Range) -> bool) -> bool {
    match r {
        Bounds::Static(r) => {
            length(r) == 0 || position(of, r.left).is_some() && position(of, r.right).is_some()
        }
        Bounds::Dynamic(r) => {
            let mut bounds = Vec::new();
            range_operands(r, &mut bounds);
            bounds.iter().all(|x| is_in(*x, of))
        }
    }
}

/// The least and the greatest value of a range that is not null.
fn ends(r: &Range) -> Span {
    let (l, r, d) = (i128::from(r.left), i128::from(r.right), r.direction);
    match d {
        Direction::To => (l, r),
        Direction::Downto => (r, l),
    }
}
