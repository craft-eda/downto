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
//! consumer can keep what it derived from one. A unit names the units it
//! instantiates only by [`ChildId`], so two units that differ in their
//! bindings alone can have equal `Unit`s: a consumer keys what depends on the
//! instantiated units by [`DesignUnit::children`] too.
//!
//! What the tool does not know is an entry of [`Unit::unknowns`], named by a
//! [`Known::Unknown`] exactly where the information is missing, and what a
//! version of the tool does not emit yet is listed in [`Unit::pending`].
//! Nothing is left out in silence. The enumerations are exhaustive on
//! purpose: a consumer that matches them learns of a new form when it
//! compiles.
use crate::base::{FileId, Name};
use std::fmt::Write as _;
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
    /// The design entity of one instance of a unit, in
    /// [`DesignUnit::children`].
    ChildId,
    /// A place, in [`DesignUnit::spans`].
    SpanId,
    /// Something not known, in [`Unit::unknowns`].
    UnknownId,
    /// A declaration, in [`Unit::declarations`].
    DeclarationId,
    /// A subtype, in [`Unit::types`].
    TypeId,
    /// An object, in [`Unit::objects`].
    ObjectId,
    /// An object declared outside the unit, in [`Unit::globals`].
    GlobalId,
    /// A block, in [`Unit::regions`].
    RegionId,
    /// An instance, in [`Unit::instances`].
    InstanceId,
    /// A process, in [`Unit::processes`].
    ProcessId,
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DesignUnit {
    pub unit: Arc<Unit>,
    /// The place of each [`SpanId`].
    pub spans: Vec<SourceSpan>,
    /// The diagnostic that explains each entry of [`Unit::unknowns`].
    pub explanations: Vec<Explanation>,
    /// The unit of each [`ChildId`]: one for each instance bound to a design
    /// entity, in the order of [`Unit::instances`]. It is not part of the
    /// [`Unit`].
    pub children: Vec<UnitId>,
}

impl DesignUnit {
    /// The place of a span id of this unit.
    pub fn span(&self, id: SpanId) -> SourceSpan {
        self.spans[id.index()]
    }

    /// The library, entity and architecture of the unit, as in
    /// `work.top(rtl)`.
    pub fn name(&self) -> String {
        let u = &self.unit;
        format!("{}.{}({})", u.library, u.entity, u.architecture)
    }
}

/// The diagnostic that says why something is not known. The report the
/// design comes with lists the same diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Explanation {
    pub reason: Reason,
    pub code: &'static str,
    pub message: String,
    pub span: SourceSpan,
}

/// One specialisation of a design entity: an entity and architecture with
/// the values of its generics, the subtypes of its ports and the bindings
/// of its component instances (LRM 11.7.3, 14.5.2). Instances that agree in
/// all of these share a unit, except that one with a generic or port that is
/// not known has its own, and that a generic which denotes a declaration of
/// a design entity ties the unit to one elaboration of the block that
/// declares it (DS-2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unit {
    pub library: Name,
    pub entity: Name,
    pub architecture: Name,
    pub entity_span: SpanId,
    pub architecture_span: SpanId,
    /// The declarations outside the unit's own tables that it names: of
    /// types, subtypes, subprograms, packages, components and attributes, and
    /// what else an attribute belongs to. Two entries are two declarations. Each stands after those its path names.
    pub declarations: Vec<Declaration>,
    /// The subtypes of the unit, each after the subtypes it is made of.
    pub types: Vec<Type>,
    pub unknowns: Vec<Unknown>,
    /// The generics in the order of the generic clause.
    pub generics: Vec<Generic>,
    /// The ports in the order of the port clause.
    pub ports: Vec<Port>,
    /// The generic constants, those of generic packages included, the ports,
    /// then the declared objects in the order of elaboration.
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
    /// The expressions, each after its operands. Each has one user, but for
    /// the target and the pulse rejection limit of a conditional, selected
    /// or guarded assignment, which every assignment it consists of has.
    pub exprs: Vec<Expr>,
    /// The statements, each after the statements within it. Each has one
    /// user.
    pub stmts: Vec<Stmt>,
    /// The user-defined attributes of what the unit declares, and of the
    /// declarations it names.
    pub attributes: Vec<Attribute>,
    /// What this version of the tool leaves out of the unit or gives only in
    /// part, whether or not the design entity has any. A unit is complete
    /// when this is empty.
    pub pending: Vec<Part>,
}

