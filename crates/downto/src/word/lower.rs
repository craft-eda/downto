//! The words of a unit: the items of its processes, and the refusals of those
//! that have none.
//!
//! [`process`] lowers process statements, assertions and the concurrent signal
//! assignments that can keep the value of their target or have an edge. Any
//! other concurrent signal assignment is looked at first and lowered after.
//! [`Lower::plan`] executes its statement and finds the reasons against items
//! for it. Only where there is none are its expressions copied and its items
//! made, so nothing is left of a process that is refused.
mod aggregates;
mod calls;
mod cases;
mod edges;
mod flow;
mod impedance;
mod owners;
mod parts;
mod process;
mod ranges;
mod register;
mod settled;
mod signals;
mod slices;
mod stored;
mod switched;

use super::activity::{Observed, Reader, is_edge};
use super::expr::{operands, renamed};
use super::external::Externals;
use super::implicit::Own;
use super::model::{
    Alternative, Arm, Delay, Driven, Expr, ExprKind, Forced, Item, ItemId, ItemKind, Mechanism,
    Outcome, Part, Process, Reason, Refusal, RefusalId, Refused, Source, Start, Target, WordUnit,
};
use super::names::{
    Difference, End, Exprs, Name, Shape, Types, at, length, name, name_in, overlap, position, shown,
};
use super::resolution::Functions;
use super::sources::Drivers;
use crate::base::{FastHasher, FastMap, FastSet};
use crate::design::{
    self, BaseType, Body, Bounds, Call, Callee, Choice, DeclarationId, Design, DesignUnit,
    Elements, ExprId, GlobalId, IndexRange, Init, Known, Mode, ObjectId, ObjectKind, Operation,
    ParameterClass, ProcessId, ProcessOrigin, Range, RegionKind, Scope, Segment, Selector,
    Sensitivity, SpanId, StmtId, StmtKind, Type, TypeId, TypeKind, Unit, UnknownId, Value,
};
use owners::Owner;
use parts::{Assigned, Atoms, Part as Place, joined};
use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
use std::hash::{Hash as _, Hasher as _};

/// The most parts of one signal in an aggregate target that are compared one
/// by one with a name assigned to it. With more, any part counts as kept.
const PARTS: usize = 16;

/// A reason against items for a process.
struct Fault {
    reason: Reason,
    span: SpanId,
    message: String,
    unknown: Option<UnknownId>,
}

/// The first of the reasons found so far, in the order of WS-12.
struct Faults<'a> {
    of: &'a DesignUnit,
    first: Option<Fault>,
}

impl Faults<'_> {
    fn add(&mut self, reason: Reason, span: SpanId, message: impl Into<String>) {
        self.put(reason, span, None, || message.into());
    }

    /// Something the design does not know.
    fn unknown(&mut self, u: UnknownId, span: SpanId) {
        let unit = &*self.of.unit;
        self.put(Reason::Unknown, span, Some(u), || unknown_message(unit, u));
    }

    fn put(
        &mut self,
        reason: Reason,
        span: SpanId,
        unknown: Option<UnknownId>,
        message: impl FnOnce() -> String,
    ) {
        let key = |reason: Reason, span: SpanId| (reason, self.of.span(span));
        if let Some(f) = &self.first
            && key(f.reason, f.span) <= key(reason, span)
        {
            return;
        }
        self.first = Some(Fault {
            reason,
            span,
            message: message(),
            unknown,
        });
    }
}

/// What a subtype is made of, as far as it matters to an expression.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    /// Discrete types, and arrays and records of such.
    Discrete,
    /// With an access, file or protected type.
    Access,
    /// With a range that has a value only when the design runs.
    Dynamic,
    Unknown(UnknownId),
}

impl Class {
    fn rank(self) -> u32 {
        match self {
            Self::Discrete => 0,
            Self::Access => 2,
            Self::Dynamic => 3,
            Self::Unknown(_) => 4,
        }
    }
}

/// Whether each type is physical or floating-point or has an element that is.
fn numeric(types: &[Type]) -> Vec<bool> {
    let mut out: Vec<bool> = Vec::with_capacity(types.len());
    for t in types {
        let of = |t: TypeId| out.get(t.index()).copied().unwrap_or(false);
        let numeric = match &t.kind {
            TypeKind::Physical { .. } | TypeKind::Floating { .. } => true,
            TypeKind::Array { element, .. } => of(*element),
            TypeKind::Record { fields } => fields.iter().any(|f| of(f.ty)),
            _ => false,
        };
        out.push(numeric);
    }
    out
}

fn classes(types: &[Type]) -> Vec<Class> {
    let mut out: Vec<Class> = Vec::with_capacity(types.len());
    for t in types {
        let of = |t: TypeId| out.get(t.index()).copied().unwrap_or(Class::Dynamic);
        let class = match &t.kind {
            TypeKind::Enumeration { range, .. } | TypeKind::Integer { range } => match range {
                Bounds::Static(_) => Class::Discrete,
                Bounds::Dynamic(_) => Class::Dynamic,
            },
            TypeKind::Physical { .. } | TypeKind::Floating { .. } => Class::Discrete,
            TypeKind::Array { indexes, element } => {
                let ranges = indexes.iter().map(|i| match i.range {
                    IndexRange::Static(_) | IndexRange::Open => Class::Discrete,
                    IndexRange::Dynamic(_) => Class::Dynamic,
                    IndexRange::Unknown(u) => Class::Unknown(u),
                });
                ranges
                    .chain([of(*element)])
                    .max_by_key(|c| c.rank())
                    .unwrap_or(Class::Discrete)
            }
            TypeKind::Record { fields } => (fields.iter().map(|f| of(f.ty)))
                .max_by_key(|c| c.rank())
                .unwrap_or(Class::Discrete),
            TypeKind::Access { .. } | TypeKind::File { .. } | TypeKind::Protected => Class::Access,
        };
        out.push(class);
    }
    out
}

const NOT_STATIC: &str = "a physical or floating-point value is not static";

/// What an assignment that is executed does to the drivers of its target.
struct Leaf {
    span: SpanId,
    value: ExprId,
    /// None with a fault.
    delay: Option<Option<Delay>>,
}

/// The execution of a process whose one statement assigns each part of its
/// target once on every path.
struct Paths<'a> {
    form: Form<'a>,
    /// In the order of the source.
    leaves: Vec<Leaf>,
}

/// How the path through a statement is chosen. A path is the number of its
/// leaf.
enum Form<'a> {
    Simple,
    /// The conditions of all leaves but the last one.
    Select(Vec<ExprId>),
    Case {
        matching: bool,
        selector: ExprId,
        /// The choices of each leaf.
        choices: Vec<&'a [Choice]>,
    },
}

/// A signal of the target of an assignment, with its place in the value
/// assigned where the target is an aggregate.
struct Piece {
    name: Name,
    path: Vec<Selector>,
}

/// What a process that has items does.
struct Plan<'a> {
    paths: Paths<'a>,
    /// The subtype of the whole target.
    target: TypeId,
    pieces: Vec<Piece>,
}

/// A value assigned, or a part of one.
#[derive(Clone)]
enum Data<'a> {
    /// A constant, whose elements are at the index values of the shape: its
    /// own ranges do not count.
    Value(Cow<'a, Value>, Shape),
    Expr(ExprId, Shape),
}

/// Whether the elements of a value of a logic type are `'Z'`.
#[derive(Clone, Copy, Default)]
struct Off {
    some: bool,
    /// Whether one is another value, or not a literal.
    other: bool,
}

pub(super) struct Lower<'a> {
    design: &'a Design,
    externals: &'a Externals,
    /// The sources that the signals of the unit have by external names.
    incoming: Option<&'a FastMap<ObjectId, Remote>>,
    of: &'a DesignUnit,
    unit: &'a Unit,
    number: usize,
    /// How many objects the source gives the unit: those after them are
    /// anonymous signals, which nothing can name.
    named: u32,
    observed: &'a Observed,
    hidden: &'a Drivers<'a>,
    /// Why no statement of the unit has items, if that is so.
    without: Option<(Reason, &'static str)>,
    /// Whether an external name that is not known can be the source of any signal.
    external: bool,
    /// The sources of its signals, and its type BOOLEAN, once they are needed.
    owners: OnceCell<owners::Owners>,
    boolean: OnceCell<Option<TypeId>>,
    /// The number of scalar elements of each type, once it is needed.
    sizes: OnceCell<Vec<Option<i128>>>,
    max_steps: u64,
    types: Types<'a>,
    classes: Vec<Class>,
    numeric: Vec<bool>,
    /// The declaration of STD_ULOGIC, if the unit names it.
    logic: Option<DeclarationId>,
    /// Whether each expression has an edge in it; empty where none has.
    edges: Vec<bool>,
    /// The same with an attribute of an index range, or an index where a
    /// subtype leaves it open.
    measures: Vec<bool>,
    /// Whether each type of the design leaves an index range open.
    open: Vec<bool>,
    /// Whether the unit has a loop.
    loops: bool,
    /// The mode of each port.
    modes: FastMap<ObjectId, Mode>,
    /// The implicit signals GUARD with their conditions.
    guards: FastMap<ObjectId, ExprId>,
    /// The constants looked at for `'Z'`.
    off: FastMap<Driven, Off>,
    calls: calls::Calls,
    /// What the objects of the calls that are executed stand for.
    bound: calls::Bound,
    /// The subprograms that each process declares, at any depth.
    declared: FastMap<ProcessId, Vec<u32>>,
    spare: process::Spare,
    out: WordUnit,
}

/// When a process with one place to wait runs its other statements.
#[derive(Clone, Copy, PartialEq, Eq)]
enum When {
    /// At the start, and then for each event on a signal it waits for.
    Each,
    /// For each event after which the condition holds.
    First,
    /// So too, and at the start without the condition.
    Last,
}

/// How a process waits.
struct Waits<'a> {
    /// The names of the signals, with those that the text leaves out.
    on: Cow<'a, [ExprId]>,
    condition: Option<ExprId>,
    when: When,
    /// The other statements.
    body: &'a [StmtId],
    /// The place of the wait statement, or of the process without one.
    span: SpanId,
}

/// The names `on` of a sensitivity set and those that the process waits for
/// besides.
fn all<'a>(on: &'a [ExprId], also: &[ExprId]) -> Cow<'a, [ExprId]> {
    match also {
        [] => Cow::Borrowed(on),
        also => Cow::Owned([on, also].concat()),
    }
}

/// The expressions of one process.
#[derive(Default)]
struct Entries {
    /// By the hash of the subtype and form. One whose hash another entry has
    /// stands at the next number that is free.
    known: FastMap<u64, ExprId>,
    /// By expression of the design.
    copied: FastMap<ExprId, ExprId>,
    /// The index ranges that have been looked for.
    extents: RefCell<ranges::Extents>,
    /// The innermost call that is executed.
    call: Option<SpanId>,
}

impl Entries {
    /// Leave no expression, and the memory of a small process for the next.
    fn clear(&mut self) {
        // To clear a table takes as long as it is large.
        if self.known.capacity() > 256 {
            self.known = FastMap::default();
        }
        if self.copied.capacity() > 256 {
            self.copied = FastMap::default();
        }
        self.extents.get_mut().clear();
        self.known.clear();
        self.copied.clear();
        self.call = None;
    }
}

