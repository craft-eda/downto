//! Processes with one place to wait: the items for their drivers and for the
//! variables that keep a value from one run to the next (WS-5 to WS-8).
//!
//! The statements are executed for a run without an edge, and once more for
//! each set of edges that can occur in one cycle ([`super::edges`]), with
//! expressions for values. What these runs leave in a driver makes its item
//! ([`super::register`], [`super::stored`]). Each part of a signal or variable
//! that is assigned on its own has a slot ([`super::parts`]), and the last
//! assignment to it counts. An if statement executes each of its branches from
//! the same slots and joins what they leave there, and so does a case statement
//! ([`super::cases`]). A loop is executed iteration by iteration
//! ([`super::flow`]). A variable is replaced by its value where it is read, and
//! the signal GUARD of a block by its condition.
//!
//! An assignment of `null` gives a driver a value that stands for its being off.
//! Before the items are made it becomes the value from before the run where the
//! signal keeps that, and the item is a three-state driver where not.
//!
//! What a process reads and does is looked at as it is executed. Its
//! expressions stand behind those of the unit until the end. Then only those
//! stay that an item uses, and none if the process is refused.
use super::aggregates::Context;
use super::calls::{Active, Do};
use super::cases::{Cases, Test};
use super::edges::{Edges, Truth};
use super::flow::{self, End, Goal, Jump, Loop, Names, Written};
use super::parts::{Assigned, Atoms, Part, joined};
use super::ranges::{Extent, NOT_KNOWN, VARIES, is_measure};
use super::register::Kept;
use super::settled::{Check, Early};
use super::stored::{HOLD, STATE};
use super::{
    Alone, Assigns, Data, Entries, Fault, Faults, Lost, Lower, OFF, Off, Piece, Waits, When, Why,
    insert, later, place, twice,
};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, Association, Callee, Choice, ExprId, Init, Known, ObjectId, ObjectKind, ProcessId,
    ProcessOrigin, Selector, SpanId, StmtId, StmtKind, TypeId, Value,
};
use crate::word::activity::is_edge;
use crate::word::expr::operands;
use crate::word::model::{
    Arm, Delay, Driven, EarlyRead, ExprKind, Item, ItemKind, Mechanism, Reason, Start, State,
    StateId, Step, Target,
};
use crate::word::names::{
    Difference, End as NameEnd, Exprs, Name, Shape, name, name_in, overlap, shown,
};
use std::borrow::Cow;

/// What a part of a signal or variable has at a point of the execution.
#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub held: Held,
    /// The delay of the assignments to it, if there is one.
    pub delay: Option<Option<Delay>>,
    /// The assignments it is from, in [`Run::origins`].
    pub origin: Option<u32>,
}

#[derive(Clone, Copy)]
pub(super) enum Held {
    /// What it had before the run.
    Before,
    /// Of a variable that no item can store, that on some path or in some
    /// elements.
    Mixed,
    /// Nothing that can be said, after a fault.
    Fault,
    /// With `hold` for what a signal had before, and the state for a variable.
    Value(ExprId),
}

impl Slot {
    /// Whether it has the same value with the same delay.
    pub fn is_like(&self, other: &Self) -> bool {
        let same = match (self.held, other.held) {
            (Held::Before, Held::Before)
            | (Held::Mixed, Held::Mixed)
            | (Held::Fault, Held::Fault) => true,
            (Held::Value(a), Held::Value(b)) => a == b,
            _ => false,
        };
        same && self.delay == other.delay
    }
}

/// What a run leaves.
pub(super) struct Outcome {
    /// The edges that occur in it, one bit for each.
    pub edges: u64,
    /// By atom.
    pub slots: Vec<Slot>,
}

/// The assignments that a value is from.
pub(super) enum Origin {
    At(SpanId),
    Of(Vec<u32>),
}

/// An if or case statement that is executed, or what is executed where a jump
/// is not taken.
pub(super) struct Frame<'a> {
    pub span: SpanId,
    /// None with a fault.
    conditions: Vec<Option<ExprId>>,
    /// One for each condition and one for the rest.
    bodies: Vec<&'a [StmtId]>,
    /// The number of the branch, of all that are executed.
    pub serial: u32,
    /// The slots the branch has changed, with what they had before it.
    pub changed: Vec<(u32, Slot, u32)>,
    /// What each branch before it leaves in those it changed.
    left: Vec<Vec<(u32, Slot)>>,
    /// The ways out of each branch before it, if one of them has a jump.
    ends: Vec<Vec<End>>,
    /// The jump, for what is executed where that is not taken.
    pub jump: Option<Jump>,
    /// Whether a variable from before the run decides that it is executed.
    late: bool,
}

impl Frame<'_> {
    pub fn of_jump(span: SpanId, serial: u32, jump: Jump, late: bool) -> Self {
        Self {
            span,
            conditions: Vec::new(),
            bodies: Vec::new(),
            serial,
            changed: Vec::new(),
            left: Vec::new(),
            ends: Vec::new(),
            jump: Some(jump),
            late,
        }
    }
}

/// What is left to execute, the last one first.
pub(super) enum Task<'a> {
    List(std::slice::Iter<'a, StmtId>),
    /// Go on with the next branch of the innermost if statement.
    Branch,
    /// Go on with the next iteration of the innermost loop.
    Iterate,
    /// Look at the condition of the innermost loop, whose calls are done.
    Advance,
    /// The statement whose calls are done.
    Ready(StmtId),
    /// Go on with a call.
    Call(Do<'a>),
}

/// A step in the evaluation of an expression of the design.
enum Eval {
    /// With whether it can be the outermost of a name.
    Enter(ExprId, bool),
    /// Its operands have their values.
    Build(ExprId),
    /// The left operand of `and` or `or` has its value.
    Short(ExprId),
    /// The left operand, which has its value, can decide that the right one is
    /// not evaluated. That one is the next step.
    Right(ExprId),
    /// The right one has its value.
    Leave,
    /// The name of a part of a variable, whose indexes have theirs.
    Read(ExprId),
    /// The signal GUARD, whose condition has its value.
    Guard(ExprId, ExprId),
    /// An attribute of an index range, whose prefix has its value.
    Measure(ExprId),
}

/// The state of an execution.
pub(super) struct Run<'a> {
    pub atoms: Atoms,
    /// Whether each of them is of a signal.
    pub signals: Vec<bool>,
    /// The first expression of the process, and what each from it on reads.
    pub first: usize,
    pub reads: Vec<u8>,
    /// Whether each signal looked at has the value of its driver here.
    pub own: FastMap<usize, bool>,
    pub edges: Edges,
    /// The conditions that hold in the branch that is executed, and those that
    /// do not.
    pub facts: FastMap<ExprId, bool>,
    /// By atom.
    pub slots: Vec<Slot>,
    /// The branch in which each slot was changed last.
    pub changed_in: Vec<u32>,
    pub branches: u32,
    pub frames: Vec<Frame<'a>>,
    /// The loops that are executed, the innermost one last.
    pub loops: Vec<Loop<'a>>,
    /// Where the execution goes on, if not with the next statement.
    pub dead: Option<Goal>,
    /// How often a slot got another value.
    pub changes: u64,
    /// Whether the process has a loop or a call. Operations with static values are then
    /// computed.
    pub has_loop: bool,
    /// Whether it can call a subprogram.
    pub has_call: bool,
    /// Whether it is a concurrent signal assignment.
    pub is_assignment: bool,
    /// The values of conditions of a guard, with the signal GUARD that has an
    /// event where they change.
    pub guards: FastMap<ExprId, ObjectId>,
    /// Whether an assignment turns a driver off.
    has_off: bool,
    /// The atoms that a run leaves off and whose signal does not keep its value
    /// then.
    pub off: FastSet<usize>,
    /// The expressions of such a process that have been looked at.
    checked: FastSet<ExprId>,
    /// The names that are assigned, where these are asked for.
    pub written: Option<Written>,
    pub cases: Cases,
    /// The calls that are executed.
    pub calls: Active,
    pub entries: Entries,
    origins: Vec<Origin>,
    /// The values of the expressions of the statement.
    pub values: Values,
    /// What gives the aggregate of the statement its index range.
    pub context: Option<Context>,
    /// The expressions that are evaluated, and the operands of one of them.
    todo: Vec<Eval>,
    below: Vec<ExprId>,
    pub(super) steps: u64,
    assertions: Vec<SpanId>,
    pub early: Early,
    /// What the run evaluates with a variable from before it or because of one,
    /// each with whether such a variable decides that it does.
    pub checks: Vec<(Check, bool)>,
    /// How many conditions of that kind decide about what is evaluated now, but
    /// for those of the frames and calls.
    pub under: u32,
    /// The drivers that have a settled value, and the variables it is for.
    pub settled: FastSet<usize>,
    pub found: Vec<EarlyRead>,
}

/// The values of the expressions of the design in the statement that is
/// executed: in another one the variables can have changed.
#[derive(Default)]
pub(super) struct Values {
    /// The number of the statement, of all of the unit.
    statement: u64,
    /// By expression, with the statement in which it had the value. None is one
    /// with a fault.
    list: Vec<(u64, Option<ExprId>)>,
}

impl Values {
    /// Forget them all, of `count` expressions.
    pub fn forget(&mut self, count: usize) {
        self.statement += 1;
        self.list.resize(count, (0, None));
    }

    fn has(&self, e: ExprId) -> bool {
        self.list[e.index()].0 == self.statement
    }

    fn put(&mut self, e: ExprId, value: Option<ExprId>) {
        self.list[e.index()] = (self.statement, value);
    }

    fn get(&self, e: ExprId) -> Option<ExprId> {
        self.list[e.index()].1.filter(|_| self.has(e))
    }
}

/// What one execution leaves for the next one of the unit to use again.
#[derive(Default)]
pub(super) struct Spare {
    pub entries: Entries,
    values: Values,
    todo: Vec<Eval>,
    below: Vec<ExprId>,
    /// What the targets of a process that is refused name, in the order of the
    /// source.
    pub driven: Option<Vec<Target>>,
}

impl Run<'_> {
    pub fn set(&mut self, atom: usize, slot: Slot) {
        if !self.slots[atom].is_like(&slot) {
            self.changes += 1;
        }
        let serial = self.frames.last_mut().map_or(0, |f| {
            if self.changed_in[atom] != f.serial {
                let before = (atom as u32, self.slots[atom], self.changed_in[atom]);
                f.changed.push(before);
            }
            f.serial
        });
        self.changed_in[atom] = serial;
        self.slots[atom] = slot;
    }

    fn origin(&mut self, o: Origin) -> Option<u32> {
        self.origins.push(o);
        Some(self.origins.len() as u32 - 1)
    }

    pub fn joined(&mut self, of: impl IntoIterator<Item = Option<u32>>) -> Option<u32> {
        let mut list: Vec<u32> = of.into_iter().flatten().collect();
        list.sort_unstable();
        list.dedup();
        match list.as_slice() {
            [] => None,
            [one] => Some(*one),
            _ => self.origin(Origin::Of(list)),
        }
    }

    /// Whether a variable from before the run decides that what comes now is
    /// executed.
    pub fn is_late(&self) -> bool {
        let of_call = self.calls.around(self.frames.len());
        self.under > 0 || of_call.unwrap_or_else(|| self.frames.last().is_some_and(|f| f.late))
    }

    pub fn origins(&self) -> &[Origin] {
        &self.origins
    }

    pub fn put(&mut self, e: ExprId, value: Option<ExprId>) {
        self.values.put(e, value);
    }

    pub fn value(&self, e: ExprId) -> Option<ExprId> {
        self.values.get(e)
    }
}

/// The expressions of the design, with the values that the variables in them
/// have now.
struct Now<'n, 'a> {
    lower: &'n Lower<'a>,
    values: &'n Values,
    entries: &'n Entries,
}

impl Exprs for Now<'_, '_> {
    fn kind(&self, e: ExprId) -> Option<&design::ExprKind> {
        self.lower.unit.exprs.kind(e)
    }

    fn ty(&self, e: ExprId) -> Known<TypeId> {
        self.lower.unit.exprs.ty(e)
    }

    fn index(&self, e: ExprId) -> Option<i64> {
        let now = || self.lower.out.exprs.index(self.values.get(e)?);
        self.lower.unit.exprs.index(e).or_else(now)
    }

    fn range(&self, r: &design::DynamicRange) -> Option<design::Range> {
        let value = |e| self.values.get(e);
        (self.lower).range_now(self.entries, r, |e| self.index(e), value)
    }

    fn actual(&self, o: ObjectId) -> Option<&Name> {
        self.lower.bound.get(&o)?.signal.as_ref()
    }
}

/// The items that a process leaves, before they are numbered.
pub(super) struct Done {
    pub items: Vec<Item>,
    pub assertions: Vec<SpanId>,
    pub early: Vec<EarlyRead>,
}