impl Unit {
    /// Whether the unit leaves out nothing the format describes. What is
    /// not known is still in [`Unit::unknowns`].
    pub fn is_complete(&self) -> bool {
        self.pending.is_empty()
    }

    /// The library and path of a declaration written out, such as
    /// `work.p.f[std.standard.bit return std.standard.bit]`: the identity of
    /// the declaration as a text that means the same in every unit and
    /// design. A type of the generic list of a subprogram is `<t>` in its
    /// signature, a signature that is not known `[?]`, and a homograph after
    /// the first has its number, as in `f[?]#2`.
    pub fn expanded_name(&self, id: DeclarationId) -> String {
        expanded_name(&self.declarations, id)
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

/// Something the tool knows, or the entry that says what is not known.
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

/// Something not known. [`DesignUnit::explanations`] says why.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unknown {
    /// What is not known, in words, such as `the subtype of port d`.
    pub what: String,
    pub span: SpanId,
}

/// The class of reasons something is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reason {
    /// An error in the design, which the explanation is.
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

/// A declaration a unit names. It is identified by the way to it from its
/// library, through the package instances it is seen through: the
/// declarations of two instances of one package are distinct (LRM 4.9, 6.2).
/// An overloaded declaration has its signature in the path (LRM 4.5.3).
///
/// Two declarations of one unit are the same exactly when they are one
/// entry. Across units and designs, [`Unit::expanded_name`] writes the path
/// out: equal names are the same declaration in every design of the same
/// sources. The name survives an edit that adds, removes or moves other
/// declarations, overloads included, with the exception
/// [`Segment::Name::homograph`] describes. It changes when the declaration,
/// something around it, or the base type of a parameter or result is
/// renamed or moved to another region.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Declaration {
    pub library: Name,
    /// From the design unit to the declaration itself.
    pub path: Vec<Segment>,
    /// For a declaration of a package instance, the declaration of the
    /// uninstantiated package it stands for.
    pub uninstantiated: Option<DeclarationId>,
    pub span: SpanId,
}

/// See [`Unit::expanded_name`].
pub(super) fn expanded_name(declarations: &[Declaration], id: DeclarationId) -> String {
    let d = &declarations[id.index()];
    let mut text = d.library.to_string();
    for s in &d.path {
        let _ = match s {
            Segment::Name {
                name,
                signature,
                homograph,
            } => {
                let _ = write!(text, ".{name}");
                if let Some(s) = signature {
                    write_signature(declarations, s, &mut text);
                }
                match homograph {
                    0 => Ok(()),
                    n => write!(text, "#{}", n + 1),
                }
            }
            Segment::Architecture(a) => write!(text, "({a})"),
            Segment::Body => write!(text, "(body)"),
            Segment::Alternative { label: Some(l), .. } => write!(text, ".<alternative {l}>"),
            Segment::Alternative {
                label: None,
                position,
            } => write!(text, ".<alternative #{position}>"),
            Segment::Unlabelled(n) => write!(text, ".<unlabelled {n}>"),
        };
    }
    text
}

fn write_signature(declarations: &[Declaration], s: &Signature, text: &mut String) {
    let Signature::Types { parameters, result } = s else {
        text.push_str("[?]");
        return;
    };
    let of = |t: &SignatureType| match t {
        SignatureType::Declared(d) => expanded_name(declarations, *d),
        SignatureType::Generic(path) => {
            let path: Vec<&str> = path.iter().map(|n| n.as_str()).collect();
            format!("<{}>", path.join("."))
        }
    };
    let list: Vec<String> = parameters.iter().map(of).collect();
    let _ = write!(text, "[{}", list.join(", "));
    if let Some(r) = result {
        let gap = if list.is_empty() { "" } else { " " };
        let _ = write!(text, "{gap}return {}", of(r));
    }
    text.push(']');
}

