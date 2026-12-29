//! Intrinsics: native implementations of functions of the bundled IEEE
//! packages STD_LOGIC_1164, NUMERIC_STD, NUMERIC_BIT, NUMERIC_STD_UNSIGNED,
//! NUMERIC_BIT_UNSIGNED and MATH_REAL, used in place of their interpreted
//! bodies.
//!
//! - [`table`]: which declarations have one. An intrinsic is bound to the
//!   declaration, never to a name: a user's function of the same name and
//!   profile, or a host's copy of the package, runs its own body.
//! - [`logic`], [`numeric`], [`real`]: the kernels. A kernel either returns
//!   the value the package body returns, with the same bounds and
//!   direction, or declines; a declined call runs the body. Kernels decline
//!   every call on which the body reports an assertion of severity ERROR or
//!   FAILURE or fails, so those diagnostics come from the body itself. The
//!   bodies of STD_LOGIC_1164 and of the numeric packages define their
//!   functions (LRM 16.7 b, 16.8.5.2); that of MATH_REAL is a guideline
//!   (16.6 b, G.1.2), and where it departs from a function's definition the
//!   kernel follows the definition (see [`real`]).
//!
//! A call that an intrinsic answers is evaluated as the body would be:
//! actuals are evaluated in the caller and converted to the subtypes of the
//! formals of the declaration, defaults come from the declaration, and the
//! result is as static as a call of the body (LRM 9.4.2 e, 9.4.3). The
//! package body is neither parsed nor lowered for it. The call is charged
//! steps in proportion to the elements it reads and writes, before its
//! kernel runs, so the limit on steps bounds its work.
//!
//! [`crate::db::Intrinsics::Off`] turns intrinsics off, so the package
//! bodies run; the intrinsics are tested against them.
mod logic;
mod numeric;
mod real;
pub(crate) mod table;

use super::direct::Ev;
use super::interp::{DEPTH, ELEMENTS, STEPS, Site};
use super::subtype::Sub;
use super::value::{ArrayData, Bounds, Value};
use super::{Stop, Why};
use crate::base::FastMap;
use crate::db::Intrinsics;
use crate::hir::{DeclData, ExprId};
use crate::index::UnitKind;
use crate::ir::Actual;
use crate::resolve::{Arena, DeclKey};
use std::rc::Rc;
use table::{NumOp, Op, Operands};

type R<T> = Result<T, Stop>;

/// A one-dimensional array of an enumeration type, as the kernels read
/// it: the position numbers of its elements, leftmost first.
pub(super) struct Vector<'a> {
    pub data: &'a [u8],
    pub bounds: Bounds,
}

impl<'a> Vector<'a> {
    /// The vector `v` holds, if it is one with packed elements.
    pub(super) fn of(v: &'a Value) -> Option<Self> {
        let a = v.array()?;
        let [bounds] = a.dims.as_slice() else {
            return None;
        };
        match &a.data {
            ArrayData::Bytes(data) => Some(Self {
                data,
                bounds: *bounds,
            }),
            _ => None,
        }
    }
}

pub(super) fn vector(bounds: Bounds, data: Vec<u8>) -> Value {
    Value::array1(bounds, ArrayData::Bytes(data))
}

pub(super) fn boolean(b: bool) -> Value {
    Value::boolean(b)
}

/// The steps a call of `op` with the converted actuals `args` is charged:
/// one per element of each array actual, plus the length a SIZE or NEW_SIZE
/// integer actual gives the result, plus, for a multiplication, the
/// product of the lengths of its operands, an integer operand counting
/// as long as the vector operand. Every result has at most this many
/// elements, and no kernel reads or writes more than this many.
fn cost(op: Op, args: &[Value]) -> u64 {
    let len = |i: usize| args.get(i).map_or(0, super::direct::elements);
    let read = args
        .iter()
        .map(super::direct::elements)
        .fold(0u64, u64::saturating_add);
    let extra = match op {
        Op::Num {
            op: NumOp::ToVector { size_res: false } | NumOp::Resize { size_res: false },
            ..
        } => args
            .get(1)
            .and_then(Value::int)
            .map_or(0, |s| u64::try_from(s).unwrap_or(0)),
        Op::Num {
            op: NumOp::Mul(o), ..
        } => {
            let (a, b) = match o {
                Operands::Vv => (len(0), len(1)),
                Operands::Vi => (len(0), len(0)),
                Operands::Iv => (len(1), len(1)),
                Operands::Ve | Operands::Ev => (len(0).max(len(1)), 1),
            };
            a.saturating_mul(b)
        }
        _ => 0,
    };
    read.saturating_add(extra)
}

