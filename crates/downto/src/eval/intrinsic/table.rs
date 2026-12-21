//! Which declarations have an intrinsic.
//!
//! An intrinsic is bound to one declaration: a subprogram declared at the
//! top of a package declaration of library IEEE whose source is one of the
//! bundled files, which only the session marks bundled, each with its
//! pinned content hash, and which has the designator and the profile, as
//! written, of a row below. A declaration of a user, or of a host-supplied
//! IEEE source, never matches, whatever its name: its body runs. So does a
//! homograph that hides or overloads a bundled declaration, since it is a
//! different declaration.
use crate::db::{Db, Origin};
use crate::index::UnitKind;
use crate::resolve::{Arena, DeclKey};

/// A logical operator of STD_LOGIC_1164 (LRM 16.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Logic {
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Xnor,
}

/// The operand shapes of a binary logical operator: two scalars, two
/// vectors, a vector and a scalar, a scalar and a vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Form {
    Ss,
    Vv,
    Vs,
    Sv,
}

/// A shift or rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Shift {
    Sll,
    Srl,
    Rol,
    Ror,
    Sla,
    Sra,
}

/// The strength strippers of STD_LOGIC_1164 and their tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Strip {
    X01,
    X01z,
    Ux01,
}

/// The argument of a conversion of STD_LOGIC_1164: a STD_ULOGIC, a
/// STD_ULOGIC_VECTOR, a BIT or a BIT_VECTOR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Arg {
    Sul,
    Sulv,
    Bit,
    Bits,
}

/// The element type of a numeric package: STD_ULOGIC, whose metavalues
/// the operations detect, or BIT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Elem {
    Std,
    Bit,
}

/// The operands of a numeric operation: two vectors, a vector and a
/// NATURAL or INTEGER, the reverse, a vector and an element, the reverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Operands {
    Vv,
    Vi,
    Iv,
    Ve,
    Ev,
}

/// A relational operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Cmp {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
}

/// An operation of NUMERIC_STD, NUMERIC_BIT and their unsigned variants
/// (LRM 16.8.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum NumOp {
    ToInteger,
    /// TO_UNSIGNED, TO_SIGNED and the vector conversions of the unsigned
    /// packages; `size_res` when the size is the length of a vector.
    ToVector {
        size_res: bool,
    },
    Resize {
        size_res: bool,
    },
    Add(Operands),
    Sub(Operands),
    Mul(Operands),
    Abs,
    Neg,
    Cmp(Cmp, Operands),
    /// SHIFT_LEFT, SHIFT_RIGHT, ROTATE_LEFT, ROTATE_RIGHT: `Sll`, `Srl`
    /// (arithmetic for SIGNED), `Rol`, `Ror`, with a NATURAL count.
    ShiftFn(Shift),
    /// The shift operators, with an INTEGER count.
    ShiftOp(Shift),
}

/// A function of MATH_REAL whose body uses only exact operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum RealOp {
    Sign,
    Ceil,
    Floor,
    Round,
    Trunc,
    Mod,
    Realmax,
    Realmin,
}

/// An intrinsic: the operation a bundled declaration denotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Op {
    Logic(Logic, Form),
    Not {
        vector: bool,
    },
    Reduce(Logic),
    Shift1164(Shift),
    ToBit,
    ToBitVector,
    ToStdULogic,
    /// To_StdLogicVector and To_StdULogicVector of a BIT_VECTOR (`Bits`)
    /// or of a STD_ULOGIC_VECTOR (`Sulv`): the elements in a
    /// `(N-1 downto 0)` vector.
    ToSulv(Arg),
    Strip(Strip, Arg),
    To01(Arg),
    Cond,
    IsX {
        vector: bool,
    },
    Num {
        elem: Elem,
        signed: bool,
        op: NumOp,
    },
    Real(RealOp),
}

/// The packages that have intrinsics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pkg {
    Logic,
    NumStd,
    NumBit,
    NumStdUnsigned,
    NumBitUnsigned,
    MathReal,
}