/// One step of the path of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Segment {
    /// A design unit, or a declaration or label in the region before it.
    Name {
        name: Name,
        /// What tells overloaded declarations of the name apart: of a
        /// subprogram, an enumeration literal or an alias of one of these.
        /// None for any other declaration, whose name is its own in the
        /// region (LRM 12.3).
        signature: Option<Signature>,
        /// Which of the declarations with this name and signature in the
        /// region it is, from 0 in the order of the source. It is above 0
        /// only where an error declares one twice or leaves the signatures
        /// unknown, and for generic subprograms that differ in nothing but
        /// their own generic types. Only there does a declaration added
        /// before it change the identity of this one.
        homograph: u32,
    },
    /// An architecture of the entity before it.
    Architecture(Name),
    /// The body of the package or package instance before it.
    Body,
    /// The alternative of the if or case generate statement before it whose
    /// block declares what follows (LRM 11.8): its label, and its position
    /// from 0. Two alternatives can declare the same name.
    Alternative { label: Option<Name>, position: u32 },
    /// A process, block or loop without a label, by its position among
    /// those in the region before it, from 0.
    Unlabelled(u32),
}

/// The parameter and result types of an overloaded declaration (LRM 4.5.3).
/// Those of a declaration of a package instance are the types the
/// uninstantiated package declares it with: two generic types that tell two
/// subprograms apart can have the same actual (LRM 12.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Signature {
    Types {
        /// The base type of each parameter; none for a literal.
        parameters: Vec<SignatureType>,
        /// The base type of the result; none for a procedure.
        result: Option<SignatureType>,
    },
    /// The declaration has no profile, because the type of a parameter or
    /// of the result is not known.
    Unknown,
}

/// A type in a [`Signature`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SignatureType {
    /// A type, by an entry before the one the signature belongs to.
    Declared(DeclarationId),
    /// A type the generic list of the subprogram itself declares, by the
    /// names that lead to it from the subprogram: a generic type, or a type
    /// of a generic package (LRM 4.2.1, 6.5.3, 6.5.5).
    Generic(Vec<Name>),
}

/// A subtype with its evaluated constraints (LRM 5, 6.3). Entries that are
/// equal are one entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Type {
    pub base: BaseType,
    /// The type or subtype declaration the type mark denotes; none for a
    /// subtype whose constraint is written where it is used, or comes from
    /// a value or an actual.
    pub mark: Option<DeclarationId>,
    pub kind: TypeKind,
}

/// The base type of a subtype (LRM 5.1). Two types are the same type when
/// their declarations are (LRM 6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BaseType {
    Declared(DeclarationId),
    UniversalInteger,
    UniversalReal,
}

/// The class of a subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeKind {
    /// An enumeration (LRM 5.2.2): its literals by position number, and a
    /// range of position numbers. The encoding is the consumer's choice.
    Enumeration {
        literals: Vec<Name>,
        range: Bounds,
    },
    Integer {
        range: Bounds,
    },
    /// A physical type (LRM 5.2.4): its values count the primary unit.
    Physical {
        units: Vec<PhysicalUnit>,
        range: Bounds,
    },
    Floating {
        range: Bounds<Real>,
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

/// The direction of a range (LRM 5.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    To,
    Downto,
}

/// A range of integers or position numbers, or of floating-point values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Range<T = i64> {
    pub left: T,
    pub direction: Direction,
    pub right: T,
}

/// A range with a bound that is not known before the design runs, such as
/// one that reads a parameter or a signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DynamicRange {
    Bounds {
        left: ExprId,
        direction: Direction,
        right: ExprId,
    },
    /// The attribute RANGE of an array, or REVERSE_RANGE (LRM 16.2).
    Attribute {
        prefix: ExprId,
        /// The dimension, from 0.
        dimension: u32,
        reverse: bool,
    },
}

/// The range of a scalar subtype, slice or loop. The expressions of the
/// dynamic range of a slice or loop are evaluated where the name or statement
/// is. Those of a subtype, its index ranges included, read only constants,
/// index ranges and [`ObjectKind::Bound`], so they have the value that they had
/// at the elaboration of the declaration wherever it is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bounds<T = i64> {
    Static(Range<T>),
    Dynamic(DynamicRange),
}

/// A floating-point value, IEEE 754 binary64 (LRM 5.2.5.1), compared by its
/// bits. There is one zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Real(u64);