/// The words of the unit `number` of a design, of which the source gives `own`.
/// The second result is how many of the types are those of its processes: the
/// ones after them are of the assignments to anonymous signals.
pub(super) fn unit(
    of: &Of<'_>,
    number: usize,
    incoming: &Incoming,
    functions: &Functions<'_>,
    without: Option<(Reason, &'static str)>,
) -> (WordUnit, usize) {
    let own = of.own[number];
    let mut lower = Lower::new(of, number, without);
    lower.external |= incoming.any;
    lower.incoming = incoming.units.get(&number);
    let (processes, all) = (own.processes as u32, lower.unit.processes.len() as u32);
    (0..processes).for_each(|i| lower.process(ProcessId(i)));
    let types = lower.types.added.len();
    lower.types.show();
    (processes..all).for_each(|i| lower.process(ProcessId(i)));
    match without {
        // The run has an error.
        Some((Reason::Unknown, _)) => lower.out.pending.push(Part::Signals),
        _ => lower.signals(functions),
    }
    lower.out.types = lower.types.added;
    (lower.out, types)
}

/// What the lowering of every unit of a design goes by.
pub(super) struct Of<'a> {
    pub design: &'a Design,
    pub own: &'a [Own],
    pub externals: &'a Externals,
    pub observed: &'a Observed,
    pub hidden: &'a Drivers<'a>,
    pub max_steps: u64,
}

/// The sources that a signal has by external names (LRM 8.7).
#[derive(Default)]
struct Remote {
    /// One for each instance with such a name.
    sources: Vec<Source>,
    forced: Forced,
    /// Whether a target that is not known can be one.
    is_open: bool,
}

/// The same of every signal of a design, by unit.
#[derive(Default)]
pub(super) struct Incoming {
    units: FastMap<usize, FastMap<ObjectId, Remote>>,
    /// Whether any signal can have one.
    any: bool,
}

/// Look for the sources that external names are. The statements of the units
/// that are `without` have none.
pub(super) fn incoming(of: &Of<'_>, without: &[Option<(Reason, &'static str)>]) -> Incoming {
    let mut out = Incoming::default();
    // By unit, the signals that it drives by such a name.
    let mut drives: Vec<(usize, GlobalId, Remote)> = Vec::new();
    let mut wanted = vec![false; of.design.units.len()];
    for (i, without) in without.iter().enumerate() {
        let has_names = of.externals.of_unit(i).next().is_some();
        if without.is_some() || !(has_names || of.observed.named) {
            continue;
        }
        let lower = Lower::new(of, i, None);
        // What the process does not call can have a name that is not shown.
        let processes = (0..).map(ProcessId).zip(&lower.unit.processes);
        out.any |= of.observed.named
            && processes
                .filter(|(_, p)| p.origin == ProcessOrigin::Process)
                .any(|(id, _)| lower.is_hidden(id));
        if !has_names {
            continue;
        }
        let owners = lower.find_owners();
        for (g, _) in of.externals.of_unit(i) {
            let mut remote = Remote {
                is_open: !owners.blind.is_empty(),
                ..Remote::default()
            };
            let mut is_source = false;
            for e in owners.list.get(&Driven::Global(g)).into_iter().flatten() {
                match e.owner {
                    Owner::Force { effective: true } => remote.forced.effective = true,
                    Owner::Force { effective: false } => remote.forced.driving = true,
                    _ => is_source = true,
                }
            }
            wanted[i] |= is_source;
            if is_source || remote.is_open || remote.forced != Forced::default() {
                // Its sources have a place once the instances are known.
                remote.sources.extend(is_source.then_some(Source::Unknown));
                drives.push((i, g, remote));
            }
        }
    }
    if drives.is_empty() {
        return out;
    }
    let instances = of.externals.instances(of.design, &wanted);
    for (i, g, remote) in drives {
        let Some(at) = of.externals.get(i, g) else {
            continue;
        };
        let to = out.units.entry(at.unit).or_default();
        let to = to.entry(at.object).or_default();
        to.is_open |= remote.is_open;
        to.forced.driving |= remote.forced.driving;
        to.forced.effective |= remote.forced.effective;
        if !remote.sources.is_empty() {
            let by = instances.get(&i).into_iter().flatten();
            to.sources.extend(by.map(|by| Source::External {
                instance: at.instance.clone(),
                by: by.clone(),
            }));
        }
    }
    out
}

impl<'a> Lower<'a> {
    fn new(of: &Of<'a>, number: usize, without: Option<(Reason, &'static str)>) -> Self {
        let Of {
            design,
            own,
            externals,
            observed,
            hidden,
            max_steps,
        } = *of;
        let own = own[number];
        let of = &design.units[number];
        let unit = &*of.unit;
        let mut modes = FastMap::default();
        let mut guards = FastMap::default();
        modes.extend(unit.ports.iter().map(|p| (p.object, p.mode)));
        for r in &unit.regions {
            if let RegionKind::Block { guard, ports, .. } = &r.kind {
                modes.extend(ports.iter().map(|p| (p.object, p.mode)));
                guards.extend(guard.map(|g| (g.signal, g.condition)));
            }
        }
        Self {
            design,
            externals,
            incoming: None,
            of,
            unit,
            number,
            named: own.objects as u32,
            observed,
            hidden,
            without,
            external: observed.external,
            owners: OnceCell::new(),
            boolean: OnceCell::new(),
            sizes: OnceCell::new(),
            max_steps,
            types: Types::new(&unit.types, own.types),
            classes: classes(&unit.types),
            numeric: numeric(&unit.types),
            logic: logic(unit),
            edges: edges::with_edges(unit, &guards),
            measures: ranges::with_measures(unit),
            open: ranges::open(&unit.types),
            loops: (unit.stmts.iter()).any(|s| matches!(s.kind, StmtKind::Loop { .. })),
            modes,
            guards,
            off: FastMap::default(),
            calls: calls::Calls::new(unit),
            bound: calls::Bound::default(),
            declared: declared(unit),
            spare: process::Spare::default(),
            out: WordUnit::default(),
        }
    }
}

/// The steps of a value that parts of a target take, from the first to the one
/// after the last, by the array the parts are elements of and by how far they
/// are moved in it.
type Placed<'a> = FastMap<(Driven, &'a [Selector], i128), Vec<(i128, i128)>>;

/// The type of the logic package that has the value `'Z'` (LRM 16.7).
fn logic(unit: &Unit) -> Option<DeclarationId> {
    let is = |s: &Segment, n: &str| matches!(s, Segment::Name { name, .. } if name.as_str() == n);
    let at = unit.declarations.iter().position(|d| {
        d.library.as_str() == "ieee"
            && matches!(d.path.as_slice(), [p, t] if is(p, "std_logic_1164") && is(t, "std_ulogic"))
    })?;
    Some(DeclarationId(at as u32))
}

/// What stands for the value of a driver that is off while a process is
/// executed. No item has it, and nothing of the design has this number.
const OFF: design::ExprKind = design::ExprKind::Unknown(UnknownId(u32::MAX));

/// The position number of `'Z'` in it.
const HIGH_IMPEDANCE: i64 = 4;

/// The subprograms that each process declares: only these can assign to a
/// signal that is no parameter (LRM 10.5.2.2).
fn declared(unit: &Unit) -> FastMap<ProcessId, Vec<u32>> {
    let mut found: Vec<Option<Option<ProcessId>>> = vec![None; unit.subprograms.len()];
    let mut out: FastMap<ProcessId, Vec<u32>> = FastMap::default();
    for i in 0..unit.subprograms.len() {
        let mut way = Vec::new();
        let mut next = i;
        let process = loop {
            if let Some(p) = found[next] {
                break p;
            }
            way.push(next);
            match unit.subprograms[next].within {
                Some(Scope::Subprogram(s)) if way.len() <= unit.subprograms.len() => {
                    next = s.index();
                }
                Some(Scope::Process(p)) => break Some(p),
                _ => break None,
            }
        };
        way.iter().for_each(|w| found[*w] = Some(process));
        if let Some(p) = process {
            out.entry(p).or_default().push(i as u32);
        }
    }
    out
}

/// Whether two values are equal by the predefined equality (LRM 9.2.3), which
/// does not compare index ranges.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => a.elements == b.elements,
        _ => a == b,
    }
}

impl<'a> Lower<'a> {
    fn process(&mut self, id: ProcessId) {
        let p = &self.unit.processes[id.index()];
        let mut faults = Faults {
            of: self.of,
            first: None,
        };
        let (mut assertions, mut early) = (Vec::new(), Vec::new());
        let mut done = None;
        let plan = match self.without {
            Some((reason, why)) => {
                faults.add(reason, p.span, why);
                None
            }
            None if self.is_run(p) => {
                if p.origin == ProcessOrigin::Process && self.is_hidden(id) {
                    let what = "a process that declares a subprogram with an assignment to a \
                                signal or a call of a procedure and does not call it";
                    later(&mut faults, p.span, what);
                }
                if let Some(waits) = self.waits(p, &mut faults) {
                    done = self.run(id, &waits, &mut faults);
                }
                None
            }
            None => {
                let mut keeps = false;
                let plan = self.plan(p, &mut keeps, &mut faults);
                if keeps {
                    // It can be a latch or a three-state driver, whatever else was found.
                    faults.first = None;
                    let waits = self.waits(p, &mut faults);
                    done = waits.and_then(|w| self.run(id, &w, &mut faults));
                }
                plan.filter(|_| !keeps)
            }
        };
        let outcome = match (faults.first, plan) {
            (None, Some(plan)) => match self.items(id, &plan) {
                Ok(items) => Ok(items),
                Err(fault) => Err(fault),
            },
            (None, None) => Ok(done.map_or(Vec::new(), |done| {
                (assertions, early) = (done.assertions, done.early);
                self.number(done.items)
            })),
            (Some(fault), _) => Err(fault),
        };
        let outcome = match outcome {
            Ok(items) => Outcome::Items(items),
            Err(fault) => {
                let refusal = RefusalId(self.out.refusals.len() as u32);
                let drivers = match self.spare.driven.take() {
                    Some(list) => distinct(list),
                    None => self.drivers(id),
                };
                self.out.refusals.push(Refusal {
                    of: Refused::Process(id),
                    reason: fault.reason,
                    span: fault.span,
                    message: fault.message,
                    unknown: fault.unknown,
                    drivers,
                });
                Outcome::Refused(refusal)
            }
        };
        self.out.processes.push(Process {
            outcome,
            assertions,
            early,
        });
    }

    /// Whether the name `e` leads through an access value.
    fn is_designated(&self, mut e: ExprId) -> bool {
        loop {
            e = match &self.unit.exprs[e.index()].kind {
                design::ExprKind::Dereference(_) => return true,
                design::ExprKind::Index { prefix, .. }
                | design::ExprKind::Slice { prefix, .. }
                | design::ExprKind::Field { prefix, .. }
                | design::ExprKind::Convert(prefix) => *prefix,
                _ => return false,
            };
        }
    }

    /// Whether the process declares a subprogram that can drive a signal and
    /// that the design has not.
    fn is_hidden(&self, id: ProcessId) -> bool {
        let own = || {
            let own = self.declared.get(&id).into_iter().flatten();
            let own = own.map(|s| self.unit.subprograms[*s as usize].span);
            own.map(|s| self.of.span(s)).collect()
        };
        let span = self.unit.processes[id.index()].span;
        self.hidden.has(self.of.span(span), own)
    }