/// The value `op` gives for the converted actuals `args`, or nothing when
/// the body is to answer.
fn eval(op: Op, args: &[Value]) -> Option<Value> {
    match op {
        Op::Logic(l, f) => logic::binary(l, f, args),
        Op::Not { vector } => logic::negate(vector, args),
        Op::Reduce(l) => logic::reduce(l, args),
        Op::Shift1164(s) => logic::shift(s, args),
        Op::ToBit => logic::to_bit(args),
        Op::ToBitVector => logic::to_bitvector(args),
        Op::ToStdULogic => logic::to_std_ulogic(args),
        Op::ToSulv(a) => logic::to_sulv(a, args),
        Op::Strip(s, a) => logic::strip(s, a, args),
        Op::To01(a) => logic::to_01(a, args),
        Op::Cond => logic::cond(args),
        Op::IsX { vector } => logic::is_x(vector, args),
        Op::Num { elem, signed, op } => numeric::eval(elem, signed, op, args),
        Op::Real(r) => real::eval(r, args),
    }
}

/// What one evaluator knows of intrinsics.
#[derive(Default)]
pub(crate) struct Cache {
    /// Whether the project uses intrinsics, once read.
    on: Option<bool>,
    /// The intrinsic of each called declaration, if it has one here.
    ops: FastMap<DeclKey, Option<Op>>,
    /// The subtypes of the formals of each declaration with an intrinsic.
    formals: FastMap<DeclKey, Option<Rc<[Sub]>>>,
}