impl Real {
    pub fn new(value: f64) -> Self {
        Self(if value == 0.0 { 0 } else { value.to_bits() })
    }

    pub fn get(self) -> f64 {
        f64::from_bits(self.0)
    }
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
    pub range: IndexRange,
}

/// An index range (LRM 5.3.2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IndexRange {
    Static(Range),
    Dynamic(DynamicRange),
    /// Undefined in the subtype, as in the designated subtype of an access
    /// to an unconstrained array, whose objects each have their own, in the
    /// actual of a generic type, or in the type of the values of a file. It
    /// is so too in a constant whose value, a parameter whose argument, and a
    /// function result that has its range only when the design runs. The
    /// subtype of any other object is never open.
    Open,
    Unknown(UnknownId),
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
    /// The access value that designates no object (LRM 5.4.1). No other
    /// access value outlives the evaluation that made it.
    Null,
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
    /// Values of any other element type.
    Values(Vec<Value>),
}

/// How a signal, or each part of it, gets one value from several sources
/// (LRM 4.6, 6.4.2.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resolution {
    /// Not resolved: it has at most one source.
    Unresolved,
    /// Resolved as a whole by this function.
    Function(DeclarationId),
    /// An array whose elements resolve so.
    Elements(Box<Resolution>),
    /// A record whose elements resolve so, in order.
    Fields(Vec<Resolution>),
    Unknown(UnknownId),
}

/// A generic of the design entity, of a block statement or of a package
/// (LRM 6.5.6.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Generic {
    pub name: Name,
    pub kind: GenericKind,
    pub span: SpanId,
}

/// What a generic is, with what its actual or default gives it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GenericKind {
    /// A generic constant: the object that has its subtype and value.
    Constant(ObjectId),
    /// A generic type and the subtype of its actual.
    Type(Known<TypeId>),
    /// A generic subprogram and the subprogram it denotes.
    Subprogram(Known<SubprogramActual>),
    /// A generic package and the package instance it denotes.
    Package(Known<PackageActual>),
}

/// The subprogram a generic subprogram denotes (LRM 6.5.4, 14.3.3.4), named
/// by its declaration: an entry of [`Unit::subprograms`] is a subprogram for
/// one call shape, which a generic map does not have. A call through the
/// generic subprogram is a call of this subprogram.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SubprogramActual {
    /// A declared subprogram. One declared in a design entity around the unit
    /// is named by the way to its declaration. Units whose generics are equal
    /// are one unit, also where they are instantiated in different instances
    /// of that design entity.
    Declared(DeclarationId),
    /// A predefined operation of a type (LRM 5.2.6, 5.3.2.4, 9.2).
    Predefined {
        /// The type whose declaration implies the operation.
        of: BaseType,
        operation: Operation,
    },
}

/// The package instance a generic package denotes (LRM 6.5.5, 14.3.3.5).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PackageActual {
    /// An instance whose declarations are the same wherever the unit is
    /// instantiated: one of a library or of a library package, or one of a
    /// design entity whose generic map reads nothing of its instance.
    Library(DeclarationId),
    /// Any other instance declared in a design entity around the unit. Its
    /// declarations are named through the generic package.
    Local {
        /// The uninstantiated package.
        package: DeclarationId,
        /// Its generics, in the order of its generic clause.
        generics: Vec<Generic>,
    },
}

/// The mode of a port or parameter (LRM 6.5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    In,
    Out,
    Inout,
    Buffer,
    Linkage,
}

/// A port of the design entity or of a block statement (LRM 6.5.6.3). The
/// value of its default expression is the initial value of its object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Port {
    pub object: ObjectId,
    pub mode: Mode,
}

/// An object of the unit (LRM 6.4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Object {
    pub name: Name,
    pub kind: ObjectKind,
    pub ty: Known<TypeId>,
    /// The value of a constant, or the initial or default value a
    /// declaration gives explicitly. None where the implicit initial value
    /// applies (LRM 6.4.2.3, 6.4.2.4), and for every port while
    /// [`Part::PortDefaults`] is pending.
    pub init: Option<Init>,
    /// The block that declares it, or that holds the process or subprogram
    /// that does.
    pub region: RegionId,
    /// The package or package instance of the unit it is declared in, or the
    /// body of one, itself declared in that block; none for an object declared
    /// in the block.
    pub package: Option<DeclarationId>,
    pub span: SpanId,
}

