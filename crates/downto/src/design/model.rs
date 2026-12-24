//! The typed design a consumer reads.
//!
//! A [`Design`] holds one [`Unit`] per specialisation of a design entity.
//! Each unit owns flat tables of its types, objects, expressions,
//! statements and so on, and refers to their entries by the id types below,
//! so a design of any depth is walked, compared and dropped without
//! recursion. An id is an index into the table of the unit that holds it
//! and means nothing in another unit.
//!
//! A unit holds no byte offset: each entry names a [`SpanId`], and
//! [`DesignUnit::spans`] gives the places in the current texts. An edit that
//! only moves text leaves the [`Unit`] itself equal, and shared, so a
//! consumer can keep what it derived from one.
//!
//! What the tool does not know is an entry of [`Unit::unknowns`], named by a
//! [`Known::Unknown`] exactly where the information is missing, and what a
//! version of the tool does not emit yet is listed in [`Unit::pending`].
//! Nothing is left out in silence. The enumerations are exhaustive on
//! purpose: a consumer that matches them learns of a new form when it
//! compiles.
use crate::base::{FileId, Name};
pub use crate::eval::value::Real;
pub use crate::hir::{BinaryOp, Direction, Mode, UnaryOp};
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
    /// A unit, in [`Design::units`].
    UnitId,
    /// A design entity a unit instantiates, in [`DesignUnit::children`].
    ChildId,
    /// A place, in [`DesignUnit::spans`].
    SpanId,
    /// Something not known, in [`Unit::unknowns`].
    UnknownId,
    /// A subtype, in [`Unit::types`].
    TypeId,
    /// An object, in [`Unit::objects`].
    ObjectId,
    /// An object declared outside the unit, in [`Unit::globals`].
    GlobalId,
    /// A block, in [`Unit::regions`].
    RegionId,
    /// An expression, in [`Unit::exprs`].
    ExprId,
    /// A statement, in [`Unit::stmts`].
    StmtId,
    /// A subprogram, in [`Unit::subprograms`].
    SubprogramId,
}

/// The elaborated design under one root (LRM 14.2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Design {
    /// The source files the spans of the design lie in, by path and library.
    pub files: Vec<File>,
    /// The configuration declaration that is the root, if one is.
    pub configuration: Option<Name>,
    /// The units, each after every unit it instantiates.
    pub units: Vec<DesignUnit>,
    /// The unit of the root design entity; none when an error reported in an
    /// earlier stage keeps the root from being elaborated.
    pub top: Option<UnitId>,
}

/// A source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// The host's id of the file, which the host chose and no dump shows.
    pub id: FileId,
    pub path: Arc<str>,
    pub library: Name,
}

/// A half-open range of bytes of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceSpan {
    /// The index of the file in [`Design::files`].
    pub file: u32,
    pub start: usize,
    pub end: usize,
}

/// A unit with what depends on its place in the texts and in the design.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignUnit {
    pub unit: Arc<Unit>,
    /// The place of each [`SpanId`].
    pub spans: Vec<SourceSpan>,
    /// The diagnostic that explains each entry of [`Unit::unknowns`].
    pub explanations: Vec<Explanation>,
    /// The unit of each [`ChildId`].
    pub children: Vec<UnitId>,
}

impl DesignUnit {
    /// The place of a span id of this unit.
    pub fn span(&self, id: SpanId) -> SourceSpan {
        self.spans[id.index()]
    }
}

/// The diagnostic that says why something is not known. The report the
/// design comes with lists the same diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    pub code: &'static str,
    pub message: String,
    pub span: SourceSpan,
}

