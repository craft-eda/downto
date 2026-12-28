//! The identity of operations in the design (DS-11). A design calls every
//! operation of every type and every subprogram of the bundled IEEE packages,
//! each in a statement with a label of its own, and what the design says is
//! called is compared with a table.
//!
//! The table of the predefined operations is written from the tables and
//! declarations of LRM 1076-2008 5.2.6, 5.3.2.4, 5.4.3, 5.5.2 and 9.2. Each
//! operation is reached as an operator or by its name, by a selected name and
//! by an alias, for the types of two instances of a generic package in two
//! instances of the entity, and `=` and `/=` as the operations of a generic
//! type too. Where a parameter is of an integer type its argument is also the
//! quotient of two physical values, which is converted implicitly (LRM 9.3.6).
//! The operations of the universal types are those of LRM 5.2.3.1, 5.2.5.1 and
//! 9.5, on operands that are not static. The table of the IEEE subprograms is read from the text of the
//! packages by a scanner of this file, which shares nothing with the tool.
//!
//! The calls in the designs of the corpus are counted by what they name, and
//! none may name an IEEE package by a callee.
use downto::api::{ArchDefault, ElabRequest, Session};
use downto::design::{
    BaseType, BinaryOp as B, Body, Call, Callee, ExprId, ExprKind, Operation, StmtKind,
    UnaryOp as U, Unit,
};
use downto::SourceId;
use downto::base::{Name, Severity};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

mod common;
use common::corpus::{designs, files_of};
use common::pool;
use common::session::Reused;