/// The initial value of an object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Init {
    /// Evaluated once, by elaboration.
    Value(Known<Value>),
    /// Evaluated each time the declaration is elaborated, in the order of the
    /// declarations: once for a process, at each call for a subprogram (LRM
    /// 14.5.5, 14.6).
    Expr(ExprId),
}

/// The class of an object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    /// A port: a signal.
    Port { resolution: Resolution },
    /// A signal, with the kind of a guarded one (LRM 6.4.2.3).
    Signal {
        resolution: Resolution,
        guarded: Option<SignalKind>,
    },
    /// A constant, a generic constant or a generate parameter.
    Constant,
    /// A variable of a process or subprogram, or a shared one.
    Variable { shared: bool },
    /// A file with what its declaration opens it with (LRM 6.4.2.5).
    File { open: Option<FileOpen> },
    /// The parameter of a loop, which has a value only while it runs.
    LoopParameter,
    /// A formal parameter of a subprogram.
    Parameter,
    /// A bound of the subtype of a declaration in a subprogram, or an array
    /// whose index range that has, where the source gives it with an expression
    /// that can have another value later. It has its initial value, taken when
    /// the declaration is elaborated, for as long as the call runs (LRM
    /// 14.4.2.4, 14.6). The source has no such object. The name says what it is
    /// of, such as `a'left` or `r.f'right`.
    Bound,
}

/// The file open information of a file declaration (LRM 6.4.2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileOpen {
    pub logical_name: ExprId,
    pub kind: Option<ExprId>,
}

/// The kind of a guarded signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalKind {
    Register,
    Bus,
}

/// An object declared outside the unit, once however often it is named.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Global {
    pub origin: GlobalOrigin,
    pub kind: ObjectKind,
    pub ty: Known<TypeId>,
    /// As for an [`Object`]. One of a signal that an external name denotes is
    /// where the object is, and absent here.
    pub init: Option<Init>,
    /// The declaration of the object, or the external name.
    pub span: SpanId,
}

/// Where an object outside the unit is declared.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GlobalOrigin {
    /// In a package.
    Package(DeclarationId),
    /// Where an external name says (LRM 8.7): the labels from the root of
    /// the design to the object, with the values of generate parameters, as
    /// the attribute PATH_NAME spells them.
    External(Known<Arc<str>>),
}

/// A block of the unit (LRM 11.2, 14.5.2, 14.5.3). Region 0 is the block of
/// the design entity itself.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Region {
    /// The block around it; none for region 0.
    pub parent: Option<RegionId>,
    /// The label; none for region 0.
    pub label: Option<Name>,
    pub kind: RegionKind,
    /// What package instances of the block declare that is beyond the limit
    /// on package instances (DS-14), and so not among the objects.
    pub undeclared: Option<UnknownId>,
    pub span: SpanId,
}

/// What a block stands for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RegionKind {
    DesignEntity,
    /// A block statement with its guard condition and header.
    Block {
        guard: Option<Guard>,
        generics: Vec<Generic>,
        ports: Vec<Port>,
        /// The port map, by position in `ports`.
        connections: Vec<Connection>,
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
    /// A block or generate statement elaboration stopped at, or the
    /// blocks of a generate statement after the last one elaborated. It
    /// declares and holds nothing.
    Unknown(UnknownId),
}

/// The guard condition of a block statement (LRM 11.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Guard {
    /// The implicit signal GUARD, which has the value of the condition.
    pub signal: ObjectId,
    pub condition: ExprId,
}

/// A component instantiation statement (LRM 11.7).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Instance {
    pub label: Name,
    pub region: RegionId,
    pub binding: Binding,
    /// The associations of the ports of the unit, or of the component of a
    /// black box; empty for an instance that is not elaborated.
    pub connections: Vec<Connection>,
    pub span: SpanId,
}