impl<'a> Lower<'a> {
    /// The items of the process `id`, which waits as `waits` says.
    pub(super) fn run(
        &mut self,
        id: ProcessId,
        waits: &Waits<'a>,
        faults: &mut Faults<'_>,
    ) -> Option<Done> {
        let (first, types) = (self.out.exprs.len(), self.types.added.len());
        let mut spare = std::mem::take(&mut self.spare);
        let (mut driven, mut lost) = (Vec::new(), Vec::new());
        let reached = self.reached(&self.unit.processes[id.index()].body);
        let names = self.assigned(id, &reached, &mut spare.values, &mut driven, &mut lost);
        let has_loop = !reached.is_empty() || self.has_loop(id);
        // What a loop assigns by an index with a value is known once it is
        // executed.
        let is_open = has_loop && names.iter().any(|n| n.2.iter().any(|a| a.dynamic));
        let kept = is_open.then(|| names.clone());
        let atoms = self.atoms(names);
        let mut run = Run {
            signals: atoms.list.iter().map(|a| self.is_signal(a.of)).collect(),
            first,
            reads: Vec::new(),
            own: FastMap::default(),
            atoms,
            loops: Vec::new(),
            dead: None,
            changes: 0,
            has_loop,
            has_call: !reached.is_empty(),
            is_assignment: self.unit.processes[id.index()].origin == ProcessOrigin::Assignment,
            guards: FastMap::default(),
            has_off: false,
            off: FastSet::default(),
            checked: FastSet::default(),
            written: is_open.then(Written::default),
            cases: Cases::default(),
            calls: Active::default(),
            edges: Edges::default(),
            facts: FastMap::default(),
            slots: Vec::new(),
            changed_in: Vec::new(),
            branches: 0,
            frames: Vec::new(),
            entries: spare.entries,
            origins: Vec::new(),
            values: spare.values,
            context: None,
            todo: spare.todo,
            below: spare.below,
            steps: 0,
            assertions: Vec::new(),
            early: Early::default(),
            checks: Vec::new(),
            under: 0,
            settled: FastSet::default(),
            found: Vec::new(),
        };
        let outcomes = match &kept {
            None => self.outcomes(&mut run, waits, faults),
            Some(names) => self.outcomes_apart(&mut run, names, types, waits, faults),
        };
        let (mut items, states) = match outcomes {
            Some((mut start, mut outcomes)) => {
                if run.has_off {
                    let all = start.iter_mut().chain(&mut outcomes).collect();
                    self.kept_when_off(&mut run, id, all, faults);
                }
                self.results_or_settled(&mut run, id, waits, &start, outcomes, first, faults)
            }
            None => Default::default(),
        };
        self.bound.clear();
        // An execution has looked at those that it reached.
        for (span, why) in lost {
            match why {
                Why::Unknown(u) => faults.unknown(u, span),
                Why::Force => faults.add(Reason::Force, span, FORCED),
                Why::Form(what) => later(faults, span, what),
            }
        }
        if faults.first.is_none() {
            self.with_cases(&mut run, &mut items, first, faults);
        }
        run.entries.clear();
        self.spare = Spare {
            entries: run.entries,
            values: run.values,
            todo: run.todo,
            below: run.below,
            driven: None,
        };
        if faults.first.is_some() {
            self.out.exprs.truncate(first);
            self.types.keep(types, &[]);
            self.spare.driven = Some(driven);
            return None;
        }
        if !run.edges.list.is_empty() || waits.when == When::Last || !reached.is_empty() {
            // Several runs or calls can have found the same.
            run.assertions.sort_by_key(|s| self.of.span(*s));
            run.assertions.dedup();
        }
        let items = self.compact(items, first, types);
        Some(Done {
            items: self.number_states(items, id, &run.atoms, &states, first),
            assertions: run.assertions,
            early: run.found,
        })
    }

    /// The same as [`Lower::outcomes`], with an atom for each part that an index
    /// with a value selects. An execution with those of `names` finds these
    /// parts, and another one follows if there are some.
    fn outcomes_apart(
        &mut self,
        run: &mut Run<'a>,
        names: &Names,
        types: usize,
        waits: &Waits<'a>,
        faults: &mut Faults<'_>,
    ) -> Option<(Option<Outcome>, Vec<Outcome>)> {
        let mut own = Faults {
            of: faults.of,
            first: None,
        };
        let outcomes = self.outcomes(run, waits, &mut own);
        let written = run.written.take().unwrap_or_default();
        let apart = outcomes
            .is_some()
            .then(|| written.apart(names, |of| self.is_signal(of)));
        let Some(names) = apart.flatten() else {
            if let Some(f) = own.first {
                faults.put(f.reason, f.span, f.unknown, || f.message);
            }
            return outcomes;
        };
        drop(outcomes);
        self.out.exprs.truncate(run.first);
        self.types.keep(types, &[]);
        run.entries.clear();
        run.atoms = self.atoms(names);
        run.signals = run
            .atoms
            .list
            .iter()
            .map(|a| self.is_signal(a.of))
            .collect();
        run.reads.clear();
        run.own.clear();
        run.guards.clear();
        run.has_off = false;
        run.edges = Edges::default();
        run.facts.clear();
        run.frames.clear();
        run.loops.clear();
        run.dead = None;
        run.checked.clear();
        run.cases = Cases::default();
        run.origins.clear();
        run.assertions.clear();
        run.early = Early::default();
        run.checks.clear();
        if run.has_call {
            run.calls = Active::default();
            self.bound.clear();
        }
        self.outcomes(run, waits, faults)
    }

    /// What the run without an edge leaves, which is the first one, and what a
    /// run for each other set of edges does that can occur in one cycle, those
    /// with fewer edges first. Before them stands what the first run of a
    /// process leaves that waits last. None if that takes too many steps.
    fn outcomes(
        &mut self,
        run: &mut Run<'a>,
        waits: &Waits<'a>,
        faults: &mut Faults<'_>,
    ) -> Option<(Option<Outcome>, Vec<Outcome>)> {
        let mut start = None;
        if waits.when == When::Last && waits.condition.is_some() {
            start = Some(self.once(run, waits, None, 0, faults)?);
        }
        let mut known: FastMap<u64, Outcome> = FastMap::default();
        known.insert(0, self.once(run, waits, waits.condition, 0, faults)?);
        let mut sets = vec![0];
        // A run can find an edge that no run before it has.
        let mut count = 0;
        while count < run.edges.list.len() {
            count = run.edges.list.len();
            sets.clear();
            let events = run.edges.events();
            let mut at = vec![0; events.len()];
            loop {
                let set = events.iter().zip(&at).fold(0, |set, (e, i)| set | e[*i]);
                if let std::collections::hash_map::Entry::Vacant(e) = known.entry(set) {
                    e.insert(self.once(run, waits, waits.condition, set, faults)?);
                }
                sets.push(set);
                let next = (0..at.len()).find(|i| at[*i] + 1 < events[*i].len());
                let Some(next) = next else { break };
                at[next] += 1;
                at[..next].fill(0);
            }
        }
        sets.sort_unstable_by_key(|s| (s.count_ones(), *s));
        let outcomes = sets.iter().filter_map(|s| known.remove(s)).collect();
        Some((start, outcomes))
    }

    /// Execute the statements once, behind `condition` if there is one, where
    /// the edges in `edges` occur.
    fn once(
        &mut self,
        run: &mut Run<'a>,
        waits: &Waits<'a>,
        condition: Option<ExprId>,
        edges: u64,
        faults: &mut Faults<'_>,
    ) -> Option<Outcome> {
        let before = Slot {
            held: Held::Before,
            delay: None,
            origin: None,
        };
        let count = run.atoms.list.len();
        run.slots.clear();
        run.slots.resize(count, before);
        run.changed_in.clear();
        run.changed_in.resize(count, 0);
        run.edges.now = edges;
        if edges != 0 && !self.step(run, count, waits.span, faults) {
            return None;
        }
        let mut todo = Vec::new();
        let mut body = Some(waits.body);
        if let Some(c) = condition {
            run.values.forget(self.unit.exprs.len());
            run.edges.alone = self.alone(waits);
            let branch = [(Test::Condition(c), waits.body)];
            body = self.choose(run, branch.into_iter(), &[], waits.span, faults);
            run.edges.alone = None;
        }
        todo.push(match body {
            Some(body) => Task::List(body.iter()),
            None => Task::Branch,
        });
        let slots = |run: &mut Run<'_>| std::mem::take(&mut run.slots);
        let is_done = self.execute(run, todo, faults) && !run.edges.is_over;
        is_done.then(|| Outcome {
            edges,
            slots: slots(run),
        })
    }

    /// The parts that the statements of the process assign, those that are not
    /// executed included: each of them has a driver (LRM 14.7.2). The signals
    /// among them are added to `driven`, and what can assign to one that has
    /// no name here to `lost`.
    fn assigned(
        &self,
        id: ProcessId,
        reached: &[usize],
        seen: &mut Values,
        driven: &mut Vec<Target>,
        lost: &mut Vec<Lost>,
    ) -> Names {
        seen.forget(self.unit.exprs.len());
        let mut names: Names = Vec::new();
        let mut at: FastMap<Driven, usize> = FastMap::default();
        let mut todo: Vec<ExprId> = Vec::new();
        for (target, assigns) in self.targets(id, reached, lost) {
            let is_signal = assigns != Assigns::Variable;
            todo.push(target);
            while let Some(e) = todo.pop() {
                if seen.has(e) {
                    continue;
                }
                seen.put(e, None);
                let x = &self.unit.exprs[e.index()];
                if let design::ExprKind::Aggregate(list) = &x.kind {
                    todo.extend(list.iter().rev().map(|a| a.value));
                    continue;
                }
                // A variable has no driver, so one that no execution reaches
                // does not matter.
                let mut lose = |why| {
                    if is_signal {
                        lost.push((x.span, why));
                    }
                };
                let Some(n) = name(self.unit, &self.types, e) else {
                    lose(match &x.kind {
                        design::ExprKind::Unknown(u) => Why::Unknown(*u),
                        _ => Why::Form("a target that is no name of an object"),
                    });
                    continue;
                };
                // The driver is that of the actual (LRM 4.2.2.3).
                if let (true, Driven::Object(o)) = (is_signal, n.of)
                    && self.is_signal_parameter(o)
                {
                    continue;
                }
                let is_right = match is_signal {
                    true => self.is_signal(n.of),
                    false => matches!(
                        n.of,
                        Driven::Object(o) if matches!(self.unit.objects[o.index()].kind,
                            ObjectKind::Variable { shared: false } | ObjectKind::Parameter)
                    ),
                };
                if !is_right {
                    lose(Why::Form("a target that is no signal of the design"));
                    continue;
                }
                if is_signal {
                    driven.push(Target {
                        of: n.of,
                        part: n.part.clone(),
                    });
                }
                if assigns == Assigns::Force {
                    continue;
                }
                let whole = match (n.of, n.end) {
                    (_, Some(NameEnd::Unknown(u))) => {
                        lose(Why::Unknown(u));
                        continue;
                    }
                    (_, Some(NameEnd::Outside)) => {
                        lose(Why::Form("a target with an index outside the index range"));
                        continue;
                    }
                    (Driven::Object(o), _) => self.unit.objects[o.index()].ty,
                    (Driven::Global(g), _) => self.unit.globals[g.index()].ty,
                    (Driven::State(_), _) => continue,
                };
                let whole = match whole {
                    Known::Known(whole) => whole,
                    Known::Unknown(u) => {
                        lose(Why::Unknown(u));
                        continue;
                    }
                };
                if n.is_null() {
                    continue;
                }
                let i = *at.entry(n.of).or_insert_with(|| {
                    names.push((n.of, whole.into(), Vec::new()));
                    names.len() - 1
                });
                names[i].2.push(Assigned {
                    part: Part::of(&n),
                    // The call can assign to a part of its actual.
                    dynamic: n.end.is_some() || assigns == Assigns::Actual,
                    span: x.span,
                });
            }
        }
        let mut own = Vec::new();
        self.own_objects(reached, &mut own);
        for (of, shape, list) in own {
            match at.get(&of) {
                Some(i) => names[*i].2.extend(list),
                None => names.push((of, shape, list)),
            }
        }
        names.sort_by_key(|n| n.0);
        names
    }

    /// The atoms of the objects in `names`.
    fn atoms(&self, mut names: Names) -> Atoms {
        // What the process does not assign of a variable can be read too.
        let mut real = Vec::new();
        for (of, _, list) in &mut names {
            if !self.is_signal(*of) && !list.iter().any(|a| a.part.is_whole()) {
                real.extend(list.iter().map(|a| (*of, a.part.clone())));
                list.push(Assigned {
                    part: Part::whole(),
                    dynamic: false,
                    span: list[0].span,
                });
            }
        }
        let mut atoms = Atoms::new(&self.types, names);
        atoms.leave(&real);
        atoms
    }

    /// Count `n` steps; false where these are too many.
    pub(super) fn step(
        &self,
        run: &mut Run<'_>,
        n: usize,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        run.steps = run.steps.saturating_add(n as u64);
        let is_over = run.steps > self.max_steps;
        if is_over {
            let message = format!(
                "the process takes more than {} steps to execute",
                self.max_steps
            );
            faults.add(Reason::Limit, span, message);
            if let Some(span) = run.endless() {
                faults.add(Reason::Loop, span, flow::NOT_LEFT);
            }
        }
        !is_over
    }