/// The bundled package of library IEEE that declares `key` at its top
/// level, if it is one with intrinsics.
fn package(db: &dyn Db, key: &DeclKey) -> Option<Pkg> {
    if key.instance.is_some() || !key.region.is_empty() || key.which.nth != 0 {
        return None;
    }
    let Arena::Unit(unit) = key.arena else {
        return None;
    };
    if !matches!(unit.file.origin(db), Origin::Bundled(_)) {
        return None;
    }
    let id = crate::resolve::unit_id(db, unit)?;
    if id.kind != UnitKind::Package || id.library.as_str() != "ieee" {
        return None;
    }
    Some(match id.primary.as_str() {
        "std_logic_1164" => Pkg::Logic,
        "numeric_std" => Pkg::NumStd,
        "numeric_bit" => Pkg::NumBit,
        "numeric_std_unsigned" => Pkg::NumStdUnsigned,
        "numeric_bit_unsigned" => Pkg::NumBitUnsigned,
        "math_real" => Pkg::MathReal,
        _ => return None,
    })
}

/// The intrinsic of the declaration `key` denotes, if it has one.
pub(crate) fn lookup(db: &dyn Db, key: &DeclKey) -> Option<Op> {
    let pkg = package(db, key)?;
    let profile = key.which.profile.as_ref();
    let rest = profile.strip_prefix("function(")?;
    let (params, result) = rest.split_once(')')?;
    let params: Vec<&str> = if params.is_empty() {
        Vec::new()
    } else {
        params.split(',').collect()
    };
    let name = key.name.as_str();
    match pkg {
        Pkg::Logic => logic(name, &params, result),
        Pkg::NumStd => numeric(Elem::Std, false, name, &params, result),
        Pkg::NumBit => numeric(Elem::Bit, false, name, &params, result),
        Pkg::NumStdUnsigned => numeric(Elem::Std, true, name, &params, result),
        Pkg::NumBitUnsigned => numeric(Elem::Bit, true, name, &params, result),
        Pkg::MathReal => real(name, &params, result),
    }
}

fn logic_op(name: &str) -> Option<Logic> {
    Some(match name {
        "\"and\"" => Logic::And,
        "\"nand\"" => Logic::Nand,
        "\"or\"" => Logic::Or,
        "\"nor\"" => Logic::Nor,
        "\"xor\"" => Logic::Xor,
        "\"xnor\"" => Logic::Xnor,
        _ => return None,
    })
}

/// The STD_LOGIC_1164 rows. In this edition STD_LOGIC_VECTOR names a
/// subtype of STD_ULOGIC_VECTOR, so the declarations use it only as a
/// type mark.
fn logic(name: &str, params: &[&str], result: &str) -> Option<Op> {
    const SUL: &str = "std_ulogic";
    const SULV: &str = "std_ulogic_vector";
    let arg = |m: &str| match m {
        SUL => Some(Arg::Sul),
        SULV | "std_logic_vector" => Some(Arg::Sulv),
        "bit" => Some(Arg::Bit),
        "bit_vector" => Some(Arg::Bits),
        _ => None,
    };
    if let Some(op) = logic_op(name) {
        return match (params, result) {
            ([SUL, SUL], "ux01") => Some(Op::Logic(op, Form::Ss)),
            ([SULV, SULV], SULV) => Some(Op::Logic(op, Form::Vv)),
            ([SULV, SUL], SULV) => Some(Op::Logic(op, Form::Vs)),
            ([SUL, SULV], SULV) => Some(Op::Logic(op, Form::Sv)),
            ([SULV], SUL) => Some(Op::Reduce(op)),
            _ => None,
        };
    }
    let shift = match name {
        "\"sll\"" => Some(Shift::Sll),
        "\"srl\"" => Some(Shift::Srl),
        "\"rol\"" => Some(Shift::Rol),
        "\"ror\"" => Some(Shift::Ror),
        _ => None,
    };
    if let Some(s) = shift {
        return matches!((params, result), ([SULV, "integer"], SULV)).then_some(Op::Shift1164(s));
    }
    match (name, params, result) {
        ("\"not\"", [SUL], "ux01") => Some(Op::Not { vector: false }),
        ("\"not\"", [SULV], SULV) => Some(Op::Not { vector: true }),
        ("to_bit", [SUL, "bit"], "bit") => Some(Op::ToBit),
        ("to_bitvector", [SULV, "bit"], "bit_vector") => Some(Op::ToBitVector),
        ("to_stdulogic", ["bit"], SUL) => Some(Op::ToStdULogic),
        ("to_stdlogicvector", [a @ ("bit_vector" | SULV)], "std_logic_vector")
        | ("to_stdulogicvector", [a @ ("bit_vector" | "std_logic_vector")], SULV) => {
            Some(Op::ToSulv(arg(a)?))
        }
        ("to_x01", [a], r) => strip(Strip::X01, arg(a)?, r, "x01"),
        ("to_x01z", [a], r) => strip(Strip::X01z, arg(a)?, r, "x01z"),
        ("to_ux01", [a], r) => strip(Strip::Ux01, arg(a)?, r, "ux01"),
        ("to_01", [a, SUL], r) => {
            let a = arg(a)?;
            let want = match a {
                Arg::Sul | Arg::Bit => SUL,
                Arg::Sulv | Arg::Bits => SULV,
            };
            (r == want).then_some(Op::To01(a))
        }
        ("\"??\"", [SUL], "boolean") => Some(Op::Cond),
        ("is_x", [SUL], "boolean") => Some(Op::IsX { vector: false }),
        ("is_x", [SULV], "boolean") => Some(Op::IsX { vector: true }),
        _ => None,
    }
}