/// A type of the table with what the LRM makes its operations depend on.
#[derive(Clone, Copy)]
struct Type {
    /// Its name, in the generic package where that has a `.` in front.
    name: &'static str,
    class: Class,
    /// The constraint an object of it needs.
    constraint: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
enum Class {
    Enumeration,
    Integer,
    Floating,
    Physical,
    /// A one-dimensional array, with the element type and whether that is a
    /// character type with character literals alone.
    Array(&'static str, bool),
    /// An array of two dimensions.
    Matrix,
    Record,
    Access,
    /// A file, with the type of its elements.
    File(&'static str),
}

const TYPES: &[Type] = &[
    of(".en", Class::Enumeration, ""),
    of(".nt", Class::Integer, ""),
    of(".fl", Class::Floating, ""),
    of(".ph", Class::Physical, ""),
    of(".letter", Class::Enumeration, ""),
    of(".rec", Class::Record, ""),
    of(".mat", Class::Matrix, ""),
    of(".ptr", Class::Access, ""),
    of(".v_en", Class::Array(".en", false), "(0 to 3)"),
    of(".v_nt", Class::Array(".nt", false), "(0 to 3)"),
    of(".v_fl", Class::Array(".fl", false), "(0 to 3)"),
    of(".v_ph", Class::Array(".ph", false), "(0 to 3)"),
    of(".v_letter", Class::Array(".letter", true), "(0 to 3)"),
    of(".v_rec", Class::Array(".rec", false), "(0 to 3)"),
    of(".v_bit", Class::Array(BIT, true), "(0 to 3)"),
    of(".v_boolean", Class::Array(BOOLEAN, false), "(0 to 3)"),
    of(".v_logic", Class::Array(LOGIC, true), "(0 to 3)"),
    of(".v_vector", Class::Array(".v_fixed", false), "(0 to 3)"),
    of(".f_nt", Class::File(".nt"), ""),
    of(".f_rec", Class::File(".rec"), ""),
    of(BOOLEAN, Class::Enumeration, ""),
    of(BIT, Class::Enumeration, ""),
    of("std.standard.character", Class::Enumeration, ""),
    of("std.standard.severity_level", Class::Enumeration, ""),
    of(INTEGER, Class::Integer, ""),
    of(REAL, Class::Floating, ""),
    of(TIME, Class::Physical, ""),
    of(BIT_VECTOR, Class::Array(BIT, true), "(0 to 3)"),
    of("std.standard.boolean_vector", Class::Array(BOOLEAN, false), "(0 to 3)"),
    of("std.standard.integer_vector", Class::Array(INTEGER, false), "(0 to 3)"),
    of("std.standard.real_vector", Class::Array(REAL, false), "(0 to 3)"),
    of("std.standard.time_vector", Class::Array(TIME, false), "(0 to 3)"),
    of(STRING, Class::Array("std.standard.character", false), "(1 to 4)"),
    of(LOGIC, Class::Enumeration, ""),
    of(
        "ieee.std_logic_1164.std_ulogic_vector",
        Class::Array(LOGIC, true),
        "(0 to 3)",
    ),
    of(
        SIGNED,
        Class::Array(LOGIC, true),
        "(0 to 3)",
    ),
];

const BOOLEAN: &str = "std.standard.boolean";
const BIT: &str = "std.standard.bit";
const INTEGER: &str = "std.standard.integer";
const REAL: &str = "std.standard.real";
const TIME: &str = "std.standard.time";
const STRING: &str = "std.standard.string";
const BIT_VECTOR: &str = "std.standard.bit_vector";
const LOGIC: &str = "ieee.std_logic_1164.std_ulogic";
const SIGNED: &str = "ieee.numeric_std.unresolved_signed";
const UNIVERSAL: &str = "universal_integer";
const OPEN_KIND: &str = "std.standard.file_open_kind";
const OPEN_STATUS: &str = "std.standard.file_open_status";

const fn of(name: &'static str, class: Class, constraint: &'static str) -> Type {
    Type {
        name,
        class,
        constraint,
    }
}

/// A predefined operation of a type.
struct Row {
    designator: &'static str,
    operation: Operation,
    parameters: Vec<&'static str>,
    result: Option<&'static str>,
}

const LOGICAL: [(&str, B, U); 6] = [
    ("and", B::And, U::And),
    ("or", B::Or, U::Or),
    ("nand", B::Nand, U::Nand),
    ("nor", B::Nor, U::Nor),
    ("xor", B::Xor, U::Xor),
    ("xnor", B::Xnor, U::Xnor),
];

/// The predefined operations of the type `t`, by the clauses in the comments.
fn operations(t: &Type) -> Vec<Row> {
    let mut rows = Vec::new();
    let me = t.name;
    let mut row = |designator, operation, parameters: &[&'static str], result| {
        rows.push(Row {
            designator,
            operation,
            parameters: parameters.to_vec(),
            result: Some(result),
        });
    };
    let named = |n: &str| Operation::Predefined(Name::new(n));
    let two = Operation::Binary;
    let one = Operation::Unary;
    let element = match t.class {
        Class::Array(e, _) => TYPES.iter().find(|t| t.name == e),
        _ => None,
    };
    let is_scalar = |c| {
        use Class as C;
        matches!(c, C::Enumeration | C::Integer | C::Floating | C::Physical)
    };
    let is_discrete = |c| matches!(c, Class::Enumeration | Class::Integer);
    let scalar = is_scalar(t.class);
    let numeric = scalar && t.class != Class::Enumeration;
    let discrete_array = element.is_some_and(|e| is_discrete(e.class));
    let logical = |n: &str| n == BIT || n == BOOLEAN;
    let matching = |n: &str| n == BIT || n == LOGIC;

    // 9.2.2
    for (n, binary, unary) in LOGICAL {
        if logical(me) {
            row(n, two(binary), &[me, me], me);
        }
        if let Some(e) = element.filter(|e| logical(e.name)) {
            row(n, two(binary), &[me, me], me);
            row(n, two(binary), &[me, e.name], me);
            row(n, two(binary), &[e.name, me], me);
            row(n, one(unary), &[me], e.name);
        }
    }
    if logical(me) || element.is_some_and(|e| logical(e.name)) {
        row("not", one(U::Not), &[me], me);
    }
    // 9.2.3
    if !matches!(t.class, Class::File(_)) {
        row("=", two(B::Eq), &[me, me], BOOLEAN);
        row("/=", two(B::Ne), &[me, me], BOOLEAN);
    }
    if scalar || discrete_array {
        for (n, o) in [("<", B::Lt), ("<=", B::Le), (">", B::Gt), (">=", B::Ge)] {
            row(n, two(o), &[me, me], BOOLEAN);
        }
    }
    let of_matching = match element {
        Some(e) => Some(e.name).filter(|e| matching(e)),
        None => Some(me).filter(|e| matching(e)),
    };
    if let Some(e) = of_matching {
        row("?=", two(B::MatchEq), &[me, me], e);
        row("?/=", two(B::MatchNe), &[me, me], e);
    }
    if matching(me) {
        for (n, o) in [
            ("?<", B::MatchLt),
            ("?<=", B::MatchLe),
            ("?>", B::MatchGt),
            ("?>=", B::MatchGe),
        ] {
            row(n, two(o), &[me, me], me);
        }
    }
    // 9.2.4
    if element.is_some_and(|e| logical(e.name)) {
        for (n, o) in [
            ("sll", B::Sll),
            ("srl", B::Srl),
            ("sla", B::Sla),
            ("sra", B::Sra),
            ("rol", B::Rol),
            ("ror", B::Ror),
        ] {
            row(n, two(o), &[me, INTEGER], me);
        }
    }
    // 9.2.5
    if numeric {
        row("+", two(B::Add), &[me, me], me);
        row("-", two(B::Sub), &[me, me], me);
    }
    if let Class::Array(e, _) = t.class {
        for (l, r) in [(me, me), (me, e), (e, me), (e, e)] {
            row("&", two(B::Concat), &[l, r], me);
        }
    }
    // 9.2.6 to 9.2.9
    if numeric {
        row("+", one(U::Plus), &[me], me);
        row("-", one(U::Minus), &[me], me);
        row("abs", one(U::Abs), &[me], me);
    }
    if matches!(t.class, Class::Integer | Class::Floating) {
        row("*", two(B::Mul), &[me, me], me);
        row("/", two(B::Div), &[me, me], me);
        row("**", two(B::Pow), &[me, INTEGER], me);
    }
    if matches!(t.class, Class::Integer | Class::Physical) {
        row("mod", two(B::Mod), &[me, me], me);
        row("rem", two(B::Rem), &[me, me], me);
    }
    if t.class == Class::Physical {
        for number in [INTEGER, REAL] {
            row("*", two(B::Mul), &[me, number], me);
            row("*", two(B::Mul), &[number, me], me);
            row("/", two(B::Div), &[me, number], me);
        }
        row("/", two(B::Div), &[me, me], UNIVERSAL);
    }
    if me == BIT {
        row("??", one(U::Condition), &[me], BOOLEAN);
    }
    // 5.2.6
    if scalar {
        row("minimum", named("minimum"), &[me, me], me);
        row("maximum", named("maximum"), &[me, me], me);
        row("to_string", named("to_string"), &[me], STRING);
    }
    if logical(me) {
        row("rising_edge", named("rising_edge"), &[me], BOOLEAN);
        row("falling_edge", named("falling_edge"), &[me], BOOLEAN);
    }
    if me == TIME {
        row("to_string", named("to_string"), &[me, me], STRING);
    }
    if me == REAL {
        row("to_string", named("to_string"), &[me, INTEGER], STRING);
        row("to_string", named("to_string"), &[me, STRING], STRING);
    }
    // 5.3.2.4
    if discrete_array {
        row("minimum", named("minimum"), &[me, me], me);
        row("maximum", named("maximum"), &[me, me], me);
    }
    if let Some(e) = element.filter(|e| is_scalar(e.class)) {
        row("minimum", named("minimum"), &[me], e.name);
        row("maximum", named("maximum"), &[me], e.name);
    }
    if matches!(t.class, Class::Array(_, true)) {
        row("to_string", named("to_string"), &[me], STRING);
    }
    if me == BIT_VECTOR {
        for (n, of) in [
            ("to_bstring", "to_string"),
            ("to_binary_string", "to_string"),
            ("to_ostring", "to_ostring"),
            ("to_octal_string", "to_ostring"),
            ("to_hstring", "to_hstring"),
            ("to_hex_string", "to_hstring"),
        ] {
            row(n, named(of), &[me], STRING);
        }
    }
    // 5.4.3, 5.5.2
    let mut procedure = |n: &'static str, parameters: &[&'static str]| {
        rows.push(Row {
            designator: n,
            operation: named(n),
            parameters: parameters.to_vec(),
            result: None,
        });
    };
    match t.class {
        Class::Access => procedure("deallocate", &[me]),
        Class::File(e) => {
            procedure("file_open", &[me, STRING, OPEN_KIND]);
            procedure("file_open", &[OPEN_STATUS, me, STRING, OPEN_KIND]);
            procedure("file_close", &[me]);
            procedure("read", &[me, e]);
            procedure("write", &[me, e]);
            procedure("flush", &[me]);
            rows.push(Row {
                designator: "endfile",
                operation: named("endfile"),
                parameters: vec![me],
                result: Some(BOOLEAN),
            });
        }
        _ => {}
    }
    if me == SIGNED {
        // NUMERIC_STD declares its other operators and MINIMUM and MAXIMUM.
        rows.retain(|r| matches!(r.designator, "&" | "to_string"));
    }
    rows
}

/// The types of the generic package.
const DECLARATIONS: &str = "
  type en is (a, b, c);
  type nt is range 0 to 100;
  type fl is range 0.0 to 1.0;
  type ph is range 0 to 1000 units u; k = 10 u; end units;
  type letter is ('p', 'q', 'r');
  type rec is record a : integer; b : bit_vector(0 to w); end record;
  type mat is array (0 to 1, 0 to 1) of bit;
  type ptr is access rec;
  subtype v_fixed is bit_vector(0 to w);
  type v_en is array (natural range <>) of en;
  type v_nt is array (natural range <>) of nt;
  type v_fl is array (natural range <>) of fl;
  type v_ph is array (natural range <>) of ph;
  type v_letter is array (natural range <>) of letter;
  type v_rec is array (natural range <>) of rec;
  type v_bit is array (natural range <>) of bit;
  type v_boolean is array (natural range <>) of boolean;
  type v_logic is array (natural range <>) of ieee.std_logic_1164.std_ulogic;
  type v_vector is array (natural range <>) of v_fixed;
  type f_nt is file of nt;
  type f_rec is file of rec;
";

/// The name `n` of a type in the instance `package` of the generic package.
fn within(package: &str, n: &str) -> String {
    match n {
        ".v_fixed" => format!("{package}.v_fixed"),
        n if n.starts_with('.') => format!("{package}{n}"),
        n => n.to_owned(),
    }
}

/// The base type of a type of the table, as a design names it.
fn base(package: &str, n: &str) -> String {
    match n {
        ".v_fixed" => BIT_VECTOR.to_owned(),
        n if n.starts_with('.') => format!("work.dut(rtl).{package}{n}"),
        n => n.to_owned(),
    }
}

fn is_word(designator: &str) -> bool {
    designator.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// A designator that is an operator, in quotes.
fn quoted(row: &Row) -> String {
    match row.operation {
        Operation::Predefined(_) => row.designator.to_owned(),
        _ => format!("\"{}\"", row.designator),
    }
}

/// What a statement calls.
struct Expected {
    operation: Operation,
    parameters: Vec<String>,
    result: Option<String>,
}

/// The text of the declarations and statements of a process, with an object
/// for each type it needs.
#[derive(Default)]
struct Text {
    objects: BTreeMap<String, String>,
    signals: BTreeMap<String, String>,
    takers: BTreeMap<String, String>,
    statements: String,
}

impl Text {
    /// The `n`th object of the type `ty`, which is written `constrained`.
    fn object(&mut self, ty: &str, constrained: &str, file: bool, n: usize) -> String {
        let name = format!("o{}_{n}", self.number(ty));
        let class = if file { "file" } else { "variable" };
        let line = format!("    {class} {name} : {constrained};\n");
        self.objects.insert(name.clone(), line);
        name
    }

    fn signal(&mut self, ty: &str, constrained: &str) -> String {
        let name = format!("s{}", self.number(ty));
        self.signals
            .insert(name.clone(), format!("  signal {name} : {constrained};\n"));
        name
    }

    /// A number for the type `ty`.
    fn number(&mut self, ty: &str) -> usize {
        let next = self.takers.len();
        let name = self
            .takers
            .entry(ty.to_owned())
            .or_insert_with(|| format!("take_{next}"));
        name["take_".len()..].parse().unwrap()
    }

    /// The statement `label` with the call `call` of a function with a result
    /// of the type `ty`, or of a procedure.
    fn statement(&mut self, label: &str, call: &str, ty: Option<&str>) {
        let _ = match ty {
            Some(ty) => {
                let n = self.number(ty);
                writeln!(self.statements, "    {label} : take_{n}({call});")
            }
            None => writeln!(self.statements, "    {label} : {call};"),
        };
    }

    /// Procedures that take what the functions return.
    fn takers(&self) -> String {
        let mut out = String::new();
        for (ty, name) in &self.takers {
            // A file or access value is no constant.
            if ty.contains(".f_") || ty.contains(".ptr") || ty == "std.textio.line" {
                continue;
            }
            let _ = writeln!(
                out,
                "  procedure {name}(x : in {ty}) is begin end procedure;"
            );
        }
        out
    }
}

/// How a statement reaches an operation.
#[derive(Clone, Copy, Debug)]
enum Form {
    Direct,
    Selected,
    Alias,
}

/// An entity that calls every predefined operation of every type, and what
/// each statement should call, by its label.
fn predefined_source() -> (String, HashMap<String, Expected>) {
    let mut aliases = String::new();
    let mut text = Text::default();
    let mut expected = HashMap::new();
    let mut generics = String::new();
    for package in ["pa", "pb"] {
        for (at, t) in TYPES.iter().enumerate() {
            for (n, row) in operations(t).iter().enumerate() {
                let quoted = quoted(row);
                let home = match t.name.rsplit_once('.') {
                    Some(("", _)) => package,
                    Some((home, _)) => home,
                    None => unreachable!(),
                };
                let list: Vec<&str> = row
                    .parameters
                    .iter()
                    .map(|p| p.strip_prefix('.').unwrap_or(p))
                    .collect();
                if package == "pa" {
                    let prefix = if t.name.starts_with('.') {
                        String::new()
                    } else {
                        format!("{home}.")
                    };
                    let result = row.result.map_or(String::new(), |r| {
                        // The universal types have no name to write.
                        let r = if r == UNIVERSAL { INTEGER } else { r };
                        format!(" return {}", r.strip_prefix('.').unwrap_or(r))
                    });
                    if row.result != Some(UNIVERSAL) {
                        let _ = writeln!(
                            aliases,
                            "  alias a{at}_{n} is {prefix}{quoted}[{}{result}];",
                            list.join(", ")
                        );
                    }
                }
                let edge = row.designator.ends_with("_edge");
                let arguments: Vec<String> = row
                    .parameters
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let ty = within(package, p);
                        let found = TYPES.iter().find(|t| t.name == *p);
                        let constrained = format!("{ty}{}", found.map_or("", |t| t.constraint));
                        let file = found.is_some_and(|t| matches!(t.class, Class::File(_)));
                        if edge {
                            text.signal(&ty, &constrained)
                        } else {
                            text.object(&ty, &constrained, file, i)
                        }
                    })
                    .collect();
                // Each argument of an integer type as a quotient.
                let integer = |p: &&str| matches!(*p, ".nt" | INTEGER);
                let quotients: Option<Vec<String>> =
                    (row.parameters.iter().any(integer) && row.designator != "read").then(|| {
                        let l = text.object(TIME, TIME, false, 0);
                        let r = text.object(TIME, TIME, false, 1);
                        let quotient = format!("({l} / {r})");
                        let both = row.parameters.iter().zip(&arguments);
                        both.map(|(p, a)| if integer(p) { &quotient } else { a }.clone())
                            .collect()
                    });
                let mut calls: Vec<(Form, &[String], &str)> =
                    [Form::Direct, Form::Selected, Form::Alias]
                        .map(|f| (f, arguments.as_slice(), ""))
                        .to_vec();
                if let Some(q) = &quotients {
                    // STANDARD has the operation of universal_integer too.
                    if t.name.starts_with('.') {
                        calls.push((Form::Selected, q, "_quotient"));
                    }
                    calls.push((Form::Alias, q, "_quotient"));
                }
                for (form, arguments, suffix) in calls {
                    let list = arguments.join(", ");
                    let call = match (form, arguments) {
                        (Form::Direct, [x]) if !is_word(&quoted) => {
                            format!("({} {x})", row.designator)
                        }
                        (Form::Direct, [l, r]) if !is_word(&quoted) => {
                            format!("({l} {} {r})", row.designator)
                        }
                        (Form::Direct, _) => format!("{quoted}({list})"),
                        (Form::Selected, _) => format!("{home}.{quoted}({list})"),
                        (Form::Alias, _) if row.result == Some(UNIVERSAL) => continue,
                        (Form::Alias, _) => format!("{package}.a{at}_{n}({list})"),
                    };
                    let label = format!("{package}_{at}_{n}_{form:?}{suffix}").to_lowercase();
                    // A quotient is converted to the type of its parameter.
                    let result = row.result.map(|r| match r {
                        UNIVERSAL => INTEGER,
                        r => r,
                    });
                    let taken = result.map(|r| within(package, r));
                    text.statement(&label, &call, taken.as_deref());
                    expected.insert(
                        label,
                        Expected {
                            operation: row.operation.clone(),
                            parameters: row.parameters.iter().map(|p| base(package, p)).collect(),
                            result: result.map(|r| base(package, r)),
                        },
                    );
                }
            }
            // The operations of a generic type (LRM 6.5.3).
            if !matches!(t.class, Class::File(_) | Class::Access) {
                let ty = within(package, t.name);
                let constrained = format!("{ty}{}", t.constraint);
                let name = format!("g_{package}_{at}");
                let _ = writeln!(
                    generics,
                    "  package {name} is new work.gen generic map (t => {constrained});"
                );
                let (l, r) = (
                    text.object(&ty, &constrained, false, 0),
                    text.object(&ty, &constrained, false, 1),
                );
                for (f, o) in [("eq", B::Eq), ("ne", B::Ne)] {
                    let label = format!("{name}_{f}");
                    text.statement(&label, &format!("{name}.{f}({l}, {r})"), Some(BOOLEAN));
                    let own = base(package, t.name);
                    expected.insert(
                        label,
                        Expected {
                            operation: Operation::Binary(o),
                            parameters: vec![own.clone(), own],
                            result: Some(BOOLEAN.to_owned()),
                        },
                    );
                }
            }
        }
    }
    let mut source = format!(
        "library ieee;
package types is
  generic (w : positive);
{DECLARATIONS}{aliases}end package;
package gen is
  generic (type t);
  function eq(l, r : t) return boolean;
  function ne(l, r : t) return boolean;
end package;
package body gen is
  function eq(l, r : t) return boolean is begin return l = r; end function;
  function ne(l, r : t) return boolean is begin return l /= r; end function;
end package body;
library ieee;
entity dut is generic (n : positive); end entity;
architecture rtl of dut is
  package pa is new work.types generic map (w => n);
  package pb is new work.types generic map (w => n + 1);
  use pa.all, pb.all;
  use ieee.std_logic_1164.all, ieee.numeric_std.all;
"
    );
    source.push_str(&generics);
    source.push_str(&text.takers());
    source.extend(text.signals.values().map(String::as_str));
    source.push_str("begin\n  process\n");
    source.extend(text.objects.values().map(String::as_str));
    let _ = write!(
        source,
        "  begin\n{}    wait;\n  end process;\nend architecture;
entity top is end entity;
architecture rtl of top is
begin
  one : entity work.dut generic map (3);
  two : entity work.dut generic map (5);
end architecture;
",
        text.statements
    );
    (source, expected)
}

/// The names of the base types of the arguments of a call; none for one that
/// is not known.
fn argument_types(unit: &Unit, call: &Call) -> Vec<Option<String>> {
    let types = call.arguments.iter();
    types
        .map(|a| type_name(unit, a.expect("every parameter has an argument")))
        .collect()
}

fn type_name(unit: &Unit, x: ExprId) -> Option<String> {
    let ty = unit.exprs[x.index()].ty.known()?;
    Some(match unit.types[ty.index()].base {
        BaseType::Declared(d) => unit.expanded_name(d),
        BaseType::UniversalInteger => UNIVERSAL.to_owned(),
        BaseType::UniversalReal => "universal_real".to_owned(),
    })
}

/// The call that the labelled statement is about, with the type of its
/// result: the argument of a procedure `take_N`, or the statement itself. A
/// function of the package `gen` stands for the call in its return statement.
fn subject<'a>(unit: &'a Unit, call: &'a Call) -> (&'a Call, Option<String>) {
    let callee = |c: &Call| match c.callee {
        Callee::Subprogram(s) => Some(&unit.subprograms[s.index()]),
        _ => None,
    };
    let Some(_) = callee(call) else {
        return (call, None);
    };
    let mut x = call.arguments[0].unwrap();
    loop {
        match &unit.exprs[x.index()].kind {
            ExprKind::Convert(y) => x = *y,
            ExprKind::Call(c) => match callee(c) {
                Some(s) => {
                    let Body::Statements(list) = &s.body else {
                        panic!("no body");
                    };
                    let [only] = list.as_slice() else {
                        panic!("{} statements", list.len());
                    };
                    let StmtKind::Return { value: Some(v) } = unit.stmts[only.index()].kind else {
                        panic!("no return statement");
                    };
                    x = v;
                }
                None => return (c, type_name(unit, x)),
            },
            other => panic!("{other:?} is no call"),
        }
    }
}