    /// Whether [`Lower::run`] looks at the process: it has statements of its
    /// own, is an assertion, or is a conditional or selected assignment with an
    /// edge or with a path that assigns nothing.
    fn is_run(&self, p: &design::Process) -> bool {
        let kind = |s: &StmtId| &self.unit.stmts[s.index()].kind;
        let origin = match p.origin {
            ProcessOrigin::Process | ProcessOrigin::Call => true,
            ProcessOrigin::Assignment if self.has_call(&p.body) => true,
            ProcessOrigin::Assertion => {
                p.sensitivity != Sensitivity::None
                    && !p
                        .body
                        .iter()
                        .any(|s| matches!(kind(s), StmtKind::Unknown(_)))
            }
            ProcessOrigin::Assignment => p.body.iter().any(|s| match kind(s) {
                StmtKind::If {
                    branches,
                    otherwise,
                } => {
                    branches.iter().any(|b| self.has_edge(b.condition))
                        || self.leaves_out(branches.iter().map(|b| &b.body).chain([otherwise]))
                }
                StmtKind::Case { alternatives, .. } => {
                    self.leaves_out(alternatives.iter().map(|a| &a.body))
                }
                _ => false,
            }),
            _ => false,
        };
        origin && !p.postponed
    }

    /// Whether one of the branches `bodies` of a concurrent assignment assigns
    /// nothing and another one does, or whether it is a guarded assignment with
    /// a branch that turns the driver off or has branches of its own.
    fn leaves_out<'s>(&self, bodies: impl Iterator<Item = &'s Vec<StmtId>>) -> bool {
        let (mut some, mut none) = (false, false);
        for b in bodies {
            match b.as_slice() {
                [] => none = true,
                [s] => match &self.unit.stmts[s.index()].kind {
                    StmtKind::SignalAssign { waveform, .. } => match waveform.first() {
                        None => none = true,
                        Some(e) if e.value.is_none() => return true,
                        Some(_) => some = true,
                    },
                    StmtKind::If { .. } | StmtKind::Case { .. } => return true,
                    _ => return false,
                },
                _ => return false,
            }
        }
        some && none
    }

    /// How the process waits, if it does in one place that is the first or
    /// last of its statements (LRM 10.2, 11.3, RTL 6.1.3.2).
    fn waits(&mut self, p: &'a design::Process, faults: &mut Faults<'_>) -> Option<Waits<'a>> {
        let on = match &p.sensitivity {
            Sensitivity::List(on) | Sensitivity::Inferred(on) => Some(all(on, &p.also)),
            // An assignment without a signal to read runs once (LRM 11.6, note 1).
            Sensitivity::None if p.origin == ProcessOrigin::Assignment => Some(Cow::default()),
            Sensitivity::None => None,
        };
        if let Some(on) = on {
            return Some(Waits {
                on,
                condition: None,
                when: When::Each,
                body: &p.body,
                span: p.span,
            });
        }
        let mut waits = Vec::new();
        let mut calls = false;
        let mut todo: Vec<StmtId> = p.body.iter().rev().copied().collect();
        while let Some(s) = todo.pop() {
            let stmt = &self.unit.stmts[s.index()];
            match &stmt.kind {
                StmtKind::Wait { .. } => waits.push(s),
                StmtKind::Call(_) => calls = true,
                // It can be one that waits.
                StmtKind::Unknown(u) => faults.unknown(*u, stmt.span),
                StmtKind::If {
                    branches,
                    otherwise,
                } => {
                    todo.extend(otherwise.iter().rev());
                    todo.extend(branches.iter().rev().flat_map(|b| b.body.iter().rev()));
                }
                StmtKind::Case { alternatives, .. } => {
                    todo.extend(alternatives.iter().rev().flat_map(|a| a.body.iter().rev()));
                }
                StmtKind::Loop { body, .. } => todo.extend(body.iter().rev()),
                _ => {}
            }
        }
        let within = match calls && waits.is_empty() {
            true => {
                let reached = self.reached(&p.body);
                self.waits_in(&reached)
            }
            false => None,
        };
        let mut refuse = |span: SpanId, message: &str| {
            faults.add(Reason::Wait, span, message);
            None
        };
        let [wait] = waits.as_slice() else {
            return match waits.get(1) {
                Some(second) => {
                    let span = self.unit.stmts[second.index()].span;
                    refuse(span, "the process waits in more than one place")
                }
                None if let Some(span) = within => refuse(span, process::WAITS),
                None => refuse(p.span, "the process does not wait"),
            };
        };
        let stmt = &self.unit.stmts[wait.index()];
        let StmtKind::Wait {
            on,
            also,
            until,
            timeout,
        } = &stmt.kind
        else {
            return None;
        };
        let on = all(on, also);
        if timeout.is_some() {
            return refuse(stmt.span, "the process waits for a time");
        }
        let (when, body) = match p.body.as_slice() {
            [first, body @ ..] if first == wait => (When::First, body),
            [body @ .., last] if last == wait => match until {
                None => (When::Each, body),
                Some(_) => (When::Last, body),
            },
            _ => return refuse(stmt.span, "the process waits between other statements"),
        };
        if on.is_empty() && (when != When::Each || until.is_some()) {
            return refuse(
                stmt.span,
                "the process waits for no signal, so it never goes on",
            );
        }
        for e in &*on {
            self.check_waited(*e, &on, faults);
        }
        Some(Waits {
            on,
            condition: *until,
            when,
            body,
            span: stmt.span,
        })
    }

    /// Look at the element `e` of the names `on` that a wait statement waits
    /// for. An attribute that is a signal is one (LRM 10.2): `c'stable` has an
    /// event with `c` and one after it, in a run in which no edge occurs. That
    /// adds nothing where `c` is waited for too.
    fn check_waited(&self, e: ExprId, on: &[ExprId], faults: &mut Faults<'_>) {
        let x = &self.unit.exprs[e.index()];
        let named = |e: ExprId| name(self.unit, &self.types, e).map(|n| (n.of, n.part));
        match &x.kind {
            design::ExprKind::Unknown(u) => faults.unknown(*u, x.span),
            design::ExprKind::Attribute {
                prefix,
                attribute,
                argument,
            } => {
                let with = named(*prefix);
                let is_edge = attribute.as_str() == "stable" && self.is_zero(*argument);
                if !(is_edge && with.is_some() && on.iter().any(|o| named(*o) == with)) {
                    let message = format!("the process waits for the attribute {attribute}");
                    faults.add(Reason::Attribute, x.span, message);
                }
            }
            _ if named(e).is_none() => later(faults, x.span, "a wait for this expression"),
            _ => {}
        }
    }

    /// Whether the argument of an attribute is absent or zero.
    fn is_zero(&self, argument: Option<ExprId>) -> bool {
        argument.is_none_or(|a| {
            matches!(
                self.unit.exprs[a.index()].kind,
                design::ExprKind::Value(Value::Integer(0))
            )
        })
    }

    /// Add items to those of the unit.
    fn number(&mut self, items: Vec<Item>) -> Vec<ItemId> {
        let first = self.out.items.len() as u32;
        self.out.items.extend(items);
        (first..self.out.items.len() as u32).map(ItemId).collect()
    }

    /// Execute the process, if it is of a form that has items. None where it
    /// drives nothing, or where there is a fault. `keeps` tells that the
    /// assignment can give its target what it has, or is `'Z'` in part.
    fn plan(
        &mut self,
        p: &'a design::Process,
        keeps: &mut bool,
        faults: &mut Faults<'_>,
    ) -> Option<Plan<'a>> {
        if p.postponed {
            let message = "the process is postponed, and runs in the last delta cycle of a time \
                           alone (LRM 11.3, 14.7.5.3)";
            faults.add(Reason::Postponed, p.span, message);
        }
        let kind = match p.origin {
            ProcessOrigin::Assignment => None,
            ProcessOrigin::Process => Some("a process"),
            ProcessOrigin::Call => Some("a concurrent procedure call"),
            ProcessOrigin::Assertion => Some("a concurrent assertion"),
            ProcessOrigin::Psl => Some("a PSL directive"),
        };
        let [s] = p.body.as_slice() else {
            if !p.postponed {
                later(faults, p.span, kind.unwrap_or("a process of this form"));
            }
            return None;
        };
        let stmt = &self.unit.stmts[s.index()];
        if let (StmtKind::Unknown(u), true) = (&stmt.kind, p.origin != ProcessOrigin::Process) {
            faults.unknown(*u, stmt.span);
            return None;
        }
        if let Some(kind) = kind {
            if !p.postponed {
                later(faults, p.span, kind);
            }
            return None;
        }
        let Some(target) = self.assignments(*s, faults) else {
            // Without an assignment there is no driver (LRM 11.6, note 2),
            // and nothing to do.
            return None;
        };
        let pieces = self.pieces(target, &*self.unit.exprs, faults);
        let paths = self.paths(stmt, pieces.len() as u64, faults);
        let mut reads = Vec::new();
        match &paths.form {
            Form::Simple => {}
            Form::Select(conditions) => {
                conditions
                    .iter()
                    .for_each(|c| self.check(*c, Some(&mut reads), Alone::Nothing, faults));
            }
            Form::Case { selector, .. } => {
                self.check(*selector, Some(&mut reads), Alone::Nothing, faults)
            }
        }
        for l in &paths.leaves {
            self.check(l.value, Some(&mut reads), Alone::Nothing, faults);
        }
        self.numeric(&paths, faults);
        *keeps = !p.postponed
            && (self.is_off_in_part(&paths) || self.kept(target, &pieces, &paths).is_some());
        if let Sensitivity::List(on) | Sensitivity::Inferred(on) = &p.sensitivity {
            self.waits_for(&all(on, &p.also), reads, faults);
        }
        let x = &self.unit.exprs[target.index()];
        for p in &pieces {
            self.driven(&p.name, x.span, false, faults);
        }
        if let Some(of) = twice(&pieces) {
            let message = format!(
                "the target names an element of {} twice, which is an error (LRM 10.5.2.1)",
                shown(self.unit, of, &[])
            );
            faults.add(Reason::Unknown, x.span, message);
        }
        let target = match x.ty {
            Known::Known(t) => t,
            Known::Unknown(u) => {
                faults.unknown(u, x.span);
                return None;
            }
        };
        match self.classes[target.index()] {
            Class::Discrete | Class::Access => {}
            Class::Dynamic => later(faults, x.span, "a subtype with a range that is not static"),
            Class::Unknown(u) => faults.unknown(u, x.span),
        }
        Some(Plan {
            paths,
            target,
            pieces,
        })
    }

    /// The target of the assignments of the statement `s` of a concurrent
    /// signal assignment, which they share; none where all of them are
    /// `unaffected`.
    fn assignments(&self, s: StmtId, faults: &mut Faults<'_>) -> Option<ExprId> {
        let mut todo = vec![s];
        while let Some(s) = todo.pop() {
            let stmt = &self.unit.stmts[s.index()];
            match &stmt.kind {
                StmtKind::Unknown(u) => faults.unknown(*u, stmt.span),
                StmtKind::SignalAssign {
                    target, waveform, ..
                } if !waveform.is_empty() => return Some(*target),
                StmtKind::If {
                    branches,
                    otherwise,
                } => {
                    todo.extend(otherwise);
                    todo.extend(branches.iter().flat_map(|b| &b.body));
                }
                StmtKind::Case { alternatives, .. } => {
                    todo.extend(alternatives.iter().flat_map(|a| &a.body));
                }
                _ => {}
            }
        }
        None
    }

    /// Execute the statement of a concurrent signal assignment whose target
    /// has `parts` parts. A condition or selector with a value decides now
    /// (LRM 10.8, 10.9).
    fn paths(&self, stmt: &'a design::Stmt, parts: u64, faults: &mut Faults<'_>) -> Paths<'a> {
        // A constant of a composite type is named, not replaced.
        let constant = |kind: &ObjectKind, init: &'a Option<Init>| match (kind, init) {
            (ObjectKind::Constant, Some(Init::Value(Known::Known(v)))) => Some(v),
            _ => None,
        };
        let value = |e: ExprId| match &self.unit.exprs[e.index()].kind {
            design::ExprKind::Value(v) => Some(v),
            design::ExprKind::Object(o) => {
                let o = &self.unit.objects[o.index()];
                constant(&o.kind, &o.init)
            }
            design::ExprKind::Global(g) => {
                let g = &self.unit.globals[g.index()];
                constant(&g.kind, &g.init)
            }
            _ => None,
        };
        let mut lists: Vec<&'a [StmtId]> = Vec::new();
        let form = match &stmt.kind {
            StmtKind::If {
                branches,
                otherwise,
            } => {
                let mut conditions = Vec::new();
                let mut last = otherwise.as_slice();
                for b in branches {
                    match value(b.condition) {
                        Some(Value::Integer(0)) => {}
                        Some(_) => {
                            last = &b.body;
                            break;
                        }
                        None => {
                            conditions.push(b.condition);
                            lists.push(&b.body);
                        }
                    }
                }
                lists.push(last);
                match conditions.is_empty() {
                    true => Form::Simple,
                    false => Form::Select(conditions),
                }
            }
            StmtKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                let chosen = value(*selector).filter(|_| !matching).and_then(|v| {
                    let is = |c: &Choice| match (c, v) {
                        (Choice::Others, _) => true,
                        (Choice::Value(c), v) => same(c, v),
                        (Choice::Range(r), Value::Integer(i)) => {
                            (r.left.min(r.right)..=r.left.max(r.right)).contains(i) && length(r) > 0
                        }
                        _ => false,
                    };
                    alternatives.iter().find(|a| a.choices.iter().any(is))
                });
                match chosen {
                    Some(a) => {
                        lists.push(&a.body);
                        Form::Simple
                    }
                    None => {
                        lists.extend(alternatives.iter().map(|a| a.body.as_slice()));
                        Form::Case {
                            matching: *matching,
                            selector: *selector,
                            choices: alternatives.iter().map(|a| a.choices.as_slice()).collect(),
                        }
                    }
                }
            }
            _ => Form::Simple,
        };
        let one: Vec<&design::Stmt> = match &stmt.kind {
            StmtKind::If { .. } | StmtKind::Case { .. } => {
                let mut out = Vec::with_capacity(lists.len());
                for l in lists {
                    let [s] = l else {
                        let message = "the target keeps its value where no condition of the \
                                       assignment holds, which this version of the stage does \
                                       not lower";
                        faults.add(Reason::Unknown, stmt.span, message);
                        continue;
                    };
                    out.push(&self.unit.stmts[s.index()]);
                }
                out
            }
            _ => vec![stmt],
        };
        let joined = if one.len() > 1 { parts } else { 0 };
        let mut steps = 0u64;
        let mut leaves = Vec::with_capacity(one.len());
        for (i, s) in one.into_iter().enumerate() {
            // Each choice stands in the value of each part.
            let choices = match &form {
                Form::Case { choices, .. } => choices.get(i).map_or(1, |c| c.len() as u64),
                _ => 1,
            };
            steps = steps.saturating_add(1 + joined.saturating_mul(choices));
            if steps > self.max_steps {
                let message = format!(
                    "the assignment takes more than {} steps to execute",
                    self.max_steps
                );
                faults.add(Reason::Limit, s.span, message);
                break;
            }
            leaves.extend(self.leaf(s, faults));
        }
        if let Some(l) = leaves.iter().find(|l| l.delay != leaves[0].delay)
            && leaves.iter().all(|l| l.delay.is_some())
        {
            let message = "the paths of the assignment have different delays";
            faults.add(
                Reason::Delay,
                self.unit.exprs[l.value.index()].span,
                message,
            );
        }
        Paths { form, leaves }
    }

    /// What the assignment `s` does; none where it assigns no value.
    fn leaf(&self, s: &design::Stmt, faults: &mut Faults<'_>) -> Option<Leaf> {
        let (value, delay) = self.waveform(s, faults)?;
        // Of the statements that turn a driver off, only one of a postponed
        // assignment is not executed.
        let value = value?;
        Some(Leaf {
            span: s.span,
            value,
            delay,
        })
    }

    /// The value of the first element of the waveform of `s`, none for a null
    /// one, and its delay, none with a fault.
    fn waveform(
        &self,
        s: &design::Stmt,
        faults: &mut Faults<'_>,
    ) -> Option<(Option<ExprId>, Option<Option<Delay>>)> {
        let (mechanism, waveform) = match &s.kind {
            StmtKind::SignalAssign {
                delay, waveform, ..
            } => (delay, waveform),
            StmtKind::Unknown(u) => {
                faults.unknown(*u, s.span);
                return None;
            }
            // The statement of a guarded assignment that is postponed is in an if
            // statement on the signal GUARD.
            _ => return None,
        };
        let place = |e: ExprId| self.unit.exprs[e.index()].span;
        let [element, more @ ..] = waveform.as_slice() else {
            let message = "the target keeps its value where the waveform is unaffected, which \
                           this version of the stage does not lower";
            faults.add(Reason::Unknown, s.span, message);
            return None;
        };
        if let Some(second) = more.first() {
            let span = second.value.map_or(s.span, place);
            let message = format!("the waveform has {} elements", waveform.len());
            faults.add(Reason::Delay, span, message);
        }
        for e in more {
            if let Some(v) = e.value {
                self.check(v, None, Alone::Nothing, faults);
                self.only_static(vec![v], faults);
            }
        }
        let time = |e: Option<ExprId>, what: &str, clause: &str, faults: &mut Faults<'_>| match e {
            None => Some(None),
            Some(e) => match &self.unit.exprs[e.index()].kind {
                design::ExprKind::Value(Value::Integer(t)) if *t >= 0 => Some(Some(*t)),
                design::ExprKind::Value(_) => {
                    let message = format!("{what} is negative, which is an error (LRM {clause})");
                    faults.add(Reason::Delay, place(e), message);
                    None
                }
                design::ExprKind::Unknown(u) => {
                    faults.unknown(*u, place(e));
                    None
                }
                _ => {
                    let message = format!("{what} is not static");
                    faults.add(Reason::Delay, place(e), message);
                    None
                }
            },
        };
        let after = time(element.after, "the delay", "10.5.2.2", faults);
        let reject = match mechanism {
            design::Delay::Inertial { reject } => {
                time(*reject, "the pulse rejection limit", "10.5.2.1", faults)
            }
            design::Delay::Transport => Some(None),
        };
        let delay = after.zip(reject).and_then(|(after, reject)| {
            let after = after.unwrap_or(0);
            let reject = reject.unwrap_or(after);
            if reject > after {
                let message = "the pulse rejection limit is greater than the delay, which is an \
                               error (LRM 10.5.2.1)";
                faults.add(Reason::Delay, s.span, message);
                return None;
            }
            let mechanism = match mechanism {
                design::Delay::Transport => Mechanism::Transport,
                design::Delay::Inertial { .. } => Mechanism::Inertial { reject },
            };
            Some((after > 0).then_some(Delay { after, mechanism }))
        });
        Some((element.value, delay))
    }

    /// The signals that the target `e` consists of (LRM 10.5.2.1), in the
    /// order of the source, each with its place in the value assigned. The names
    /// are those of `exprs`, expressions of the design.
    fn pieces(
        &self,
        e: ExprId,
        exprs: &(impl Exprs + ?Sized),
        faults: &mut Faults<'_>,
    ) -> Vec<Piece> {
        let mut out = Vec::new();
        let mut todo = vec![(e, Vec::new())];
        while let Some((e, path)) = todo.pop() {
            let x = &self.unit.exprs[e.index()];
            let design::ExprKind::Aggregate(list) = &x.kind else {
                match &x.kind {
                    design::ExprKind::Unknown(u) => faults.unknown(*u, x.span),
                    _ => match name_in(self.unit, &self.types, exprs, e) {
                        Some(name) => out.push(Piece { name, path }),
                        None if self.is_designated(e) => {
                            let message = "what an access value designates is assigned";
                            faults.add(Reason::SideEffect, x.span, message);
                        }
                        None => later(faults, x.span, "a target that is no name of an object"),
                    },
                }
                continue;
            };
            let parts = self.associations(x, list);
            let Some(parts) = parts else {
                match x.ty {
                    Known::Unknown(u) => faults.unknown(u, x.span),
                    Known::Known(_) => later(faults, x.span, "an aggregate target of this form"),
                }
                continue;
            };
            for (e, s) in parts.into_iter().rev() {
                let mut path = path.clone();
                path.push(s);
                todo.push((e, path));
            }
        }
        out
    }

    /// The part of the value of an aggregate that each of its associations
    /// `list` stands for (LRM 9.3.3.2, 9.3.3.3). None where one has several
    /// choices or an index range is not known.
    fn associations(
        &self,
        x: &design::Expr,
        list: &[design::Association],
    ) -> Option<Vec<(ExprId, Selector)>> {
        let ty = *x.ty.known()?;
        let base = self.types.get(ty).base;
        let range = match &self.types.get(ty).kind {
            TypeKind::Record { .. } => None,
            _ => Some(self.types.range(ty.into())?),
        };
        let mut steps = 0i128;
        let mut out = Vec::with_capacity(list.len());
        for (i, a) in list.iter().enumerate() {
            let choice = match a.choices.as_slice() {
                [] => None,
                [c] => Some(c),
                _ => return None,
            };
            let Some(range) = &range else {
                let field = match choice {
                    None => i as u32,
                    Some(Choice::Field(f)) => *f,
                    Some(_) => return None,
                };
                out.push((a.value, Selector::Field(field)));
                continue;
            };
            let part = *self.unit.exprs[a.value.index()].ty.known()?;
            // An association with a value of the type of the aggregate itself
            // stands for a slice.
            let part = (self.types.get(part).base == base).then_some(part);
            let selector = match (choice, part) {
                (None, None) => {
                    steps += 1;
                    Selector::Index(vec![at(range, steps - 1)?])
                }
                (None, Some(part)) => {
                    let n = length(&self.types.range(part.into())?);
                    let first = steps;
                    steps += n;
                    if n == 0 {
                        // No element of the value: nothing is assigned.
                        return None;
                    }
                    Selector::Slice(Range {
                        left: at(range, first)?,
                        direction: range.direction,
                        right: at(range, steps - 1)?,
                    })
                }
                (Some(Choice::Value(Value::Integer(i))), None) => Selector::Index(vec![*i]),
                (Some(Choice::Range(r)), Some(part))
                    if length(r) == length(&self.types.range(part.into())?) && length(r) > 0 =>
                {
                    Selector::Slice(*r)
                }
                _ => return None,
            };
            out.push((a.value, selector));
        }
        Some(out)
    }

    /// Look at the expression `e` for what keeps the process from having
    /// items, and add the signals it reads to `reads`, if there is one. What
    /// `alone` names is looked at elsewhere.
    fn check(
        &self,
        e: ExprId,
        mut reads: Option<&mut Vec<(Name, SpanId)>>,
        alone: Alone,
        faults: &mut Faults<'_>,
    ) {
        let edges = alone == Alone::Edges;
        // With each expression goes whether it can be the outermost of a name.
        let mut next = Some((e, true));
        let mut todo = Vec::new();
        let mut below = Vec::new();
        // The signals GUARD that are read, and how many of their conditions have
        // been begun. What these read is for GUARD to wait for.
        let (mut guards, mut begun): (Vec<ObjectId>, usize) = (Vec::new(), 0);
        loop {
            let Some((e, outermost)) = next.take().or_else(|| todo.pop()) else {
                let Some(g) = guards.get(begun) else { break };
                begun += 1;
                reads = None;
                next = Some((self.guards[g], true));
                continue;
            };
            let x = &self.unit.exprs[e.index()];
            self.check_type(x, faults);
            if outermost && let Some(n) = self.name(e) {
                self.check_object(n.of, x.span, faults);
                if !self.guards.is_empty()
                    && let Driven::Object(o) = n.of
                    && self.guards.contains_key(&o)
                    && !guards.contains(&o)
                {
                    guards.push(o);
                }
                todo.extend(n.dynamic.iter().map(|d| (*d, true)));
                if let Some(End::Unknown(u)) = n.end {
                    faults.unknown(u, x.span);
                }
                if let Some(reads) = &mut reads
                    && self.is_signal(n.of)
                {
                    reads.push((n, x.span));
                }
                continue;
            }
            below.clear();
            operands(&x.kind, &mut below);
            // What stands in a name that is of no object is none itself.
            let mut prefix = false;
            match &x.kind {
                design::ExprKind::Index { .. }
                | design::ExprKind::Slice { .. }
                | design::ExprKind::Field { .. }
                | design::ExprKind::Convert(_) => prefix = true,
                design::ExprKind::Unknown(u) => faults.unknown(*u, x.span),
                design::ExprKind::Dereference(_) | design::ExprKind::Allocate(_) => {
                    faults.add(Reason::SideEffect, x.span, "an access value is read");
                }
                design::ExprKind::Attribute {
                    attribute,
                    argument,
                    ..
                } => {
                    let zero = self.is_zero(*argument);
                    let edge = match attribute.as_str() {
                        "event" | "last_value" => true,
                        name => name == "stable" && zero,
                    };
                    let measured =
                        alone != Alone::Nothing && ranges::is_measure(attribute.as_str());
                    if !(edge && edges || measured) {
                        self.check_attribute(attribute.as_str(), zero, x.span, faults);
                    }
                    // The prefix is not read.
                    continue;
                }
                design::ExprKind::Call(c) => {
                    self.check_call(c, x.span, edges, faults);
                    if begun > 0 && matches!(c.callee, Callee::Subprogram(_)) {
                        later(
                            faults,
                            x.span,
                            "a call of a subprogram in a guard condition",
                        );
                    }
                    // The arguments of a call that is executed are looked at
                    // there.
                    if let Callee::Subprogram(_) = c.callee
                        && self.calls.has(e)
                    {
                        continue;
                    }
                }
                _ => {}
            }
            // The last operand is looked at first, so that the first one is
            // the first of several at one place.
            let list = below.iter().enumerate().rev();
            todo.extend(list.map(|(i, b)| (*b, !(prefix && i == 0))));
        }
    }

    /// Whether the expression is a value, a constant or a conversion of one: all
    /// that a physical or floating-point value can be (WS-3).
    fn is_fixed<'e>(
        &self,
        mut kind: &'e design::ExprKind,
        of: &dyn Fn(ExprId) -> Option<&'e design::ExprKind>,
    ) -> bool {
        loop {
            let declared = match kind {
                design::ExprKind::Value(_) => return true,
                design::ExprKind::Object(o) => &self.unit.objects[o.index()].kind,
                design::ExprKind::Global(g) => &self.unit.globals[g.index()].kind,
                design::ExprKind::Convert(x) => match of(*x) {
                    Some(k) => {
                        kind = k;
                        continue;
                    }
                    None => return false,
                },
                _ => return false,
            };
            return matches!(declared, ObjectKind::Constant);
        }
    }

    /// Look at what an assignment consists of for a physical or floating-point
    /// value that is not static (WS-3).
    fn numeric(&self, paths: &Paths<'_>, faults: &mut Faults<'_>) {
        let mut all: Vec<ExprId> = paths.leaves.iter().map(|l| l.value).collect();
        // Of several values, which one it is depends on a signal.
        if !matches!(paths.form, Form::Simple) {
            for x in all.iter().map(|v| &self.unit.exprs[v.index()]) {
                if x.ty.known().is_some_and(|t| self.is_numeric(*t)) {
                    faults.add(Reason::Type, x.span, NOT_STATIC);
                }
            }
        }
        match &paths.form {
            Form::Simple => {}
            Form::Select(conditions) => all.extend(conditions),
            Form::Case { selector, .. } => all.push(*selector),
        }
        self.only_static(all, faults);
    }

    /// The same for the expressions `todo` and all they consist of, also where
    /// a name goes through it.
    fn only_static(&self, mut todo: Vec<ExprId>, faults: &mut Faults<'_>) {
        let of = |x: ExprId| Some(&self.unit.exprs[x.index()].kind);
        while let Some(e) = todo.pop() {
            let x = &self.unit.exprs[e.index()];
            let numeric = x.ty.known().is_some_and(|t| self.is_numeric(*t));
            if numeric && !self.is_fixed(&x.kind, &of) {
                faults.add(Reason::Type, x.span, NOT_STATIC);
            }
            operands(&x.kind, &mut todo);
        }
    }

    /// The same for the entries of a process, from `first` on.
    fn numeric_entry(&self, first: usize) -> Option<Fault> {
        let exprs = &self.out.exprs;
        let of = |x: ExprId| match &exprs[x.index()].kind {
            ExprKind::Design(k) => Some(k),
            _ => None,
        };
        let entries = (first..exprs.len()).map(|i| ExprId(i as u32));
        let mut entries = entries.filter(|e| self.is_numeric(exprs[e.index()].ty));
        let found = entries.find(|e| !of(*e).is_some_and(|k| self.is_fixed(k, &of)))?;
        Some(Fault {
            reason: Reason::Type,
            span: exprs[found.index()].span,
            message: NOT_STATIC.to_owned(),
            unknown: None,
        })
    }

    fn is_numeric(&self, t: TypeId) -> bool {
        match self.numeric.get(t.index()) {
            Some(n) => *n,
            // One the stage adds is an array of a type of the design.
            None => match &self.types.get(t).kind {
                TypeKind::Array { element, .. } => self.is_numeric(*element),
                _ => false,
            },
        }
    }

    fn check_type(&self, x: &design::Expr, faults: &mut Faults<'_>) {
        let t = match x.ty {
            Known::Known(t) => t,
            Known::Unknown(u) => return faults.unknown(u, x.span),
        };
        match self.classes[t.index()] {
            Class::Discrete => {}
            Class::Access => {
                let message = "an access value, a file or a protected object is read";
                faults.add(Reason::SideEffect, x.span, message);
            }
            Class::Dynamic => later(faults, x.span, "a subtype with a range that is not static"),
            Class::Unknown(u) => faults.unknown(u, x.span),
        }
    }

    fn check_attribute(&self, name: &str, zero: bool, span: SpanId, faults: &mut Faults<'_>) {
        match name {
            "event" => faults.add(Reason::Clock, span, edges::MISUSED),
            "stable" if zero => faults.add(Reason::Clock, span, edges::MISUSED),
            "last_value" => {
                let message = "the attribute last_value reads an earlier value outside an edge";
                faults.add(Reason::Attribute, span, message);
            }
            "stable" | "active" | "quiet" | "transaction" | "last_active" | "last_event"
            | "delayed" | "driving" | "driving_value" => {
                let message =
                    format!("the attribute {name} reads the time, the activity or a driver");
                faults.add(Reason::Attribute, span, message);
            }
            _ => {
                let what = format!("the attribute {name} of an object without a static range");
                later(faults, span, &what);
            }
        }
    }

    fn check_call(&self, c: &Call, span: SpanId, edges: bool, faults: &mut Faults<'_>) {
        if c.object.is_some() {
            faults.add(Reason::SideEffect, span, "a protected object is read");
        }
        match &c.callee {
            Callee::Unknown(u) => faults.unknown(*u, span),
            Callee::Operation(Operation::Predefined(n)) if n.as_str() == "now" => {
                faults.add(Reason::Attribute, span, "the function now reads the time");
            }
            Callee::Operation(o) if is_edge(self.unit, o) => {
                if !edges {
                    faults.add(Reason::Clock, span, edges::MISUSED);
                }
            }
            Callee::Operation(_) => {}
            Callee::Subprogram(s) => match &self.unit.subprograms[s.index()].body {
                Body::Foreign(_) => {
                    let s = &self.unit.subprograms[s.index()];
                    let name = self.unit.expanded_name(s.declaration);
                    faults.add(Reason::Foreign, span, format!("{name} has no body in VHDL"));
                }
                Body::Unknown(u) => faults.unknown(*u, span),
                Body::Statements(_) => {}
            },
        }
    }

    /// Look at an object that is read.
    fn check_object(&self, of: Driven, span: SpanId, faults: &mut Faults<'_>) {
        let (kind, init) = match of {
            Driven::Object(o) => {
                let o = &self.unit.objects[o.index()];
                (&o.kind, &o.init)
            }
            Driven::Global(g) => {
                let g = &self.unit.globals[g.index()];
                (&g.kind, &g.init)
            }
            Driven::State(_) => return,
        };
        match kind {
            _ if !self.bound.is_empty()
                && matches!(of, Driven::Object(o) if self.bound.contains_key(&o)) => {}
            ObjectKind::Port { .. } | ObjectKind::Signal { .. } => {}
            ObjectKind::Constant => match init {
                Some(Init::Value(Known::Known(_))) => {}
                Some(Init::Value(Known::Unknown(u))) => faults.unknown(*u, span),
                _ => later(faults, span, "a constant without a static value"),
            },
            ObjectKind::Variable { shared: true } => {
                faults.add(Reason::SideEffect, span, "a shared variable is read");
            }
            ObjectKind::File { .. } => {
                faults.add(Reason::SideEffect, span, "a file is read");
            }
            // Only the process that declares it names it, and has its value.
            ObjectKind::Variable { shared: false } | ObjectKind::Parameter => {}
            // It has a value in each iteration.
            ObjectKind::LoopParameter => {}
            ObjectKind::Bound => later(faults, span, "an object of a process or subprogram"),
        }
    }

    /// The condition of the implicit signal GUARD that `e` names.
    #[inline]
    fn guard(&self, e: ExprId) -> Option<ExprId> {
        if self.guards.is_empty() {
            return None;
        }
        match &self.unit.exprs[e.index()].kind {
            design::ExprKind::Object(o) => self.guards.get(o).copied(),
            _ => None,
        }
    }

    /// Whether the entry `x` of a process stands for a driver that is off.
    fn is_off(&self, x: ExprId) -> bool {
        matches!(&self.out.exprs[x.index()].kind, ExprKind::Design(k) if *k == OFF)
    }

    /// The mode of a port, also of one that an external name denotes.
    fn mode_of(&self, of: Driven) -> Option<Mode> {
        match of {
            Driven::Object(o) => self.modes.get(&o).copied(),
            Driven::Global(g) => self.externals.get(self.number, g)?.mode,
            Driven::State(_) => None,
        }
    }

    fn is_signal(&self, of: Driven) -> bool {
        let kind = match of {
            Driven::Object(o) => &self.unit.objects[o.index()].kind,
            Driven::Global(g) => &self.unit.globals[g.index()].kind,
            Driven::State(_) => return false,
        };
        matches!(kind, ObjectKind::Port { .. } | ObjectKind::Signal { .. })
    }

    /// Look at a signal that is assigned, by a name at `span`, which can have
    /// an index that is not static if it is `dynamic`.
    fn driven(&self, n: &Name, span: SpanId, dynamic: bool, faults: &mut Faults<'_>) {
        let shown = || shown(self.unit, n.of, &n.part);
        match n.end {
            None => {}
            Some(End::Dynamic) if dynamic => {}
            Some(End::Dynamic) => later(faults, span, "a target with an index that is not static"),
            Some(End::Outside) => {
                let message = "the target has an index outside the index range, which is an error \
                               when the assignment is executed (LRM 8.4)";
                faults.add(Reason::Unknown, span, message);
            }
            Some(End::Unclear) => later(faults, span, "a target of this form"),
            Some(End::Unknown(u)) => faults.unknown(u, span),
        }
        let input = self.mode_of(n.of) == Some(Mode::In);
        if !self.is_signal(n.of) || input {
            let message = format!("{} has no driver that can be assigned", shown());
            faults.add(Reason::Unknown, span, message);
        }
        self.unobserved(n.of, &n.part, span, faults);
    }

    /// Look for something that reads the activity of a signal that is driven
    /// (WS-2).
    fn unobserved(&self, of: Driven, part: &[Selector], span: SpanId, faults: &mut Faults<'_>) {
        let shown = || shown(self.unit, of, part);
        let observed = match of {
            Driven::Object(o) => self.observed.object(self.number, o),
            Driven::Global(g) => self.observed.global(self.number, self.unit, g),
            Driven::State(_) => None,
        };
        if let Some(reader) = observed {
            let message = match reader {
                Reader::Known => format!("the design reads the activity of {}", shown()),
                Reader::Attribute => format!(
                    "the design reads the activity of a signal it does not know, which can be {}",
                    shown()
                ),
                Reader::Foreign => format!(
                    "what has the attribute FOREIGN can read the activity of {} (LRM 20.5, \
                     21.3.2.5)",
                    shown()
                ),
                Reader::Subprogram => format!(
                    "{}, which has the attribute FOREIGN, can read the activity of {} (LRM \
                     20.4.2, 21.3.2.5)",
                    self.observed
                        .subprogram
                        .as_deref()
                        .unwrap_or("a subprogram"),
                    shown()
                ),
                Reader::Verification => format!(
                    "a PSL verification unit can read the activity of {} (LRM 14.2)",
                    shown()
                ),
                Reader::Unknown => format!(
                    "the design has something it does not know, which can read the activity of {}",
                    shown()
                ),
            };
            faults.add(Reason::Activity, span, message);
        }
    }

    /// The value of a path that assigns an element of a target what it has.
    /// Whether that is a store or a read of a signal that others drive too is
    /// for [`Lower::is_own`] to decide (WS-6). A delay, and a port of mode
    /// `inout`, settle it: the signal is read.
    fn kept(&self, whole: ExprId, pieces: &[Piece], paths: &Paths<'_>) -> Option<ExprId> {
        let range =
            (self.unit.exprs[whole.index()].ty.known()).and_then(|t| self.types.range((*t).into()));
        // The parts by object, and those that are at known steps of the value
        // by the array they are elements of and by how far they are moved.
        let mut parts: FastMap<Driven, Vec<&[Selector]>> = FastMap::default();
        let mut placed: Placed<'_> = FastMap::default();
        let mut rough = false;
        for p in pieces {
            if self.mode_of(p.name.of) == Some(Mode::Inout) {
                continue;
            }
            parts.entry(p.name.of).or_default().push(&p.name.part);
            let step = match (p.path.as_slice(), &range) {
                ([], _) => Some(0),
                ([Selector::Index(i)], Some(r)) => i.first().and_then(|i| position(r, *i)),
                ([Selector::Slice(s)], Some(r)) => position(r, s.left),
                _ => None,
            };
            let count = match p.path.as_slice() {
                [Selector::Index(_)] => Some(1),
                _ => p.name.shape.map(|s| self.count(s)),
            };
            let one = matches!(p.path.as_slice(), [Selector::Index(_)]);
            match step.zip(count) {
                Some((step, count)) => {
                    let (of, left) = place(&p.name, one);
                    let key = (p.name.of, of, left - step);
                    placed.entry(key).or_default().push((step, step + count));
                }
                None => rough = true,
            }
        }
        if parts.is_empty() {
            return None;
        }
        placed.values_mut().for_each(|v| v.sort_unstable());
        for l in paths.leaves.iter().filter(|l| l.delay == Some(None)) {
            for (e, step, one) in self.elements(l.value) {
                let Some(n) = name(self.unit, &self.types, e) else {
                    continue;
                };
                let Some(parts) = parts.get(&n.of) else {
                    continue;
                };
                let keeps = match (step, n.shape, n.end) {
                    (Some(step), Some(shape), None) if !rough => {
                        let (of, left) = place(&n, one);
                        let end = step + if one { 1 } else { self.count(shape) };
                        let list = placed.get(&(n.of, of, left - step));
                        list.is_some_and(|list| {
                            let i = list.partition_point(|p| p.1 <= step);
                            list.get(i).is_some_and(|p| p.0 < end)
                        })
                    }
                    _ => parts.len() > PARTS || parts.iter().any(|p| overlap(p, &n.part)),
                };
                if keeps {
                    return Some(e);
                }
            }
        }
        None
    }

    /// How many elements an array has; one for any other subtype.
    fn count(&self, s: Shape) -> i128 {
        self.types.range(s).map_or(1, |r| length(&r))
    }

    /// The expressions whose values, one after the other, are the elements of
    /// the value of `e`: each with its steps from the left, where these are
    /// known, and whether it is one element of the array that `e` is.
    fn elements(&self, e: ExprId) -> Vec<(ExprId, Option<i128>, bool)> {
        let mut out = Vec::new();
        let mut todo = vec![(e, Some(0), false)];
        while let Some((e, step, one)) = todo.pop() {
            let x = &self.unit.exprs[e.index()];
            match &x.kind {
                design::ExprKind::Convert(y) | design::ExprKind::Qualify(y) => {
                    todo.push((*y, step, one));
                }
                design::ExprKind::Aggregate(list) => {
                    todo.extend(list.iter().map(|a| (a.value, None, one)));
                }
                design::ExprKind::Call(c) if is_concat(c) && !one => {
                    let of = |e: ExprId| self.unit.exprs[e.index()].ty;
                    todo.extend(self.operands_of_concat(c, x.ty, step, &of));
                }
                _ => out.push((e, step, one)),
            }
        }
        out
    }

    /// The operands of a concatenation of the subtype `ty` that is `step` steps
    /// from the left of a value, each in the form of [`Lower::elements`].
    fn operands_of_concat(
        &self,
        c: &Call,
        ty: Known<TypeId>,
        mut step: Option<i128>,
        of: &dyn Fn(ExprId) -> Known<TypeId>,
    ) -> Vec<(ExprId, Option<i128>, bool)> {
        let mut out = Vec::with_capacity(c.arguments.len());
        // An operand is an array of the type of the result or an element of it
        // (LRM 9.2.5).
        let whole = ty.known().map(|t| self.types.get(*t).base);
        for y in c.arguments.iter().flatten() {
            let ty = of(*y).known().copied();
            let one = ty.map(|t| self.types.get(t).base) != whole;
            out.push((*y, step, one));
            let count = match one {
                true => Some(1),
                false => ty
                    .and_then(|t| self.types.range(t.into()))
                    .map(|r| length(&r)),
            };
            step = step.zip(count).map(|(a, b)| a + b);
        }
        out
    }

    /// Whether the assignment gives `'Z'` on some paths or to some elements
    /// alone. One that does so everywhere has that value like any other.
    fn is_off_in_part(&mut self, paths: &Paths<'_>) -> bool {
        let mut all = Off::default();
        for l in &paths.leaves {
            for (e, _, _) in self.elements(l.value) {
                // A part of a constant with 'Z' in it can be either.
                let (mut root, mut is_part) = (e, false);
                while let design::ExprKind::Index { prefix, .. }
                | design::ExprKind::Slice { prefix, .. }
                | design::ExprKind::Field { prefix, .. } = &self.unit.exprs[root.index()].kind
                {
                    (root, is_part) = (*prefix, true);
                }
                let x = &self.unit.exprs[root.index()];
                let mut of = match (&x.kind, x.ty) {
                    (design::ExprKind::Value(v), Known::Known(t)) => self.off_in(v, t),
                    (design::ExprKind::Object(o), _) => {
                        let o = &self.unit.objects[o.index()];
                        self.off_of(&x.kind, &o.kind, &o.init, o.ty)
                    }
                    (design::ExprKind::Global(g), _) => {
                        let g = &self.unit.globals[g.index()];
                        self.off_of(&x.kind, &g.kind, &g.init, g.ty)
                    }
                    _ => Off {
                        some: false,
                        other: true,
                    },
                };
                of.other |= is_part;
                all.some |= of.some;
                all.other |= of.other;
            }
        }
        all.some && all.other
    }

    /// Whether the elements of a constant are `'Z'`, looked at once.
    fn off_of(
        &mut self,
        name: &design::ExprKind,
        kind: &ObjectKind,
        init: &Option<Init>,
        ty: Known<TypeId>,
    ) -> Off {
        let other = Off {
            some: false,
            other: true,
        };
        let of = match name {
            design::ExprKind::Object(o) => Driven::Object(*o),
            design::ExprKind::Global(g) => Driven::Global(*g),
            _ => return other,
        };
        let (ObjectKind::Constant, Some(Init::Value(Known::Known(v))), Known::Known(t)) =
            (kind, init, ty)
        else {
            return other;
        };
        if let Some(o) = self.off.get(&of) {
            return *o;
        }
        let o = self.off_in(v, t);
        self.off.insert(of, o);
        o
    }

    /// Whether a type is STD_ULOGIC.
    fn is_logic_type(&self, t: TypeId) -> bool {
        matches!(self.types.get(t).base, BaseType::Declared(d) if Some(d) == self.logic)
    }

    fn off_in(&self, v: &Value, ty: TypeId) -> Off {
        let mut out = Off::default();
        let is_logic = |t: TypeId| self.is_logic_type(t);
        let mut todo = vec![(v, ty)];
        while let Some((v, t)) = todo.pop() {
            let mut one = |high: bool| {
                out.some |= high;
                out.other |= !high;
            };
            match (v, &self.types.get(t).kind) {
                (Value::Integer(i), _) => one(is_logic(t) && *i == HIGH_IMPEDANCE),
                (Value::Array(a), TypeKind::Array { element, .. }) => match &a.elements {
                    Elements::Values(list) => todo.extend(list.iter().map(|v| (v, *element))),
                    Elements::Positions(list) if is_logic(*element) => {
                        list.iter()
                            .for_each(|i| one(i64::from(*i) == HIGH_IMPEDANCE));
                    }
                    Elements::Positions(list) if list.is_empty() => {}
                    Elements::Integers(list) if list.is_empty() => {}
                    _ => one(false),
                },
                (Value::Record(list), TypeKind::Record { fields }) => {
                    todo.extend(list.iter().zip(fields).map(|(v, f)| (v, f.ty)));
                }
                _ => one(false),
            }
        }
        out
    }

    /// Look for a signal among `reads` that a process which waits for the
    /// signals `list` does not wait for (WS-5).
    fn waits_for(&mut self, list: &[ExprId], reads: Vec<(Name, SpanId)>, faults: &mut Faults<'_>) {
        if reads.is_empty() {
            return;
        }
        let names = list.iter().filter_map(|e| name(self.unit, &self.types, *e));
        let names: Vec<Name> = names.collect();
        let waits: FastSet<(Driven, &[Selector])> =
            names.iter().map(|n| (n.of, n.part.as_slice())).collect();
        // The parts of them that are apart, once a read asks for these.
        let mut atoms: Option<Atoms> = None;
        let mut missing: Vec<String> = Vec::new();
        let mut listed = FastSet::default();
        let mut first = None;
        for (n, span) in reads {
            if n.is_null() {
                continue;
            }
            // The name itself or what it is a part of.
            let shown = || shown(self.unit, n.of, &n.part);
            let found = (0..=n.part.len()).any(|k| waits.contains(&(n.of, &n.part[..k])));
            let found = found || {
                let atoms = atoms.get_or_insert_with(|| self.waited(list));
                self.is_in(atoms, &n)
            };
            if !found && listed.insert((n.of, n.part.clone())) {
                missing.push(shown());
                first = first.or(Some(span));
            }
        }
        if let Some(span) = first {
            let message = format!("the process does not wait for {}", missing.join(", "));
            faults.add(Reason::Sensitivity, span, message);
        }
    }

    /// The parts of signals that the names `list` of a sensitivity list have.
    fn waited(&self, list: &[ExprId]) -> Atoms {
        let mut names: FastMap<Driven, Vec<Assigned>> = FastMap::default();
        for e in list {
            let Some(n) = name(self.unit, &self.types, *e) else {
                continue;
            };
            if n.end.is_none() && !n.is_null() {
                names.entry(n.of).or_default().push(Assigned {
                    part: Place::of(&n),
                    dynamic: false,
                    span: self.unit.exprs[e.index()].span,
                });
            }
        }
        let with_shape = names.into_iter().filter_map(|(of, list)| {
            let whole = self.shape(of, &[])?;
            Some((of, whole, list))
        });
        Atoms::new(&self.types, with_shape.collect())
    }

    /// Whether the name `n` has no element that is in none of `atoms`: a
    /// signal is waited for if each of its scalar elements is (LRM 10.2).
    fn is_in(&mut self, atoms: &Atoms, n: &Name) -> bool {
        let part = Place::of(n);
        let Some(shape) = n.shape else {
            return false;
        };
        let over = atoms.list[atoms.over(n.of, &part)].iter();
        let pieces = over.map(|a| (part.way(&a.part.common(&part)), ()));
        joined(&mut self.types, shape, pieces.collect(), |_, _, _| ()).is_ok()
    }

    /// The items of the process `id`, which does what `plan` says, in the
    /// order of their objects and parts.
    fn items(&mut self, id: ProcessId, plan: &Plan<'_>) -> Result<Vec<ItemId>, Fault> {
        let mut entries = std::mem::take(&mut self.spare.entries);
        let (before, types) = (self.out.exprs.len(), self.types.added.len());
        let built = self.build(&mut entries, id, plan);
        entries.clear();
        self.spare.entries = entries;
        let built = built.and_then(|items| self.numeric_entry(before).map_or(Ok(items), Err));
        if built.is_err() {
            self.out.exprs.truncate(before);
            self.types.keep(types, &[]);
        }
        let mut items = built?;
        if self.types.added.len() > types {
            // One can be left that only a step on the way to a value has.
            items = self.compact(items, before, types);
        }
        Ok(self.number(items))
    }

    fn build(
        &mut self,
        entries: &mut Entries,
        id: ProcessId,
        plan: &Plan<'_>,
    ) -> Result<Vec<Item>, Fault> {
        let leaves = &plan.paths.leaves;
        let mut values = Vec::with_capacity(leaves.len());
        let whole = Shape::from(plan.target);
        let form = match &plan.paths.form {
            Form::Simple => Form::Simple,
            Form::Select(list) => {
                let list: Result<_, Fault> = list.iter().map(|c| self.copy(entries, *c)).collect();
                Form::Select(list?)
            }
            Form::Case {
                matching,
                selector,
                choices,
            } => Form::Case {
                matching: *matching,
                selector: self.copy(entries, *selector)?,
                choices: choices.clone(),
            },
        };
        for l in leaves {
            let x = &self.unit.exprs[l.value.index()];
            let ty = self.known(x)?;
            let v = match &x.kind {
                design::ExprKind::Value(v) => Data::Value(Cow::Borrowed(v), ty.into()),
                _ => Data::Expr(self.copy(entries, l.value)?, ty.into()),
            };
            // The parts are at the index values of the target.
            values.push(match (self.types.difference(plan.target, ty), v) {
                (Difference::None, v) => v,
                (Difference::Outer, Data::Value(v, _)) => Data::Value(v, whole),
                (_, v) => {
                    let x = self.converted(entries, v, plan.target, x.span);
                    Data::Expr(x, whole)
                }
            });
        }
        let mut order: Vec<usize> = (0..plan.pieces.len()).collect();
        order.sort_by_key(|i| {
            let n = &plan.pieces[*i].name;
            (n.of, &n.order)
        });
        let mut spans: Vec<SpanId> = leaves.iter().map(|l| l.span).collect();
        spans.dedup();
        let mut items = Vec::with_capacity(order.len());
        for piece in order.iter().map(|i| &plan.pieces[*i]) {
            let shape = piece.name.shape.unwrap_or(whole);
            let ty = self.types.of(shape);
            let mut parts = Vec::with_capacity(values.len());
            for (v, l) in values.iter().zip(leaves) {
                let span = self.unit.exprs[l.value.index()].span;
                let mut v = v.clone();
                for s in &piece.path {
                    v = self.part(entries, v, s, span)?;
                }
                parts.push(self.converted(entries, v, ty, span));
            }
            let data = match (&form, parts.as_slice()) {
                (Form::Select(conditions), [arms @ .., otherwise]) => {
                    let kind = ExprKind::Select {
                        arms: (conditions.iter().zip(arms))
                            .map(|(c, v)| Arm {
                                condition: *c,
                                value: *v,
                            })
                            .collect(),
                        otherwise: *otherwise,
                    };
                    self.entry(entries, ty, kind, leaves[0].span)
                }
                (
                    Form::Case {
                        matching,
                        selector,
                        choices,
                    },
                    parts,
                ) => {
                    let kind = ExprKind::Case {
                        matching: *matching,
                        selector: *selector,
                        alternatives: (choices.iter().zip(parts))
                            .map(|(c, v)| Alternative {
                                choices: c.to_vec(),
                                value: *v,
                            })
                            .collect(),
                    };
                    self.entry(entries, ty, kind, leaves[0].span)
                }
                (_, parts) => parts[0],
            };
            items.push(Item {
                process: id,
                target: Target {
                    of: piece.name.of,
                    part: piece.name.part.clone(),
                },
                ty,
                kind: ItemKind::Assign { data },
                start: Start::Run,
                delay: leaves[0].delay.flatten(),
                settled: false,
                spans: spans.clone(),
            });
        }
        Ok(items)
    }

    fn fault(&self, u: UnknownId, span: SpanId) -> Fault {
        Fault {
            reason: Reason::Unknown,
            span,
            message: unknown_message(self.unit, u),
            unknown: Some(u),
        }
    }

    fn known(&self, x: &design::Expr) -> Result<TypeId, Fault> {
        match x.ty {
            Known::Known(t) => Ok(t),
            Known::Unknown(u) => Err(self.fault(u, x.span)),
        }
    }

    /// The entry of an expression of the process, which equal ones share.
    fn entry(&mut self, entries: &mut Entries, ty: TypeId, kind: ExprKind, span: SpanId) -> ExprId {
        insert(&mut self.out.exprs, entries, ty, kind, span)
    }

    /// The entry of the expression `e` of the design, after those of its
    /// operands. A stack of its own holds what is left to copy.
    fn copy(&mut self, entries: &mut Entries, e: ExprId) -> Result<ExprId, Fault> {
        let mut todo = vec![(e, false)];
        let mut below = Vec::new();
        while let Some((e, ready)) = todo.pop() {
            if entries.copied.contains_key(&e) {
                continue;
            }
            let x = &self.unit.exprs[e.index()];
            if let Some(c) = self.guard(e) {
                // GUARD has the value of its condition (LRM 14.7.4).
                match entries.copied.get(&c) {
                    Some(id) => {
                        let id = *id;
                        entries.copied.insert(e, id);
                    }
                    None => todo.extend([(e, true), (c, false)]),
                }
                continue;
            }
            if !ready {
                todo.push((e, true));
                below.clear();
                operands(&x.kind, &mut below);
                todo.extend(below.iter().rev().map(|b| (*b, false)));
                continue;
            }
            let ty = self.known(x)?;
            let kind = renamed(&x.kind, &|x| entries.copied[&x]);
            let id = self.entry(entries, ty, ExprKind::Design(kind), x.span);
            entries.copied.insert(e, id);
        }
        Ok(entries.copied[&e])
    }

    /// The part `s` of a value.
    fn part(
        &mut self,
        entries: &mut Entries,
        v: Data<'a>,
        s: &Selector,
        span: SpanId,
    ) -> Result<Data<'a>, Fault> {
        let of = match &v {
            Data::Value(_, of) | Data::Expr(_, of) => *of,
        };
        let Some(shape) = self.types.part(of, s) else {
            return Err(Fault {
                reason: Reason::Unknown,
                span,
                message: "the value assigned has not the parts of the target".into(),
                unknown: None,
            });
        };
        let x = match v {
            Data::Value(v, _) => match self.part_of_value(&v, of, s) {
                Some(part) => return Ok(Data::Value(part, shape)),
                None => {
                    let ty = self.types.of(of);
                    self.converted(entries, Data::Value(v, of), ty, span)
                }
            },
            Data::Expr(x, _) => x,
        };
        let kind = match s {
            Selector::Index(list) => design::ExprKind::Index {
                prefix: x,
                indexes: self.indexes(entries, of, list, span),
            },
            Selector::Slice(r) => design::ExprKind::Slice {
                prefix: x,
                range: Bounds::Static(*r),
            },
            Selector::Field(f) => design::ExprKind::Field {
                prefix: x,
                field: *f,
            },
        };
        let ty = self.types.of(shape);
        let x = self.entry(entries, ty, ExprKind::Design(kind), span);
        Ok(Data::Expr(x, shape))
    }

    /// The index values `list` of an array of the shape `of`.
    fn indexes(
        &mut self,
        entries: &mut Entries,
        of: Shape,
        list: &[i64],
        span: SpanId,
    ) -> Vec<ExprId> {
        let index = match &self.types.get(of.ty).kind {
            TypeKind::Array { indexes, .. } => indexes.iter().map(|i| i.ty).collect(),
            _ => Vec::new(),
        };
        let one = |(i, ty): (&i64, TypeId)| {
            let kind = ExprKind::Design(design::ExprKind::Value(Value::Integer(*i)));
            self.entry(entries, ty, kind, span)
        };
        list.iter().zip(index).map(one).collect()
    }

    /// The part `s` of the value `v` with the shape `of`: of an array, one of
    /// a single dimension.
    fn part_of_value<'v>(
        &self,
        v: &Cow<'v, Value>,
        of: Shape,
        s: &Selector,
    ) -> Option<Cow<'v, Value>> {
        let one = |i: usize| match v {
            Cow::Borrowed(v) => member(v, i).map(Cow::Borrowed),
            Cow::Owned(v) => member(v, i).cloned().map(Cow::Owned),
        };
        let a = match (&**v, s) {
            (Value::Record(_), Selector::Field(f)) => return one(*f as usize),
            (Value::Array(a), _) => a,
            _ => return None,
        };
        let range = self.types.range(of)?;
        let steps = |i: i64| position(&range, i).and_then(|i| usize::try_from(i).ok());
        match s {
            Selector::Index(list) => {
                let [i] = list.as_slice() else {
                    return None;
                };
                let i = steps(*i)?;
                let value = match &a.elements {
                    Elements::Positions(v) => Value::Integer(i64::from(*v.get(i)?)),
                    Elements::Integers(v) => Value::Integer(*v.get(i)?),
                    Elements::Reals(v) => Value::Real(*v.get(i)?),
                    Elements::Values(_) => return one(i),
                };
                Some(Cow::Owned(value))
            }
            Selector::Slice(r) => {
                let (left, right) = (steps(r.left)?, steps(r.right)?);
                let elements = match &a.elements {
                    Elements::Positions(v) => Elements::Positions(v.get(left..=right)?.to_vec()),
                    Elements::Integers(v) => Elements::Integers(v.get(left..=right)?.to_vec()),
                    Elements::Reals(v) => Elements::Reals(v.get(left..=right)?.to_vec()),
                    Elements::Values(v) => Elements::Values(v.get(left..=right)?.to_vec()),
                };
                Some(Cow::Owned(Value::Array(design::ArrayValue {
                    ranges: vec![*r],
                    elements,
                })))
            }
            Selector::Field(_) => None,
        }
    }

    /// The entry of a value as one of the subtype `to`, with a conversion
    /// where the index ranges differ (LRM 10.5.2.2).
    fn converted(&mut self, entries: &mut Entries, v: Data, to: TypeId, span: SpanId) -> ExprId {
        let ty = match &v {
            Data::Value(_, of) | Data::Expr(_, of) => self.types.of(*of),
        };
        let difference = self.types.difference(to, ty);
        let (x, difference) = match v {
            Data::Expr(x, _) => (x, difference),
            Data::Value(v, _) => {
                let mut v = v.into_owned();
                let (ty, left) = match difference {
                    Difference::Outer => (to, Difference::None),
                    _ => (ty, difference),
                };
                if let Value::Array(a) = &mut v
                    && let Some(range) = self.types.range(ty.into())
                {
                    a.ranges = vec![range];
                }
                let kind = ExprKind::Design(design::ExprKind::Value(v));
                (self.entry(entries, ty, kind, span), left)
            }
        };
        match difference {
            Difference::None => x,
            _ => {
                let kind = ExprKind::Design(design::ExprKind::Convert(x));
                self.entry(entries, to, kind, span)
            }
        }
    }

    /// What the statements of the process `id` and of the subprograms it
    /// declares assign to, in the order of the source, executed or not: the
    /// target of an assignment, or what a call can assign. What can assign to a
    /// signal that no expression tells is added to `lost`, and each force and
    /// release.
    /// The subprograms `reached` are those that it can call.
    fn targets(
        &self,
        id: ProcessId,
        reached: &[usize],
        lost: &mut Vec<Lost>,
    ) -> Vec<(ExprId, Assigns)> {
        let mut names = Vec::new();
        let mut todo: Vec<StmtId> = Vec::new();
        let own = self.declared.get(&id).into_iter().flatten();
        let own = own.map(|s| *s as usize);
        let more = reached.iter().copied();
        let more = more.filter(|s| !own.clone().any(|o| o == *s));
        let mut list: Vec<usize> = own.clone().chain(more).collect();
        list.reverse();
        for s in list {
            let s = &self.unit.subprograms[s];
            match &s.body {
                Body::Statements(list) => todo.extend(list.iter().rev()),
                Body::Unknown(u) => lost.push((s.span, Why::Unknown(*u))),
                Body::Foreign(_) => {}
            }
        }
        todo.extend(self.unit.processes[id.index()].body.iter().rev());
        while let Some(s) = todo.pop() {
            let stmt = &self.unit.stmts[s.index()];
            let mut lose = |why| lost.push((stmt.span, why));
            match &stmt.kind {
                StmtKind::Unknown(u) => lose(Why::Unknown(*u)),
                StmtKind::SignalAssign {
                    target, waveform, ..
                } if !waveform.is_empty() => names.push((*target, Assigns::Signal)),
                StmtKind::VariableAssign { target, .. } => names.push((*target, Assigns::Variable)),
                // These are signal assignments too (LRM 10.5.2.1), so they are
                // taken to have a driver (LRM 14.7.2).
                StmtKind::Force { target, .. } | StmtKind::Release { target, .. } => {
                    lose(Why::Force);
                    names.push((*target, Assigns::Force));
                }
                StmtKind::Call(c) => match &c.callee {
                    Callee::Unknown(u) => lose(Why::Unknown(*u)),
                    // A predefined procedure has no parameter of class signal.
                    Callee::Operation(_) => {}
                    Callee::Subprogram(s) => {
                        let parameters = &self.unit.subprograms[s.index()].parameters;
                        for (p, x) in parameters.iter().zip(&c.arguments) {
                            let what = match p.class {
                                _ if p.mode == Some(Mode::In) => continue,
                                ParameterClass::Signal => Assigns::Actual,
                                ParameterClass::Variable => Assigns::Variable,
                                ParameterClass::Constant | ParameterClass::File => continue,
                            };
                            match x {
                                Some(x) => names.push((*x, what)),
                                None if what == Assigns::Actual => {
                                    lose(Why::Form("a call without an actual for a signal"));
                                }
                                None => {}
                            }
                        }
                    }
                },
                StmtKind::If {
                    branches,
                    otherwise,
                } => {
                    todo.extend(otherwise.iter().rev());
                    todo.extend(branches.iter().rev().flat_map(|b| b.body.iter().rev()));
                }
                StmtKind::Case { alternatives, .. } => {
                    todo.extend(alternatives.iter().rev().flat_map(|a| a.body.iter().rev()));
                }
                StmtKind::Loop { body, .. } => todo.extend(body.iter().rev()),
                _ => {}
            }
        }
        names
    }

    /// Whether the process `id` has a loop among its statements.
    fn has_loop(&self, id: ProcessId) -> bool {
        if !self.loops {
            return false;
        }
        let mut todo = vec![&self.unit.processes[id.index()].body];
        while let Some(list) = todo.pop() {
            for s in list {
                match &self.unit.stmts[s.index()].kind {
                    StmtKind::Loop { .. } => return true,
                    StmtKind::If {
                        branches,
                        otherwise,
                    } => todo.extend(branches.iter().map(|b| &b.body).chain([otherwise])),
                    StmtKind::Case { alternatives, .. } => {
                        todo.extend(alternatives.iter().map(|a| &a.body));
                    }
                    _ => {}
                }
            }
        }
        false
    }

    /// The signals that the process `id` has drivers for (LRM 14.7.2), in the
    /// order of the source, each by its longest static prefix. What a
    /// statement drives that the design does not know is not among them.
    fn drivers(&self, id: ProcessId) -> Vec<Target> {
        let mut out = Vec::new();
        let mut targets: FastSet<ExprId> = FastSet::default();
        let mut names = Vec::new();
        for (target, _) in self.targets(id, &[], &mut Vec::new()) {
            names.push(target);
            while let Some(e) = names.pop() {
                // The assignments of a conditional assignment share theirs.
                if !targets.insert(e) {
                    continue;
                }
                if let design::ExprKind::Aggregate(list) = &self.unit.exprs[e.index()].kind {
                    names.extend(list.iter().rev().map(|a| a.value));
                    continue;
                }
                let Some(n) = name(self.unit, &self.types, e) else {
                    continue;
                };
                if self.is_signal(n.of) {
                    out.push(Target {
                        of: n.of,
                        part: n.part,
                    });
                }
            }
        }
        distinct(out)
    }
}

