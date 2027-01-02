//! The JSON form of a design, written by one rule from the types of
//! [`crate::design`] (DS-1). The macros below name every member and variant
//! of each type, so a new one that is not written does not compile.
use crate::design::*;
use std::fmt::Write as _;

/// Print the design of `report` as one line of JSON in the canonical form
/// of the format. It has the types of [`crate::design`] by this rule:
///
/// - A structure is an object with every member, in the order of its
///   fields and under their names, `ty` as `type`. There is no white space.
/// - A variant without data is its name as a string, in lower case with
///   underscores; one with data is an object with that name as its one
///   member, whose value is the data: `{"integer":{"range":...}}`.
/// - An id is the index into its table, a [`SpanId`] the span itself,
///   `[file,start,end]`, with byte offsets of the UTF-8 text.
/// - What can be absent is `null` or itself; what can be unknown is itself
///   or `{"unknown":N}` with the index into `unknowns`.
/// - A range with static bounds is `[left,"to",right]` or
///   `[left,"downto",right]`.
/// - An integer or position number is a number of up to 64 bits, also as a
///   value. A floating-point number is a string with the shortest decimal
///   that reads back as the same binary64 number, and `{"real":"0.1"}` as a
///   value.
/// - The elements of an array value are a list of values, however they are
///   packed.
/// - An entry of `unknowns` has the diagnostic that explains it as its
///   `explanation`, and a unit has its `children` as a table.
/// - The tables `globals`, `instances`, `children`, `processes`,
///   `subprograms`, `exprs`, `stmts` and `attributes` are `null` while they
///   are empty and `pending` lists the part they belong to. The tables
///   `objects` and `regions` are lists that lack what is pending.
pub fn design_json(report: &DesignReport) -> String {
    let Design {
        files,
        configuration,
        units,
        top,
    } = &report.design;
    let mut j = Json {
        out: String::new(),
        spans: &[],
    };
    j.out.push('{');
    j.member("format", FORMAT);
    j.member("version", &VERSION);
    j.member("files", files);
    j.member("configuration", configuration);
    j.member("top", top);
    j.member("units", units);
    j.out.push_str("}\n");
    j.out
}

/// A JSON text being written.
struct Json<'a> {
    out: String,
    /// The places of the unit being written.
    spans: &'a [SourceSpan],
}

impl<'a> Json<'a> {
    /// Write a member of the object that is open.
    fn member<T: Put + ?Sized>(&mut self, name: &str, value: &'a T) {
        if !self.out.ends_with('{') {
            self.out.push(',');
        }
        self.string(if name == "ty" { "type" } else { name });
        self.out.push(':');
        value.put(self);
    }

    /// Write a table of a unit, or `null` for an empty one while `part` is
    /// pending.
    fn table<T: Put>(&mut self, name: &str, list: &'a Vec<T>, part: Part, pending: &[Part]) {
        if list.is_empty() && pending.contains(&part) {
            self.member(name, &None::<bool>);
        } else {
            self.member(name, list);
        }
    }

    /// A string with the escapes of RFC 8259 that must be written, the
    /// short forms where they exist, and no others.
    fn string(&mut self, s: &str) {
        self.out.push('"');
        for c in s.chars() {
            match c {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                '\u{8}' => self.out.push_str("\\b"),
                '\u{c}' => self.out.push_str("\\f"),
                '\n' => self.out.push_str("\\n"),
                '\r' => self.out.push_str("\\r"),
                '\t' => self.out.push_str("\\t"),
                c if c < ' ' => {
                    let _ = write!(self.out, "\\u{:04x}", c as u32);
                }
                c => self.out.push(c),
            }
        }
        self.out.push('"');
    }

    /// The name of a variant: `ForGenerate` is `for_generate`.
    fn variant(&mut self, name: &str) {
        self.out.push('"');
        for (i, c) in name.char_indices() {
            if c.is_ascii_uppercase() && i > 0 {
                self.out.push('_');
            }
            self.out.push(c.to_ascii_lowercase());
        }
        self.out.push('"');
    }
}

/// What has a JSON form.
trait Put {
    fn put<'a>(&'a self, j: &mut Json<'a>);
}

