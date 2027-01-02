//! The words of a design: what each signal is assigned from which others,
//! and where a value is stored.
//!
//! A [`WordReport`] holds the [`Design`] and one [`WordUnit`] for each of its
//! units, in the same order. A word unit names the declarations, types,
//! objects, processes and places of its design unit by their ids, and has
//! tables of its own for what the stage makes of the processes.
//!
//! An [`ExprId`] in a word unit is an index into [`WordUnit::exprs`], and not
//! into the expressions of the design, unless it stands in a type of the
//! design. A [`TypeId`] counts the types of the design unit first and those
//! of [`WordUnit::types`] after them. Expressions are shared: one entry can
//! have several users. Each stands after those it uses, so a unit is walked,
//! compared and dropped without recursion.
//!
//! The enumerations are exhaustive on purpose, as those of the design are.
use crate::base::Diagnostic;
use crate::design::{
    Bounds, Choice, DeclarationId, Design, DesignUnit, ExprId, GlobalId, InstanceId, Object,
    ObjectId, ProcessId, RegionId, Selector, SpanId, Type, TypeId, UnknownId, Value,
};
use std::sync::Arc;

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u32);

        impl $name {
            /// The position in the table.
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
    )*};
}

ids! {
    /// A store the stage introduces, in [`WordUnit::states`].
    StateId,
    /// An item, in [`WordUnit::items`].
    ItemId,
    /// A refusal, in [`WordUnit::refusals`].
    RefusalId,
    /// An anonymous signal, in [`WordUnit::anonymous`].
    AnonymousId,
}

/// A design with its words and the diagnostics of every stage up to this
/// one, sorted.
#[derive(Debug, Clone, Default)]
pub struct WordReport {
    pub design: Design,
    /// The words of each unit of the design, in the order of the units.
    pub units: Vec<WordUnit>,
    pub diagnostics: Vec<(Arc<str>, Diagnostic)>,
}

/// The words of one unit of the design (WS-13). It holds no byte offset, as
/// the unit of the design does not: an edit that only moves text leaves it
/// equal.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct WordUnit {
    /// The subtypes that the words use and the design unit has not, such as
    /// that of a slice of a value: the first one has the id after the last of
    /// the design unit.
    pub types: Vec<Type>,
    pub states: Vec<State>,
    /// The expressions, each after those it uses. Equal expressions of a
    /// process are one entry.
    pub exprs: Vec<Expr>,
    /// The items in the order of the processes of the design unit.
    pub items: Vec<Item>,
    /// The signals with their sources.
    pub signals: Vec<Signal>,
    /// What becomes of each process of the design unit, in the same order.
    pub processes: Vec<Process>,
    /// The anonymous signals of the associations of ports with expressions
    /// (WS-11), those of a statement together and in the order of its
    /// connections.
    pub anonymous: Vec<Anonymous>,
    pub refusals: Vec<Refusal>,
    /// The tables that are left out, which is the case where the run has an
    /// error.
    pub pending: Vec<Part>,
}

impl WordUnit {
    /// The subtype `id` of this unit, whose design unit is `of`.
    pub fn ty<'a>(&'a self, of: &'a DesignUnit, id: TypeId) -> &'a Type {
        let types = &of.unit.types;
        match id.index().checked_sub(types.len()) {
            None => &types[id.index()],
            Some(i) => &self.types[i],
        }
    }

    /// The object `id` of this unit, whose design unit is `of`: one of that or
    /// an anonymous signal.
    pub fn object<'a>(&'a self, of: &'a DesignUnit, id: ObjectId) -> &'a Object {
        let objects = &of.unit.objects;
        match id.index().checked_sub(objects.len()) {
            None => &objects[id.index()],
            Some(i) => &self.anonymous[i].object,
        }
    }
}

/// A signal without a name that has the value of an expression in the place of
/// an actual, by a concurrent assignment around the statement (LRM 6.5.6.3,
/// 14.3.5). It is the actual of the port, or of the part of it, in place of
/// the expression that the design has there. Nothing else reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Anonymous {
    pub of: Associated,
    /// The signal. Its name, such as `<u1.a>`, is made of the label and the
    /// port and is not unique. Its subtype is that of the formal. It has the
    /// [`ObjectId`] after those of the design unit, by its position in
    /// [`WordUnit::anonymous`].
    pub object: Object,
    pub outcome: Assignment,
}