fn designed(source: &str) -> downto::api::DesignReport {
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", source);
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let errors: Vec<String> = report
        .diagnostics
        .iter()
        .filter(|(_, d)| d.severity == Severity::Error)
        .map(|(p, d)| {
            let r = &d.span.range;
            let text = source.get(r.clone()).unwrap_or_default();
            format!("{p}: {}: {}: {text}", d.code, d.message)
        })
        .collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    report
}

/// Every predefined operation of every type class is named by its operator or
/// designator, on operands of the types the LRM declares it for.
#[test]
fn every_predefined_operation_has_its_identity() {
    let (source, expected) = predefined_source();
    let report = designed(&source);
    let units: Vec<_> = (report.design.units.iter())
        .filter(|u| u.unit.entity.as_str() == "dut")
        .collect();
    assert_eq!(units.len(), 2);
    let mut faults = Vec::new();
    for unit in units {
        let unit = &unit.unit;
        let mut seen = BTreeSet::new();
        for s in &unit.stmts {
            let (Some(label), StmtKind::Call(call)) = (&s.label, &s.kind) else {
                continue;
            };
            let e = &expected[label.as_str()];
            seen.insert(label.as_str());
            let (call, result) = subject(unit, call);
            let types = argument_types(unit, call);
            let same = types.len() == e.parameters.len()
                && types.iter().zip(&e.parameters).all(|(t, p)| match t {
                    Some(t) => t == p,
                    // What an access value or an object of its type has.
                    None => p.ends_with(".ptr"),
                });
            if call.callee != Callee::Operation(e.operation.clone()) || !same || result != e.result
            {
                faults.push(format!(
                    "{label}: {:?} of {types:?} gives {result:?}, not {:?} of {:?} giving {:?}",
                    call.callee, e.operation, e.parameters, e.result
                ));
            }
        }
        assert_eq!(seen.len(), expected.len(), "statements are missing");
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    println!("{} statements in each of two units", expected.len());
    assert!(expected.len() > 1500, "{}", expected.len());
}

/// The operations of universal_integer and universal_real, which no name or
/// signature can choose, on the quotient of two physical values and on a
/// product with it. `=` takes the result of each that has a universal one, for
/// only a literal, an attribute or such a quotient is converted (LRM 9.3.6).
#[test]
fn every_universal_operation_has_its_identity() {
    const REAL: &str = "universal_real";
    let mut rows: Vec<(&str, Operation, Vec<&str>, &str)> = Vec::new();
    for me in [UNIVERSAL, REAL] {
        for (n, o) in [
            ("=", B::Eq),
            ("/=", B::Ne),
            ("<", B::Lt),
            ("<=", B::Le),
            (">", B::Gt),
            (">=", B::Ge),
        ] {
            rows.push((n, Operation::Binary(o), vec![me, me], BOOLEAN));
        }
        for (n, o) in [("+", B::Add), ("-", B::Sub), ("*", B::Mul), ("/", B::Div)] {
            rows.push((n, Operation::Binary(o), vec![me, me], me));
        }
        for (n, o) in [("+", U::Plus), ("-", U::Minus), ("abs", U::Abs)] {
            rows.push((n, Operation::Unary(o), vec![me], me));
        }
        rows.push(("**", Operation::Binary(B::Pow), vec![me, INTEGER], me));
        for n in ["minimum", "maximum"] {
            rows.push((n, Operation::Predefined(Name::new(n)), vec![me, me], me));
        }
        let n = "to_string";
        rows.push((n, Operation::Predefined(Name::new(n)), vec![me], STRING));
    }
    for (n, o) in [("mod", B::Mod), ("rem", B::Rem)] {
        let two = vec![UNIVERSAL, UNIVERSAL];
        rows.push((n, Operation::Binary(o), two, UNIVERSAL));
    }
    for (n, o, two) in [
        ("*", B::Mul, vec![REAL, UNIVERSAL]),
        ("*", B::Mul, vec![UNIVERSAL, REAL]),
        ("/", B::Div, vec![REAL, UNIVERSAL]),
    ] {
        rows.push((n, Operation::Binary(o), two, REAL));
    }
    let operand = |t: &str| match t {
        UNIVERSAL => "(t / u)",
        REAL => "(t / u * 1.0)",
        STRING => "\"1\"",
        _ => "n",
    };
    let mut source = "
package types is type small is range 0 to 15; end package;
use work.types.all;
entity top is port (t, u : in time; n : in integer); end entity;
architecture rtl of top is
  procedure take(x : in boolean) is begin end procedure;
begin
  process begin
"
    .to_owned();
    for (at, (n, _, parameters, result)) in rows.iter().enumerate() {
        let call = match parameters.as_slice() {
            [x] if n.ends_with("string") => format!("{n}({})", operand(x)),
            [x] => format!("({n} {})", operand(x)),
            [l, r] if n.ends_with("imum") => format!("{n}({}, {})", operand(l), operand(r)),
            [l, r] => format!("({} {n} {})", operand(l), operand(r)),
            _ => unreachable!(),
        };
        let _ = match *result {
            BOOLEAN => writeln!(source, "    r{at} : take({call});"),
            r => writeln!(source, "    r{at} : take({call} = {});", operand(r)),
        };
    }
    source.push_str("    wait;\n  end process;\nend architecture;\n");
    let report = designed(&source);
    let unit = &report.design.units[0].unit;
    let mut seen = 0;
    for s in &unit.stmts {
        let (Some(label), StmtKind::Call(call)) = (&s.label, &s.kind) else {
            continue;
        };
        let (n, operation, parameters, result) = &rows[label.as_str()[1..].parse::<usize>().unwrap()];
        let (mut call, mut given) = subject(unit, call);
        if *result != BOOLEAN {
            assert_eq!(call.callee, Callee::Operation(Operation::Binary(B::Eq)));
            let same = Some((*result).to_owned());
            assert_eq!(argument_types(unit, call), [same.clone(), same], "{n}");
            let x = call.arguments[0].unwrap();
            let ExprKind::Call(c) = &unit.exprs[x.index()].kind else {
                panic!("{n} is no call");
            };
            (call, given) = (c, type_name(unit, x));
        }
        assert_eq!(call.callee, Callee::Operation(operation.clone()), "{n}");
        let types: Vec<String> = argument_types(unit, call).into_iter().flatten().collect();
        assert_eq!(types, *parameters, "{n}");
        assert_eq!(given.as_deref(), Some(*result), "{n}");
        seen += 1;
    }
    assert_eq!(seen, rows.len());
}

/// A generic function that an alias of STANDARD is associated with calls the
/// operation the alias names (LRM 5.3.2.4, 6.5.4).
#[test]
fn a_generic_function_is_the_operation_an_alias_names() {
    let names = [
        ("to_bstring", "to_string"),
        ("to_binary_string", "to_string"),
        ("to_octal_string", "to_ostring"),
        ("to_hex_string", "to_hstring"),
    ];
    for (alias, operation) in names {
        let report = designed(&format!(
            "
package gen is
  generic (function text(x : bit_vector) return string);
  function shown(x : bit_vector) return string;
end package;
package body gen is
  function shown(x : bit_vector) return string is begin return text(x); end function;
end package body;
entity top is port (v : in bit_vector(3 downto 0)); end entity;
architecture rtl of top is
  package q is new work.gen generic map (text => {alias});
begin
  process (v) begin
    report q.shown(v);
  end process;
end architecture;
"
        ));
        let unit = &report.design.units[0].unit;
        let called: Vec<&Callee> = unit
            .exprs
            .iter()
            .filter_map(|e| match &e.kind {
                ExprKind::Call(c) => Some(&c.callee),
                _ => None,
            })
            .filter(|c| matches!(c, Callee::Operation(_)))
            .collect();
        let named = Callee::Operation(Operation::Predefined(Name::new(operation)));
        assert_eq!(called, [&named], "{alias}");
    }
}

/// A subprogram that the text of a package declares.
struct Declared {
    /// The designator in lower case, with its quotes.
    designator: String,
    /// The class and the type mark of each parameter.
    parameters: Vec<(String, String)>,
    result: Option<String>,
}

/// What the text of a package declares, by lower-case names.
#[derive(Default)]
struct Package {
    subprograms: Vec<Declared>,
    /// The mark each subtype or alias is made of; itself for a type.
    marks: HashMap<String, String>,
    aliases: BTreeSet<String>,
    /// The types and subtypes that leave their index range open.
    open: BTreeSet<String>,
}

/// The words, literals and signs of a VHDL text in lower case, without its
/// comments.
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let end = |from: usize, sign: char| rest[from..].find(sign).map_or(rest.len(), |i| from + i);
        let quote = rest.as_bytes().get(2) == Some(&b'\'');
        let length = match c {
            '-' if rest.starts_with("--") => {
                rest = &rest[end(0, '\n')..];
                continue;
            }
            '"' => end(1, '"') + 1,
            '\'' if quote => 3,
            c if c.is_ascii_alphanumeric() => rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || "_.".contains(c)))
                .unwrap_or(rest.len()),
            c => c.len_utf8(),
        };
        let word = &rest[..length];
        if !word.trim().is_empty() {
            out.push(word.to_ascii_lowercase());
        }
        rest = &rest[length..];
    }
    out
}