/// One specialisation of a design entity: an entity and architecture with
/// the values of its generics, the subtypes of its ports and the bindings
/// of its component instances (LRM 11.7.3, 14.5.2). Instances that agree in
/// all of these share a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub library: Name,
    pub entity: Name,
    pub architecture: Name,
    pub entity_span: SpanId,
    pub architecture_span: SpanId,
    /// The subtypes of the unit, each after the subtypes it is made of.
    pub types: Vec<Type>,
    pub unknowns: Vec<Unknown>,
    /// The generics in the order of the generic clause.
    pub generics: Vec<Generic>,
    /// The ports in the order of the port clause.
    pub ports: Vec<Port>,
    /// The ports, then the declared objects in the order of elaboration.
    pub objects: Vec<Object>,
    /// The objects of packages and of other units that expressions name.
    pub globals: Vec<Global>,
    /// The block of the design entity, then the blocks within it, each
    /// after the block around it.
    pub regions: Vec<Region>,
    pub instances: Vec<Instance>,
    pub processes: Vec<Process>,
    /// The subprograms the unit calls, one per call shape, each after those
    /// it calls unless they call each other.
    pub subprograms: Vec<Subprogram>,
    /// The expressions, each after its operands. Each has one user.
    pub exprs: Vec<Expr>,
    /// The statements, each after the statements within it. Each has one
    /// user.
    pub stmts: Vec<Stmt>,
    /// The user-defined attributes of the unit's named entities.
    pub attributes: Vec<Attribute>,
    /// What this version of the tool leaves out of the unit, whether or not
    /// the design entity has any. A unit is complete when this is empty.
    pub pending: Vec<Part>,
}

impl Unit {
    /// Whether the unit leaves out nothing the format describes. What is
    /// not known is still in [`Unit::unknowns`].
    pub fn is_complete(&self) -> bool {
        self.pending.is_empty()
    }
}

/// A part of a unit that a version of the tool can leave out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    /// The values of the default expressions of the ports.
    PortDefaults,
    /// The objects the design entity declares, and those outside it that
    /// it names.
    DeclaredObjects,
    /// The blocks of block statements and generate statements. The block of
    /// the design entity is always there.
    Regions,
    Instances,
    /// Processes and the statements equivalent to them, with their
    /// expressions.
    Processes,
    Subprograms,
    Attributes,
}

impl Part {
    /// The words a dump names the part with.
    pub fn word(self) -> &'static str {
        match self {
            Self::PortDefaults => "port defaults",
            Self::DeclaredObjects => "declared objects",
            Self::Regions => "nested blocks",
            Self::Instances => "instances",
            Self::Processes => "processes",
            Self::Subprograms => "subprograms",
            Self::Attributes => "attributes",
        }
    }

    /// The requirement of the specification that describes the part.
    pub fn requirement(self) -> &'static str {
        match self {
            Self::PortDefaults => "DS-4",
            Self::DeclaredObjects | Self::Attributes => "DS-5",
            Self::Regions => "DS-6",
            Self::Instances => "DS-7",
            Self::Processes => "DS-8",
            Self::Subprograms => "DS-10",
        }
    }
}

/// Something the tool knows, or the reason it does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Known<T> {
    Known(T),
    Unknown(UnknownId),
}

impl<T> Known<T> {
    /// The known thing.
    pub fn known(&self) -> Option<&T> {
        match self {
            Self::Known(t) => Some(t),
            Self::Unknown(_) => None,
        }
    }
}

/// Something not known. [`DesignUnit::explanations`] holds the diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unknown {
    pub reason: Reason,
    /// What is not known and why, in words.
    pub message: String,
    pub span: SpanId,
}

/// The class of reasons something is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reason {
    /// An error in the design.
    Error,
    /// A port of the root whose subtype leaves an index range open, which
    /// an actual would give (LRM 5.3.2.2).
    Unconstrained,
    /// A legal construct the tool does not elaborate.
    Unsupported,
}

impl Reason {
    /// The word a dump names the reason with.
    pub fn word(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Unconstrained => "unconstrained",
            Self::Unsupported => "unsupported",
        }
    }
}

/// A subtype with its evaluated constraints (LRM 5, 6.3). Entries that are
/// equal are one entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Type {
    /// The declaration of the base type as an expanded name, such as
    /// `ieee.numeric_std.unresolved_unsigned`. Two types are the same type
    /// when their declarations are (LRM 6.2).
    pub base: Arc<str>,
    /// The simple name of the subtype the type mark denotes; none for a
    /// subtype whose constraint is written where it is used.
    pub mark: Option<Name>,
    pub kind: TypeKind,
}