    /// Execute `todo`. False if that takes too many steps.
    fn execute(
        &mut self,
        run: &mut Run<'a>,
        mut todo: Vec<Task<'a>>,
        faults: &mut Faults<'_>,
    ) -> bool {
        let unit = self.unit;
        while let Some(task) = todo.pop() {
            let s = match task {
                // The statements after a jump are not reached.
                Task::List(_) if run.dead.is_some() => continue,
                Task::List(mut list) => {
                    let Some(&id) = list.next() else { continue };
                    todo.push(Task::List(list));
                    let s = &unit.stmts[id.index()];
                    if !self.step(run, 1, s.span, faults) {
                        return false;
                    }
                    if run.has_call
                        && let Some(steps) = self.before(id)
                    {
                        run.values.forget(self.unit.exprs.len());
                        run.calls.results.clear();
                        todo.push(Task::Ready(id));
                        todo.push(Task::Call(Do::Steps(steps, 0)));
                        continue;
                    }
                    s
                }
                Task::Ready(id) => &unit.stmts[id.index()],
                Task::Call(what) => {
                    if !self.go_on(run, what, &mut todo, faults) {
                        return false;
                    }
                    continue;
                }
                Task::Advance => {
                    if !self.advance(run, &mut todo, true, faults) {
                        return false;
                    }
                    continue;
                }
                Task::Iterate => {
                    if !self.iterate(run, &mut todo, faults) {
                        return false;
                    }
                    continue;
                }
                Task::Branch => {
                    match self.branch(run, faults) {
                        Some(true) => {
                            let frame = run.frames.last().map(|f| f.bodies[f.left.len()]);
                            todo.push(Task::Branch);
                            todo.push(Task::List(frame.unwrap_or_default().iter()));
                        }
                        Some(false) => {}
                        None => return false,
                    }
                    continue;
                }
            };
            run.values.forget(unit.exprs.len());
            match &s.kind {
                StmtKind::Null => {}
                StmtKind::Unknown(u) => faults.unknown(*u, s.span),
                StmtKind::Assert {
                    condition,
                    report,
                    severity,
                } => {
                    let list = [Some(*condition), *report, *severity];
                    for e in list.into_iter().flatten() {
                        self.assert(run, e, faults);
                    }
                    run.assertions.push(s.span);
                }
                StmtKind::Report { message, severity } => {
                    for e in [Some(*message), *severity].into_iter().flatten() {
                        self.assert(run, e, faults);
                    }
                    run.assertions.push(s.span);
                }
                // `unaffected` is a null statement (LRM 10.5.2.1).
                StmtKind::SignalAssign { waveform, .. } if waveform.is_empty() => {}
                StmtKind::SignalAssign { target, .. } => {
                    let (value, delay) = self.waveform(s, faults).unwrap_or_default();
                    if value.is_none() {
                        if !self.turn_off(run, *target, delay, s.span, faults) {
                            return false;
                        }
                        continue;
                    }
                    if !self.assign(run, *target, value, delay, true, s.span, faults) {
                        return false;
                    }
                }
                StmtKind::VariableAssign { target, value } => {
                    if !self.assign(run, *target, Some(*value), None, false, s.span, faults) {
                        return false;
                    }
                }
                StmtKind::If {
                    branches,
                    otherwise,
                } => {
                    let branches = branches
                        .iter()
                        .map(|b| (Test::Condition(b.condition), b.body.as_slice()));
                    todo.push(
                        match self.choose(run, branches, otherwise, s.span, faults) {
                            Some(body) => Task::List(body.iter()),
                            None => Task::Branch,
                        },
                    );
                }
                StmtKind::Case {
                    matching,
                    selector,
                    alternatives,
                } => {
                    let of = (*matching, *selector, alternatives.as_slice());
                    match self.case(run, of, s.span, faults) {
                        Some(Some(body)) => todo.push(Task::List(body.iter())),
                        Some(None) => todo.push(Task::Branch),
                        None => return false,
                    }
                }
                StmtKind::Loop { scheme, body } => {
                    if !self.enter(run, scheme, body, s.span, &mut todo, faults) {
                        return false;
                    }
                }
                StmtKind::Next { outward, condition } => {
                    let goal = run.loop_at(*outward).map(Goal::Next);
                    self.jump(run, goal, *condition, s.span, faults);
                }
                StmtKind::Exit { outward, condition } => {
                    let goal = run.loop_at(*outward).map(Goal::Exit);
                    self.jump(run, goal, *condition, s.span, faults);
                }
                StmtKind::Call(c) => {
                    if self.call(run, c, None, s.span, &mut todo, faults).is_none() {
                        return false;
                    }
                }
                StmtKind::Wait { .. } if run.calls.list.is_empty() => {
                    later(faults, s.span, "a wait statement");
                }
                StmtKind::Wait { .. } => faults.add(Reason::Wait, s.span, WAITS),
                StmtKind::Force { .. } | StmtKind::Release { .. } => {
                    faults.add(Reason::Force, s.span, FORCED);
                }
                StmtKind::Return { value } => self.leave_call(run, *value, s.span, faults),
            }
        }
        true
    }