macro_rules! numbers {
    ($($t:ty),*) => {$(
        impl Put for $t {
            fn put<'a>(&'a self, j: &mut Json<'a>) {
                let _ = write!(j.out, "{self}");
            }
        }
    )*};
}
numbers!(bool, u8, u32, usize, i64);

macro_rules! strings {
    ($($t:ty),*) => {$(
        impl Put for $t {
            fn put<'a>(&'a self, j: &mut Json<'a>) {
                j.string(self);
            }
        }
    )*};
}
strings!(str, String, std::sync::Arc<str>);

macro_rules! ids {
    ($($t:ident),*) => {$(
        impl Put for $t {
            fn put<'a>(&'a self, j: &mut Json<'a>) {
                self.0.put(j);
            }
        }
    )*};
}
ids!(
    UnitId,
    UnknownId,
    DeclarationId,
    TypeId,
    ObjectId,
    GlobalId,
    RegionId,
    InstanceId,
    ProcessId,
    ExprId,
    StmtId,
    SubprogramId,
    ChildId
);

/// Structures, with every field.
macro_rules! structs {
    ($($t:ident { $($f:ident),* $(,)? })*) => {$(
        impl Put for $t {
            fn put<'a>(&'a self, j: &mut Json<'a>) {
                let $t { $($f),* } = self;
                j.out.push('{');
                $(j.member(stringify!($f), $f);)*
                j.out.push('}');
            }
        }
    )*};
}

/// Enumerations: the variants without data, with one datum, with fields.
macro_rules! enums {
    ($($t:ident $([$p:ident])? {
        $($unit:ident),*;
        $($one:ident),*;
        $($many:ident { $($f:ident),* }),*
    })*) => {$(
        impl $(<$p: Put>)? Put for $t $(<$p>)? {
            fn put<'a>(&'a self, j: &mut Json<'a>) {
                match self {
                    $(Self::$unit => j.variant(stringify!($unit)),)*
                    $(Self::$one(x) => {
                        j.out.push('{');
                        j.variant(stringify!($one));
                        j.out.push(':');
                        x.put(j);
                        j.out.push('}');
                    })*
                    $(Self::$many { $($f),* } => {
                        j.out.push('{');
                        j.variant(stringify!($many));
                        j.out.push_str(":{");
                        $(j.member(stringify!($f), $f);)*
                        j.out.push_str("}}");
                    })*
                }
            }
        }
    )*};
}

impl Put for crate::base::Name {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        j.string(self.as_str());
    }
}

impl<T: Put> Put for Vec<T> {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        j.out.push('[');
        for (i, x) in self.iter().enumerate() {
            if i > 0 {
                j.out.push(',');
            }
            x.put(j);
        }
        j.out.push(']');
    }
}

impl<T: Put> Put for Option<T> {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        match self {
            Some(x) => x.put(j),
            None => j.out.push_str("null"),
        }
    }
}

impl<T: Put> Put for Box<T> {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        (**self).put(j);
    }
}

impl<T: Put> Put for Known<T> {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        match self {
            Known::Known(x) => x.put(j),
            Known::Unknown(u) => {
                let _ = write!(j.out, "{{\"unknown\":{}}}", u.0);
            }
        }
    }
}

impl Put for SourceSpan {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        let _ = write!(j.out, "[{},{},{}]", self.file, self.start, self.end);
    }
}

impl Put for SpanId {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        j.spans[self.index()].put(j);
    }
}

impl<T: Put> Put for Range<T> {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        j.out.push('[');
        self.left.put(j);
        j.out.push(',');
        self.direction.put(j);
        j.out.push(',');
        self.right.put(j);
        j.out.push(']');
    }
}

impl Put for Real {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        let _ = write!(j.out, "\"{:?}\"", self.get());
    }
}

impl Put for Value {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        let (name, data): (_, &dyn Put) = match self {
            Value::Integer(i) => return i.put(j),
            Value::Null => return j.variant("Null"),
            Value::Real(r) => ("Real", r),
            Value::Array(a) => ("Array", a),
            Value::Record(list) => ("Record", list),
        };
        j.out.push('{');
        j.variant(name);
        j.out.push(':');
        data.put(j);
        j.out.push('}');
    }
}