/// The class of a subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeKind {
    /// An enumeration (LRM 5.2.2): its literals by position number, and a
    /// range of position numbers. The encoding is the consumer's choice.
    Enumeration {
        literals: Vec<Name>,
        range: Range,
    },
    Integer {
        range: Range,
    },
    /// A physical type (LRM 5.2.4): its values count the primary unit.
    Physical {
        units: Vec<PhysicalUnit>,
        range: Range,
    },
    Floating {
        range: RealRange,
    },
    /// An array (LRM 5.3.2), one entry of `indexes` per dimension.
    Array {
        indexes: Vec<Index>,
        element: TypeId,
    },
    Record {
        fields: Vec<Field>,
    },
    /// An access type (LRM 5.4). Its designated subtype can come later in
    /// the table, as a record can hold an access to itself.
    Access {
        designated: Known<TypeId>,
    },
    File {
        of: Known<TypeId>,
    },
    Protected,
}

/// A range of integers or position numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Range {
    pub left: i64,
    pub direction: Direction,
    pub right: i64,
}

/// A range of floating-point values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RealRange {
    pub left: Real,
    pub direction: Direction,
    pub right: Real,
}

/// A unit of a physical type, the primary unit first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhysicalUnit {
    pub name: Name,
    /// How many of the primary unit it is.
    pub position: Known<i64>,
}

/// One dimension of an array subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Index {
    /// The index subtype.
    pub ty: TypeId,
    /// The index range.
    pub range: Known<Range>,
}

/// An element of a record type, in the order of declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Field {
    pub name: Name,
    pub ty: TypeId,
}

/// A value. Its type is that of the entry that holds it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Value {
    /// An integer, or the position number of an enumeration or physical
    /// value.
    Integer(i64),
    Real(Real),
    Array(ArrayValue),
    /// The values of the elements in the order of the record type.
    Record(Vec<Value>),
}

/// An array value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArrayValue {
    /// The index range of each dimension.
    pub ranges: Vec<Range>,
    /// The elements from the left bounds on, the last dimension fastest.
    pub elements: Elements,
}

/// The elements of an array value, packed by the element type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Elements {
    /// Position numbers of an enumeration of at most 256 literals.
    Positions(Vec<u8>),
    /// Integers, and position numbers of any other type.
    Integers(Vec<i64>),
    Reals(Vec<Real>),
    /// Arrays and records.
    Composites(Vec<Value>),
}

/// How a signal, or each part of it, gets one value from several sources
/// (LRM 4.6, 6.4.2.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resolution {
    /// Not resolved: it has at most one source.
    Unresolved,
    /// Resolved as a whole by the function with this expanded name.
    Function(Arc<str>),
    /// An array whose elements resolve so.
    Elements(Box<Resolution>),
    /// A record whose elements resolve so, in order.
    Fields(Vec<Resolution>),
    Unknown(UnknownId),
}

/// A generic of the design entity (LRM 6.5.6.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generic {
    pub name: Name,
    pub kind: GenericKind,
    pub span: SpanId,
}

/// What a generic is, with what its actual or default gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenericKind {
    Constant {
        ty: Known<TypeId>,
        value: Known<Value>,
    },
    /// A generic type and the subtype of its actual.
    Type { ty: Known<TypeId> },
    /// A generic subprogram and the subprogram it denotes.
    Subprogram { denotes: Known<Arc<str>> },
    /// A generic package and the package instance it denotes.
    Package { denotes: Known<Arc<str>> },
}

/// A port of the design entity (LRM 6.5.6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    pub object: ObjectId,
    pub mode: Mode,
    /// The value of the default expression (LRM 14.3.5); none without one,
    /// and none for every port while [`Part::PortDefaults`] is pending.
    pub default: Option<Known<Value>>,
}

/// An object of the unit (LRM 6.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub name: Name,
    pub kind: ObjectKind,
    pub ty: Known<TypeId>,
    /// The value of a constant, or the initial or default value a
    /// declaration gives explicitly. None where the implicit initial value
    /// applies (LRM 6.4.2.3, 6.4.2.4), and for a port, whose default is in
    /// [`Port::default`].
    pub value: Option<Known<Value>>,
    /// The block that declares it.
    pub region: RegionId,
    pub span: SpanId,
}