/// What an instance is bound to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Binding {
    /// A design entity, instantiated directly or bound to a component.
    Unit {
        unit: ChildId,
        component: Option<DeclarationId>,
        /// The configuration declaration it is bound through.
        configuration: Option<DeclarationId>,
    },
    /// A component bound to no design entity (LRM 7.3.3, 14.5.4): a black
    /// box with the generics and ports of the component declaration.
    BlackBox {
        component: DeclarationId,
        generics: Vec<BlackBoxGeneric>,
        ports: Vec<BlackBoxPort>,
    },
    /// An instance that is not elaborated.
    Unknown(UnknownId),
}

/// A generic of a component bound to no design entity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlackBoxGeneric {
    pub name: Name,
    pub kind: BlackBoxGenericKind,
    pub span: SpanId,
}

/// What a generic of a black box is, with what its actual or default gives
/// it. It is no object of the unit: a [`GenericKind`] differs in its
/// constants.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BlackBoxGenericKind {
    Constant {
        ty: Known<TypeId>,
        value: Known<Value>,
    },
    Type(Known<TypeId>),
    Subprogram(Known<SubprogramActual>),
    /// A generic package, by the instance it denotes.
    Package(Known<DeclarationId>),
}

/// A port of a component bound to no design entity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlackBoxPort {
    pub name: Name,
    pub mode: Mode,
    pub ty: Known<TypeId>,
    /// The value of the default expression.
    pub default: Option<Known<Value>>,
    pub span: SpanId,
}

/// One association of a port map (LRM 6.5.7), from the port of the bound
/// entity to the actual of the instance: the port map of the binding and
/// that of the instance, one after the other, are one connection. The
/// elements of the part of the port match those of the actual from the left,
/// and an actual can have more of them than the port (LRM 6.5.7.1, 9.2.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Connection {
    /// The port, by its position in the port clause.
    pub port: u32,
    /// The part of the port, outermost first; empty for the whole port.
    pub part: Vec<Selector>,
    /// The conversions of the formal parts, applied to the value of the
    /// port in this order on its way to the actual (LRM 6.5.7.1).
    pub conversions: Vec<Conversion>,
    /// The actual, with the conversions of the actual parts around it; none
    /// for an open or unassociated port, which has its default. Where a
    /// port of the component of mode `in` is open and has a default, that
    /// value.
    pub actual: Option<ExprId>,
}

/// One step into a composite object with static bounds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Selector {
    /// An index value per dimension.
    Index(Vec<i64>),
    Slice(Range),
    /// A record element by position.
    Field(u32),
}

/// A conversion in the formal part of an association.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Conversion {
    /// A type conversion to this subtype (LRM 9.3.6).
    Type(TypeId),
    /// A conversion function, called with the one value.
    Function(Callee),
}

/// A process statement, or a concurrent statement in the form of its
/// equivalent process (LRM 11.3 to 11.6, 14.5.5).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Process {
    /// The label, or none where the source gives none.
    pub label: Option<Name>,
    pub region: RegionId,
    /// The statement as written.
    pub origin: ProcessOrigin,
    pub postponed: bool,
    pub sensitivity: Sensitivity,
    /// The signals that an inferred sensitivity does not have by the text, as
    /// they are in an index expression in the prefix of a selected name or a
    /// slice name: `i` in `mem(i).data` (LRM 10.2). The process waits for them
    /// too, unless the text is taken literally (DT0921).
    pub also: Vec<ExprId>,
    /// The objects its declarative part declares, those of its packages
    /// included. The parameter of a loop is named by the loop.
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
    /// A PSL directive (LRM 11.1), which is not lowered: the body is
    /// unknown.
    Psl,
}

/// What resumes a process at its implicit final wait statement (LRM 11.3).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Sensitivity {
    /// No sensitivity list: the process waits only where it says so.
    None,
    /// The names of a sensitivity list.
    List(Vec<ExprId>),
    /// The names `all` stands for, or those of the equivalent process of a
    /// concurrent statement. A process with none is never resumed.
    Inferred(Vec<ExprId>),
}

/// A sequential statement (LRM 10).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Stmt {
    pub label: Option<Name>,
    pub kind: StmtKind,
    pub span: SpanId,
}