fn strip(s: Strip, a: Arg, result: &str, scalar: &str) -> Option<Op> {
    let want = match a {
        Arg::Sul | Arg::Bit => scalar,
        Arg::Sulv | Arg::Bits => "std_ulogic_vector",
    };
    (result == want).then_some(Op::Strip(s, a))
}

/// The role of a type mark in a numeric profile.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Unsigned,
    Signed,
    Natural,
    Integer,
    Element,
    Boolean,
}

/// The rows of NUMERIC_STD and NUMERIC_BIT, and of their unsigned
/// variants, whose vectors are STD_ULOGIC_VECTOR or BIT_VECTOR read as
/// UNSIGNED (LRM 16.8.5.1).
fn numeric(
    elem: Elem,
    unsigned_pkg: bool,
    name: &str,
    params: &[&str],
    result: &str,
) -> Option<Op> {
    let role = |m: &str| -> Option<Role> {
        Some(match (m, elem, unsigned_pkg) {
            ("unresolved_unsigned", Elem::Std, false) | ("unsigned", Elem::Bit, false) => {
                Role::Unsigned
            }
            ("unresolved_signed", Elem::Std, false) | ("signed", Elem::Bit, false) => Role::Signed,
            ("std_ulogic_vector" | "std_logic_vector", Elem::Std, true)
            | ("bit_vector", Elem::Bit, true) => Role::Unsigned,
            ("std_ulogic", Elem::Std, _) | ("bit", Elem::Bit, _) => Role::Element,
            ("natural", ..) => Role::Natural,
            ("integer", ..) => Role::Integer,
            ("boolean", ..) => Role::Boolean,
            _ => return None,
        })
    };
    let ps: Vec<Role> = params.iter().map(|m| role(m)).collect::<Option<_>>()?;
    let r = role(result)?;
    let vec = |x: Role| matches!(x, Role::Unsigned | Role::Signed);
    // The vector type of the operation, and the scalar the other operand
    // must have for it: NATURAL with UNSIGNED, INTEGER with SIGNED.
    let num = |signed: bool, op: NumOp| Some(Op::Num { elem, signed, op });
    let int_of = |v: Role| {
        if v == Role::Signed {
            Role::Integer
        } else {
            Role::Natural
        }
    };
    let operands = |ps: &[Role]| -> Option<(bool, Operands)> {
        match *ps {
            [a, b] if vec(a) && a == b => Some((a == Role::Signed, Operands::Vv)),
            [a, b] if vec(a) && b == int_of(a) => Some((a == Role::Signed, Operands::Vi)),
            [a, b] if vec(b) && a == int_of(b) => Some((b == Role::Signed, Operands::Iv)),
            [a, Role::Element] if vec(a) => Some((a == Role::Signed, Operands::Ve)),
            [Role::Element, b] if vec(b) => Some((b == Role::Signed, Operands::Ev)),
            _ => None,
        }
    };
    let cmp = match name {
        "\"<\"" => Some(Cmp::Lt),
        "\"<=\"" => Some(Cmp::Le),
        "\">\"" => Some(Cmp::Gt),
        "\">=\"" => Some(Cmp::Ge),
        "\"=\"" => Some(Cmp::Eq),
        "\"/=\"" => Some(Cmp::Ne),
        _ => None,
    };
    if let Some(c) = cmp {
        let (signed, o) = operands(&ps)?;
        return (r == Role::Boolean && matches!(o, Operands::Vv | Operands::Vi | Operands::Iv))
            .then_some(Op::Num {
                elem,
                signed,
                op: NumOp::Cmp(c, o),
            });
    }
    match (name, ps.as_slice()) {
        ("\"+\"" | "\"-\"" | "\"*\"", [_, _]) => {
            let (signed, o) = operands(&ps)?;
            let rv = if signed { Role::Signed } else { Role::Unsigned };
            if r != rv || (name == "\"*\"" && matches!(o, Operands::Ve | Operands::Ev)) {
                return None;
            }
            let op = match name {
                "\"+\"" => NumOp::Add(o),
                "\"-\"" => NumOp::Sub(o),
                _ => NumOp::Mul(o),
            };
            num(signed, op)
        }
        ("\"abs\"", [Role::Signed]) if r == Role::Signed => num(true, NumOp::Abs),
        ("\"-\"", [Role::Signed]) if r == Role::Signed => num(true, NumOp::Neg),
        ("to_integer", [v]) if vec(*v) && r == int_of(*v) => {
            num(*v == Role::Signed, NumOp::ToInteger)
        }
        (
            "to_unsigned" | "to_signed" | "to_stdlogicvector" | "to_stdulogicvector"
            | "to_bitvector",
            [i, Role::Natural],
        ) if vec(r) && *i == int_of(r) => {
            num(r == Role::Signed, NumOp::ToVector { size_res: false })
        }
        (
            "to_unsigned" | "to_signed" | "to_stdlogicvector" | "to_stdulogicvector"
            | "to_bitvector",
            [i, v],
        ) if vec(r) && *v == r && *i == int_of(r) => {
            num(r == Role::Signed, NumOp::ToVector { size_res: true })
        }
        ("resize", [v, Role::Natural]) if vec(*v) && r == *v => {
            num(r == Role::Signed, NumOp::Resize { size_res: false })
        }
        ("resize", [v, w]) if vec(*v) && *w == *v && r == *v => {
            num(r == Role::Signed, NumOp::Resize { size_res: true })
        }
        (
            f @ ("shift_left" | "shift_right" | "rotate_left" | "rotate_right"),
            [v, Role::Natural],
        ) if vec(*v) && r == *v => {
            let s = match f {
                "shift_left" => Shift::Sll,
                "shift_right" => Shift::Srl,
                "rotate_left" => Shift::Rol,
                _ => Shift::Ror,
            };
            num(r == Role::Signed, NumOp::ShiftFn(s))
        }
        (
            f @ ("\"sll\"" | "\"srl\"" | "\"rol\"" | "\"ror\"" | "\"sla\"" | "\"sra\""),
            [v, Role::Integer],
        ) if vec(*v) && r == *v => {
            let s = match f {
                "\"sll\"" => Shift::Sll,
                "\"srl\"" => Shift::Srl,
                "\"rol\"" => Shift::Rol,
                "\"ror\"" => Shift::Ror,
                "\"sla\"" => Shift::Sla,
                _ => Shift::Sra,
            };
            num(r == Role::Signed, NumOp::ShiftOp(s))
        }
        _ => None,
    }
}

/// The MATH_REAL rows.
fn real(name: &str, params: &[&str], result: &str) -> Option<Op> {
    if result != "real" || params.iter().any(|p| *p != "real") {
        return None;
    }
    let op = match (name, params.len()) {
        ("sign", 1) => RealOp::Sign,
        ("ceil", 1) => RealOp::Ceil,
        ("floor", 1) => RealOp::Floor,
        ("round", 1) => RealOp::Round,
        ("trunc", 1) => RealOp::Trunc,
        ("\"mod\"", 2) => RealOp::Mod,
        ("realmax", 2) => RealOp::Realmax,
        ("realmin", 2) => RealOp::Realmin,
        _ => return None,
    };
    Some(Op::Real(op))
}
