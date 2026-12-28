//! Processes that are combinational: with a sensitivity list or `all`, and
//! with a value for each driver on every path (WS-5, WS-6).
//!
//! The statements are executed once, with expressions for values. Each part
//! of a signal or variable that is assigned on its own has a slot
//! ([`super::parts`]), and the last assignment to it counts. An if statement
//! executes each of its branches from the same slots and joins what they
//! leave there. A variable is replaced by its value where it is read.
//!
//! What a process reads and does is looked at as it is executed. Its
//! expressions stand behind those of the unit until the end. Then only those
//! stay that an item uses, and none if the process is refused.
use super::parts::{Assigned, Atom, Atoms, Missing, Part, joined};
use super::{
    Assigns, Data, Entries, Fault, Faults, Lost, Lower, Off, Piece, Why, insert, later, place,
    twice,
};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, Association, Choice, ExprId, GlobalOrigin, Init, Known, Mode, ObjectKind, ProcessId,
    Selector, SpanId, StmtId, StmtKind, TypeId, Value,
};
use crate::word::expr::operands;
use crate::word::model::{
    Arm, Delay, Driven, ExprKind, Item, ItemKind, Mechanism, Reason, Start, Step, Target,
};
use crate::word::names::{Difference, End, Exprs, Name, Shape, name, name_in, overlap, shown};
use std::borrow::Cow;

/// What a part of a signal or variable has at a point of the execution.
#[derive(Clone, Copy)]
struct Slot {
    held: Held,
    /// The delay of the assignments to it, if there is one.
    delay: Option<Option<Delay>>,
    /// The assignments it is from, in [`Run::origins`].
    origin: Option<u32>,
}

#[derive(Clone, Copy)]
enum Held {
    /// What it had before the run.
    Before,
    /// That on some path or in some elements, by the construct at the place.
    InPart(SpanId),
    /// That or the values of assignments to parts of it, the first one at the
    /// place, where an index that is not static selects from the whole.
    Apart(SpanId),
    /// Nothing that can be said, after a fault.
    Fault,
    Value(ExprId),
}

/// The assignments that a value is from.
enum Origin {
    At(SpanId),
    Of(Vec<u32>),
}

/// An if statement that is executed.
struct Frame<'a> {
    span: SpanId,
    /// None with a fault.
    conditions: Vec<Option<ExprId>>,
    /// One for each condition and one for the rest.
    bodies: Vec<&'a [StmtId]>,
    /// The number of the branch, of all that are executed.
    serial: u32,
    /// The slots the branch has changed, with what they had before it.
    changed: Vec<(u32, Slot, u32)>,
    /// What each branch before it leaves in those it changed.
    left: Vec<Vec<(u32, Slot)>>,
}

/// What is left to execute, the last one first.
enum Task<'a> {
    List(std::slice::Iter<'a, StmtId>),
    /// Go on with the next branch of the innermost if statement.
    Branch,
}

/// A step in the evaluation of an expression of the design.
enum Eval {
    /// With whether it can be the outermost of a name.
    Enter(ExprId, bool),
    /// Its operands have their values.
    Build(ExprId),
    /// The name of a part of a variable, whose indexes have theirs.
    Read(ExprId),
}

/// The state of an execution.
struct Run<'a> {
    atoms: Atoms,
    /// By atom.
    slots: Vec<Slot>,
    /// The branch in which each slot was changed last.
    changed_in: Vec<u32>,
    branches: u32,
    frames: Vec<Frame<'a>>,
    entries: Entries,
    origins: Vec<Origin>,
    /// The values of the expressions of the statement.
    values: Values,
    /// The expressions that are evaluated, and the operands of one of them.
    todo: Vec<Eval>,
    below: Vec<ExprId>,
    steps: u64,
    assertions: Vec<SpanId>,
}

/// The values of the expressions of the design in the statement that is
/// executed: in another one the variables can have changed.
#[derive(Default)]
struct Values {
    /// The number of the statement, of all of the unit.
    statement: u64,
    /// By expression, with the statement in which it had the value. None is one
    /// with a fault.
    list: Vec<(u64, Option<ExprId>)>,
}