/// The class of an object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectKind {
    /// A port of the design entity: a signal.
    Port {
        resolution: Resolution,
    },
    /// A signal, with the kind of a guarded one (LRM 6.4.2.3).
    Signal {
        resolution: Resolution,
        guarded: Option<SignalKind>,
    },
    Constant,
    /// A variable of a process or subprogram, or a shared one.
    Variable {
        shared: bool,
    },
    File,
    /// The parameter of a loop, which has a value only while it runs.
    LoopParameter,
    /// A formal parameter of a subprogram.
    Parameter,
}

/// The kind of a guarded signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalKind {
    Register,
    Bus,
}

/// An object declared outside the unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Global {
    pub kind: GlobalKind,
    pub ty: Known<TypeId>,
}

/// Where an object outside the unit is declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlobalKind {
    /// A signal or shared variable of a package, by its expanded name.
    Package(Arc<str>),
    /// The object an external name denotes, by its path from the root (LRM
    /// 8.7).
    External(Known<Arc<str>>),
}

/// A block of the unit (LRM 11.2, 14.5.2, 14.5.3). Region 0 is the block of
/// the design entity itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    /// The block around it; none for region 0.
    pub parent: Option<RegionId>,
    /// The label; none for region 0.
    pub label: Option<Name>,
    pub kind: RegionKind,
    pub span: SpanId,
}

/// What a block stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionKind {
    DesignEntity,
    /// A block statement with its guard condition. Its generics are
    /// constants of the region, its ports signals of it.
    Block {
        guard: Option<ExprId>,
        ports: Vec<Connection>,
    },
    /// The block of one value of the parameter of a for generate statement.
    ForGenerate {
        parameter: ObjectId,
    },
    /// The block of the alternative an if or case generate statement
    /// chooses: its label, and its position from 0.
    Alternative {
        label: Option<Name>,
        position: u32,
    },
}

/// A component instantiation statement (LRM 11.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    pub label: Name,
    pub region: RegionId,
    pub binding: Binding,
    pub ports: Vec<Connection>,
    pub span: SpanId,
}

/// What an instance is bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    /// A design entity, instantiated directly or bound to a component.
    Unit {
        unit: ChildId,
        component: Option<Name>,
        /// The configuration declaration it is bound through.
        configuration: Option<Name>,
    },
    /// A component bound to no design entity (LRM 7.3.3, 14.5.4): a black
    /// box with the generics and ports of the component declaration.
    BlackBox {
        component: Name,
        generics: Vec<Generic>,
        ports: Vec<BlackBoxPort>,
    },
    /// An instance that is not elaborated.
    Unknown(UnknownId),
}

/// A port of a component bound to no design entity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlackBoxPort {
    pub name: Name,
    pub mode: Mode,
    pub ty: Known<TypeId>,
    pub span: SpanId,
}

/// One association of a port map (LRM 6.5.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// The port, by its position in the port clause.
    pub port: u32,
    /// The part of the port, outermost first; empty for the whole port.
    pub part: Vec<Selector>,
    /// The conversion a formal part applies to the port's value (6.5.7.1).
    pub conversion: Option<Conversion>,
    /// The actual; none for an open or unassociated port.
    pub actual: Option<ExprId>,
}

/// One step into a composite object with static bounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    /// An index value per dimension.
    Index(Vec<i64>),
    Slice(Range),
    /// A record element by position.
    Field(u32),
}

/// A conversion in an association.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conversion {
    /// A type conversion to this subtype (LRM 9.3.6).
    Type(TypeId),
    /// A conversion function.
    Function(Callee),
}

/// A process statement, or a concurrent statement in the form of its
/// equivalent process (LRM 11.3 to 11.6, 14.5.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    /// The label, or the implicit label `_pN`.
    pub label: Name,
    pub region: RegionId,
    /// The statement as written.
    pub origin: ProcessOrigin,
    pub postponed: bool,
    pub sensitivity: Sensitivity,
    /// The objects its declarative part declares.
    pub locals: Vec<ObjectId>,
    pub body: Vec<StmtId>,
    pub span: SpanId,
}