    /// The branch of an if or case statement that is executed, where the
    /// conditions are known. None where they are not: the statement is then the
    /// innermost one of the run, with the branches that can be executed.
    pub(super) fn choose(
        &mut self,
        run: &mut Run<'a>,
        branches: impl Iterator<Item = (Test, &'a [StmtId])>,
        otherwise: &'a [StmtId],
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<&'a [StmtId]> {
        let mut conditions = Vec::new();
        let mut bodies: Vec<&[StmtId]> = Vec::new();
        let mut last = otherwise;
        let under = run.under;
        for (c, body) in branches {
            let truth = match c {
                Test::Condition(c) => self.condition(run, c, faults),
                Test::Chosen(c) => c.map(|c| self.settled(run, Truth::Value(c))),
            };
            let c = match truth {
                Some(Truth::Known(false)) => continue,
                Some(Truth::Known(true)) => {
                    last = body;
                    break;
                }
                Some(Truth::Value(x)) => {
                    // The next conditions are evaluated where it is FALSE.
                    run.facts.insert(x, false);
                    if self.reads_of(run, x) & STATE != 0 {
                        run.under += 1;
                    }
                    Some(x)
                }
                None => None,
            };
            conditions.push(c);
            bodies.push(body);
        }
        run.under = under;
        if conditions.is_empty() {
            return Some(last);
        }
        bodies.push(last);
        // Each branch begins with its own.
        for x in conditions.iter().flatten() {
            run.facts.remove(x);
        }
        run.frames.push(Frame {
            span,
            conditions,
            bodies,
            serial: 0,
            changed: Vec::new(),
            left: Vec::new(),
            ends: Vec::new(),
            jump: None,
            late: run.is_late(),
        });
        None
    }

    /// The value of a condition, if it is known: it is static, or that of a
    /// condition of a statement around it.
    pub(super) fn decided(&self, run: &Run<'_>, c: ExprId) -> Option<bool> {
        if let Some(b) = run.facts.get(&c) {
            return Some(*b);
        }
        let ExprKind::Design(k) = &self.out.exprs[c.index()].kind else {
            return None;
        };
        let (kind, init) = match k {
            design::ExprKind::Value(v) => return Some(*v != Value::Integer(0)),
            design::ExprKind::Object(o) => {
                let o = &self.unit.objects[o.index()];
                (&o.kind, &o.init)
            }
            design::ExprKind::Global(g) => {
                let g = &self.unit.globals[g.index()];
                (&g.kind, &g.init)
            }
            _ => return None,
        };
        match (kind, init) {
            (ObjectKind::Constant, Some(Init::Value(Known::Known(v)))) => {
                Some(*v != Value::Integer(0))
            }
            _ => None,
        }
    }

    /// End the branch of the innermost if statement and begin the next one.
    /// False after the last one, whose statement is then joined; none if that
    /// takes too many steps.
    fn branch(&mut self, run: &mut Run<'a>, faults: &mut Faults<'_>) -> Option<bool> {
        // The jumps that the branch can have taken stand above the statement.
        let mut ends = None;
        if run.dead.is_some() || run.frames.last().is_some_and(|f| f.jump.is_some()) {
            let from = run.frames.iter().rposition(|f| f.jump.is_none())? + 1;
            let span = run.frames[from - 1].span;
            ends = Some(self.region(run, from, None, span, faults)?);
        }
        let mut frame = run.frames.pop()?;
        if frame.serial != 0 {
            let slots = &run.slots;
            let mut left: Vec<(u32, Slot)> = (frame.changed.iter())
                .map(|c| (c.0, slots[c.0 as usize]))
                .collect();
            left.sort_unstable_by_key(|l| l.0);
            for (atom, slot, branch) in frame.changed.drain(..) {
                run.slots[atom as usize] = slot;
                run.changed_in[atom as usize] = branch;
            }
            if let Some(ends) = &mut ends {
                for e in ends {
                    e.over(&left);
                }
            }
            frame.left.push(left);
        }
        if let Some(ends) = ends {
            // Those before it have none.
            let before = frame.left.len() - 1;
            (frame.ends.len()..before)
                .for_each(|i| frame.ends.push(vec![End::falls(&frame.left[i])]));
            frame.ends.push(ends);
        }
        let next = frame.left.len();
        let condition = |i: usize| frame.conditions.get(i).copied().flatten();
        if let Some(x) = next.checked_sub(1).and_then(condition) {
            run.facts.insert(x, false);
        }
        if frame.left.len() < frame.bodies.len() {
            if let Some(x) = condition(next) {
                run.facts.insert(x, true);
                // It decides about the branches after this one too.
                frame.late |= self.reads_of(run, x) & STATE != 0;
            }
            run.branches += 1;
            frame.serial = run.branches;
            run.frames.push(frame);
            return Some(true);
        }
        for x in frame.conditions.iter().flatten() {
            run.facts.remove(x);
        }
        if !frame.ends.is_empty() {
            let left = &frame.left;
            (frame.ends.len()..left.len())
                .for_each(|i| frame.ends.push(vec![End::falls(&left[i])]));
            let is_done = self.settle(run, &frame.conditions, frame.ends, frame.span, faults);
            return is_done.then_some(false);
        }
        let mut atoms: Vec<u32> = frame.left.iter().flatten().map(|l| l.0).collect();
        atoms.sort_unstable();
        atoms.dedup();
        let steps = atoms.len().saturating_mul(frame.bodies.len());
        if !self.step(run, steps, frame.span, faults) {
            return None;
        }
        let mut next = vec![0; frame.left.len()];
        let mut slots = Vec::with_capacity(next.len());
        for atom in atoms {
            let i = atom as usize;
            slots.clear();
            for (left, next) in frame.left.iter().zip(&mut next) {
                slots.push(match left.get(*next) {
                    Some((a, slot)) if *a == atom => {
                        *next += 1;
                        *slot
                    }
                    _ => run.slots[i],
                });
            }
            let slot = self.join(run, i, &frame.conditions, &slots, frame.span, faults);
            run.set(i, slot);
        }
        Some(false)
    }

    /// What the atom has after an if statement at `span` with these conditions,
    /// whose branches leave `slots`.
    pub(super) fn join(
        &mut self,
        run: &mut Run<'a>,
        atom: usize,
        conditions: &[Option<ExprId>],
        slots: &[Slot],
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Slot {
        // What a call leaves in its own variables is nothing.
        if run.has_call && !run.signals[atom] && slots.iter().all(|s| s.is_like(&slots[0])) {
            return slots[0];
        }
        let delay = slots.iter().find_map(|s| s.delay);
        if slots.iter().any(|s| s.delay.is_some() && s.delay != delay) {
            self.other_delay(run, atom, span, faults);
        }
        let mut kept = false;
        let mut mixed = false;
        let mut fault = false;
        for s in slots {
            match s.held {
                Held::Before => kept = true,
                Held::Fault => fault = true,
                Held::Mixed => mixed = true,
                Held::Value(_) => {}
            }
        }
        let held = match kept {
            _ if fault => Held::Fault,
            _ if mixed => Held::Mixed,
            true if !self.is_stored(run, atom) => Held::Mixed,
            _ => {
                let hold = kept.then(|| self.hold(run, atom));
                let ty = self.types.of(run.atoms.list[atom].shape);
                // Only a call leaves values with index ranges of their own.
                let is_open = self.is_open(ty) || self.is_open_inside(ty);
                let joined = match run.has_call && is_open {
                    true => self.joined_values(&mut run.entries, ty, slots),
                    false => Ok((ty, None)),
                };
                match joined {
                    Err(what) => {
                        later(faults, span, what);
                        Held::Fault
                    }
                    Ok((ty, own)) => {
                        let kind = select(conditions, own.as_deref().unwrap_or(slots), hold);
                        kind.map_or(Held::Fault, |kind| {
                            Held::Value(self.entry(&mut run.entries, ty, kind, span))
                        })
                    }
                }
            }
        };
        run.keep_early(atom, slots, held);
        // Only the item of a value names its assignments.
        let origin = match held {
            Held::Value(_) => run.joined(slots.iter().map(|s| s.origin)),
            _ => None,
        };
        Slot {
            held,
            delay,
            origin,
        }
    }

    /// The subtype of one of the values `slots` of an object with the subtype
    /// `ty`, which leaves an index range open, and the slots to join. Where the
    /// values have the same index range it is that, and where they only have the
    /// same length it stays open. Arrays in the values have to have the same one.
    fn joined_values(
        &mut self,
        entries: &mut Entries,
        ty: TypeId,
        slots: &[Slot],
    ) -> Result<(TypeId, Option<Vec<Slot>>), &'static str> {
        let values = slots.iter().filter_map(|s| match s.held {
            Held::Value(x) => Some(x),
            _ => None,
        });
        let values: Vec<ExprId> = values.collect();
        let Some(first) = values.first() else {
            return Ok((ty, None));
        };
        self.agree_inside(entries, ty, &values)?;
        let first = self.out.exprs[first.index()].ty;
        let are = |t: TypeId| values.iter().all(|x| self.out.exprs[x.index()].ty == t);
        if !self.is_open(first) && are(first) {
            return Ok((first, None));
        }
        if !self.is_open(ty) {
            return Ok((ty, None));
        }
        let extents: Vec<Extent> = values.iter().map(|x| self.extent(entries, *x)).collect();
        let to = match Extent::any(extents.iter().copied(), true) {
            Extent::Range(r) => self.types.of(Shape {
                ty: first,
                range: Some(r),
            }),
            Extent::Length(_) | Extent::Varies(_) => return Ok((ty, None)),
            Extent::Unknown => {
                return Err(match extents.iter().all(|e| e.length().is_some()) {
                    true => "a function that returns values with different lengths",
                    false => {
                        "a function that returns a value with an index range that is not known"
                    }
                });
            }
        };
        let fit = |s: &Slot| match s.held {
            Held::Value(x) => {
                let span = self.out.exprs[x.index()].span;
                Slot {
                    held: Held::Value(self.fitted(entries, x, to, span)),
                    ..*s
                }
            }
            _ => *s,
        };
        Ok((to, Some(slots.iter().map(fit).collect())))
    }

    /// Whether an item could store what the atom has.
    fn is_stored(&self, run: &Run<'_>, atom: usize) -> bool {
        run.signals[atom] || !self.is_numeric(run.atoms.list[atom].shape.ty)
    }

    /// The value that the atom had before the run: what its driver has stored,
    /// or the state of a variable.
    pub(super) fn hold(&mut self, run: &mut Run<'_>, atom: usize) -> ExprId {
        let a = &run.atoms.list[atom];
        let (span, ty) = (a.span, self.types.of(a.shape));
        let kind = match run.signals[atom] {
            true => ExprKind::Hold,
            false => super::stored::state(atom),
        };
        self.entry(&mut run.entries, ty, kind, span)
    }

    fn other_delay(&self, run: &Run<'_>, atom: usize, span: SpanId, faults: &mut Faults<'_>) {
        let a = &run.atoms.list[atom];
        let message = format!(
            "{} is assigned with different delays",
            shown(self.unit, a.of, &a.part.part)
        );
        faults.add(Reason::Delay, span, message);
    }

    /// The value that the expression `e` has now; none with a fault.
    pub(super) fn evaluate(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        if !run.has_loop || run.checked.insert(e) {
            self.check(e, None, Alone::Measures, faults);
        }
        let value = self.value_of(run, e, faults);
        if value.is_none() && faults.first.is_none() {
            // Without a fault its assignment would be lost without a word.
            let span = self.unit.exprs[e.index()].span;
            later(faults, span, "an expression without a known value");
        }
        value
    }

    /// Look at the expression `e` of an assertion or report. It has no result,
    /// so an edge in it does no harm.
    fn assert(&mut self, run: &mut Run<'a>, e: ExprId, faults: &mut Faults<'_>) {
        self.check(e, None, Alone::Edges, faults);
        run.calls.asserts = true;
        self.value_of(run, e, faults);
        run.calls.asserts = false;
    }

    fn value_of(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        match run.has_call {
            true => self.value_in::<true>(run, e, faults),
            false => self.value_in::<false>(run, e, faults),
        }
    }

    /// The value of `e` in a process that `CALLS` a subprogram or has no call.
    fn value_in<const CALLS: bool>(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let mut todo = std::mem::take(&mut run.todo);
        todo.push(Eval::Enter(e, true));
        let mut below = std::mem::take(&mut run.below);
        while let Some(task) = todo.pop() {
            match task {
                Eval::Enter(e, outermost) => {
                    if run.values.has(e) {
                        continue;
                    }
                    let kind = &self.unit.exprs[e.index()].kind;
                    below.clear();
                    if let Some(c) = self.guard(e) {
                        todo.extend([Eval::Guard(e, c), Eval::Enter(c, true)]);
                        continue;
                    }
                    let is_read = outermost
                        && match kind {
                            design::ExprKind::Object(o) => self.is_variable(*o),
                            design::ExprKind::Index { .. }
                            | design::ExprKind::Slice { .. }
                            | design::ExprKind::Field { .. } => self.links(e, &mut below),
                            _ => false,
                        };
                    if is_read {
                        todo.push(Eval::Read(e));
                        todo.extend(below.iter().rev().map(|b| Eval::Enter(*b, true)));
                        continue;
                    }
                    if CALLS && self.calls.has(e) && self.enter_call(run, e, &mut todo, faults) {
                        continue;
                    }
                    // Of the prefix only the index range is looked at.
                    if let design::ExprKind::Attribute {
                        prefix, attribute, ..
                    } = kind
                        && is_measure(attribute.as_str())
                    {
                        todo.extend([Eval::Measure(e), Eval::Enter(*prefix, true)]);
                        continue;
                    }
                    // These have a fault or stand in an assertion, and the
                    // prefix of an attribute is not read.
                    if let design::ExprKind::Attribute { .. }
                    | design::ExprKind::Dereference(_)
                    | design::ExprKind::Allocate(_)
                    | design::ExprKind::Unknown(_) = kind
                    {
                        run.put(e, None);
                        continue;
                    }
                    // So does an edge, whose signal is read.
                    let is_edge = self.has_edge(e)
                        && matches!(kind, design::ExprKind::Call(c)
                            if matches!(&c.callee, Callee::Operation(o) if is_edge(self.unit, o)));
                    if is_edge {
                        run.put(e, None);
                        continue;
                    }
                    let prefix = matches!(
                        kind,
                        design::ExprKind::Index { .. }
                            | design::ExprKind::Slice { .. }
                            | design::ExprKind::Field { .. }
                    );
                    operands(kind, &mut below);
                    if below.is_empty() {
                        self.build_value::<CALLS>(run, e, &below, faults);
                        continue;
                    }
                    todo.push(Eval::Build(e));
                    if let Some(s) = self.short(e) {
                        todo.extend([
                            Eval::Enter(s.right, true),
                            Eval::Right(s.left),
                            Eval::Enter(s.left, true),
                        ]);
                        continue;
                    }
                    let list = below.iter().enumerate().rev();
                    todo.extend(list.map(|(i, b)| Eval::Enter(*b, !(prefix && i == 0))));
                }
                Eval::Build(e) => {
                    below.clear();
                    operands(&self.unit.exprs[e.index()].kind, &mut below);
                    self.build_value::<CALLS>(run, e, &below, faults);
                }
                Eval::Short(e) => self.after_left(run, e, &mut todo),
                Eval::Right(a) => self.enter_right(run, a, &mut todo),
                Eval::Leave => run.under -= 1,
                Eval::Guard(e, c) => {
                    let value = run.value(c);
                    if let (Some(x), design::ExprKind::Object(o)) =
                        (value, &self.unit.exprs[e.index()].kind)
                    {
                        run.guards.insert(x, *o);
                    }
                    run.put(e, value);
                }
                Eval::Measure(e) => {
                    let value = self.measured_value(run, e, faults);
                    run.put(e, value);
                }
                Eval::Read(e) => {
                    let value = self.read(run, e, faults);
                    run.put(e, value);
                }
            }
        }
        run.todo = todo;
        run.below = below;
        run.value(e)
    }

    /// Begin with `e`, which is a call that is executed or has one in it. False
    /// if it is evaluated as any other expression.
    #[inline(never)]
    fn enter_call(
        &self,
        run: &mut Run<'a>,
        e: ExprId,
        todo: &mut Vec<Eval>,
        faults: &mut Faults<'_>,
    ) -> bool {
        if let design::ExprKind::Call(design::Call {
            callee: Callee::Subprogram(_),
            ..
        }) = &self.unit.exprs[e.index()].kind
        {
            let value = run.calls.results.get(&e).copied();
            if value.is_none() && !run.calls.asserts {
                self.no_result(e, faults);
            }
            run.put(e, value.flatten());
            return true;
        }
        let Some(s) = self.short(e) else {
            return false;
        };
        todo.extend([Eval::Short(e), Eval::Enter(s.left, true)]);
        true
    }

    /// Go on with the operation `e`, whose left operand has its value and can
    /// decide about the result.
    #[inline(never)]
    fn after_left(&mut self, run: &mut Run<'a>, e: ExprId, todo: &mut Vec<Eval>) {
        let Some(s) = self.short(e) else {
            return;
        };
        let left = run.value(s.left);
        if left.and_then(|x| self.decided(run, x)) != Some(s.decides) {
            todo.extend([Eval::Build(e), Eval::Enter(s.right, true)]);
            self.enter_right(run, s.left, todo);
        } else if s.decides == s.result {
            run.put(e, left);
        } else {
            let kind = design::ExprKind::Value(Value::Integer(i64::from(s.result)));
            let span = self.unit.exprs[e.index()].span;
            let x = self.entry(&mut run.entries, s.ty, ExprKind::Design(kind), span);
            run.put(e, Some(x));
        }
    }

    /// Begin with the right operand, which is the next step, of an operation that
    /// evaluates it only for some values of the left one, `a`.
    #[inline]
    fn enter_right(&self, run: &mut Run<'a>, a: ExprId, todo: &mut Vec<Eval>) {
        if run
            .value(a)
            .is_some_and(|x| self.reads_of(run, x) & STATE != 0)
            && let Some(right) = todo.pop()
        {
            todo.extend([Eval::Leave, right]);
            run.under += 1;
        }
    }

    /// Give `e` its value, once its operands `below` have theirs.
    fn build_value<const CALLS: bool>(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        below: &[ExprId],
        faults: &mut Faults<'_>,
    ) {
        let x = &self.unit.exprs[e.index()];
        if CALLS
            && let design::ExprKind::Object(o) = &x.kind
            && let Some(a) = self.bound.get(o)
        {
            let value = a.value;
            return run.put(e, value);
        }
        let known = below.iter().all(|b| run.value(*b).is_some());
        let value = match x.ty {
            Known::Known(ty) if known => {
                let mut kind = super::renamed(&x.kind, &|x| run.value(x).unwrap_or(x));
                let ty = self.fixed_ranges(&run.entries, &mut kind, ty);
                let ty = match &run.context {
                    Some(c) if c.of == e => self.in_context(&run.entries, c, &kind, ty, faults),
                    _ => ty,
                };
                self.with_ranges(&mut run.entries, ty, &mut kind, x.span, faults);
                // A body can ask for the index range of an actual in a condition.
                let fixed = match CALLS && !run.has_loop && self.is_boolean(ty) {
                    true => (self.computed_entry(run, ty, kind.clone(), x.span))
                        .filter(|x| self.constant(*x).is_some()),
                    false => None,
                };
                match run.has_loop {
                    true => self.computed_entry(run, ty, kind, x.span),
                    false => fixed.or_else(|| {
                        let kind = ExprKind::Design(kind);
                        Some(self.entry(&mut run.entries, ty, kind, x.span))
                    }),
                }
            }
            _ => None,
        };
        // An operand that stands for the whole is no operation of its own.
        if let Some(x) = value
            && !below.is_empty()
            && below.iter().all(|b| run.value(*b) != value)
        {
            self.note(run, Check::Operation(x));
        }
        run.put(e, value);
    }

    /// The value of the attribute `e` of an index range, once its prefix has a
    /// value (LRM 16.2.3).
    fn measured_value(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let x = &self.unit.exprs[e.index()];
        let design::ExprKind::Attribute {
            prefix,
            attribute,
            argument,
        } = &x.kind
        else {
            return None;
        };
        let Some(prefix) = run.value(*prefix) else {
            // What is not known in the prefix has no fault of its own, as the
            // prefix is not read. A call in an assertion is not executed.
            if faults.first.is_none() && !run.calls.asserts {
                self.check_attribute(attribute.as_str(), false, x.span, faults);
            }
            return None;
        };
        let dimension = match argument {
            Some(a) => self
                .unit
                .exprs
                .index(*a)
                .and_then(|i| u32::try_from(i - 1).ok()),
            None => Some(0),
        };
        let value =
            dimension.and_then(|d| self.measure(&run.entries, attribute.as_str(), prefix, d));
        let Some(i) = value else {
            match self.varies(&run.entries, prefix) {
                true => later(faults, x.span, VARIES),
                false => self.check_attribute(attribute.as_str(), false, x.span, faults),
            }
            return None;
        };
        let kind = ExprKind::Design(design::ExprKind::Value(Value::Integer(i)));
        Some(self.entry(&mut run.entries, *x.ty.known()?, kind, x.span))
    }

    /// Whether the object is a variable of a process or of a call.
    #[inline]
    pub(super) fn is_variable(&self, o: ObjectId) -> bool {
        match self.unit.objects[o.index()].kind {
            ObjectKind::Variable { shared } => !shared,
            // Any other one stands for something else.
            ObjectKind::Parameter => !self.bound.contains_key(&o),
            _ => false,
        }
    }

    /// Whether `e` is the name of a variable of a process or of a part of it.
    /// Its indexes are added to `indexes`. A conversion around a name is none:
    /// it can lead to another type.
    #[inline]
    pub(super) fn links(&self, mut e: ExprId, indexes: &mut Vec<ExprId>) -> bool {
        let exprs = &self.unit.exprs;
        if let design::ExprKind::Convert(_) = exprs[e.index()].kind {
            return false;
        }
        loop {
            let before = indexes.len();
            e = match &exprs[e.index()].kind {
                design::ExprKind::Object(o) => {
                    let is_variable = self.is_variable(*o);
                    if !is_variable {
                        indexes.clear();
                    }
                    return is_variable;
                }
                design::ExprKind::Convert(x) => *x,
                k @ (design::ExprKind::Index { prefix, .. }
                | design::ExprKind::Slice { prefix, .. }
                | design::ExprKind::Field { prefix, .. }) => {
                    operands(k, indexes);
                    // The first operand is the prefix.
                    indexes.remove(before);
                    *prefix
                }
                _ => {
                    indexes.clear();
                    return false;
                }
            };
        }
    }

    /// The value of the name `e` of a variable or of a part of it.
    fn read(&mut self, run: &mut Run<'a>, e: ExprId, faults: &mut Faults<'_>) -> Option<ExprId> {
        let now = Now {
            lower: self,
            values: &run.values,
            entries: &run.entries,
        };
        let mut n = name_in(self.unit, &self.types, &now, e)?;
        let x = &self.unit.exprs[e.index()];
        if run.has_call {
            self.check_shared(run, &n, false, x.span, faults);
        }
        // A slice without elements is one of what it is a slice of.
        let empty = match n.is_null() {
            true => n.part.pop(),
            false => None,
        };
        if empty.is_some() {
            n.order.pop();
            n.shape = self.shape(n.of, &n.part);
        }
        let shape = n.shape?;
        let mut value = self.fetch(run, n.of, &Part::of(&n), shape, x.span, faults)?;
        if let Some(Selector::Slice(r)) = empty {
            let kind = ExprKind::Design(design::ExprKind::Slice {
                prefix: value,
                range: design::Bounds::Static(r),
            });
            let slice = Shape {
                ty: shape.ty,
                range: Some(r),
            };
            let ty = self.types.of(slice);
            value = self.entry(&mut run.entries, ty, kind, x.span);
        }
        let view = self.types.of(n.view);
        value = self.fitted(&mut run.entries, value, view, x.span);
        // The names around the static one.
        let mut below = Vec::new();
        for link in &n.rest {
            let l = &self.unit.exprs[link.index()];
            below.clear();
            operands(&l.kind, &mut below);
            let (prefix, indexes) = below.split_first()?;
            if indexes.iter().any(|i| run.value(*i).is_none()) {
                return None;
            }
            let of = |x: ExprId| match x == *prefix {
                true => Some(value),
                false => run.value(x),
            };
            let ty = *l.ty.known()?;
            let mut kind = super::renamed(&l.kind, &|x| of(x).unwrap_or(x));
            let ty = self.fixed_ranges(&run.entries, &mut kind, ty);
            self.with_ranges(&mut run.entries, ty, &mut kind, l.span, faults);
            value = self.entry(&mut run.entries, ty, ExprKind::Design(kind), l.span);
            self.note(run, Check::Operation(value));
        }
        Some(value)
    }

    /// The shape of the part of an object that `part` leads to.
    pub(super) fn shape(&self, of: Driven, part: &[Selector]) -> Option<Shape> {
        let ty = match of {
            Driven::Object(o) => self.unit.objects[o.index()].ty,
            Driven::Global(g) => self.unit.globals[g.index()].ty,
            Driven::State(_) => return None,
        };
        let whole = Shape::from(*ty.known()?);
        part.iter().try_fold(whole, |s, by| self.types.part(s, by))
    }

    /// The value of the part `p` of a variable, which has the shape `shape`.
    pub(super) fn fetch(
        &mut self,
        run: &mut Run<'a>,
        of: Driven,
        p: &Part,
        shape: Shape,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let atoms = run.atoms.over(of, p);
        if !self.step(run, atoms.len().saturating_sub(1), span, faults) {
            return None;
        }
        if atoms.is_empty() {
            return self.never_assigned(run, of, &p.part, shape, span, faults);
        }
        let mut pieces = Vec::with_capacity(atoms.len());
        for i in atoms {
            let x = match run.slots[i].held {
                Held::Value(x) => x,
                Held::Fault => return None,
                Held::Before if !run.atoms.list[i].is_assigned => {
                    let atom = &run.atoms.list[i];
                    let (part, shape) = (atom.part.part.clone(), atom.shape);
                    self.never_assigned(run, of, &part, shape, span, faults)?
                }
                Held::Before if self.is_stored(run, i) => self.hold(run, i),
                Held::Before | Held::Mixed => {
                    let fault = self.not_stored(of, &p.part, span);
                    return self.or_fault(Err(fault), faults);
                }
            };
            self.read_early(run, i, x, span);
            let atom = &run.atoms.list[i].part;
            let common = atom.common(p);
            let (way, to) = (atom.way(&common), p.way(&common));
            let part = to.iter().try_fold(shape, |s, by| self.types.part(s, by))?;
            let ty = self.types.of(part);
            let x = self.taken(&mut run.entries, x, &way, ty, span);
            pieces.push((to, self.or_fault(x, faults)?));
        }
        let exprs = &mut self.out.exprs;
        let entries = &mut run.entries;
        let value = joined(&mut self.types, shape, pieces, |types, of, parts| {
            let list = parts.into_iter().map(|(s, value)| Association {
                choices: vec![choice(&s)],
                value,
            });
            let kind = design::ExprKind::Aggregate(list.collect());
            insert(exprs, entries, types.of(of), ExprKind::Design(kind), span)
        });
        if value.is_err() {
            let what = "a read of a variable that is assigned in parts of this form";
            later(faults, span, what);
        }
        value.ok()
    }

    pub(super) fn or_fault<T>(&self, r: Result<T, Fault>, faults: &mut Faults<'_>) -> Option<T> {
        r.map_err(|f| faults.put(f.reason, f.span, f.unknown, || f.message))
            .ok()
    }

    /// The part of the value `x` that `way` leads to, as one of the subtype
    /// `to`.
    pub(super) fn taken(
        &mut self,
        entries: &mut Entries,
        x: ExprId,
        way: &[Selector],
        to: TypeId,
        span: SpanId,
    ) -> Result<ExprId, Fault> {
        if way.is_empty() {
            return Ok(self.fitted(entries, x, to, span));
        }
        let e = &self.out.exprs[x.index()];
        let mut shape = Shape::from(e.ty);
        if let ExprKind::Design(design::ExprKind::Value(v)) = &e.kind {
            let mut v = Some(Cow::Borrowed(v));
            for s in way {
                v = v.and_then(|v| self.part_of_value(&v, shape, s));
                match self.types.part(shape, s) {
                    Some(s) => shape = s,
                    None => v = None,
                }
            }
            if let Some(v) = v {
                let v = Data::Value(Cow::Owned(v.into_owned()), shape);
                return Ok(self.converted(entries, v, to, span));
            }
            shape = e.ty.into();
        }
        let mut v = Data::Expr(x, shape);
        for s in way {
            v = self.part(entries, v, s, span)?;
        }
        Ok(self.converted(entries, v, to, span))
    }

    /// The value `x` as one of the subtype `to`.
    pub(super) fn fitted(
        &mut self,
        entries: &mut Entries,
        x: ExprId,
        to: TypeId,
        span: SpanId,
    ) -> ExprId {
        let e = &self.out.exprs[x.index()];
        if self.types.difference(to, e.ty) == Difference::None {
            return x;
        }
        let v = match &e.kind {
            ExprKind::Design(design::ExprKind::Value(v)) => {
                Data::Value(Cow::Owned(v.clone()), e.ty.into())
            }
            _ => Data::Expr(x, e.ty.into()),
        };
        self.converted(entries, v, to, span)
    }

    /// Execute an assignment to a signal or a variable. False if that takes
    /// too many steps.
    #[allow(clippy::too_many_arguments)]
    fn assign(
        &mut self,
        run: &mut Run<'a>,
        target: ExprId,
        value: Option<ExprId>,
        delay: Option<Option<Delay>>,
        is_signal: bool,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        self.expect_of_target(run, target, value, faults);
        let data = value.and_then(|v| self.evaluate(run, v, faults));
        self.evaluate_indexes(run, target, faults);
        if let Some(value) = value {
            self.check_parts(target, value, faults);
        }
        self.store(run, target, data, delay, is_signal, span, faults)
    }

    /// Execute an assignment of `null` (LRM 10.5.2.2). False if that takes too
    /// many steps.
    fn turn_off(
        &mut self,
        run: &mut Run<'a>,
        target: ExprId,
        mut delay: Option<Option<Delay>>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        if let (true, Some(Some(d))) = (run.is_assignment, delay) {
            let message = format!(
                "the driver is disconnected {} fs after the guard becomes false (LRM 7.4, 11.6)",
                d.after
            );
            faults.add(Reason::Disconnection, span, message);
            delay = None;
        }
        self.evaluate_indexes(run, target, faults);
        let x = &self.unit.exprs[target.index()];
        let off = match x.ty {
            Known::Known(t) => Some(self.entry(&mut run.entries, t, ExprKind::Design(OFF), x.span)),
            Known::Unknown(_) => None,
        };
        run.has_off = true;
        self.store(run, target, off, delay, true, span, faults)
    }

    /// Give the index expressions of the name `target` their values.
    #[inline]
    pub(super) fn evaluate_indexes(
        &mut self,
        run: &mut Run<'a>,
        target: ExprId,
        faults: &mut Faults<'_>,
    ) {
        let mut indexes = Vec::new();
        let mut at = target;
        while let k @ (design::ExprKind::Index { prefix, .. }
        | design::ExprKind::Slice { prefix, .. }
        | design::ExprKind::Field { prefix, .. }
        | design::ExprKind::Convert(prefix)) = &self.unit.exprs[at.index()].kind
        {
            let before = indexes.len();
            operands(k, &mut indexes);
            indexes.remove(before);
            at = *prefix;
        }
        for i in indexes {
            self.evaluate(run, i, faults);
        }
    }

    /// The name `e` with the values that its indexes have now.
    pub(super) fn name_now(&self, run: &Run<'_>, e: ExprId) -> Option<Name> {
        let now = Now {
            lower: self,
            values: &run.values,
            entries: &run.entries,
        };
        name_in(self.unit, &self.types, &now, e)
    }

    /// Give the target the value `data`, once its indexes have theirs. False if
    /// that takes too many steps.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub(super) fn store(
        &mut self,
        run: &mut Run<'a>,
        target: ExprId,
        data: Option<ExprId>,
        delay: Option<Option<Delay>>,
        is_signal: bool,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> bool {
        let x = &self.unit.exprs[target.index()];
        let ty = match x.ty {
            Known::Known(t) => Some(t),
            Known::Unknown(u) => {
                faults.unknown(u, x.span);
                None
            }
        };
        if let Some(t) = ty {
            self.check_target(t, x.span, faults);
        }
        let now = Now {
            lower: self,
            values: &run.values,
            entries: &run.entries,
        };
        let pieces = self.pieces(target, &now, faults);
        let mut ty = ty;
        if let (Some(t), [p]) = (&mut ty, pieces.as_slice())
            && p.path.is_empty()
            && p.name.end.is_none()
            && matches!(
                &x.kind,
                design::ExprKind::Slice {
                    range: design::Bounds::Dynamic(_),
                    ..
                }
            )
        {
            *t = self.types.of(p.name.view);
            // A loop makes its bounds static.
            if let (Some(v), Some(r)) = (data, self.types.range(p.name.view))
                && !self.is_off(v)
            {
                let r = design::Bounds::Static(r);
                self.elements_of(&run.entries, &r, v, x.span, faults);
            }
        }
        if let Some(t) = &mut ty
            && run.has_call
        {
            match self.target_type(run, *t, &pieces, data) {
                Ok(own) => *t = own,
                Err(what) => later(faults, x.span, what),
            }
        }
        for p in &pieces {
            if run.has_call {
                self.check_effect(run, &p.name, x.span, faults);
            }
            if is_signal {
                self.driven(&p.name, x.span, true, faults);
            } else {
                self.check_variable(&p.name, x.span, faults);
            }
        }
        if let Some(of) = twice(&pieces) {
            let clause = if is_signal { "10.5.2.1" } else { "10.6.2.1" };
            let message = format!(
                "the target names an element of {} twice, which is an error (LRM {clause})",
                shown(self.unit, of, &[])
            );
            faults.add(Reason::Unknown, x.span, message);
        }
        let is_off = data.is_some_and(|x| self.is_off(x));
        let data = data.zip(ty).map(|(x, t)| {
            if is_off {
                return x;
            }
            self.note(run, Check::Fits(x, t));
            let at = self.out.exprs[x.index()].span;
            self.fitted(&mut run.entries, x, t, at)
        });
        let origin = run.origin(Origin::At(span));
        let new = New {
            data,
            is_off,
            delay,
            origin,
            span: x.span,
        };
        pieces.iter().all(|p| self.write(run, p, &new, faults))
    }

    /// The subtype of a target with the subtype `ty` that the value `data` is
    /// assigned to. Where it leaves an index range open that is the one of the
    /// signal that a parameter stands for, or of the value that a variable got
    /// from its actual and keeps (LRM 5.3.2.2).
    fn target_type(
        &mut self,
        run: &Run<'_>,
        ty: TypeId,
        pieces: &[Piece],
        data: Option<ExprId>,
    ) -> Result<TypeId, &'static str> {
        const NONE: &str = "a target without a static index range";
        let n = match pieces {
            [p] if p.path.is_empty() => &p.name,
            list => {
                // The places in an aggregate are index values, and its value
                // tells none of the index ranges of its parts.
                let mut is_open = false;
                for p in list {
                    let t = self.types.of(p.name.view);
                    is_open |= self.is_open(t) || self.is_open_inside(t);
                }
                return match data.is_some_and(|x| self.varies(&run.entries, x)) {
                    true => Err(VARIES),
                    false if is_open => Err(NONE),
                    false => Ok(ty),
                };
            }
        };
        // Behind an index that is not static the elements of the value have a
        // place in the target by position.
        if n.end.is_some() {
            return match self.is_open_inside(ty) {
                true => Err(NONE),
                false => Ok(ty),
            };
        }
        let view = self.types.of(n.view);
        if !self.is_open(view) && !self.is_open_inside(view) {
            return Ok(ty);
        }
        let target = Part::of(n);
        let mut atoms = run.atoms.over(n.of, &target);
        let (Some(atom), None) = (atoms.next(), atoms.next()) else {
            return Err(NONE);
        };
        let part = &run.atoms.list[atom].part;
        let (Held::Value(held), true) = (run.slots[atom].held, target.is_within(part)) else {
            return Err(NONE);
        };
        self.type_of_target(&run.entries, view, (held, &part.way(&target)), data)
    }