/// The items of the assignment to an anonymous signal, or its refusal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Assignment {
    /// One item for the whole signal, or some for its parts. The process of
    /// each has the [`ProcessId`] after those of the design unit, by the same
    /// position.
    Items(Vec<Item>),
    Refused(RefusalId),
}

/// An association of a port map, by the position of its connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Associated {
    Block {
        region: RegionId,
        connection: u32,
    },
    Instance {
        instance: InstanceId,
        connection: u32,
    },
}

/// A table of a word unit that a version of the tool can leave empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    /// [`WordUnit::signals`].
    Signals,
}

impl Part {
    /// The words a dump names the part with.
    pub fn word(self) -> &'static str {
        match self {
            Self::Signals => "sources of signals",
        }
    }

    /// The requirement of the specification that describes the part.
    pub fn requirement(self) -> &'static str {
        match self {
            Self::Signals => "WS-10",
        }
    }
}

/// A store for a variable of a process, or for a part of it, that keeps its
/// value from one run to the next (WS-8).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct State {
    pub variable: ObjectId,
    pub part: Vec<Selector>,
    pub ty: TypeId,
    pub process: ProcessId,
    pub span: SpanId,
}

/// An expression with its subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Expr {
    pub ty: TypeId,
    pub kind: ExprKind,
    /// The place of the source expression, or of the assignment or statement
    /// that made it.
    pub span: SpanId,
    /// The call it was inlined from, if it is of a subprogram.
    pub call: Option<SpanId>,
}

/// An expression by form (WS-4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExprKind {
    /// An expression in a form of the design (DS-9), whose operands are
    /// entries of [`WordUnit::exprs`].
    Design(crate::design::ExprKind),
    /// A read of a state, as of a signal that its item drives.
    State(StateId),
    /// The value a register or latch stored last, in its data or in the value
    /// of an asynchronous branch.
    Hold,
    /// The value of the first arm whose condition is TRUE, or else
    /// `otherwise`. The conditions are evaluated in order, up to the one that
    /// decides, and of the values only the chosen one is.
    Select { arms: Vec<Arm>, otherwise: ExprId },
    /// The value of the alternative that the selector chooses (LRM 10.9): no
    /// other one is evaluated.
    Case {
        /// Whether the choices are compared by the matching relation.
        matching: bool,
        selector: ExprId,
        alternatives: Vec<Alternative>,
    },
    /// The composite value `base` with one part replaced by `value`.
    Update {
        base: ExprId,
        /// The part, outermost first.
        part: Vec<Step>,
        value: ExprId,
    },
}

/// A condition of type BOOLEAN with the value where it is TRUE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Arm {
    pub condition: ExprId,
    pub value: ExprId,
}

/// An alternative of a [`ExprKind::Case`]: its choices are values, ranges
/// and `others`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Alternative {
    pub choices: Vec<Choice>,
    pub value: ExprId,
}

/// One step into a composite value, at a place known when the design runs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Step {
    /// An index per dimension.
    Index(Vec<ExprId>),
    /// The step after it, if any, selects from the slice, so an index outside
    /// the slice is an error also where the object has it.
    Slice(Bounds),
    /// A record element by position.
    Field(u32),
}

/// What an item drives, or a process that has no items would drive: a
/// signal or a state, or the part of a signal with static bounds that its
/// name denotes (LRM 14.7.2). The part has the index values of the object,
/// also where the source names it by an alias.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Target {
    pub of: Driven,
    /// Outermost first; empty for the whole.
    pub part: Vec<Selector>,
}

/// The object of a [`Target`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Driven {
    Object(ObjectId),
    /// A signal declared outside the unit.
    Global(GlobalId),
    State(StateId),
}

/// The value of one driver of one process of the source (WS-4). Its meaning
/// is that of its defining process.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Item {
    pub process: ProcessId,
    pub target: Target,
    /// The subtype of the target. Its data has the same index ranges.
    pub ty: TypeId,
    pub kind: ItemKind,
    pub start: Start,
    pub delay: Option<Delay>,
    /// Whether the value is the settled one of a process that reads a variable
    /// before it assigns it (WS-5): that which the driver has once the process
    /// has run again for the same signals until nothing changes. The source
    /// gives it that value in a later run, and not in the same cycle.
    pub settled: bool,
    /// The assignments that contribute to it.
    pub spans: Vec<SpanId>,
}