impl Values {
    /// Forget them all, of `count` expressions.
    fn forget(&mut self, count: usize) {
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
    fn set(&mut self, atom: usize, slot: Slot) {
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

    fn joined(&mut self, of: impl IntoIterator<Item = Option<u32>>) -> Option<u32> {
        let mut list: Vec<u32> = of.into_iter().flatten().collect();
        list.sort_unstable();
        list.dedup();
        match list.as_slice() {
            [] => None,
            [one] => Some(*one),
            _ => self.origin(Origin::Of(list)),
        }
    }

    fn put(&mut self, e: ExprId, value: Option<ExprId>) {
        self.values.put(e, value);
    }

    fn value(&self, e: ExprId) -> Option<ExprId> {
        self.values.get(e)
    }
}

/// The expressions of the design, with the values that the variables in them
/// have now.
struct Now<'a> {
    design: &'a [design::Expr],
    values: &'a Values,
    words: &'a [super::Expr],
}

impl Exprs for Now<'_> {
    fn kind(&self, e: ExprId) -> Option<&design::ExprKind> {
        self.design.kind(e)
    }

    fn ty(&self, e: ExprId) -> Known<TypeId> {
        self.design.ty(e)
    }

    fn index(&self, e: ExprId) -> Option<i64> {
        let now = || self.words.index(self.values.get(e)?);
        self.design.index(e).or_else(now)
    }
}

/// The items that a process leaves, before they are numbered.
pub(super) struct Done {
    pub items: Vec<Item>,
    pub assertions: Vec<SpanId>,
}

impl<'a> Lower<'a> {
    /// The items of the process `id`, which has a place to wait at the end and
    /// no other one.
    pub(super) fn run(&mut self, id: ProcessId, faults: &mut Faults<'_>) -> Option<Done> {
        let (first, types) = (self.out.exprs.len(), self.types.added.len());
        let mut spare = std::mem::take(&mut self.spare);
        let (mut driven, mut lost) = (Vec::new(), Vec::new());
        let atoms = self.atoms(id, &mut spare.values, &mut driven, &mut lost);
        let before = Slot {
            held: Held::Before,
            delay: None,
            origin: None,
        };
        let count = atoms.list.len();
        let mut run = Run {
            atoms,
            slots: vec![before; count],
            changed_in: vec![0; count],
            branches: 0,
            frames: Vec::new(),
            entries: spare.entries,
            origins: Vec::new(),
            values: spare.values,
            todo: spare.todo,
            below: spare.below,
            steps: 0,
            assertions: Vec::new(),
        };
        let p = &self.unit.processes[id.index()];
        let items = match self.execute(&mut run, &p.body, faults) {
            true => self.results(&mut run, id, first, faults),
            false => Vec::new(),
        };
        // An execution has looked at those that it reached.
        for (span, why) in lost {
            match why {
                Why::Unknown(u) => faults.unknown(u, span),
                Why::Force => faults.add(Reason::Force, span, FORCED),
                Why::Form(what) => later(faults, span, what),
            }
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
        Some(Done {
            items: self.compact(items, first, types),
            assertions: run.assertions,
        })
    }

    /// The parts that the statements of the process assign, those that are not
    /// executed included: each of them has a driver (LRM 14.7.2). The signals
    /// among them are added to `driven`, and what can assign to one that has
    /// no name here to `lost`.
    fn atoms(
        &self,
        id: ProcessId,
        seen: &mut Values,
        driven: &mut Vec<Target>,
        lost: &mut Vec<Lost>,
    ) -> Atoms {
        seen.forget(self.unit.exprs.len());
        let mut names: Vec<(Driven, Shape, Vec<Assigned>)> = Vec::new();
        let mut at: FastMap<Driven, usize> = FastMap::default();
        let mut todo: Vec<ExprId> = Vec::new();
        for (target, assigns) in self.targets(id, lost) {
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
                let is_right = match is_signal {
                    true => self.is_signal(n.of),
                    false => matches!(
                        n.of,
                        Driven::Object(o) if self.unit.objects[o.index()].kind
                            == ObjectKind::Variable { shared: false }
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
                    (_, Some(End::Unknown(u))) => {
                        lose(Why::Unknown(u));
                        continue;
                    }
                    (_, Some(End::Outside)) => {
                        lose(Why::Form("a target with an index outside the index range"));
                        continue;
                    }
                    (Driven::Object(o), _) => self.unit.objects[o.index()].ty,
                    (Driven::Global(g), _) => {
                        let g = &self.unit.globals[g.index()];
                        if let GlobalOrigin::External(_) = g.origin {
                            lose(Why::Form("an external name"));
                        }
                        g.ty
                    }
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
                    dynamic: n.end.is_some(),
                    span: x.span,
                });
            }
        }
        names.sort_by_key(|n| n.0);
        Atoms::new(&self.types, names)
    }