    /// Look at the subtype of a target.
    fn check_target(&self, t: TypeId, span: SpanId, faults: &mut Faults<'_>) {
        match self.classes[t.index()] {
            super::Class::Discrete | super::Class::Access => {}
            super::Class::Dynamic => {
                later(faults, span, "a subtype with a range that is not static");
            }
            super::Class::Unknown(u) => faults.unknown(u, span),
        }
    }

    /// Look at a variable that is assigned.
    fn check_variable(&self, n: &Name, span: SpanId, faults: &mut Faults<'_>) {
        match n.end {
            None | Some(NameEnd::Dynamic) => {}
            Some(NameEnd::Outside) => {
                let message = "the target has an index outside the index range, which is an error \
                               when the assignment is executed (LRM 8.4)";
                faults.add(Reason::Unknown, span, message);
            }
            Some(NameEnd::Unclear) => later(faults, span, "a target of this form"),
            Some(NameEnd::Unknown(u)) => faults.unknown(u, span),
        }
        let kind = match n.of {
            Driven::Object(o) => &self.unit.objects[o.index()].kind,
            Driven::Global(g) => &self.unit.globals[g.index()].kind,
            Driven::State(_) => return,
        };
        match kind {
            ObjectKind::Variable { shared: false } | ObjectKind::Parameter => {}
            ObjectKind::Variable { shared: true } => {
                faults.add(Reason::SideEffect, span, "a shared variable is assigned");
            }
            _ => later(faults, span, "a target that is no variable of the process"),
        }
    }