/// The concurrent statement a process stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProcessOrigin {
    Process,
    Assignment,
    Call,
    Assertion,
}

/// What resumes a process at its implicit final wait statement (LRM 11.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sensitivity {
    /// No sensitivity list: the process waits only where it says so.
    None,
    /// The names of a sensitivity list.
    List(Vec<ExprId>),
    /// The names `all` stands for, or those of the equivalent process of a
    /// concurrent statement.
    Inferred(Vec<ExprId>),
}

/// A sequential statement (LRM 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    pub label: Option<Name>,
    pub kind: StmtKind,
    pub span: SpanId,
}

/// A sequential statement by form. Conditional and selected assignments are
/// the if and case statements they are equivalent to (LRM 10.5.3, 10.5.4,
/// 10.6.3, 10.6.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StmtKind {
    Null,
    Wait {
        on: Vec<ExprId>,
        until: Option<ExprId>,
        timeout: Option<ExprId>,
    },
    Assert {
        condition: ExprId,
        report: Option<ExprId>,
        severity: Option<ExprId>,
    },
    Report {
        message: ExprId,
        severity: Option<ExprId>,
    },
    SignalAssign {
        target: ExprId,
        delay: Delay,
        /// The waveform elements; empty for `unaffected`.
        waveform: Vec<WaveformElement>,
    },
    /// `force`, of the effective value of the signal or of its driving
    /// value (LRM 10.5.2.1).
    Force {
        target: ExprId,
        effective: bool,
        value: ExprId,
    },
    /// `release`, of the same two.
    Release {
        target: ExprId,
        effective: bool,
    },
    VariableAssign {
        target: ExprId,
        value: ExprId,
    },
    Call(Call),
    If {
        /// The condition and statements of each branch in order.
        branches: Vec<(ExprId, Vec<StmtId>)>,
        otherwise: Vec<StmtId>,
    },
    Case {
        /// `case?`, with the matching relation (LRM 10.9).
        matching: bool,
        selector: ExprId,
        alternatives: Vec<Alternative>,
    },
    Loop {
        scheme: Scheme,
        body: Vec<StmtId>,
    },
    /// `next` of the loop this many loops outward, 0 for the innermost.
    Next {
        outward: u32,
        condition: Option<ExprId>,
    },
    /// `exit` of the loop this many loops outward, 0 for the innermost.
    Exit {
        outward: u32,
        condition: Option<ExprId>,
    },
    Return {
        value: Option<ExprId>,
    },
    Unknown(UnknownId),
}

/// The delay mechanism of a signal assignment (LRM 10.5.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delay {
    Transport,
    Inertial { reject: Option<ExprId> },
}

/// `value after time`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaveformElement {
    /// The value; none for `null`, which turns a driver off.
    pub value: Option<ExprId>,
    pub after: Option<ExprId>,
}

/// An alternative of a case statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternative {
    pub choices: Vec<Choice>,
    pub body: Vec<StmtId>,
}

/// A choice of a case statement or an array aggregate, evaluated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Value(Value),
    Range(Range),
    /// A record element by position.
    Field(u32),
    Others,
    /// The one choice of an aggregate that is not static (LRM 9.3.3.3).
    Expr(ExprId),
}

/// How often a loop runs (LRM 10.10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scheme {
    Forever,
    While(ExprId),
    For { parameter: ObjectId, range: Bounds },
}

/// A discrete range whose bounds need not be static.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bounds {
    Static(Range),
    Dynamic {
        left: ExprId,
        direction: Direction,
        right: ExprId,
    },
}

/// An expression with its subtype. An expression whose value is known at
/// elaboration is a [`ExprKind::Value`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub ty: Known<TypeId>,
    pub kind: ExprKind,
    pub span: SpanId,
}