/// A sequential statement by form. Conditional and selected assignments are
/// the if and case statements they are equivalent to (LRM 10.5.3, 10.5.4,
/// 10.6.3, 10.6.4).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StmtKind {
    Null,
    /// A wait statement (LRM 10.2).
    Wait {
        /// The names of the sensitivity clause or, without one, those the
        /// condition reads.
        on: Vec<ExprId>,
        /// What the process waits for besides, as [`Process::also`]; nothing
        /// with a sensitivity clause.
        also: Vec<ExprId>,
        until: Option<ExprId>,
        timeout: Option<ExprId>,
    },
    /// An assertion with the message and severity the source gives; the
    /// defaults are those of LRM 10.3.
    Assert {
        condition: ExprId,
        report: Option<ExprId>,
        severity: Option<ExprId>,
    },
    /// A report statement (LRM 10.4).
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
    /// A procedure call (LRM 10.7).
    Call(Call),
    If {
        /// The branches with a condition, in order.
        branches: Vec<Branch>,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Delay {
    Transport,
    Inertial { reject: Option<ExprId> },
}

/// `value after time`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WaveformElement {
    /// The value; none for `null`, which turns a driver off.
    pub value: Option<ExprId>,
    pub after: Option<ExprId>,
}

/// A branch of an if statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Branch {
    pub condition: ExprId,
    pub body: Vec<StmtId>,
}

/// An alternative of a case statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Alternative {
    pub choices: Vec<Choice>,
    pub body: Vec<StmtId>,
}

/// A choice of a case statement or an array aggregate, evaluated.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Choice {
    Value(Value),
    Range(Range),
    /// A record element by position.
    Field(u32),
    Others,
    /// The one choice of an aggregate that is not static (LRM 9.3.3.3).
    Expr(ExprId),
    /// That choice where it is a range.
    Dynamic(DynamicRange),
}

/// How often a loop runs (LRM 10.10).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Scheme {
    Forever,
    While(ExprId),
    /// The parameter is of the base type of the range. A dynamic range is
    /// evaluated once, when the loop begins.
    For {
        parameter: ObjectId,
        range: Bounds,
    },
}

/// An expression with its subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Expr {
    pub ty: Known<TypeId>,
    pub kind: ExprKind,
    pub span: SpanId,
}

/// An expression by form (LRM 8, 9). An expression whose value elaboration
/// knows is a [`ExprKind::Value`], except the name of a whole composite
/// constant: that stays [`ExprKind::Object`] or [`ExprKind::Global`],
/// whose entry has the value once, however often it is read.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
    /// A predefined attribute that has no value at elaboration, such as
    /// `event` (LRM 16.2).
    Attribute {
        prefix: ExprId,
        attribute: Name,
        argument: Option<ExprId>,
    },
    /// An operator or a function call.
    Call(Call),
    /// An aggregate (LRM 9.3.3).
    Aggregate(Vec<Association>),
    /// A type conversion, or an implicit subtype conversion, to the type of
    /// the expression (LRM 9.3.6). An object named through an alias with
    /// other index ranges than its own is that object, converted so (LRM
    /// 6.6.2): such a conversion can be a target too.
    Convert(ExprId),
    /// A qualified expression, which checks its operand (LRM 9.3.5).
    Qualify(ExprId),
    /// An allocator with the initial value, if any (LRM 9.3.7).
    Allocate(Option<ExprId>),
    Unknown(UnknownId),
}

/// An element association of an aggregate.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Association {
    pub choices: Vec<Choice>,
    pub value: ExprId,
}

/// A call of a subprogram, or an operation applied to its operands.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Call {
    pub callee: Callee,
    /// The protected object whose method is called (LRM 5.6.2); none for
    /// any other subprogram, and for a call from another method of the same
    /// object.
    pub object: Option<ExprId>,
    /// The actual of each parameter in the order of declaration, defaults
    /// included; none for `open` where no default applies.
    pub arguments: Vec<Option<ExprId>>,
}

/// What a call calls.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Callee {
    Subprogram(SubprogramId),
    /// An operation the consumer implements: its body is not given.
    Operation(Operation),
    Unknown(UnknownId),
}