    /// Give the part of a target that `p` stands for its part of a value.
    pub(super) fn write(
        &mut self,
        run: &mut Run<'a>,
        p: &Piece,
        new: &New,
        faults: &mut Faults<'_>,
    ) -> bool {
        let n = &p.name;
        if n.is_null() {
            return true;
        }
        let part = Part::of(n);
        let atoms = run.atoms.over(n.of, &part);
        if atoms.is_empty() {
            later(faults, new.span, "an assignment to an object of this form");
            return true;
        }
        if !self.step(run, atoms.len().saturating_sub(1), new.span, faults) {
            return false;
        }
        if let Some(written) = &mut run.written {
            written.add(n, &part, new.span);
        }
        // An index that is not static selects from one part, and each part that
        // is assigned is known as such.
        let is_apart = n.end.is_some() && atoms.len() > 1;
        if is_apart || !atoms.clone().all(|i| run.atoms.list[i].is_assigned) {
            later(
                faults,
                new.span,
                "an assignment to a part that a loop selects in this way",
            );
            return true;
        }
        // The names of the element that an index selects as the design runs.
        let mut rest = match n.end {
            None => Some(Vec::new()),
            Some(NameEnd::Dynamic) => self.steps(run, n, new.span, faults),
            Some(_) => None,
        };
        // The direction of a null slice matters too.
        if let (Some(steps @ [_, ..]), Some(shape)) = (rest.as_deref(), n.shape)
            && self.prefix(shape, steps, new.span, faults).is_none()
        {
            rest = None;
        }
        // How many elements a slice at the end of them has.
        let mut count = None;
        if let (Some(x), false, Some([.., Step::Slice(r)])) =
            (new.data, new.is_off, rest.as_deref())
        {
            let is_static = matches!(r, design::Bounds::Static(_));
            if p.path.is_empty() {
                for x in self.lengths_of(&run.entries, r, x) {
                    self.note(run, Check::Length(x));
                }
                match self.elements_of(&run.entries, r, x, new.span, faults) {
                    // A null slice has no elements to assign (LRM 8.5).
                    Some(0) => return true,
                    Some(_) if is_static => {}
                    Some(n) => count = Some(n),
                    None => rest = None,
                }
            } else if !is_static {
                later(faults, new.span, "an aggregate target of this form");
                rest = None;
            }
        }
        // The part of the value that is for this name, where it has to be taken
        // apart: with the index values of the object, which an alias or an
        // aggregate can see with others.
        let mut own: Option<Option<ExprId>> = None;
        for i in atoms {
            let old = run.slots[i];
            let atom = &run.atoms.list[i];
            let all = rest.as_ref().is_some_and(Vec::is_empty) && atom.part.is_within(&part);
            // The rule for one transaction in place of another (LRM 10.5.2.2).
            let first = old.delay.is_none();
            if !first && new.delay.is_some() && old.delay != new.delay {
                self.other_delay(run, i, new.span, faults);
            } else if let (false, Some(Some(d))) = (first, new.delay)
                && !matches!(
                    d.mechanism,
                    Mechanism::Transport | Mechanism::Inertial { reject: 0 }
                )
            {
                let message = format!(
                    "{} is assigned twice in one run with a pulse rejection limit, where the \
                     first assignment can remove a value that is still to come and that the last \
                     one alone would keep (LRM 10.5.2.2)",
                    shown(self.unit, atom.of, &atom.part.part)
                );
                faults.add(Reason::Delay, new.span, message);
            }
            // What the elements have that the assignment does not reach.
            let base = match old.held {
                Held::Before if !all => match self.is_stored(run, i) {
                    true => Held::Value(self.hold(run, i)),
                    false => Held::Mixed,
                },
                held => held,
            };
            let atom = &run.atoms.list[i];
            // The value of an aggregate fits its parts one by one.
            let mut fit = None;
            let held = match (new.data, &rest) {
                (Some(_), Some(_)) if new.is_off => match all {
                    true => {
                        let ty = self.types.of(atom.shape);
                        let kind = ExprKind::Design(OFF);
                        Held::Value(self.entry(&mut run.entries, ty, kind, new.span))
                    }
                    false => {
                        let what = "a driver that is turned off in part, next to or by an index that is not static,";
                        later(faults, new.span, what);
                        Held::Fault
                    }
                },
                (Some(x), Some(rest)) => {
                    // The elements that the atom and the target have in common.
                    let common = match all {
                        true => Cow::Borrowed(&atom.part),
                        false => Cow::Owned(atom.part.common(&part)),
                    };
                    let inner = part.way(&common);
                    let into = atom.part.way(&common);
                    let mut shape = atom.shape;
                    let mut whole = self.types.of(shape);
                    let at = self.out.exprs[x.index()].span;
                    let entries = &mut run.entries;
                    let (x, way) = match (inner.as_slice(), n.shape) {
                        ([_, ..], Some(shape)) => {
                            let own = *own.get_or_insert_with(|| {
                                let ty = self.types.of(shape);
                                let v = self.taken(entries, x, &p.path, ty, at);
                                self.or_fault(v, faults)
                            });
                            (own, inner.as_slice())
                        }
                        _ => (Some(x), p.path.as_slice()),
                    };
                    let Some(x) = x else {
                        run.set(
                            i,
                            Slot {
                                held: Held::Fault,
                                ..old
                            },
                        );
                        continue;
                    };
                    if all {
                        let v = self.taken(entries, x, way, whole, at);
                        let v = self.or_fault(v, faults);
                        fit = v.map(|v| (v, whole));
                        v.map_or(Held::Fault, Held::Value)
                    } else if let Held::Value(base) = base {
                        let mut steps = Vec::with_capacity(into.len() + rest.len());
                        for s in &into {
                            steps.push(self.selected(entries, shape, s, new.span));
                            shape = self.types.part(shape, s).unwrap_or(shape);
                        }
                        // Behind an index that is not static the value has the
                        // subtype of the target.
                        let to = match rest.is_empty() {
                            true => self.types.of(shape),
                            false => self.out.exprs[x.index()].ty,
                        };
                        steps.extend(rest.iter().cloned());
                        if self.is_open(whole) || self.is_open_inside(whole) {
                            whole = self.out.exprs[base.index()].ty;
                            if !self.states_places(base, &steps) {
                                later(faults, new.span, NOT_KNOWN);
                            }
                        }
                        let v = self.taken(entries, x, way, to, at);
                        let mut v = self.or_fault(v, faults);
                        fit = v.map(|v| match rest.is_empty() {
                            true => (v, to),
                            false => (v, self.types.of(n.view)),
                        });
                        if !rest.is_empty() {
                            let of = self.prefix(whole.into(), &steps, new.span, faults);
                            v = match (count, v, of) {
                                (Some(n), Some(x), Some(of)) => {
                                    self.in_slice(entries, x, n, of, new.span, faults)
                                }
                                (_, v, of) => v.filter(|_| of.is_some()),
                            };
                        }
                        match v {
                            Some(value) => {
                                let kind = ExprKind::Update {
                                    base,
                                    part: steps,
                                    value,
                                };
                                Held::Value(self.entry(entries, whole, kind, new.span))
                            }
                            None => Held::Fault,
                        }
                    } else {
                        base
                    }
                }
                _ => Held::Fault,
            };
            if let (Some((x, to)), false) = (fit, p.path.is_empty()) {
                self.note(run, Check::Fits(x, to));
            }
            if let (Held::Value(x), false) = (held, all) {
                self.note(run, Check::Operation(x));
            }
            let origin = match all {
                true => new.origin,
                false => run.joined([old.origin, new.origin]),
            };
            let slot = Slot {
                held,
                delay: old.delay.or(new.delay),
                origin,
            };
            if !all {
                run.keep_early(i, &[old], held);
            }
            run.set(i, slot);
        }
        true
    }