/// What a look at an expression leaves to its evaluation.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Alone {
    Nothing,
    /// The attributes of an index range.
    Measures,
    /// These and the edges, which have no value in an assertion.
    Edges,
}

/// What an assignment assigns to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Assigns {
    Signal,
    /// A signal or a part of it, by a call.
    Actual,
    /// A signal, by a force or release.
    Force,
    Variable,
}

/// A place at which a process assigns to a signal, or can assign to one, in a
/// way that refuses it.
type Lost = (SpanId, Why);

/// Why it does.
#[derive(Clone, Copy)]
enum Why {
    /// The design does not know what it is.
    Unknown(UnknownId),
    /// The assignment forces or releases the signal.
    Force,
    /// It is of this form.
    Form(&'static str),
}

/// The first of those of `list` that are the same.
fn distinct(mut list: Vec<Target>) -> Vec<Target> {
    if list.len() > 1 {
        let mut seen = FastSet::default();
        list.retain(|t| seen.insert((t.of, t.part.clone())));
    }
    list
}

/// The array that a name of some of its elements is of, as a part of the
/// object, and the steps of the first of them from the left. With `one` the
/// name is of an element.
fn place(n: &Name, one: bool) -> (&[Selector], i128) {
    match n.part.split_last() {
        Some((Selector::Slice(_), of)) if !one => (of, n.order.last().copied().unwrap_or(0)),
        Some((Selector::Index(i), of)) if one && i.len() == 1 => {
            (of, n.order.last().copied().unwrap_or(0))
        }
        _ => (&n.part, 0),
    }
}

/// The object of which `pieces`, those of one target, name an element twice.
fn twice(pieces: &[Piece]) -> Option<Driven> {
    if pieces.len() < 2 {
        return None;
    }
    // In the order of the parts, two with an element in common have neighbours
    // that have one.
    let mut order: Vec<&Name> = pieces.iter().map(|p| &p.name).collect();
    order.retain(|n| !n.is_null());
    order.sort_by_key(|n| (n.of, &n.order));
    let mut pairs = order.windows(2);
    let of = pairs.find(|w| w[0].of == w[1].of && overlap(&w[0].part, &w[1].part));
    of.map(|w| w[0].of)
}

/// Whether the call is the operator `&` for arrays.
fn is_concat(c: &Call) -> bool {
    let concat = Operation::Binary(design::BinaryOp::Concat);
    matches!(&c.callee, Callee::Operation(o) if *o == concat)
}

/// The entry of an expression among those of a process, which equal ones share.
fn insert(
    exprs: &mut Vec<Expr>,
    entries: &mut Entries,
    ty: TypeId,
    kind: ExprKind,
    span: SpanId,
) -> ExprId {
    let next = ExprId(exprs.len() as u32);
    let mut hasher = FastHasher::default();
    (ty, &kind).hash(&mut hasher);
    let mut hash = hasher.finish();
    loop {
        let found = *entries.known.entry(hash).or_insert(next);
        if found == next {
            break;
        }
        let e = &exprs[found.index()];
        if e.ty == ty && e.kind == kind {
            return found;
        }
        hash = hash.wrapping_add(1);
    }
    exprs.push(Expr {
        ty,
        kind,
        span,
        call: entries.call,
    });
    next
}

/// The value of the element `i` of a record, or of an array of composites.
fn member(v: &Value, i: usize) -> Option<&Value> {
    match v {
        Value::Record(list) => list.get(i),
        Value::Array(design::ArrayValue {
            elements: Elements::Values(list),
            ..
        }) => list.get(i),
        _ => None,
    }
}

pub(super) fn unknown_message(unit: &Unit, u: UnknownId) -> String {
    format!("the design does not know {}", unit.unknowns[u.index()].what)
}

/// Refuse a construct that a later slice of the stage lowers.
fn later(faults: &mut Faults<'_>, span: SpanId, what: &str) {
    let message = format!("{what} is not lowered by this version of the stage");
    faults.add(Reason::Unknown, span, message);
}