/// An item by form.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// `t <= data;`
    Assign { data: ExprId },
    /// `if c1 then s := v1; elsif EDGE1 then s := data1; end if; t <= s;`
    Register {
        /// The asynchronous branches in order.
        asynchronous: Vec<Arm>,
        clocks: Vec<Clock>,
        initial: Initial,
    },
    /// `if enable then s := data; end if; t <= s;`
    Latch {
        enable: ExprId,
        data: ExprId,
        initial: Initial,
    },
    /// `if enable then t <= data; else t <= off; end if;`
    Tristate {
        enable: ExprId,
        data: ExprId,
        off: Off,
    },
}

/// A clock branch of a register.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Clock {
    pub edge: Edge,
    pub data: ExprId,
    /// Whether an item of the design drives the clock (WS-7).
    pub driven: bool,
    /// The place of the condition.
    pub span: SpanId,
}

/// An event on a clock, from one of some values to one of others (WS-4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Edge {
    /// The name of a scalar signal.
    pub clock: ExprId,
    pub direction: EdgeDirection,
    /// Position numbers of the type of the clock, in ascending order.
    pub from: Vec<i64>,
    pub to: Vec<i64>,
}

/// The direction of an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EdgeDirection {
    Rising,
    Falling,
}

/// The value of a store at the start (WS-3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Initial {
    pub value: Value,
    /// Whether the source gives it.
    pub given: bool,
}

/// What a three-state driver has while it is not enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Off {
    HighImpedance,
    /// The driver takes no part in the resolution (LRM 14.7.3.2).
    Null,
}

/// When the defining process runs for the first time (WS-4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Start {
    /// At the start of the simulation.
    Run,
    /// After the first event on one of these signals.
    Wait(Vec<ExprId>),
}

/// The delay of an assignment (LRM 10.5.2.1), in the primary unit of type
/// TIME. A delay of zero is none, as no mechanism makes a difference then
/// (LRM 10.5.2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Delay {
    pub after: i64,
    pub mechanism: Mechanism,
}

/// A delay mechanism.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mechanism {
    Transport,
    /// With the pulse rejection limit, also where the source has none, which
    /// is then the delay.
    Inertial {
        reject: i64,
    },
}

/// A signal of the unit, or one outside of it that the unit has a source of,
/// with its sources and how they give it one value (WS-10). The kind of a
/// guarded signal is that of its object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Signal {
    pub signal: Driven,
    /// At least one: the items by number, the processes that are refused, the
    /// ports of blocks and of instances, and what is unknown.
    pub sources: Vec<Source>,
    pub forced: Forced,
    pub resolution: Rule,
}

/// Which values of a signal, or of a part of it, a statement of the unit forces
/// or releases (LRM 10.5.2.1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Forced {
    /// The value that it gives as a source (LRM 14.7.3.2).
    pub driving: bool,
    /// The value that is read of it (LRM 14.7.3.3).
    pub effective: bool,
}

/// A source of a signal or of a part of it (LRM 6.4.2.3).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    Item(ItemId),
    /// What a process that is refused drives of it.
    Process(ProcessId),
    /// A port of a block statement, by the position of its connection.
    Block {
        region: RegionId,
        connection: u32,
    },
    /// A port of an instance, by the position of its connection.
    Instance {
        instance: InstanceId,
        connection: u32,
    },
    /// Statements or a port map elsewhere drive it by an external name (LRM 8.7).
    External {
        /// The path from the root of the instance of the unit whose signal it is.
        /// Others do not have this source.
        instance: Arc<str>,
        /// The path of the instance with the name.
        by: Arc<str>,
    },
    /// Something that the design does not know can be a source.
    Unknown,
}

/// How a signal, or each part of it, gets one value from its sources: the form
/// of its [`Resolution`](crate::design::Resolution), with the results of the
/// functions in place of their names (LRM 4.6, 14.7.3.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Rule {
    /// It has the value of its one source.
    Unresolved,
    /// By the function RESOLVED of the logic package (LRM 16.7).
    Resolved,
    /// By another function, which gives the value of the whole.
    Function {
        function: DeclarationId,
        /// The values that a source can have.
        values: Vec<Value>,
        /// What the sources give together. The first entry is for none; each
        /// source that is not off, in any order, leads on by its value.
        merges: Vec<Merge>,
    },
    /// An array whose elements resolve so.
    Elements(Box<Rule>),
    /// A record whose elements resolve so, in order.
    Fields(Vec<Rule>),
    /// The stage does not say.
    Refused(RefusalId),
}