    /// The steps from the static part of the name `n` to what it denotes.
    fn steps(
        &self,
        run: &Run<'_>,
        n: &Name,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<Vec<Step>> {
        let own = n.shape?;
        let same = own.ty == n.view.ty && own.range == n.view.range
            || own.range.is_none()
                && n.view.range.is_none()
                && self.types.difference(own.ty, n.view.ty) == Difference::None;
        let mut out = Vec::with_capacity(n.rest.len());
        for link in &n.rest {
            out.push(match &self.unit.exprs[link.index()].kind {
                design::ExprKind::Index { indexes, .. } => Step::Index(
                    indexes
                        .iter()
                        .map(|i| run.value(*i))
                        .collect::<Option<_>>()?,
                ),
                design::ExprKind::Slice {
                    range: r @ design::Bounds::Static(_),
                    ..
                } => Step::Slice(*r),
                design::ExprKind::Slice {
                    range: design::Bounds::Dynamic(r),
                    ..
                } if let Some(r) = self.range_now(
                    &run.entries,
                    r,
                    |e| self.integer(run.value(e)?),
                    |e| run.value(e),
                ) =>
                {
                    Step::Slice(design::Bounds::Static(r))
                }
                design::ExprKind::Slice {
                    range:
                        design::Bounds::Dynamic(design::DynamicRange::Bounds {
                            left,
                            direction,
                            right,
                        }),
                    ..
                } => Step::Slice(design::Bounds::Dynamic(design::DynamicRange::Bounds {
                    left: run.value(*left)?,
                    direction: *direction,
                    right: run.value(*right)?,
                })),
                design::ExprKind::Field { field, .. } => Step::Field(*field),
                _ => {
                    later(faults, span, "a target of this form");
                    return None;
                }
            });
        }
        if !same {
            // The index has to be one of the object.
            later(faults, span, "an index of an alias that is not static");
            return None;
        }
        Some(out)
    }

    /// The step into a composite of the shape `of` that `s` stands for.
    fn selected(&mut self, entries: &mut Entries, of: Shape, s: &Selector, span: SpanId) -> Step {
        match s {
            Selector::Index(list) => Step::Index(self.indexes(entries, of, list, span)),
            Selector::Slice(r) => Step::Slice(design::Bounds::Static(*r)),
            Selector::Field(f) => Step::Field(*f),
        }
    }

    /// The items for the signals the process drives and for the states they
    /// read, if it has no fault, from what its runs leave, with the atoms of the
    /// states. Their expressions are still among those from `first` on that no
    /// item uses.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn results(
        &mut self,
        run: &mut Run<'a>,
        id: ProcessId,
        waits: &Waits<'a>,
        start: &Option<Outcome>,
        outcomes: &[Outcome],
        first: usize,
        faults: &mut Faults<'_>,
    ) -> (Vec<Item>, Vec<usize>) {
        // Each item with its atom.
        let mut found: Vec<(usize, Item)> = Vec::new();
        let mut late = FastSet::default();
        let mut seen = FastSet::default();
        let all: Vec<&Outcome> = start.iter().chain(outcomes).collect();
        let mut todo: Vec<usize> = (0..run.signals.len()).filter(|i| run.signals[*i]).collect();
        let mut stored: FastSet<usize> = FastSet::default();
        while !todo.is_empty() {
            let mut below = Vec::new();
            for i in std::mem::take(&mut todo) {
                if let Some(start) = start {
                    self.starts_alike(run, i, start, &outcomes[0], waits, faults);
                }
                let kind = self.kind(run, id, i, outcomes, &all, &mut late, faults);
                if self
                    .check_settled(run, i, &all, &outcomes[0], faults)
                    .is_none()
                {
                    return Default::default();
                }
                let Some(kind) = kind else { continue };
                let atom = &run.atoms.list[i];
                let of = match run.signals[i] {
                    true => atom.of,
                    false => Driven::State(StateId(i as u32)),
                };
                let part = match run.signals[i] {
                    true => atom.part.part.clone(),
                    false => Vec::new(),
                };
                let delay = outcomes.iter().find_map(|o| o.slots[i].delay);
                let origins = outcomes.iter().map(|o| o.slots[i].origin);
                let mut spans = self.places(&run.origins, origins);
                if spans.is_empty() {
                    // No run executes an assignment to it, so nothing has looked
                    // at it yet.
                    spans.push(atom.span);
                    self.unobserved(atom.of, &atom.part.part, atom.span, faults);
                }
                let item = Item {
                    process: id,
                    target: Target { of, part },
                    ty: self.types.of(atom.shape),
                    kind,
                    start: Start::Run,
                    delay: delay.flatten(),
                    settled: run.settled.contains(&i),
                    spans,
                };
                item.operands(&mut below);
                found.push((i, item));
            }
            todo = self.states_below(run, below, &mut seen);
            todo.retain(|i| stored.insert(*i));
        }
        if let Some(f) = self.numeric_entry(first) {
            self.or_fault::<()>(Err(f), faults);
        }
        if found.is_empty() {
            return Default::default();
        }
        // The states come first.
        found.sort_by_key(|(i, _)| (run.signals[*i], *i));
        let (of, items): (Vec<usize>, Vec<Item>) = found.into_iter().unzip();
        let parts = self.values(run, first);
        self.stores_off(run, &items, &of, &parts, first, faults);
        self.keeps(run, id, &items, &of, &parts, first, faults);
        let (mut items, of) = self.with_high_impedance(run, items, of, &parts, first, faults);
        let reads = self.reads(run, &items, first);
        self.waits_for(&waits.on, reads, faults);
        if waits.when == When::First {
            let late = of.iter().map(|i| late.contains(i)).collect();
            self.starts_late(run, &mut items, late, &waits.on, faults);
        }
        let states = of.into_iter().filter(|i| !run.signals[*i]).collect();
        (items, states)
    }

    /// Give the states of the process their numbers in the unit. `states` are
    /// the atoms of those that have items, in order.
    fn number_states(
        &mut self,
        mut items: Vec<Item>,
        process: ProcessId,
        atoms: &Atoms,
        states: &[usize],
        first: usize,
    ) -> Vec<Item> {
        if states.is_empty() {
            return items;
        }
        let next = self.out.states.len();
        let number = |s: &mut StateId| {
            // Only what an item reads is left, and that has one.
            let at = states.binary_search(&s.index()).unwrap_or_default();
            *s = StateId((next + at) as u32);
        };
        for e in &mut self.out.exprs[first..] {
            if let ExprKind::State(s) = &mut e.kind {
                number(s);
            }
        }
        for (i, item) in states.iter().zip(&mut items) {
            let atom = &atoms.list[*i];
            if let (Driven::State(s), Driven::Object(variable)) = (&mut item.target.of, atom.of) {
                number(s);
                self.out.states.push(State {
                    variable,
                    part: atom.part.part.clone(),
                    ty: item.ty,
                    process,
                    span: atom.span,
                });
            }
        }
        items
    }

    /// The form of the item of the atom `i`; none with a fault. The atom is
    /// added to `late` if its first run does something without an edge that the
    /// form does not show. `all` are the runs, that at the start included.
    #[allow(clippy::too_many_arguments)]
    fn kind(
        &mut self,
        run: &mut Run<'a>,
        id: ProcessId,
        i: usize,
        outcomes: &[Outcome],
        all: &[&Outcome],
        late: &mut FastSet<usize>,
        faults: &mut Faults<'_>,
    ) -> Option<ItemKind> {
        let slots = || outcomes.iter().map(|o| &o.slots[i]);
        if slots().any(|s| matches!(s.held, Held::Fault | Held::Mixed)) {
            return None;
        }
        // Two runs can assign the same value with different delays.
        let delay = slots().find_map(|s| s.delay);
        if slots().any(|s| s.delay.is_some() && s.delay != delay) {
            self.other_delay(run, i, run.atoms.list[i].span, faults);
            return None;
        }
        let hold = self.hold(run, i);
        let mut values: Vec<ExprId> = Vec::with_capacity(outcomes.len());
        for o in outcomes {
            values.push(self.left(run, o, i));
        }
        if run.off.contains(&i) {
            return self.tristate(run, i, outcomes, &values, faults);
        }
        let mut initial = None;
        if run.signals[i] {
            let read = values[0];
            if delay.flatten().is_none() {
                self.own_reads(run, id, i, &mut values, hold, faults)?;
            }
            if self.reads_of(run, values[0]) & STATE != 0 {
                let kept = values.clone();
                initial = self.mirrored(run, i, all, &mut values, hold, faults)?;
                // Where it keeps what the signal had, that is its own value at
                // the start and not the one of the variable.
                if let (Some(x), true) = (&initial, kept[0] != read)
                    && x.value != self.initial(run, i, faults)?.value
                {
                    (initial, values) = (None, kept);
                }
            }
        }
        let is_one = values.iter().all(|x| *x == values[0]);
        let mut kind = match is_one {
            false => self.register(run, i, outcomes, values, hold, faults)?,
            true if run.signals[i] && self.reads_of(run, values[0]) & (STATE | HOLD) == 0 => {
                return Some(ItemKind::Assign { data: values[0] });
            }
            true => {
                let tree = self.tree(run, values[0], faults)?;
                match self.keeping(&tree, hold)[&values[0]] {
                    Kept::Nothing if run.signals[i] => ItemKind::Assign { data: values[0] },
                    Kept::Nothing => {
                        let span = self.out.exprs[values[0].index()].span;
                        let message = format!(
                            "{} is read before it is assigned and then assigned on every path, so \
                             that a second run for the same signals can read another value (LRM \
                             6.4.2.4)",
                            self.name_of(run, i)
                        );
                        faults.add(Reason::Unsettled, span, message);
                        return None;
                    }
                    _ => self.latch(run, i, values[0], hold, faults)?,
                }
            }
        };
        if let (Some(first), ItemKind::Register { initial, .. } | ItemKind::Latch { initial, .. }) =
            (initial, &mut kind)
        {
            *initial = first;
            late.insert(i);
        }
        if !run.signals[i] {
            self.own_state(run, i, &mut kind, faults)?;
        }
        Some(kind)
    }

    /// Look for an effect of the first run of a process that waits last, which
    /// comes before the condition, where a run without an edge has another one.
    fn starts_alike(
        &self,
        run: &Run<'_>,
        i: usize,
        start: &Outcome,
        without: &Outcome,
        waits: &Waits<'_>,
        faults: &mut Faults<'_>,
    ) {
        let same = match (start.slots[i].held, without.slots[i].held) {
            (Held::Before, Held::Before) => true,
            (Held::Value(a), Held::Value(b)) => a == b,
            _ => false,
        };
        if !same {
            let atom = &run.atoms.list[i];
            let message = format!(
                "the process waits after its other statements, which give {} a value in a first \
                 run without the condition (LRM 14.7.5.2)",
                shown(self.unit, atom.of, &atom.part.part)
            );
            faults.add(Reason::Wait, waits.span, message);
        }
    }

    /// Let the items of a process that waits first begin with the signals `on`
    /// that it waits for. A register that changes at an edge alone has nothing
    /// to do before one, if it is not among those that are `late`.
    fn starts_late(
        &mut self,
        run: &mut Run<'a>,
        items: &mut [Item],
        mut late: Vec<bool>,
        on: &[ExprId],
        faults: &mut Faults<'_>,
    ) {
        for (i, late) in items.iter().zip(&mut late) {
            *late |= !matches!(&i.kind, ItemKind::Register { asynchronous, .. } if asynchronous.is_empty());
        }
        if !late.contains(&true) {
            return;
        }
        let mut names = Vec::with_capacity(on.len());
        for e in on {
            if self.guard(*e).is_some() {
                let what = "a process that waits for the signal GUARD before its first run";
                later(faults, self.unit.exprs[e.index()].span, what);
            } else if name(self.unit, &self.types, *e).is_some() {
                let x = self.copy(&mut run.entries, *e);
                names.extend(self.or_fault(x, faults));
            }
        }
        for (i, _) in items.iter_mut().zip(late).filter(|l| l.1) {
            i.start = Start::Wait(names.clone());
        }
    }

    /// The assignments below the origins `of`, in the order of the source.
    pub(super) fn places(
        &self,
        origins: &[Origin],
        of: impl Iterator<Item = Option<u32>>,
    ) -> Vec<SpanId> {
        let mut out = Vec::new();
        let mut seen = FastSet::default();
        let mut todo: Vec<u32> = of.flatten().collect();
        while let Some(o) = todo.pop() {
            if !seen.insert(o) {
                continue;
            }
            match &origins[o as usize] {
                Origin::At(s) => out.push(*s),
                Origin::Of(list) => todo.extend(list),
            }
        }
        out.sort_by_key(|s| self.of.span(*s));
        out.dedup();
        out
    }

    /// What the elements of each expression from `first` on are, as far as
    /// they are those of others and not computed.
    fn values(&mut self, run: &Run<'_>, first: usize) -> Vec<Made> {
        let mut out: Vec<Made> = Vec::with_capacity(self.out.exprs.len() - first);
        let other = Made {
            off: Off {
                some: false,
                other: true,
            },
            own: false,
            is_name: false,
        };
        let mut changes = FastMap::default();
        for i in first..self.out.exprs.len() {
            let of = |x: ExprId| out[x.index() - first];
            let all = |list: &mut dyn Iterator<Item = ExprId>| {
                let start = Made {
                    off: Off::default(),
                    ..other
                };
                list.map(of).fold(start, |a, b| Made {
                    off: Off {
                        some: a.off.some || b.off.some,
                        other: a.off.other || b.off.other,
                    },
                    own: a.own || b.own,
                    is_name: false,
                })
            };
            let e = &self.out.exprs[i];
            let made = match &e.kind {
                ExprKind::Design(k) => match k {
                    design::ExprKind::Value(v) => Made {
                        off: self.off_in(v, e.ty),
                        ..other
                    },
                    design::ExprKind::Object(o) => {
                        let object = &self.unit.objects[o.index()];
                        let own = run.atoms.has(Driven::Object(*o));
                        Made {
                            off: self.off_of(&k.clone(), &object.kind, &object.init, object.ty),
                            own,
                            is_name: true,
                        }
                    }
                    design::ExprKind::Global(g) => {
                        let global = &self.unit.globals[g.index()];
                        let own = run.atoms.has(Driven::Global(*g));
                        Made {
                            off: self.off_of(&k.clone(), &global.kind, &global.init, global.ty),
                            own,
                            is_name: true,
                        }
                    }
                    design::ExprKind::Index { prefix, .. }
                    | design::ExprKind::Slice { prefix, .. }
                    | design::ExprKind::Field { prefix, .. } => {
                        let of = of(*prefix);
                        match of.is_name {
                            true => {
                                let id = ExprId(i as u32);
                                let known =
                                    of.off.some.then(|| self.off_in_part_of(id, &mut changes));
                                Made {
                                    off: known.flatten().unwrap_or(other.off),
                                    ..of
                                }
                            }
                            false => of,
                        }
                    }
                    design::ExprKind::Convert(x) => of(*x),
                    design::ExprKind::Qualify(x) => all(&mut [*x].into_iter()),
                    design::ExprKind::Aggregate(list) => all(&mut list.iter().map(|a| a.value)),
                    design::ExprKind::Call(c) if super::is_concat(c) => {
                        all(&mut c.arguments.iter().flatten().copied())
                    }
                    _ => other,
                },
                ExprKind::Select { arms, otherwise } => {
                    all(&mut arms.iter().map(|a| a.value).chain([*otherwise]))
                }
                ExprKind::Update { base, value, .. } => all(&mut [*base, *value].into_iter()),
                _ => other,
            };
            out.push(made);
        }
        out
    }