/// The declarations of the package in `text`.
fn scan(text: &str) -> Package {
    let words = words(text);
    let mut out = Package::default();
    let mut at = 0;
    while at < words.len() {
        let word = |i: usize| words.get(at + i).map_or("", String::as_str);
        let kind = word(0);
        let after = |from: usize, end: &str| {
            let found = words[from..].iter().position(|w| w == end);
            from + found.unwrap_or_else(|| panic!("no {end}"))
        };
        match kind {
            "end" => at = after(at, ";"),
            "type" => {
                let name = word(1).to_owned();
                if words[at..after(at, ";")].iter().any(|w| w == "<") {
                    out.open.insert(name.clone());
                }
                out.marks.insert(name.clone(), name);
                at += 2;
            }
            "subtype" | "alias" if word(2) == "is" => {
                let name = word(1).to_owned();
                let end = after(at, ";");
                let mut list = &words[at + 3..end];
                // The resolution indication: `(resolved)` or `resolved`.
                if list[0] == "(" {
                    list = &list[3..];
                } else if list.get(1).is_some_and(|w| w.starts_with(char::is_alphabetic) && w != "range") {
                    list = &list[1..];
                }
                let mark = list[0].clone();
                if list.get(1).is_none_or(|w| w != "(") && out.open.contains(&mark) {
                    out.open.insert(name.clone());
                }
                if kind == "alias" {
                    out.aliases.insert(name.clone());
                }
                out.marks.insert(name, mark);
                at = end;
            }
            "function" | "procedure" => {
                let mut one = Declared {
                    designator: word(1).to_owned(),
                    parameters: Vec::new(),
                    result: None,
                };
                at += 2;
                if words[at] == "(" {
                    let mut depth = 0;
                    let mut group = Vec::new();
                    loop {
                        let w = words[at].as_str();
                        at += 1;
                        match w {
                            "(" => depth += 1,
                            ")" => depth -= 1,
                            _ => {}
                        }
                        if (w == ";" && depth == 1) || depth == 0 {
                            one.parameter(&group);
                            group.clear();
                        } else if depth > 1 || w != "(" {
                            group.push(w);
                        }
                        if depth == 0 {
                            break;
                        }
                    }
                }
                if words[at] == "return" {
                    one.result = Some(words[at + 1].clone());
                }
                at = after(at, ";");
                out.subprograms.push(one);
            }
            _ => at += 1,
        }
    }
    out
}