impl Put for Elements {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        match self {
            Elements::Positions(v) => v.put(j),
            Elements::Integers(v) => v.put(j),
            Elements::Values(v) => v.put(j),
            Elements::Reals(v) => {
                j.out.push('[');
                for (i, r) in v.iter().enumerate() {
                    if i > 0 {
                        j.out.push(',');
                    }
                    j.out.push_str("{\"real\":");
                    r.put(j);
                    j.out.push('}');
                }
                j.out.push(']');
            }
        }
    }
}

/// A file without the id the host gave it.
impl Put for File {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        let File {
            id: _,
            path,
            library,
        } = self;
        j.out.push('{');
        j.member("path", path);
        j.member("library", library);
        j.out.push('}');
    }
}

impl Put for DesignUnit {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        let DesignUnit {
            unit,
            spans,
            explanations,
            children,
        } = self;
        let Unit {
            library,
            entity,
            architecture,
            entity_span,
            architecture_span,
            declarations,
            types,
            unknowns,
            generics,
            ports,
            objects,
            globals,
            regions,
            instances,
            processes,
            subprograms,
            exprs,
            stmts,
            attributes,
            pending,
        } = &**unit;
        j.spans = spans;
        j.out.push('{');
        j.member("library", library);
        j.member("entity", entity);
        j.member("architecture", architecture);
        j.member("entity_span", entity_span);
        j.member("architecture_span", architecture_span);
        j.member("declarations", declarations);
        j.member("types", types);
        j.out.push_str(",\"unknowns\":[");
        for (i, (unknown, explanation)) in unknowns.iter().zip(explanations).enumerate() {
            let Unknown { what, span } = unknown;
            j.out.push_str(if i > 0 { ",{" } else { "{" });
            j.member("what", what);
            j.member("span", span);
            j.member("explanation", explanation);
            j.out.push('}');
        }
        j.out.push(']');
        j.member("generics", generics);
        j.member("ports", ports);
        j.member("objects", objects);
        j.table("globals", globals, Part::DeclaredObjects, pending);
        j.member("regions", regions);
        j.table("instances", instances, Part::Instances, pending);
        j.table("children", children, Part::Instances, pending);
        j.table("processes", processes, Part::Processes, pending);
        j.table("subprograms", subprograms, Part::Subprograms, pending);
        j.table("exprs", exprs, Part::Processes, pending);
        j.table("stmts", stmts, Part::Processes, pending);
        j.table("attributes", attributes, Part::Attributes, pending);
        j.member("pending", pending);
        j.out.push('}');
    }
}

impl Put for Explanation {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        let Explanation {
            reason,
            code,
            message,
            span,
        } = self;
        j.out.push('{');
        j.member("reason", reason);
        j.member("code", *code);
        j.member("message", message);
        j.member("span", span);
        j.out.push('}');
    }
}

structs! {
    Declaration { library, path, uninstantiated, span }
    Type { base, mark, kind }
    PhysicalUnit { name, position }
    Index { ty, range }
    Field { name, ty }
    ArrayValue { ranges, elements }
    Generic { name, kind, span }
    Port { object, mode }
    Object { name, kind, ty, init, region, package, span }
    FileOpen { logical_name, kind }
    Global { origin, kind, ty, init, span }
    Region { parent, label, kind, undeclared, span }
    Guard { signal, condition }
    Instance { label, region, binding, connections, span }
    BlackBoxGeneric { name, kind, span }
    BlackBoxPort { name, mode, ty, default, span }
    Connection { port, part, conversions, actual }
    Process { label, region, origin, postponed, sensitivity, also, locals, body, span }
    Stmt { label, kind, span }
    WaveformElement { value, after }
    Branch { condition, body }
    Alternative { choices, body }
    Expr { ty, kind, span }
    Association { choices, value }
    Call { callee, object, arguments }
    Subprogram { declaration, within, kind, parameters, locals, body, span }
    Parameter { object, class, mode, value }
    Attribute { declaration, of, ty, value, span }
}

mod word;

pub use word::word_json;