    /// Count `n` steps; false where these are too many.
    fn step(&self, run: &mut Run<'_>, n: usize, span: SpanId, faults: &mut Faults<'_>) -> bool {
        run.steps = run.steps.saturating_add(n as u64);
        let is_over = run.steps > self.max_steps;
        if is_over {
            let message = format!(
                "the process takes more than {} steps to execute",
                self.max_steps
            );
            faults.add(Reason::Limit, span, message);
        }
        !is_over
    }

    /// Execute the statements `body`. False if that takes too many steps.
    fn execute(&mut self, run: &mut Run<'a>, body: &'a [StmtId], faults: &mut Faults<'_>) -> bool {
        let mut todo = vec![Task::List(body.iter())];
        while let Some(task) = todo.pop() {
            let mut list = match task {
                Task::List(list) => list,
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
            let Some(s) = list.next() else { continue };
            todo.push(Task::List(list));
            let unit = self.unit;
            let s = &unit.stmts[s.index()];
            if !self.step(run, 1, s.span, faults) {
                return false;
            }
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
                        self.evaluate(run, e, faults);
                    }
                    run.assertions.push(s.span);
                }
                StmtKind::Report { message, severity } => {
                    for e in [Some(*message), *severity].into_iter().flatten() {
                        self.evaluate(run, e, faults);
                    }
                    run.assertions.push(s.span);
                }
                // `unaffected` is a null statement (LRM 10.5.2.1).
                StmtKind::SignalAssign { waveform, .. } if waveform.is_empty() => {}
                StmtKind::SignalAssign { target, .. } => {
                    let leaf = self.leaf(s, faults);
                    let delay = leaf.as_ref().and_then(|l| l.delay);
                    let value = leaf.map(|l| l.value);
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
                    let mut conditions = Vec::new();
                    let mut bodies: Vec<&[StmtId]> = Vec::new();
                    let mut last = otherwise.as_slice();
                    for b in branches {
                        let c = self.evaluate(run, b.condition, faults);
                        match c.and_then(|c| self.decided(c)) {
                            Some(false) => {}
                            Some(true) => {
                                last = &b.body;
                                break;
                            }
                            None => {
                                conditions.push(c);
                                bodies.push(&b.body);
                            }
                        }
                    }
                    if conditions.is_empty() {
                        todo.push(Task::List(last.iter()));
                        continue;
                    }
                    bodies.push(last);
                    run.frames.push(Frame {
                        span: s.span,
                        conditions,
                        bodies,
                        serial: 0,
                        changed: Vec::new(),
                        left: Vec::new(),
                    });
                    todo.push(Task::Branch);
                }
                StmtKind::Case { .. } => later(faults, s.span, "a case statement in a process"),
                StmtKind::Loop { .. } => later(faults, s.span, "a loop"),
                StmtKind::Call(_) => later(faults, s.span, "a procedure call"),
                StmtKind::Wait { .. } => later(faults, s.span, "a wait statement"),
                StmtKind::Force { .. } | StmtKind::Release { .. } => {
                    faults.add(Reason::Force, s.span, FORCED);
                }
                StmtKind::Next { .. } | StmtKind::Exit { .. } | StmtKind::Return { .. } => {
                    later(faults, s.span, "a statement of this form");
                }
            }
        }
        true
    }

    /// The value of a condition, if it is known.
    fn decided(&self, c: ExprId) -> Option<bool> {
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
            frame.left.push(left);
        }
        if frame.left.len() < frame.bodies.len() {
            run.branches += 1;
            frame.serial = run.branches;
            run.frames.push(frame);
            return Some(true);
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
            let slot = self.join(run, i, &frame, &slots, faults);
            run.set(i, slot);
        }
        Some(false)
    }

    /// What the atom has after an if statement whose branches leave `slots`.
    fn join(
        &mut self,
        run: &mut Run<'a>,
        atom: usize,
        frame: &Frame<'a>,
        slots: &[Slot],
        faults: &mut Faults<'_>,
    ) -> Slot {
        let delay = slots.iter().find_map(|s| s.delay);
        if slots.iter().any(|s| s.delay.is_some() && s.delay != delay) {
            self.other_delay(run, atom, frame.span, faults);
        }
        let mut kept = None;
        let mut fault = false;
        for s in slots {
            match s.held {
                Held::Value(_) => {}
                Held::Before => kept = kept.or(Some(Held::InPart(frame.span))),
                Held::InPart(_) | Held::Apart(_) => kept = kept.or(Some(s.held)),
                Held::Fault => fault = true,
            }
        }
        let held = match kept {
            _ if fault => Held::Fault,
            Some(held) => held,
            None => {
                let kind = select(&frame.conditions, slots);
                kind.map_or(Held::Fault, |kind| {
                    let ty = self.types.of(run.atoms.list[atom].shape);
                    Held::Value(self.entry(&mut run.entries, ty, kind, frame.span))
                })
            }
        };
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

    fn other_delay(&self, run: &Run<'_>, atom: usize, span: SpanId, faults: &mut Faults<'_>) {
        let a = &run.atoms.list[atom];
        let message = format!(
            "{} is assigned with different delays",
            shown(self.unit, a.of, &a.part.part)
        );
        faults.add(Reason::Delay, span, message);
    }

    /// The value that the expression `e` has now; none with a fault.
    fn evaluate(
        &mut self,
        run: &mut Run<'a>,
        e: ExprId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        self.check(e, None, faults);
        let mut todo = std::mem::take(&mut run.todo);
        todo.push(Eval::Enter(e, true));
        let mut below = std::mem::take(&mut run.below);
        while let Some(task) = todo.pop() {
            match task {
                Eval::Enter(e, outermost) => {
                    if run.values.has(e) {
                        continue;
                    }
                    below.clear();
                    if outermost && self.links(e, &mut below) {
                        todo.push(Eval::Read(e));
                        todo.extend(below.iter().rev().map(|b| Eval::Enter(*b, true)));
                        continue;
                    }
                    let kind = &self.unit.exprs[e.index()].kind;
                    // These have a fault, and the prefix of an attribute is
                    // not read.
                    if let design::ExprKind::Attribute { .. }
                    | design::ExprKind::Dereference(_)
                    | design::ExprKind::Allocate(_)
                    | design::ExprKind::Unknown(_) = kind
                    {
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
                        self.build_value(run, e, &below);
                        continue;
                    }
                    todo.push(Eval::Build(e));
                    let list = below.iter().enumerate().rev();
                    todo.extend(list.map(|(i, b)| Eval::Enter(*b, !(prefix && i == 0))));
                }
                Eval::Build(e) => {
                    below.clear();
                    operands(&self.unit.exprs[e.index()].kind, &mut below);
                    self.build_value(run, e, &below);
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

    /// Give `e` its value, once its operands `below` have theirs.
    fn build_value(&mut self, run: &mut Run<'a>, e: ExprId, below: &[ExprId]) {
        let x = &self.unit.exprs[e.index()];
        let known = below.iter().all(|b| run.value(*b).is_some());
        let value = match x.ty {
            Known::Known(ty) if known => {
                let kind = super::renamed(&x.kind, &|x| run.value(x).unwrap_or(x));
                let kind = ExprKind::Design(kind);
                Some(self.entry(&mut run.entries, ty, kind, x.span))
            }
            _ => None,
        };
        run.put(e, value);
    }

    /// Whether `e` is the name of a variable of a process or of a part of it.
    /// Its indexes are added to `indexes`. A conversion around a name is none:
    /// it can lead to another type.
    fn links(&self, mut e: ExprId, indexes: &mut Vec<ExprId>) -> bool {
        let exprs = &self.unit.exprs;
        if let design::ExprKind::Convert(_) = exprs[e.index()].kind {
            return false;
        }
        loop {
            let before = indexes.len();
            e = match &exprs[e.index()].kind {
                design::ExprKind::Object(o) => {
                    let o = &self.unit.objects[o.index()];
                    if o.kind != (ObjectKind::Variable { shared: false }) {
                        indexes.clear();
                        return false;
                    }
                    return true;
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
            design: &self.unit.exprs,
            values: &run.values,
            words: &self.out.exprs,
        };
        let mut n = name_in(self.unit, &self.types, &now, e)?;
        let x = &self.unit.exprs[e.index()];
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
            let kind = super::renamed(&l.kind, &|x| match x == *prefix {
                true => value,
                false => run.value(x).unwrap_or(x),
            });
            let ty = *l.ty.known()?;
            value = self.entry(&mut run.entries, ty, ExprKind::Design(kind), l.span);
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
    fn fetch(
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
        let mut pieces = Vec::with_capacity(atoms.len());
        let mut kept = atoms.is_empty();
        let mut apart = false;
        for i in atoms {
            let x = match run.slots[i].held {
                Held::Value(x) => x,
                Held::Fault => return None,
                Held::Before | Held::InPart(_) | Held::Apart(_) => {
                    kept = true;
                    apart = matches!(run.slots[i].held, Held::Apart(_));
                    break;
                }
            };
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
        let value = match kept {
            true => Err(Missing::Element),
            false => joined(&mut self.types, shape, pieces, |types, of, parts| {
                let list = parts.into_iter().map(|(s, value)| Association {
                    choices: vec![choice(&s)],
                    value,
                });
                let kind = design::ExprKind::Aggregate(list.collect());
                insert(exprs, entries, types.of(of), ExprKind::Design(kind), span)
            }),
        };
        match value {
            Ok(x) => return Some(x),
            Err(Missing::Element) if apart => {
                let message = in_parts(&shown(self.unit, of, &p.part));
                faults.add(Reason::Unknown, span, message);
            }
            Err(Missing::Element) => {
                let message = format!(
                    "{} can be read before it is assigned, so that it has a value from an earlier \
                 run, which is not lowered by this version of the stage",
                    shown(self.unit, of, &p.part)
                );
                faults.add(Reason::Unknown, span, message);
            }
            Err(Missing::Dimensions) => {
                let what = "a read of an array of several dimensions that is assigned in parts";
                later(faults, span, what);
            }
        }
        None
    }

    fn or_fault<T>(&self, r: Result<T, Fault>, faults: &mut Faults<'_>) -> Option<T> {
        r.map_err(|f| faults.put(f.reason, f.span, f.unknown, || f.message))
            .ok()
    }

    /// The part of the value `x` that `way` leads to, as one of the subtype
    /// `to`.
    fn taken(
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
    fn fitted(&mut self, entries: &mut Entries, x: ExprId, to: TypeId, span: SpanId) -> ExprId {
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
        let data = value.and_then(|v| self.evaluate(run, v, faults));
        let x = &self.unit.exprs[target.index()];
        // The indexes of the target are read.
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
            design: &self.unit.exprs,
            values: &run.values,
            words: &self.out.exprs,
        };
        let pieces = self.pieces(target, &now, faults);
        for p in &pieces {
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
        let data = data.zip(ty).map(|(x, t)| {
            let at = self.out.exprs[x.index()].span;
            self.fitted(&mut run.entries, x, t, at)
        });
        let origin = match is_signal {
            true => run.origin(Origin::At(span)),
            false => None,
        };
        let new = New {
            data,
            delay,
            origin,
            span: x.span,
        };
        pieces.iter().all(|p| self.write(run, p, &new, faults))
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
            None | Some(End::Dynamic) => {}
            Some(End::Outside) => {
                let message = "the target has an index outside the index range, which is an error \
                               when the assignment is executed (LRM 8.4)";
                faults.add(Reason::Unknown, span, message);
            }
            Some(End::Unclear) => later(faults, span, "a target of this form"),
            Some(End::Unknown(u)) => faults.unknown(u, span),
        }
        let kind = match n.of {
            Driven::Object(o) => &self.unit.objects[o.index()].kind,
            Driven::Global(g) => &self.unit.globals[g.index()].kind,
            Driven::State(_) => return,
        };
        match kind {
            ObjectKind::Variable { shared: false } => {}
            ObjectKind::Variable { shared: true } => {
                faults.add(Reason::SideEffect, span, "a shared variable is assigned");
            }
            _ => later(faults, span, "a target that is no variable of the process"),
        }
    }

    /// Give the part of a target that `p` stands for its part of a value.
    fn write(&mut self, run: &mut Run<'a>, p: &Piece, new: &New, faults: &mut Faults<'_>) -> bool {
        let n = &p.name;
        if n.is_null() {
            return true;
        }
        let part = Part::of(n);
        let atoms = run.atoms.over(n.of, &part);
        if !self.step(run, atoms.len().saturating_sub(1), new.span, faults) {
            return false;
        }
        // The names of the element that an index selects as the design runs.
        let rest = match n.end {
            None => Some(Vec::new()),
            Some(End::Dynamic) => self.steps(run, n, new.span, faults),
            Some(_) => None,
        };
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
            let held = match (new.data, &rest, old.held) {
                (Some(x), Some(rest), base) => {
                    // The elements that the atom and the target have in common.
                    let common = match all {
                        true => Cow::Borrowed(&atom.part),
                        false => Cow::Owned(atom.part.common(&part)),
                    };
                    let inner = part.way(&common);
                    let into = atom.part.way(&common);
                    let mut shape = atom.shape;
                    let whole = self.types.of(shape);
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
                        self.or_fault(v, faults).map_or(Held::Fault, Held::Value)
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
                        let v = self.taken(entries, x, way, to, at);
                        match self.or_fault(v, faults) {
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
                        match base {
                            Held::Before if rest.is_empty() => Held::Apart(new.span),
                            Held::Before => Held::InPart(new.span),
                            b => b,
                        }
                    }
                }
                _ => Held::Fault,
            };
            let origin = match all {
                true => new.origin,
                false => run.joined([old.origin, new.origin]),
            };
            let slot = Slot {
                held,
                delay: old.delay.or(new.delay),
                origin,
            };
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

    /// The items for the signals the process drives, if it has no fault. Their
    /// expressions are still among those from `first` on that no item uses.
    fn results(
        &mut self,
        run: &mut Run<'a>,
        id: ProcessId,
        first: usize,
        faults: &mut Faults<'_>,
    ) -> Vec<Item> {
        let mut items = Vec::new();
        for (atom, slot) in run.atoms.list.iter().zip(&run.slots) {
            if !self.is_signal(atom.of) {
                continue;
            }
            let data = match slot.held {
                Held::Value(x) => x,
                Held::Fault => continue,
                Held::Apart(at) => {
                    let message = in_parts(&shown(self.unit, atom.of, &atom.part.part));
                    faults.add(Reason::Unknown, at, message);
                    continue;
                }
                Held::Before | Held::InPart(_) => {
                    let span = match slot.held {
                        Held::InPart(at) => at,
                        _ => atom.span,
                    };
                    faults.put(Reason::Unknown, span, None, || {
                        format!(
                            "{} can keep its value, or a part of it, on a path of the process, \
                             which is not lowered by this version of the stage",
                            shown(self.unit, atom.of, &atom.part.part)
                        )
                    });
                    continue;
                }
            };
            items.push(Item {
                process: id,
                target: Target {
                    of: atom.of,
                    part: atom.part.part.clone(),
                },
                ty: self.types.of(atom.shape),
                kind: ItemKind::Assign { data },
                start: Start::Run,
                delay: slot.delay.flatten(),
                spans: self.places(&run.origins, slot.origin),
            });
        }
        if let Some(f) = self.numeric_entry(first) {
            self.or_fault::<()>(Err(f), faults);
        }
        if items.is_empty() {
            return items;
        }
        let parts = self.values(run, first);
        self.off_in_part(&items, &parts, first, faults);
        self.keeps(run, &items, &parts, first, faults);
        let reads = self.reads(&items, first);
        self.waits_for(&self.unit.processes[id.index()], reads, faults);
        items
    }

    /// The assignments below `origin`, in the order of the source.
    fn places(&self, origins: &[Origin], origin: Option<u32>) -> Vec<SpanId> {
        let mut out = Vec::new();
        let mut seen = FastSet::default();
        let mut todo: Vec<u32> = origin.into_iter().collect();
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
                        let inout = self.modes.get(o) == Some(&Mode::Inout);
                        let own = !inout && run.atoms.has(Driven::Object(*o));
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
                            true => Made {
                                off: other.off,
                                ..of
                            },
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

    /// Look for a driver that is `'Z'` on some paths or in some elements alone.
    fn off_in_part(&self, items: &[Item], parts: &[Made], first: usize, faults: &mut Faults<'_>) {
        let some = |x: ExprId| parts[x.index() - first].off.some;
        for i in items {
            let ItemKind::Assign { data } = i.kind else {
                continue;
            };
            let off = parts[data.index() - first].off;
            if !(off.some && off.other) {
                continue;
            }
            let mut at = data;
            while let Some(x) = self.sources(at).into_iter().find(|x| some(*x)) {
                at = x;
            }
            let span = self.out.exprs[at.index()].span;
            later(faults, span, "a driver that is 'Z' in part");
        }
    }

    /// Look for a path on which a driver gets what its own signal has, as
    /// [`Lower::kept`] does for a concurrent assignment.
    fn keeps(
        &self,
        run: &mut Run<'_>,
        items: &[Item],
        parts: &[Made],
        first: usize,
        faults: &mut Faults<'_>,
    ) {
        let atoms = std::mem::take(&mut run.atoms);
        let signals = atoms.list.iter().zip(&run.slots);
        let signals: Vec<&Atom> = signals
            .filter(|(a, s)| self.is_signal(a.of) && matches!(s.held, Held::Value(_)))
            .map(|(a, _)| a)
            .collect();
        for (i, atom) in items.iter().zip(signals) {
            let ItemKind::Assign { data } = i.kind else {
                continue;
            };
            let inout =
                matches!(atom.of, Driven::Object(o) if self.modes.get(&o) == Some(&Mode::Inout));
            if i.delay.is_some() || inout || !parts[data.index() - first].own {
                continue;
            }
            // The array that the target is a part of, and its first element.
            let target = match atom.part.part.split_last() {
                Some((Selector::Slice(_), of)) => (of, atom.part.start()),
                _ => (atom.part.part.as_slice(), 0),
            };
            let count = self.count(atom.shape);
            let mut seen = FastSet::default();
            let mut todo = vec![(data, Some(0), false)];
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
                            "{} can keep its value on a path of the process, which is not lowered \
                             by this version of the stage",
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
        }
        run.atoms = atoms;
    }

    /// The signals that the items read, in the order of the source.
    fn reads(&self, items: &[Item], first: usize) -> Vec<(Name, SpanId)> {
        let exprs = &*self.out.exprs;
        let mut seen = vec![[false; 2]; exprs.len() - first];
        let mut out = Vec::new();
        let mut below = Vec::new();
        items.iter().for_each(|i| i.operands(&mut below));
        let mut todo: Vec<(ExprId, bool)> = below.iter().map(|x| (*x, true)).collect();
        while let Some((x, outermost)) = todo.pop() {
            let seen = &mut seen[x.index() - first];
            if std::mem::replace(&mut seen[usize::from(outermost)], true) {
                continue;
            }
            let e = &exprs[x.index()];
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
            if let ItemKind::Assign { data } = &mut i.kind {
                *data = to(*data);
            }
        }
        items
    }
}

/// The choice among the values of `slots`, one for each condition and one for
/// the rest. None where a condition has a fault.
fn select(conditions: &[Option<ExprId>], slots: &[Slot]) -> Option<ExprKind> {
    let value = |s: &Slot| match s.held {
        Held::Value(x) => Some(x),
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

const FORCED: &str = "a signal is forced or released (LRM 10.5.2.1)";

/// What an assignment gives to its target.
struct New {
    /// The value as one of the subtype of the target; none with a fault.
    data: Option<ExprId>,
    delay: Option<Option<Delay>>,
    origin: Option<u32>,
    span: SpanId,
}

/// What the elements of an expression are.
#[derive(Clone, Copy)]
struct Made {
    off: Off,
    /// Whether some can be those of a signal that the process drives.
    own: bool,
    /// Whether it is the name of an object or of a part of it.
    is_name: bool,
}

/// Why the object or part `of` has no value after assignments to its parts.
fn in_parts(of: &str) -> String {
    format!(
        "{of} is assigned in parts and by an index that is not static, without an assignment to \
         the whole of it before these, which is not lowered by this version of the stage"
    )
}

/// The choice of an aggregate for an element or slice.
fn choice(s: &Selector) -> Choice {
    match s {
        Selector::Index(i) => Choice::Value(Value::Integer(i.first().copied().unwrap_or(0))),
        Selector::Slice(r) => Choice::Range(*r),
        Selector::Field(f) => Choice::Field(*f),
    }
}