impl Declared {
    /// Add the parameters of one interface declaration.
    fn parameter(&mut self, words: &[&str]) {
        let colon = words.iter().position(|w| *w == ":").unwrap();
        let (mut names, mut mark) = (&words[..colon], &words[colon + 1..]);
        let mut class = "constant";
        if ["constant", "signal", "variable"].contains(&names[0]) {
            class = names[0];
            names = &names[1..];
        }
        if ["in", "out", "inout"].contains(&mark[0]) {
            if mark[0] != "in" && class == "constant" {
                class = "variable";
            }
            mark = &mark[1..];
        }
        for _ in names.iter().filter(|n| **n != ",") {
            self.parameters.push((class.to_owned(), mark[0].to_owned()));
        }
    }
}

/// The bundled packages of IEEE with subprograms: the package that is called,
/// the one whose text declares them, and those whose types that text uses.
const PACKAGES: &[(&str, &str, &[&str])] = &[
    ("std_logic_1164", "std_logic_1164", &[]),
    ("numeric_bit", "numeric_bit", &[]),
    ("numeric_std", "numeric_std", &["std_logic_1164"]),
    ("numeric_bit_unsigned", "numeric_bit_unsigned", &[]),
    ("numeric_std_unsigned", "numeric_std_unsigned", &["std_logic_1164"]),
    ("math_real", "math_real", &[]),
    ("math_complex", "math_complex", &[]),
    (
        "fixed_pkg",
        "fixed_generic_pkg",
        &["std_logic_1164", "numeric_std", "fixed_float_types"],
    ),
    (
        "float_pkg",
        "float_generic_pkg",
        &["std_logic_1164", "numeric_std", "fixed_float_types", "fixed_pkg"],
    ),
];