/// An expression by form (LRM 8, 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    Value(Value),
    Object(ObjectId),
    Global(GlobalId),
    /// An indexed name, one index per dimension.
    Index {
        prefix: ExprId,
        indexes: Vec<ExprId>,
    },
    Slice {
        prefix: ExprId,
        range: Bounds,
    },
    /// A record element by position.
    Field {
        prefix: ExprId,
        field: u32,
    },
    /// The object an access value designates.
    Dereference(ExprId),
    /// A predefined attribute of a signal or other name that has no value
    /// at elaboration, such as `event` (LRM 16.2).
    Attribute {
        prefix: ExprId,
        attribute: Name,
        argument: Option<ExprId>,
    },
    /// A predefined operation or one of an IEEE package.
    Operation {
        operation: Operation,
        operands: Vec<ExprId>,
    },
    Call(Call),
    /// An aggregate (LRM 9.3.3).
    Aggregate(Vec<(Vec<Choice>, ExprId)>),
    /// A type conversion, or an implicit subtype conversion, to the type of
    /// the expression (LRM 9.3.6).
    Convert(ExprId),
    /// A qualified expression, which checks its operand (LRM 9.3.5).
    Qualify(ExprId),
    /// An allocator with the initial value, if any (LRM 9.3.7).
    Allocate(Option<ExprId>),
    Unknown(UnknownId),
}

/// Which operation an operator or call denotes, decided by the declaration
/// overload resolution chose and never by its name alone. A user's
/// declaration is a [`Call`], whatever its name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Operation {
    /// A predefined operator of the types of its operands (LRM 9.2).
    Unary(UnaryOp),
    /// A predefined operator of the types of its operands (LRM 9.2).
    Binary(BinaryOp),
    /// Another predefined function, such as `minimum` (LRM 5.2.6, 5.3.2.4).
    Predefined(Name),
    /// A function the bundled IEEE package declares (LRM 16.7, 16.8).
    Package {
        /// The package's simple name, such as `numeric_std`.
        package: Name,
        /// The function, such as `"+"` or `shift_left`.
        function: Name,
        /// The base types of its parameters and of its result as the
        /// package declares them, which tell overloads apart.
        parameters: Vec<Arc<str>>,
        result: Arc<str>,
    },
}

/// A call of a subprogram that is no [`Operation`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub callee: Callee,
    /// The actual of each parameter in the order of declaration, defaults
    /// included; none for `open` where no default applies.
    pub arguments: Vec<Option<ExprId>>,
}

/// The subprogram a call names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Callee {
    Subprogram(SubprogramId),
    Unknown(UnknownId),
}

/// A subprogram for one call shape: its body with the subtypes of its
/// parameters, in particular their index ranges, taken from the call (LRM
/// 4.2.2, 5.3.2.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subprogram {
    /// The declaration as an expanded name.
    pub name: Arc<str>,
    pub kind: SubprogramKind,
    pub parameters: Vec<Parameter>,
    /// The objects its declarative part declares.
    pub locals: Vec<ObjectId>,
    /// The statements; unknown for a foreign subprogram (LRM 20.1).
    pub body: Known<Vec<StmtId>>,
    pub span: SpanId,
}

/// Whether a subprogram is a function or a procedure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubprogramKind {
    Function { pure: bool, result: Known<TypeId> },
    Procedure,
}

/// A formal parameter (LRM 4.2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parameter {
    pub object: ObjectId,
    pub class: ParameterClass,
    pub mode: Mode,
}

/// The class of a formal parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParameterClass {
    Constant,
    Signal,
    Variable,
    File,
}

/// A user-defined attribute a specification gives an entity of the unit
/// (LRM 7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: Name,
    pub of: Attributed,
    pub ty: Known<TypeId>,
    pub value: Known<Value>,
    pub span: SpanId,
}

/// What an attribute belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attributed {
    Entity,
    Architecture,
    Object(ObjectId),
    /// An instance, by its position in [`Unit::instances`].
    Instance(u32),
    /// A process, by its position in [`Unit::processes`].
    Process(u32),
    Region(RegionId),
    Subprogram(SubprogramId),
    /// A type, by the expanded name of its declaration.
    Type(Arc<str>),
    /// An enumeration literal, by its type and position number.
    Literal(Arc<str>, i64),
}