impl Ev<'_> {
    /// The intrinsic of a call of `key` from the arena being evaluated, if
    /// one applies. None applies within the package that declares the
    /// function or within its body, where the body is not elaborated yet
    /// when the package is (LRM 14.4.2.1).
    pub(super) fn intrinsic_of(&mut self, key: &DeclKey) -> Option<Op> {
        let on = match self.run.intrinsics.on {
            Some(on) => on,
            None => {
                let on = self.project.options(self.db).intrinsics == Intrinsics::On;
                self.run.intrinsics.on = Some(on);
                on
            }
        };
        if !on {
            return None;
        }
        if let Some(op) = self.run.intrinsics.ops.get(key) {
            return *op;
        }
        let root = self.root_arena();
        let op = table::lookup(self.db, key).filter(|_| !in_own_package(self.db, root, key));
        self.run.intrinsics.ops.insert(key.clone(), op);
        op
    }

    /// The subtypes of the formals of the declaration `key`, evaluated
    /// where it is declared.
    pub(crate) fn spec_formals(&mut self, key: &DeclKey) -> Option<Rc<[Sub]>> {
        if let Some(f) = self.run.intrinsics.formals.get(key) {
            return f.clone();
        }
        let cx = self.cx_of(key.arena);
        let f = cx.table_find(key).and_then(|d| {
            let params = cx.tree().parameters(d).to_vec();
            self.within(key.arena, |ev| {
                params
                    .iter()
                    .map(|p| match ev.decl_data(*p) {
                        Some(DeclData::Object { subtype, .. }) => ev.indication(subtype).ok(),
                        _ => None,
                    })
                    .collect::<Option<Vec<Sub>>>()
            })
        });
        let f: Option<Rc<[Sub]>> = f.map(Rc::from);
        self.run.intrinsics.formals.insert(key.clone(), f.clone());
        f
    }

    /// A call of `key` at `e` with `actuals`, from the direct evaluator,
    /// answered by an intrinsic: `Ok(None)` when the body is to answer.
    /// The call is set up as [`Self::call_decl`] sets up the call of a
    /// body, so a failure while its actuals are evaluated is reported as
    /// it would be there.
    pub(super) fn intrinsic_call(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        actuals: &[Actual],
    ) -> R<Option<Value>> {
        let Some(op) = self.intrinsic_of(key) else {
            return Ok(None);
        };
        let top = self.run.site.is_none();
        let saved = (self.run.steps, self.run.elements);
        if top {
            self.open_site(Site {
                expr: e,
                callee: key.name.clone(),
            });
        }
        let r = self.intrinsic_apply(e, key, op, actuals);
        if top {
            self.close_site();
        }
        // A call the body answers starts again from where this one did.
        if matches!(r, Ok(None)) {
            self.give_up_steps(saved.0);
            self.run.elements = saved.1;
        }
        r
    }

    /// A call of `key` at `e` in a lowered body, answered by an intrinsic:
    /// `Ok(None)` when the body is to answer.
    pub(super) fn intrinsic_site(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        actuals: &[Actual],
    ) -> R<Option<Value>> {
        match self.intrinsic_of(key) {
            Some(op) => self.intrinsic_apply(e, key, op, actuals),
            None => Ok(None),
        }
    }

    /// Bind the actuals as the call of a body binds them, then run the
    /// kernel of `op`.
    fn intrinsic_apply(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        op: Op,
        actuals: &[Actual],
    ) -> R<Option<Value>> {
        // The body reports reaching the limit on nested calls.
        if self.run.frames.len() >= DEPTH {
            return Ok(None);
        }
        let Some(formals) = self.spec_formals(key) else {
            return Ok(None);
        };
        if actuals.len() > formals.len() || actuals.iter().any(|a| matches!(a, Actual::Place(_))) {
            return Ok(None);
        }
        let caller = self.cx.arena;
        let mut args = Vec::with_capacity(formals.len());
        for (i, fsub) in formals.iter().enumerate() {
            let (value, at) = match actuals.get(i).copied().unwrap_or(Actual::Default) {
                Actual::Value(x) => (self.within(caller, |ev| ev.expr_in(x, Some(fsub)))?, x),
                Actual::Default => match self.default_of(key, key.arena, i)? {
                    Some((arena, d)) => (self.within(arena, |ev| ev.expr_in(d, Some(fsub)))?, e),
                    None => return Err(Stop::NotStatic(Why::Typing)),
                },
                Actual::Place(_) => return Ok(None),
            };
            let (value, _) = self.within(caller, |ev| ev.bind(at, value, fsub.clone()))?;
            args.push(value);
        }
        // The work is charged to the limit on steps before it is done; at
        // that limit, the body reports it. Work the budget of the elaboration
        // does not hold uses it up, whatever the body would take.
        let before = self.run.steps;
        let charged = before.saturating_add(cost(op, &args));
        if charged > STEPS {
            return Ok(None);
        }
        self.run.steps = charged;
        if charged > self.run.most.0 {
            return self.limit(e, format!("more than {STEPS} steps"));
        }
        let Some(v) = eval(op, &args) else {
            self.give_up_steps(before);
            return Ok(None);
        };
        // The elements of the result count against the limit as those the
        // body creates do; at the limit, the body reports it.
        if let Value::Array(a) = &v {
            let total = self.run.elements.saturating_add(a.len() as u64);
            if total > ELEMENTS {
                return Ok(None);
            }
            self.run.elements = total;
            self.count(e, a.len() as u64)?;
        }
        Ok(Some(v))
    }
}

/// Whether `root`, the arena being evaluated, is in the package that
/// declares `key`, or in its body.
pub(crate) fn in_own_package(db: &dyn crate::db::Db, root: Arena, key: &DeclKey) -> bool {
    let root = match root {
        Arena::Unit(u) => u,
        Arena::Body(b) => b.unit(),
    };
    let Arena::Unit(own) = key.arena else {
        return false;
    };
    match (
        crate::resolve::unit_id(db, root),
        crate::resolve::unit_id(db, own),
    ) {
        (Some(r), Some(o)) => {
            matches!(r.kind, UnitKind::Package | UnitKind::PackageBody)
                && r.library == o.library
                && r.primary == o.primary
        }
        _ => true,
    }
}