    /// The expressions that those of `x` are elements of.
    fn sources(&self, x: ExprId) -> Vec<ExprId> {
        match &self.out.exprs[x.index()].kind {
            ExprKind::Design(k) => match k {
                design::ExprKind::Index { prefix: x, .. }
                | design::ExprKind::Slice { prefix: x, .. }
                | design::ExprKind::Field { prefix: x, .. }
                | design::ExprKind::Convert(x)
                | design::ExprKind::Qualify(x) => vec![*x],
                design::ExprKind::Aggregate(list) => list.iter().map(|a| a.value).collect(),
                design::ExprKind::Call(c) => c.arguments.iter().flatten().copied().collect(),
                _ => Vec::new(),
            },
            ExprKind::Select { arms, otherwise } => {
                (arms.iter().map(|a| a.value)).chain([*otherwise]).collect()
            }
            ExprKind::Update { base, value, .. } => vec![*base, *value],
            _ => Vec::new(),
        }
    }

    /// Look for a store that has the value `'Z'`. `of` has the atom of each item.
    fn stores_off(
        &self,
        run: &Run<'_>,
        items: &[Item],
        of: &[usize],
        parts: &[Made],
        first: usize,
        faults: &mut Faults<'_>,
    ) {
        let some = |x: ExprId| parts[x.index() - first].off.some;
        let place = |mut at: ExprId| {
            while let Some(x) = self.sources(at).into_iter().find(|x| some(*x)) {
                at = x;
            }
            self.out.exprs[at.index()].span
        };
        for (i, atom) in items.iter().zip(of) {
            let (values, what): (Vec<ExprId>, _) = match &i.kind {
                ItemKind::Register {
                    asynchronous,
                    clocks,
                    ..
                } => {
                    let values = asynchronous.iter().map(|a| a.value);
                    let values = values.chain(clocks.iter().map(|c| c.data));
                    (values.collect(), "register")
                }
                ItemKind::Latch { data, .. } => (vec![*data], "latch"),
                ItemKind::Assign { .. } | ItemKind::Tristate { .. } => continue,
            };
            for x in values.into_iter().filter(|x| some(*x)) {
                let message = format!(
                    "{} stores 'Z', which a {what} does not drive",
                    self.name_of(run, *atom)
                );
                faults.add(Reason::StoredOff, place(x), message);
            }
        }
    }

    /// Look for a path on which some elements of a driver get what its own
    /// signal has in the same place, where that is certain to be what the
    /// driver has. `of` has the atom of each item. In the data of a clock branch
    /// the name is a read of the signal like any other.
    #[allow(clippy::too_many_arguments)]
    fn keeps(
        &self,
        run: &mut Run<'a>,
        id: ProcessId,
        items: &[Item],
        of: &[usize],
        parts: &[Made],
        first: usize,
        faults: &mut Faults<'_>,
    ) {
        for (i, at) in items.iter().zip(of) {
            let mut values = match &i.kind {
                ItemKind::Assign { data } | ItemKind::Latch { data, .. } => vec![*data],
                ItemKind::Register { asynchronous, .. } => {
                    asynchronous.iter().map(|a| a.value).collect()
                }
                _ => continue,
            };
            values.retain(|x| parts[x.index() - first].own);
            if i.delay.is_some() || values.is_empty() || !self.is_own(run, id, *at) {
                continue;
            }
            let atoms = std::mem::take(&mut run.atoms);
            let atom = &atoms.list[*at];
            // The array that the target is a part of, and its first element.
            let target = match atom.part.part.split_last() {
                Some((Selector::Slice(_), of)) => (of, atom.part.start()),
                _ => (atom.part.part.as_slice(), 0),
            };
            let count = self.count(atom.shape);
            let mut seen = FastSet::default();
            let mut todo: Vec<_> = values.iter().map(|x| (*x, Some(0), false)).collect();
            while let Some((x, step, one)) = todo.pop() {
                if !parts[x.index() - first].own || !seen.insert((x, step, one)) {
                    continue;
                }
                if !self.step(run, 1, i.spans[0], faults) {
                    break;
                }
                let e = &self.out.exprs[x.index()];
                if let Some(n) = name_in(self.unit, &self.types, &*self.out.exprs, x) {
                    if n.of != atom.of {
                        continue;
                    }
                    let same = match (step, n.shape, n.end) {
                        (Some(step), Some(shape), None) => {
                            let (of, left) = place(&n, one);
                            let len = if one { 1 } else { self.count(shape) };
                            (of, left - step) == target && step < count && step + len > 0
                        }
                        _ => overlap(&atom.part.part, &n.part),
                    };
                    if same {
                        let message = format!(
                            "{} can keep a part of its value on a path of the process, which is \
                             not lowered by this version of the stage",
                            shown(self.unit, n.of, &n.part)
                        );
                        faults.add(Reason::Unknown, e.span, message);
                    }
                    continue;
                }
                match &e.kind {
                    ExprKind::Design(
                        design::ExprKind::Convert(y) | design::ExprKind::Qualify(y),
                    ) => {
                        todo.push((*y, step, one));
                    }
                    ExprKind::Select { .. } => {
                        todo.extend(self.sources(x).into_iter().map(|y| (y, step, one)));
                    }
                    ExprKind::Update { base, value, .. } => {
                        todo.extend([(*base, step, one), (*value, None, one)]);
                    }
                    ExprKind::Design(design::ExprKind::Call(c)) if !one => {
                        let of = |e: ExprId| Known::Known(self.out.exprs[e.index()].ty);
                        let ty = Known::Known(e.ty);
                        todo.extend(self.operands_of_concat(c, ty, step, &of));
                    }
                    _ => todo.extend(self.sources(x).into_iter().map(|y| (y, None, one))),
                }
            }
            run.atoms = atoms;
        }
    }

    /// The signals that the items have to run for, in the order of the source:
    /// all they read, but not for the data of a clock branch. For the condition of
    /// a guard that is the signal GUARD. An edge in it can end while GUARD stays
    /// TRUE, so the data of its clock branch counts too.
    fn reads(&self, run: &Run<'_>, items: &[Item], first: usize) -> Vec<(Name, SpanId)> {
        let exprs = &*self.out.exprs;
        let mut seen = vec![[false; 2]; exprs.len() - first];
        let mut out = Vec::new();
        let mut below = Vec::new();
        for i in items {
            match &i.kind {
                ItemKind::Register {
                    asynchronous,
                    clocks,
                    ..
                } => {
                    below.extend(asynchronous.iter().flat_map(|a| [a.condition, a.value]));
                    for c in clocks {
                        let edges = run.edges.list.iter().filter(|e| e.name == c.edge.clock);
                        for e in edges {
                            match e.guard {
                                Some(g) => {
                                    below.push(c.data);
                                    out.push((self.guard_name(g), e.span));
                                }
                                None => below.push(e.name),
                            }
                        }
                    }
                }
                _ => i.operands(&mut below),
            }
        }
        let mut todo: Vec<(ExprId, bool)> = below.iter().map(|x| (*x, true)).collect();
        while let Some((x, outermost)) = todo.pop() {
            let seen = &mut seen[x.index() - first];
            if std::mem::replace(&mut seen[usize::from(outermost)], true) {
                continue;
            }
            let e = &exprs[x.index()];
            if let Some(g) = run.guards.get(&x) {
                out.push((self.guard_name(*g), e.span));
                continue;
            }
            if outermost && let Some(n) = name_in(self.unit, &self.types, exprs, x) {
                todo.extend(n.dynamic.iter().map(|d| (*d, true)));
                if self.is_signal(n.of) {
                    out.push((n, e.span));
                }
                continue;
            }
            below.clear();
            e.kind.operands(&mut below);
            let prefix = matches!(
                e.kind,
                ExprKind::Design(
                    design::ExprKind::Index { .. }
                        | design::ExprKind::Slice { .. }
                        | design::ExprKind::Field { .. }
                        | design::ExprKind::Convert(_)
                )
            );
            let list = below.iter().enumerate();
            todo.extend(list.map(|(i, b)| (*b, !(prefix && i == 0))));
        }
        out.sort_by_key(|(n, s)| (self.of.span(*s), n.of));
        out
    }

    /// The name of a signal GUARD.
    fn guard_name(&self, o: ObjectId) -> Name {
        let of = Driven::Object(o);
        let shape = self.shape(of, &[]);
        Name {
            of,
            part: Vec::new(),
            order: Vec::new(),
            end: None,
            dynamic: Vec::new(),
            shape,
            view: shape.unwrap_or(Shape::from(TypeId(0))),
            rest: Vec::new(),
        }
    }

    /// Leave only those of the expressions from `first` on, and of the
    /// subtypes added from `types` on, that `items` use.
    pub(super) fn compact(
        &mut self,
        mut items: Vec<Item>,
        first: usize,
        types: usize,
    ) -> Vec<Item> {
        let mut used = vec![false; self.out.exprs.len() - first];
        let mut below = Vec::new();
        items.iter().for_each(|i| i.operands(&mut below));
        // Each stands after those it uses.
        below.iter().for_each(|x| used[x.index() - first] = true);
        for i in (0..used.len()).rev() {
            if used[i] {
                below.clear();
                self.out.exprs[first + i].kind.operands(&mut below);
                below.iter().for_each(|x| used[x.index() - first] = true);
            }
        }
        let mut place = Vec::with_capacity(used.len());
        let mut next = first as u32;
        for u in &used {
            place.push(ExprId(next));
            next += u32::from(*u);
        }
        let own = self.types.design_len();
        let mut kept = vec![false; self.types.added.len() - types];
        let mut keep = |t: TypeId| {
            if let Some(i) = t.index().checked_sub(own + types) {
                kept[i] = true;
            }
        };
        items.iter().for_each(|i| keep(i.ty));
        let exprs = self.out.exprs[first..].iter().zip(&used);
        exprs.filter(|e| *e.1).for_each(|e| keep(e.0.ty));
        let moved = self.types.keep(types, &kept);
        let ty = |t: TypeId| match t.index().checked_sub(own + types) {
            Some(i) => moved[i],
            None => t,
        };
        let to = |x: ExprId| place[x.index() - first];
        for (i, u) in used.iter().enumerate() {
            if *u {
                let e = &self.out.exprs[first + i];
                let e = super::Expr {
                    ty: ty(e.ty),
                    kind: e.kind.renamed(&to),
                    span: e.span,
                    call: e.call,
                };
                self.out.exprs[place[i].index()] = e;
            }
        }
        self.out.exprs.truncate(next as usize);
        for i in &mut items {
            i.ty = ty(i.ty);
            i.rename(&to);
        }
        items
    }
}

/// The choice among the values of `slots`, one for each condition and one for
/// the rest, with `hold` for what was there before. None where a condition has
/// a fault.
fn select(conditions: &[Option<ExprId>], slots: &[Slot], hold: Option<ExprId>) -> Option<ExprKind> {
    let value = |s: &Slot| match s.held {
        Held::Value(x) => Some(x),
        Held::Before => hold,
        _ => None,
    };
    let (otherwise, arms) = slots.split_last()?;
    let arms = conditions.iter().zip(arms).map(|(c, s)| {
        Some(Arm {
            condition: (*c)?,
            value: value(s)?,
        })
    });
    Some(ExprKind::Select {
        arms: arms.collect::<Option<_>>()?,
        otherwise: value(otherwise)?,
    })
}

pub(super) const WAITS: &str = "the process waits in a procedure";

const FORCED: &str = "a signal is forced or released (LRM 10.5.2.1)";

/// What an assignment gives to its target.
pub(super) struct New {
    /// The value as one of the subtype of the target; none with a fault.
    pub data: Option<ExprId>,
    /// Whether that stands for a driver that is off.
    pub is_off: bool,
    pub delay: Option<Option<Delay>>,
    pub origin: Option<u32>,
    pub span: SpanId,
}

/// What the elements of an expression are.
#[derive(Clone, Copy)]
pub(super) struct Made {
    pub off: Off,
    /// Whether some can be those of a signal that the process drives.
    own: bool,
    /// Whether it is the name of an object or of a part of it.
    is_name: bool,
}

/// The choice of an aggregate for an element or slice.
pub(super) fn choice(s: &Selector) -> Choice {
    match s {
        Selector::Index(i) => Choice::Value(Value::Integer(i.first().copied().unwrap_or(0))),
        Selector::Slice(r) => Choice::Range(*r),
        Selector::Field(f) => Choice::Field(*f),
    }
}