/// What a resolution function gives for some sources.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Merge {
    /// The value for these sources alone; none where the signal never has these
    /// alone and the stage does not say.
    pub value: Option<Value>,
    /// By the position of the value of one more source in the values of the
    /// function, the entry for all of them; none where there never is one more.
    pub next: Vec<Option<u32>>,
}

/// What becomes of a process.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Process {
    pub outcome: Outcome,
    /// The places of the assertion and report statements that no item stands
    /// for; none of a process that is refused.
    pub assertions: Vec<SpanId>,
    /// The variables that it reads before it assigns them and that a settled
    /// item depends on, in the order of their reads; none of a process that is
    /// refused.
    pub early: Vec<EarlyRead>,
}

/// A variable that a process without an edge reads before it assigns it, so
/// that the read has the value of the run before (WS-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EarlyRead {
    pub variable: ObjectId,
    /// The first read that has that value, on some path at least.
    pub read: SpanId,
    /// The first assignment of the value that a run leaves.
    pub assigned: SpanId,
}

/// The items of a process, or its refusal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// Its items; none for a process that drives no signal.
    Items(Vec<ItemId>),
    Refused(RefusalId),
}

/// A process that the stage gives no items for, or a signal, instance or block
/// statement that it does not describe (WS-12).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Refusal {
    pub of: Refused,
    pub reason: Reason,
    /// The place of the construct that causes it.
    pub span: SpanId,
    pub message: String,
    /// What the design does not know, where that is the reason: the
    /// explanation of the design says why.
    pub unknown: Option<UnknownId>,
    /// The drivers that are left without an item.
    pub drivers: Vec<Target>,
}

/// What is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Refused {
    Process(ProcessId),
    Signal(Driven),
    /// An instance: what it is bound to or one of its associations.
    Instance(InstanceId),
    /// A block statement: one of the associations of its ports.
    Block(RegionId),
    /// The assignment to an anonymous signal.
    Anonymous(AnonymousId),
}

/// Why something is refused, in the order of WS-12: of several reasons the
/// first one is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reason {
    Unknown,
    Postponed,
    Foreign,
    SideEffect,
    Force,
    Attribute,
    Type,
    Wait,
    Loop,
    Limit,
    Delay,
    Disconnection,
    Clock,
    Sensitivity,
    Unsettled,
    StateMix,
    StoredOff,
    Activity,
    Resolution,
}

impl Reason {
    /// The word a dump names the reason with.
    pub fn word(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Postponed => "postponed",
            Self::Foreign => "foreign",
            Self::SideEffect => "side_effect",
            Self::Force => "force",
            Self::Attribute => "attribute",
            Self::Type => "type",
            Self::Wait => "wait",
            Self::Loop => "loop",
            Self::Limit => "limit",
            Self::Delay => "delay",
            Self::Disconnection => "disconnection",
            Self::Clock => "clock",
            Self::Sensitivity => "sensitivity",
            Self::Unsettled => "unsettled",
            Self::StateMix => "state_mix",
            Self::StoredOff => "stored_off",
            Self::Activity => "activity",
            Self::Resolution => "resolution",
        }
    }

    /// The code of the diagnostic that reports the refusal.
    pub fn code(self) -> &'static str {
        match self {
            Self::Unknown => "DT0700",
            Self::Postponed => "DT0701",
            Self::Foreign => "DT0702",
            Self::SideEffect => "DT0703",
            Self::Force => "DT0704",
            Self::Attribute => "DT0705",
            Self::Type => "DT0706",
            Self::Wait => "DT0707",
            Self::Loop => "DT0708",
            Self::Limit => "DT0709",
            Self::Delay => "DT0710",
            Self::Disconnection => "DT0711",
            Self::Clock => "DT0712",
            Self::Sensitivity => "DT0713",
            Self::Unsettled => "DT0714",
            Self::StateMix => "DT0715",
            Self::StoredOff => "DT0716",
            Self::Activity => "DT0717",
            Self::Resolution => "DT0718",
        }
    }
}