enums! {
    Part {
        PortDefaults, DeclaredObjects, Regions, Instances, Processes, Subprograms, Attributes;;
    }
    Reason { Error, Unconstrained, Unsupported;; }
    Segment {
        Body;
        Architecture, Unlabelled;
        Name { name, signature, homograph }, Alternative { label, position }
    }
    Signature { Unknown;; Types { parameters, result } }
    SignatureType {; Declared, Generic; }
    BaseType { UniversalInteger, UniversalReal; Declared; }
    TypeKind {
        Protected;;
        Enumeration { literals, range }, Integer { range }, Physical { units, range },
        Floating { range }, Array { indexes, element }, Record { fields },
        Access { designated }, File { of }
    }
    Direction { To, Downto;; }
    DynamicRange {;; Bounds { left, direction, right }, Attribute { prefix, dimension, reverse } }
    Bounds[T] {; Static, Dynamic; }
    IndexRange { Open; Static, Dynamic, Unknown; }
    Resolution { Unresolved; Function, Elements, Fields, Unknown; }
    GenericKind {; Constant, Type, Subprogram, Package; }
    SubprogramActual {; Declared; Predefined { of, operation } }
    PackageActual {; Library; Local { package, generics } }
    BlackBoxGenericKind {; Type, Subprogram, Package; Constant { ty, value } }
    Mode { In, Out, Inout, Buffer, Linkage;; }
    Init {; Value, Expr; }
    ObjectKind {
        Constant, LoopParameter, Parameter, Bound;;
        Port { resolution }, Signal { resolution, guarded }, Variable { shared }, File { open }
    }
    SignalKind { Register, Bus;; }
    GlobalOrigin {; Package, External; }
    RegionKind {
        DesignEntity;
        Unknown;
        Block { guard, generics, ports, connections }, ForGenerate { parameter },
        Alternative { label, position }
    }
    Binding {
        ; Unknown;
        Unit { unit, component, configuration }, BlackBox { component, generics, ports }
    }
    Selector {; Index, Slice, Field; }
    Conversion {; Type, Function; }
    ProcessOrigin { Process, Assignment, Call, Assertion, Psl;; }
    Sensitivity { None; List, Inferred; }
    StmtKind {
        Null; Call, Unknown;
        Wait { on, also, until, timeout }, Assert { condition, report, severity },
        Report { message, severity }, SignalAssign { target, delay, waveform },
        Force { target, effective, value }, Release { target, effective },
        VariableAssign { target, value }, If { branches, otherwise },
        Case { matching, selector, alternatives }, Loop { scheme, body },
        Next { outward, condition }, Exit { outward, condition }, Return { value }
    }
    Delay { Transport;; Inertial { reject } }
    Choice { Others; Value, Range, Field, Expr, Dynamic; }
    Scheme { Forever; While; For { parameter, range } }
    ExprKind {
        ; Value, Object, Global, Dereference, Call, Aggregate, Convert, Qualify, Allocate, Unknown;
        Index { prefix, indexes }, Slice { prefix, range }, Field { prefix, field },
        Attribute { prefix, attribute, argument }
    }
    Callee {; Subprogram, Operation, Unknown; }
    Operation {; Unary, Binary, Predefined; Attribute { of, attribute }, Package { declaration, parameters, result } }
    UnaryOp { Condition, Plus, Minus, Abs, Not, And, Or, Nand, Nor, Xor, Xnor;; }
    BinaryOp {
        And, Or, Nand, Nor, Xor, Xnor, Eq, Ne, Lt, Le, Gt, Ge, MatchEq, MatchNe, MatchLt, MatchLe,
        MatchGt, MatchGe, Sll, Srl, Sla, Sra, Rol, Ror, Add, Sub, Concat, Mul, Div, Mod, Rem, Pow;;
    }
    Scope {; Region, Process, Subprogram; }
    SubprogramKind { Procedure;; Function { pure, result } }
    Body {; Statements, Foreign, Unknown; }
    ParameterClass { Constant, Signal, Variable, File;; }
    Attributed {
        Entity, Architecture;
        Object, Instance, Process, Region, Statement, Declaration;
    }
}
