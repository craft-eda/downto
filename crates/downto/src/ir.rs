//! The lowered form of subprogram bodies that evaluation interprets.
//!
//! A body lowers to a flat list of [`Op`]s with jumps: statements become
//! branches, loops and stores, and every call of a declared subprogram in
//! an expression is hoisted out of it into a [`Op::Call`] that runs before
//! the expression and leaves its result in a hole the expression then
//! reads. Expressions without calls are evaluated whole by the direct
//! evaluator, so the interpreter needs no host recursion for calls: it
//! keeps its own stack of frames. Calls in the right operand of a
//! short-circuit operator are hoisted behind a jump, so they run only
//! when the left operand does not decide the result (LRM 9.2.1).
//!
//! Lowering reads typing and name resolution only, never values, so the
//! evaluation of a package that calls one of its own functions never waits
//! on itself. [`ir_body`] is a query per body: an edit inside one body
//! lowers that body again and nothing else.
mod callee;
mod lower;

pub use callee::{callee, subprogram_bodies_query, subprogram_body_query};
pub use lower::{actuals, ir_body, ir_body_query, thunk};

use crate::base::Name;
use crate::hir::{BodyId, Choice, DeclId, ExprId, Mode, ObjectClass, StmtId};
use crate::resolve::{Arena, DeclKey};
use std::collections::HashMap;
use std::sync::Arc;

/// Why a lowered operation cannot run in static evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gap {
    /// A signal, a wait, a shared variable or an object outside the body.
    Object,
    /// An access value, an allocator or a file.
    Access,
    /// A protected object or one of its methods.
    Protected,
    /// An alias this slice does not follow.
    Alias,
    /// A subprogram or package instance, or a generic subprogram.
    Instance,
    /// A subprogram without a body to interpret, as those of STD.
    Call,
    /// A construct the interpreter does not run.
    Unsupported,
}

/// Where a call leaves its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dest {
    /// The hole of the call expression.
    Hole,
    /// The hole of a condition converted by `??` (LRM 9.2.9).
    Cond,
    /// Nowhere: a procedure call.
    Discard,
}

/// The actual of one formal, by position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Actual {
    /// The value of an expression, for a constant parameter.
    Value(ExprId),
    /// A variable name, for a variable parameter of mode out or inout.
    Place(ExprId),
    /// No actual: the default expression of the formal.
    Default,
}

/// A call of a declared subprogram.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Call {
    /// The call expression, or the condition a `??` call converts.
    pub e: ExprId,
    pub callee: DeclKey,
    pub actuals: Result<Vec<Actual>, Gap>,
    pub dest: Dest,
}

/// One operation. Jump targets are indices into [`IrBody::code`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Op {
    /// Evaluate the expression into its own hole.
    Hole(ExprId),
    /// Jump when the hole of a left operand decides a short-circuit
    /// operator: its position is `on`.
    Short {
        lhs: ExprId,
        on: i64,
        to: u32,
    },
    Call(Arc<Call>),
    /// Assign the value of an expression to a variable target.
    Store {
        target: ExprId,
        value: ExprId,
    },
    /// Jump when the condition is `when`.
    Branch {
        cond: ExprId,
        when: bool,
        to: u32,
    },
    Jump(u32),
    /// Jump to the alternative whose choices cover the selector.
    Case {
        selector: ExprId,
        matching: bool,
        alternatives: Arc<[(Vec<Choice>, u32)]>,
        at: StmtId,
    },
    /// Start a for loop over a discrete range, or jump past it when the
    /// range is null.
    ForStart {
        slot: u32,
        range: ExprId,
        exit: u32,
    },
    /// Step the loop parameter and jump back, or fall through at the end.
    ForNext {
        slot: u32,
        body: u32,
    },
    Return {
        value: Option<ExprId>,
        at: StmtId,
    },
    /// An assertion whose condition was false, or a report statement.
    Report {
        message: Option<ExprId>,
        severity: Option<ExprId>,
        assertion: bool,
        at: StmtId,
    },
    /// Elaborate a local declaration of the body.
    Decl {
        slot: u32,
        decl: DeclId,
    },
    /// Stop: the construct cannot run in static evaluation.
    Gap {
        why: Gap,
        at: StmtId,
    },
    /// The end of a function body, reached without a return statement.
    NoReturn,
}

/// A parameter of the body's specification.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Param {
    pub key: DeclKey,
    /// The interface declaration in the tree of [`IrBody::parent`].
    pub decl: DeclId,
    pub class: ObjectClass,
    pub mode: Mode,
}

/// A lowered subprogram body, or an expression lowered as a thunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrBody {
    /// The arena whose expressions the operations name.
    pub arena: Arena,
    pub name: Name,
    pub function: bool,
    /// The arena that declares the body's specification and parameters.
    pub parent: Arena,
    /// The specification in the tree of `parent`.
    pub spec: Option<DeclId>,
    /// The body that encloses this one, for names of its objects.
    pub enclosing: Option<BodyId>,
    pub params: Vec<Param>,
    /// The declaration of each slot: the parameters first, then every
    /// local declaration of the body.
    pub slots: Vec<DeclKey>,
    pub slot_of: FastMap<DeclKey, u32>,
    pub code: Vec<Op>,
}

/// A map with [`FastHash`], for the lookups of the interpreter's inner
/// loop.
pub type FastMap<K, V> = HashMap<K, V, FastHash>;

/// A fast, non-cryptographic hasher in the manner of FxHash: keys are
/// declaration keys, types and expression ids that no input controls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FastHash;

impl std::hash::BuildHasher for FastHash {
    type Hasher = FastHasher;
    fn build_hasher(&self) -> FastHasher {
        FastHasher(0)
    }
}

pub struct FastHasher(u64);

impl FastHasher {
    fn add(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl std::hash::Hasher for FastHasher {
    fn write(&mut self, bytes: &[u8]) {
        let (chunks, rest) = bytes.as_chunks::<8>();
        for c in chunks {
            self.add(u64::from_le_bytes(*c));
        }
        if !rest.is_empty() {
            let mut b = [0u8; 8];
            b[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(b));
        }
    }
    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }
    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}