/// The types of library STD that the packages use, with their base types.
const STANDARD: &[(&str, &str)] = &[
    ("std.standard.natural", INTEGER),
    ("std.standard.positive", INTEGER),
    ("std.textio.width", INTEGER),
    ("std.standard.boolean", BOOLEAN),
    ("std.standard.bit", BIT),
    ("std.standard.integer", INTEGER),
    ("std.standard.real", REAL),
    ("std.standard.character", "std.standard.character"),
    ("std.standard.string", STRING),
    ("std.standard.bit_vector", BIT_VECTOR),
    ("std.textio.line", "std.textio.line"),
    ("std.textio.side", "std.textio.side"),
];

/// A mark of an IEEE package resolved by the text of the packages.
struct Mark {
    /// The type or subtype that the mark denotes, and its base type, through
    /// the package that is called.
    seen: String,
    base: String,
    /// The base type as a signature gives it: of the uninstantiated package.
    declared: String,
    open: bool,
    alias: bool,
}

/// Every subprogram of the bundled IEEE packages is an operation with its
/// declaration, signature and type marks, and no body of one is lowered.
#[test]
fn every_ieee_subprogram_has_its_identity() {
    let texts: HashMap<&str, Package> = downto_stdlib::ieee_2008()
        .iter()
        .filter(|s| !s.name.ends_with("-body"))
        .map(|s| (s.name, scan(s.text)))
        .collect();
    let mark = |called: &str, declared: &str, uses: &[&str], name: &str| -> Mark {
        let short = name.rsplit('.').next().unwrap();
        for (p, d) in [(called, declared)].into_iter().chain(uses.iter().map(|u| {
            let of = PACKAGES.iter().find(|p| p.0 == *u);
            (*u, of.map_or(*u, |p| p.1))
        })) {
            let text = &texts[d];
            if !text.marks.contains_key(short) {
                continue;
            }
            let mut base = short;
            while text.marks.get(base).is_some_and(|m| m != base) {
                base = &text.marks[base];
            }
            let own = text.marks.contains_key(base);
            let (base, declared) = if own {
                // The types of a generic package of the package, which its
                // text names through that (LRM 6.5.5).
                let through = match p == called {
                    false if p == "fixed_pkg" => format!("{declared}.{p}"),
                    _ => d.to_owned(),
                };
                (format!("ieee.{p}.{base}"), format!("ieee.{through}.{base}"))
            } else {
                let std = format!("std.standard.{base}");
                let found = STANDARD.iter().find(|s| s.0 == std);
                let base = found.unwrap_or_else(|| panic!("{base}")).1.to_owned();
                (base.clone(), base)
            };
            return Mark {
                seen: format!("ieee.{p}.{short}"),
                base,
                declared,
                open: text.open.contains(short),
                alias: text.aliases.contains(short),
            };
        }
        let (seen, base) = STANDARD
            .iter()
            .find(|s| s.0.rsplit('.').next() == Some(short))
            .unwrap_or_else(|| panic!("{called}: {name}"));
        Mark {
            seen: (*seen).to_owned(),
            base: (*base).to_owned(),
            declared: (*base).to_owned(),
            open: matches!(*base, STRING | BIT_VECTOR),
            alias: false,
        }
    };

    let mut text = Text::default();
    let mut expected = HashMap::new();
    let mut counts = Vec::new();
    for (called, declared, uses) in PACKAGES {
        let list = &texts[declared].subprograms;
        counts.push(list.len());
        for (n, s) in list.iter().enumerate() {
            let marks: Vec<Mark> = (s.parameters.iter())
                .map(|(_, m)| mark(called, declared, uses, m))
                .collect();
            let result = s.result.as_ref().map(|r| mark(called, declared, uses, r));
            let arguments: Vec<String> = (s.parameters.iter().zip(&marks).enumerate())
                .map(|(i, ((class, _), m))| {
                    let range = match m.base.contains(".fixed_pkg.") || m.base.contains(".float_pkg.") {
                        true => "(3 downto -2)",
                        false if m.base == STRING => "(1 to 4)",
                        false => "(3 downto 0)",
                    };
                    let constrained = format!("{}{}", m.seen, if m.open { range } else { "" });
                    match class.as_str() {
                        "signal" => text.signal(&m.seen, &constrained),
                        _ => text.object(&m.seen, &constrained, false, i),
                    }
                })
                .collect();
            let label = format!("{called}_{n}");
            let call = format!("ieee.{called}.{}({})", s.designator, arguments.join(", "));
            text.statement(&label, &call, result.as_ref().map(|r| r.seen.as_str()));
            expected.insert(label, (called, declared, s, marks, result));
        }
    }
    println!("{counts:?} subprograms");
    let source = format!(
        "library ieee;
entity top is end entity;
architecture rtl of top is
{}{}begin
  process
{}  begin
{}    wait;
  end process;
end architecture;
",
        text.takers(),
        text.signals.values().cloned().collect::<String>(),
        text.objects.values().cloned().collect::<String>(),
        text.statements
    );
    let report = designed(&source);
    let unit = &report.design.units[0].unit;
    let mut faults = Vec::new();
    let mut seen = 0;
    for s in &unit.stmts {
        let (Some(label), StmtKind::Call(call)) = (&s.label, &s.kind) else {
            continue;
        };
        seen += 1;
        let (called, declared, s, marks, result) = &expected[label.as_str()];
        let (call, given) = subject(unit, call);
        let Callee::Operation(Operation::Package {
            declaration,
            parameters,
            result: returned,
        }) = &call.callee
        else {
            faults.push(format!("{label}: {} is {:?}", s.designator, call.callee));
            continue;
        };
        let list: Vec<&str> = marks.iter().map(|m| m.declared.as_str()).collect();
        let gives = match result {
            Some(r) if list.is_empty() => format!("return {}", r.declared),
            Some(r) => format!(" return {}", r.declared),
            None => String::new(),
        };
        let signature = format!("{}[{}{gives}]", s.designator, list.join(", "));
        let name = unit.expanded_name(*declaration);
        if name != format!("ieee.{called}.{signature}") {
            faults.push(format!("{label}: {name}, not ieee.{called}.{signature}"));
        }
        let of = unit.declarations[declaration.index()].uninstantiated;
        let of = of.map(|d| unit.expanded_name(d));
        let package = (called != declared).then(|| format!("ieee.{declared}.{signature}"));
        if of != package {
            faults.push(format!("{label}: of {of:?}, not {package:?}"));
        }
        let named = parameters.iter().chain(returned);
        let wanted = marks.iter().chain(result);
        if named.clone().count() != wanted.clone().count() {
            faults.push(format!("{label}: {name} has other marks"));
        }
        for (d, m) in named.zip(wanted) {
            let mark = unit.expanded_name(*d);
            if mark != m.seen && !m.alias {
                faults.push(format!("{label}: {name} has the mark {mark}, not {}", m.seen));
            }
        }
        for (t, m) in argument_types(unit, call).iter().zip(marks) {
            if t.as_ref().is_some_and(|t| *t != m.base) {
                faults.push(format!("{label}: {name} has {t:?} for {}", m.base));
            }
        }
        if given != result.as_ref().map(|r| r.base.clone()) {
            faults.push(format!("{label}: {name} gives {given:?}"));
        }
    }
    assert_eq!(seen, expected.len());
    // The callees are those of this test.
    for s in &unit.subprograms {
        let name = unit.expanded_name(s.declaration);
        assert!(name.starts_with("work.top(rtl).take_"), "{name}");
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// In the designs of the corpus every call of a bundled package is an
/// operation or, for one of library STD, a callee with its attribute FOREIGN.
/// The two operands of a relational operator have one type, also where one is
/// converted implicitly (LRM 9.2.3, 9.3.6).
#[test]
fn corpus_calls_have_their_identity() {
    const KINDS: [&str; 7] = [
        "predefined operations",
        "of these with an operand of unknown type",
        "attributes",
        "of IEEE packages",
        "of STD.TEXTIO and STD.ENV",
        "of the design",
        "unknown",
    ];
    let designs = designs();
    let results = pool::map(
        &designs,
        |d| d.name.clone(),
        Reused::new,
        |r, design| {
            let s = r.load(&files_of(&design.files));
            let mut counts = [0usize; KINDS.len()];
            let mut faults = Vec::new();
            for top in &design.tops {
                let mut req = ElabRequest::new(&top.library, &top.unit);
                req.generics = top.generics.clone();
                req.arch_default = ArchDefault::LastInFileOrder;
                let report = s.design(&req).unwrap();
                for unit in report.design.units.iter().map(|u| &u.unit) {
                    let expressions = unit.exprs.iter().filter_map(|e| match &e.kind {
                        ExprKind::Call(c) => Some(c),
                        _ => None,
                    });
                    let statements = unit.stmts.iter().filter_map(|s| match &s.kind {
                        StmtKind::Call(c) => Some(c),
                        _ => None,
                    });
                    for call in expressions.chain(statements) {
                        let kind = match &call.callee {
                            Callee::Operation(Operation::Package { .. }) => 3,
                            Callee::Operation(Operation::Attribute { .. }) => 2,
                            Callee::Operation(o) => {
                                let types = argument_types(unit, call);
                                counts[1] += usize::from(types.contains(&None));
                                let relational = matches!(
                                    o,
                                    Operation::Binary(
                                        B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge
                                    )
                                );
                                if let [Some(l), Some(r)] = types.as_slice()
                                    && relational
                                    && l != r
                                {
                                    faults.push(format!("{}: {o:?} of {l}, {r}", design.name));
                                }
                                0
                            }
                            Callee::Subprogram(s) => {
                                let s = &unit.subprograms[s.index()];
                                let of = &unit.declarations[s.declaration.index()];
                                let foreign = matches!(s.body, Body::Foreign(_));
                                match (of.library.as_str(), foreign) {
                                    ("std", true) => 4,
                                    ("std" | "ieee", _) => {
                                        let name = unit.expanded_name(s.declaration);
                                        faults.push(format!("{}: callee {name}", design.name));
                                        5
                                    }
                                    _ => 5,
                                }
                            }
                            Callee::Unknown(_) => 6,
                        };
                        counts[kind] += 1;
                    }
                }
            }
            (counts, faults)
        },
    );
    let mut total = [0usize; KINDS.len()];
    let mut faults = Vec::new();
    for (counts, found) in results {
        faults.extend(found);
        for (t, c) in total.iter_mut().zip(counts) {
            *t += c;
        }
    }
    for (n, kind) in total.iter().zip(KINDS) {
        println!("{n} {kind}");
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    assert!(total[0] > 0 && total[3] > 0, "{total:?}");
}