/// An operation known by its identity, decided by the declaration overload
/// resolution chose and never by its name alone. A user's declaration is a
/// [`Callee::Subprogram`], whatever its name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Operation {
    /// A predefined operator of the type of its operand (LRM 9.2).
    Unary(UnaryOp),
    /// A predefined operator of the types of its operands (LRM 9.2).
    Binary(BinaryOp),
    /// Another predefined function or procedure, such as `minimum` (LRM
    /// 5.2.6, 5.3.2.4), `deallocate` (LRM 5.4.3) or `file_open` (LRM 5.5.2).
    Predefined(Name),
    /// A predefined attribute that is a function of the scalar subtype `of`,
    /// such as `pos` (LRM 16.2.2).
    Attribute { of: TypeId, attribute: Name },
    /// A subprogram of a bundled IEEE package (LRM 16.7, 16.8).
    Package {
        declaration: DeclarationId,
        /// The type marks of its parameters and of the result, none for a
        /// procedure, as the package declares them: they tell overloads
        /// apart.
        parameters: Vec<DeclarationId>,
        result: Option<DeclarationId>,
    },
}

/// A predefined unary operator (LRM 9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    /// `??`
    Condition,
    Plus,
    Minus,
    Abs,
    Not,
    And,
    Or,
    Nand,
    Nor,
    Xor,
    Xnor,
}

/// A predefined binary operator (LRM 9.2). `Match...` are the matching
/// relations, such as `?=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOp {
    And,
    Or,
    Nand,
    Nor,
    Xor,
    Xnor,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    MatchEq,
    MatchNe,
    MatchLt,
    MatchLe,
    MatchGt,
    MatchGe,
    Sll,
    Srl,
    Sla,
    Sra,
    Rol,
    Ror,
    Add,
    Sub,
    Concat,
    Mul,
    Div,
    Mod,
    Rem,
    Pow,
}

/// A subprogram for one call shape (DS-10): its body with the subtypes its
/// parameters take from the call, and the values of the arguments a subtype
/// or loop range in it depends on (LRM 4.2.2, 5.3.2.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subprogram {
    pub declaration: DeclarationId,
    /// Where it is declared, when that is within the unit: what it reads
    /// and assigns besides its parameters belongs to that place, so a
    /// subprogram declared in two blocks is two subprograms. None for one
    /// of a package.
    pub within: Option<Scope>,
    pub kind: SubprogramKind,
    pub parameters: Vec<Parameter>,
    /// The objects its declarative part declares, in the order of their
    /// elaboration, after the bounds that its parameters have.
    pub locals: Vec<ObjectId>,
    pub body: Body,
    pub span: SpanId,
}

/// A place in the unit that declares a subprogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    Region(RegionId),
    Process(ProcessId),
    Subprogram(SubprogramId),
}

/// Whether a subprogram is a function or a procedure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubprogramKind {
    Function { pure: bool, result: Known<TypeId> },
    Procedure,
}

/// What a subprogram does when it is called.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Body {
    Statements(Vec<StmtId>),
    /// Implemented outside VHDL: the value of its attribute FOREIGN (LRM
    /// 20.1).
    Foreign(Arc<str>),
    Unknown(UnknownId),
}

/// A formal parameter (LRM 4.2.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Parameter {
    pub object: ObjectId,
    pub class: ParameterClass,
    /// None for a file, which has no mode (LRM 4.2.2.1).
    pub mode: Option<Mode>,
    /// The value of the argument, where it is part of the call shape.
    pub value: Option<Value>,
}

/// The class of a formal parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParameterClass {
    Constant,
    Signal,
    Variable,
    File,
}

/// A user-defined attribute of something the unit declares or names (LRM
/// 7.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attribute {
    /// The attribute declaration.
    pub declaration: DeclarationId,
    pub of: Attributed,
    pub ty: Known<TypeId>,
    pub value: Known<Value>,
    pub span: SpanId,
}

/// What an attribute belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Attributed {
    Entity,
    Architecture,
    Object(ObjectId),
    Instance(InstanceId),
    Process(ProcessId),
    Region(RegionId),
    /// A labelled sequential statement.
    Statement(StmtId),
    /// Any other declaration, such as a type or component of a package, an
    /// enumeration literal, a subprogram, or the label of a statement that
    /// gives nothing in the unit.
    Declaration(DeclarationId),
}
