//! The interpreter of lowered subprogram bodies ([`crate::ir`]).
//!
//! A call of a declared function in an expression the evaluator evaluates
//! runs the function's body here. The interpreter keeps its own stack of
//! frames, one per active call, and never recurses on the host stack for a
//! call: a call inside a body is an operation of its own that pushes a
//! frame. Each frame holds the parameters and local objects of its body,
//! and the results of the calls hoisted out of the expression being
//! evaluated. Expressions are evaluated by the direct evaluator in the
//! arena of the body, reading objects from the frames.
//!
//! Evaluation in static mode is pure: a call that would read a signal, a
//! shared variable or a file, wait, or call a subprogram this slice does
//! not interpret leaves the expression unevaluated with a reason, never a
//! diagnostic. Three limits bound each call evaluated from a declaration:
//! steps (operations executed), nested calls, and array elements created.
//! Each is deterministic; reaching one is a warning (DT0408) and leaves the
//! declaration unevaluated.
use super::direct::{Cx, Ev};
use super::env::LibMap;
use super::ops::{Fault, code};
use super::subtype::{Scalar, Sub};
use super::value::{ArrayData, ArrayVal, Bounds, Dir, Value};
use super::{Const, DeclVal, Loc, Severity, Stop, Why};
use crate::base::Name;
use crate::hir::{self, BodyId, Choice, DeclData, DeclId, DeclKind, Expr, ExprId, StmtId};
use crate::index::UnitKind;
use crate::infer::Via;
use crate::ir::{self, Actual, Dest, FastMap, Gap, IrBody, Op};
use crate::resolve::{Arena, DeclKey};
use std::rc::Rc;
use std::sync::Arc;

mod home;
mod resolver;
pub(crate) use resolver::{Execution, Reads, Resolver};

type R<T> = Result<T, Stop>;
/// The body a called subprogram resolves to, the declaration of the root
/// arena that encloses it, if any, whether the body is in the body of the
/// package being elaborated, and whether it is the body of an instance
/// declared in that package, at the end of its body.
type Callee = (BodyId, Option<DeclId>, bool, bool, Link);

/// The instances a call runs under (LRM 4.4, 4.9): that of the body, and
/// that of the declaration whose parameter defaults apply, with that
/// declaration when it is not the subprogram called, as for a generic
/// subprogram (LRM 6.5.6.2).
#[derive(Clone, Default)]
pub(super) struct Link {
    pub bscope: u32,
    pub fscope: u32,
    pub formal: Option<Rc<DeclKey>>,
    /// Whether the subprogram is foreign, so that its body does not run.
    pub foreign: bool,
}

/// The [`Link`] of a call of `key`, which runs the subprogram `t`.
fn link(t: &super::instance::Target, key: &DeclKey, foreign: bool) -> Link {
    Link {
        foreign,
        bscope: t.bscope,
        fscope: t.fscope,
        formal: (t.formal != *key).then(|| Rc::new(t.formal.clone())),
    }
}

/// The actuals of a call evaluated by its caller, by parameter, each with
/// its expression; none for a parameter that takes its default.
type Given = Vec<Option<(Value, ExprId)>>;
/// A lowered body, per expression of it the slot of its own frame the
/// expression names, and the context of its arena.
type Lowered = (Arc<IrBody>, Rc<[u32]>, Rc<Cx>);

/// Operations one call evaluated from a declaration may execute.
pub const STEPS: u64 = 10_000_000;
/// Calls that may be active at once.
pub const DEPTH: usize = 1_000;
/// Array elements one call evaluated from a declaration may create.
pub const ELEMENTS: u64 = 1 << 24;
/// Nested runs of the interpreter on the host stack, for calls the
/// lowering could not hoist, such as one in a default expression.
const HOST: u32 = 16;

/// The call, in the declaration being evaluated, whose interpretation is
/// under way: failures inside it are reported there.
pub(super) struct Site {
    pub expr: ExprId,
    pub callee: Name,
}

#[derive(Clone)]
pub(super) enum Slot {
    /// Not yet elaborated.
    Empty,
    Object {
        value: Value,
        sub: Sub,
        /// A variable, or a parameter of mode out or inout.
        writable: bool,
    },
    Subtype(Sub),
}

pub(super) struct Frame {
    pub ir: Arc<IrBody>,
    /// Per expression of the body, the slot of this frame it names, or
    /// `u32::MAX`.
    names: Rc<[u32]>,
    /// The context of the body's arena.
    cx: Rc<Cx>,
    pc: usize,
    pub slots: Vec<Slot>,
    pub holes: Holes,
    conds: Holes,
    /// The frame of the body that encloses this body.
    link: Option<usize>,
    /// The result subtype of a function.
    result: Option<Sub>,
    /// The call expression in the caller and where its result goes.
    call: ExprId,
    dest: Dest,
    /// Parameters of mode out or inout and the places of their actuals.
    outs: Vec<(u32, Place, ExprId)>,
    /// The protected object whose state this frame holds (LRM 14.4.2.5).
    pub(super) object: Option<u32>,
    /// A method call through an object name: the frame below this one is
    /// the state of the object, parked again when this frame returns.
    release: bool,
    /// The protected objects and file objects the declarations of this
    /// frame created, released when it returns.
    owns: Vec<Value>,
    /// For the state of a protected object: the storage it holds.
    held: u64,
    /// The instance the body belongs to, or 0.
    scope: u32,
    /// What statements that lacked a value left unknown in this frame.
    lacks: Option<Box<Lacks>>,
}

/// While library packages are elaborated, what an interpreted call that
/// went on past a statement lacking a value because of a need does not
/// know: the slots that statement would have written, and the results of
/// the calls and operands it would have left in holes.
#[derive(Default)]
struct Lacks {
    slots: Vec<bool>,
    exprs: crate::base::FastSet<ExprId>,
}

impl Frame {
    fn unknown(&self, slot: u32) -> bool {
        self.lacks
            .as_ref()
            .is_some_and(|l| l.slots.get(slot as usize).copied().unwrap_or(false))
    }

    fn set_unknown(&mut self, slot: u32, unknown: bool) {
        if !unknown && self.lacks.is_none() {
            return;
        }
        let n = self.slots.len();
        let l = self.lacks.get_or_insert_with(Box::default);
        if l.slots.len() < n {
            l.slots.resize(n, false);
        }
        if let Some(s) = l.slots.get_mut(slot as usize) {
            *s = unknown;
        }
    }

    /// The hole of `e` lacks its value; a value left in it later, as in
    /// the next iteration of a loop, is read first.
    fn lack_expr(&mut self, e: ExprId) {
        self.holes.remove(&e);
        self.conds.remove(&e);
        self.lacks.get_or_insert_with(Box::default).exprs.insert(e);
    }
}

/// The frame of a [`Place`] in an object an allocator created, whose slot
/// is the slot of the object in the heap.
const HEAP_FRAME: usize = usize::MAX;

/// A variable or a part of one: its frame and slot, the path to the part,
/// and the subtype of the part. An object an allocator created has frame [`HEAP_FRAME`].
#[derive(Clone)]
pub(super) struct Place {
    frame: usize,
    slot: u32,
    path: Vec<Step>,
    pub(super) sub: Sub,
}

#[derive(Clone, Copy)]
enum Step {
    /// An element, by its offset in the array's elements.
    Elem(usize),
    /// Consecutive elements of a one-dimensional array.
    Slice {
        from: usize,
        len: usize,
    },
    Field(usize),
}

#[derive(Default)]
pub(crate) struct Run {
    pub(super) frames: Vec<Frame>,
    pub(super) site: Option<Site>,
    pub(super) steps: u64,
    /// The steps that the budget of the elaboration has counted, and the most
    /// that the call under way may take: [`STEPS`], or what the budget leaves.
    counted: u64,
    pub(super) most: Most,
    pub(super) elements: u64,
    /// For a [`Resolver`], what the variables of the outermost frame have at
    /// the start of a loop and after each iteration.
    seen: Option<Vec<Vec<Value>>>,
    /// While library packages are elaborated, how many reads and calls
    /// lacked a value because of a need; debug builds check that no
    /// operation completes after one.
    pub(super) lacks: std::cell::Cell<u32>,
    host: u32,
    /// The declarations of the root arena being evaluated, innermost last,
    /// each with whether an interpreted call asked for its value.
    pub(super) decls: Vec<(DeclId, bool)>,
    /// Each lowered body, with the slot each of its expressions names.
    irs: FastMap<BodyId, Lowered>,
    /// The body each called subprogram resolves to, with the declaration
    /// that encloses it when that is a declaration of the root arena, and
    /// whether it is in the body of the package being elaborated.
    callees: FastMap<DeclKey, Result<Callee, Stop>>,
    /// The same, per call in a lowered body.
    sites: FastMap<(Arena, ExprId, u32), Result<Callee, Stop>>,
    /// The same as `callees`, for calls under an instance.
    scoped_callees: FastMap<(u32, DeclKey), Result<Callee, Stop>>,
    /// Whether a declaration of an arena can be of a foreign subprogram.
    may_be_foreign: FastMap<Arena, bool>,
    /// The subtypes of the parameters and results of subprograms declared in
    /// a design unit, in the block whose environment holds, by the arena and
    /// the declaration of the specification and the instance evaluated: they cannot depend on the frame
    /// of an enclosing call, but each block elaborates its own (LRM 14.5.3).
    formals: FastMap<(Arena, Option<DeclId>, u32), Rc<Formals>>,
    /// Those of `formals` that no block changes: of the subprograms declared
    /// in library packages outside any instance, with the values of the
    /// library packages that hold.
    library_formals: Option<LibraryFormals>,
    pub(super) intrinsics: super::intrinsic::Cache,
    /// The objects allocators created, the file objects and the effects
    /// of the declaration being evaluated.
    pub(super) store: super::store::Store,
    /// The state of each protected object the declaration being evaluated
    /// created, by [`Value::Protected`] index: parked while none of its
    /// methods runs, taken while one does.
    pub(super) objects: Vec<Option<Frame>>,
    /// Indexes of [`Self::objects`] whose scope has ended, free for reuse.
    pub(super) free_objects: Vec<u32>,
    /// The designated subtype of each access type declared in a design
    /// unit, by the package instance evaluated, in the block whose
    /// environment holds: each block elaborates its own (LRM 14.5.3).
    pub(super) designated: FastMap<(u32, crate::ty::Ty), R<Sub>>,
    /// The lowered declarations of the body of each protected type.
    pub(super) bodies: FastMap<DeclKey, Option<Arc<IrBody>>>,
    /// The native subprogram of each called declaration, if it has one.
    pub(super) natives: FastMap<DeclKey, Option<super::native::Native>>,
}

type LibraryFormals = (
    Option<LibMap>,
    FastMap<(Arena, Option<DeclId>), Rc<Formals>>,
);

/// Whether `a` and `b` are the same values of the library packages.
fn same_library(a: &Option<LibMap>, b: &Option<LibMap>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// A limit on the steps of a call.
#[derive(Clone, Copy)]
pub(super) struct Most(pub(super) u64);

impl Default for Most {
    fn default() -> Self {
        Self(STEPS)
    }
}

/// What [`Run::enter_decl`] set aside.
pub(super) struct Saved {
    frames: Vec<Frame>,
    site: Option<Site>,
    steps: u64,
    elements: u64,
    store: super::store::Store,
    objects: Vec<Option<Frame>>,
    free_objects: Vec<u32>,
}

impl Run {
    /// Forget the parameter and designated subtypes computed so far,
    /// which may have read values that elaboration gives later.
    pub(super) fn forget(&mut self) {
        self.formals.clear();
        self.designated.clear();
    }

    /// Forget what the calls of subprograms of instances run, as the
    /// instances their names denote change.
    pub(super) fn rebind(&mut self) {
        self.callees.clear();
        self.scoped_callees.clear();
        self.sites.clear();
        self.forget();
    }

    /// Whether a call made by the evaluation of root declaration `d`, which
    /// is under way, is.
    pub(super) fn called_by(&self, d: DeclId) -> bool {
        !self.frames.is_empty()
            || self
                .decls
                .iter()
                .rev()
                .take_while(|(x, _)| *x != d)
                .any(|(_, called)| *called)
    }

    /// Start evaluating root declaration `d`, apart from any call that
    /// asked for its value.
    pub(super) fn enter_decl(&mut self, d: DeclId) -> Saved {
        self.decls.push((d, !self.frames.is_empty()));
        Saved {
            frames: std::mem::take(&mut self.frames),
            site: self.site.take(),
            steps: std::mem::take(&mut self.steps),
            elements: std::mem::take(&mut self.elements),
            store: std::mem::take(&mut self.store),
            objects: std::mem::take(&mut self.objects),
            free_objects: std::mem::take(&mut self.free_objects),
        }
    }

    pub(super) fn leave_decl(&mut self, saved: Saved) {
        self.decls.pop();
        self.frames = saved.frames;
        self.site = saved.site;
        self.steps = saved.steps;
        self.elements = saved.elements;
        self.store = saved.store;
        self.objects = saved.objects;
        self.free_objects = saved.free_objects;
    }
}

fn why(g: Gap) -> Why {
    match g {
        Gap::Object => Why::Object,
        Gap::Protected => Why::Protected,
        Gap::Alias => Why::Alias,
        Gap::Instance => Why::Instance,
        Gap::Call => Why::Call,
        Gap::Unsupported => Why::Unsupported,
    }
}

impl Ev<'_> {
    fn ir(&mut self, b: BodyId) -> Arc<IrBody> {
        self.body(b).0
    }

    /// The lowered body `b`, and per expression of it the slot of its own
    /// frame that the expression names.
    fn body(&mut self, b: BodyId) -> Lowered {
        if let Some(x) = self.run.irs.get(&b) {
            return x.clone();
        }
        let ir = ir::ir_body(self.db, self.project, b);
        let cx = self.cx_of(Arena::Body(b));
        let mut names = vec![u32::MAX; cx.expr_count()];
        for (e, k) in cx.decl_uses() {
            if let (Some(&s), Some(n)) = (ir.slot_of.get(k), names.get_mut(e.0 as usize)) {
                *n = s;
            }
        }
        let names: Rc<[u32]> = names.into();
        self.run
            .irs
            .insert(b, (ir.clone(), names.clone(), cx.clone()));
        (ir, names, cx)
    }

    /// The value of the object of the innermost frame that `e` names.
    pub(super) fn local(&self, e: ExprId) -> Option<Value> {
        let f = self.run.frames.last()?;
        if f.ir.arena != self.cx.arena {
            return None;
        }
        let s = *f.names.get(e.0 as usize)?;
        match f.slots.get(s as usize)? {
            Slot::Object { value, .. } if !f.unknown(s) => Some(value.clone()),
            _ => None,
        }
    }

    /// The object or subtype `key` declares in an active frame, following
    /// the bodies that enclose the innermost one.
    pub(super) fn frame_decl(&self, key: &DeclKey) -> Option<DeclVal> {
        let mut i = self.run.frames.len().checked_sub(1)?;
        loop {
            let f = &self.run.frames[i];
            if let Some(&s) = f.ir.slot_of.get(key) {
                if f.unknown(s) {
                    return Some(self.lacked());
                }
                return Some(match &f.slots[s as usize] {
                    Slot::Object { value, sub, .. } => DeclVal::Constant(Ok(Const {
                        value: value.clone(),
                        sub: sub.clone(),
                        global: false,
                    })),
                    Slot::Subtype(s) => DeclVal::Subtype(Ok(s.clone())),
                    Slot::Empty => DeclVal::Deferred(Why::Order),
                });
            }
            i = f.link?;
        }
    }

    /// A read of what a statement that lacked a value left unknown.
    #[cold]
    fn lacked(&self) -> DeclVal {
        self.lack();
        DeclVal::Deferred(Why::Need)
    }

    /// Count a read or call that lacks a value because of a need.
    pub(super) fn lack(&self) {
        self.run.lacks.set(self.run.lacks.get().wrapping_add(1));
    }

    /// Whether the hole of `e` in the innermost frame lacks its value
    /// because of a need; such a read is counted.
    #[inline]
    pub(super) fn lacking(&self, e: ExprId) -> bool {
        let Some(f) = self.run.frames.last() else {
            return false;
        };
        let Some(l) = &f.lacks else {
            return false;
        };
        let lacks = l.exprs.contains(&e) && f.ir.arena == self.cx.arena;
        if lacks {
            self.lacked();
        }
        lacks
    }

    /// The value at `p`, unless a statement that lacked a value left the
    /// object unknown.
    pub(super) fn read_known(&self, p: &Place) -> R<Value> {
        if p.frame != HEAP_FRAME
            && self
                .run
                .frames
                .get(p.frame)
                .is_some_and(|f| f.unknown(p.slot))
        {
            self.lacked();
            return Err(Stop::NotStatic(Why::Need));
        }
        Ok(self.read(p))
    }

    /// The value a hoisted call left for `e`, or of the object of the
    /// innermost frame that `e` names: what needs no evaluation.
    pub(super) fn ready(&self, e: ExprId) -> Option<Value> {
        let f = self.run.frames.last()?;
        if f.ir.arena != self.cx.arena {
            return None;
        }
        if let Some(v) = f.holes.get(&e) {
            return Some(v.clone());
        }
        let s = *f.names.get(e.0 as usize)?;
        match f.slots.get(s as usize)? {
            Slot::Object { value, .. } if !f.unknown(s) => Some(value.clone()),
            _ => None,
        }
    }

    /// The body that executes a call of `key` at `at`. Calling a body that
    /// is not elaborated yet is an error (LRM 14.4.2.1). Within one design
    /// unit that is certain for a body declared after the declaration
    /// being evaluated, and for a body in the package body of the package
    /// being evaluated, which is elaborated after the package (14.4.1);
    /// both are reported. The order of elaboration across units is left to
    /// elaboration.
    fn callee_body(&mut self, at: ExprId, key: &DeclKey) -> R<(BodyId, Link)> {
        let cur = self.inst.cur;
        let cached = if cur == 0 {
            self.run.callees.get(key).cloned()
        } else {
            self.run.scoped_callees.get(&(cur, key.clone())).cloned()
        };
        let found = match cached {
            Some(r) => r,
            None => {
                let r = self.find_callee(key);
                if cur == 0 {
                    self.run.callees.insert(key.clone(), r.clone());
                } else {
                    self.run
                        .scoped_callees
                        .insert((cur, key.clone()), r.clone());
                }
                r
            }
        };
        self.elaborated(at, key, found)
    }

    /// [`Self::callee_body`] for the call at `at` in a lowered body of
    /// `arena`, kept per call site.
    fn site_body(&mut self, arena: Arena, at: ExprId, key: &DeclKey) -> R<(BodyId, Link)> {
        let site = (arena, at, self.inst.cur);
        let found = match self.run.sites.get(&site) {
            Some(r) => r.clone(),
            None => {
                let r = self.find_callee(key);
                self.run.sites.insert(site, r.clone());
                r
            }
        };
        self.elaborated(at, key, found)
    }

    /// Whether what is evaluated is the interface of a component, which is
    /// elaborated with each instance of it and not with its declaration
    /// (LRM 14.4.2.8, 14.5.4): every body of the package or declarative
    /// part that declares the component is elaborated then. The header of
    /// an instance evaluates defaults outside any declaration.
    fn in_component(&self) -> bool {
        let Some(&(d, _)) = self.run.decls.last() else {
            return self.env.is_some() && self.library.is_none();
        };
        let tree = self.root_cx.tree();
        tree.regions.iter().any(|list| {
            matches!(list.owner, hir::Owner::Interface(_))
                && list.parent.is_some_and(|r| {
                    matches!(tree.region(r).owner, hir::Owner::Decl(o)
                        if tree.decl(o).kind == hir::DeclKind::Component)
                })
                && list
                    .entries
                    .iter()
                    .any(|e| matches!(e.kind, hir::EntryKind::Decl(x) if x == d))
        })
    }

    /// The body `found` if it is elaborated when the call at `at` runs.
    fn elaborated(&mut self, at: ExprId, key: &DeclKey, found: R<Callee>) -> R<(BodyId, Link)> {
        if matches!(found, Err(Stop::NotStatic(Why::Endless)))
            && self.env.is_some()
            && self.library.as_ref().is_none_or(|l| !l.probing())
        {
            self.without_end(key, at);
        }
        if matches!(found, Err(Stop::NotStatic(Why::Instance)))
            && self.env.is_some()
            && self.library.as_ref().is_none_or(|l| !l.probing())
        {
            self.report(
                Some(Loc::Expr(at)),
                Fault::new(
                    code::NOT_ELABORATED,
                    format!(
                        "{} is not called: it belongs to a package instance whose subprograms \
                         need the block that declares the instance, so the value is not known",
                        key.name
                    ),
                ),
                Severity::Warning,
            );
        }
        let (b, decl, in_own_body, in_instance, link) = found?;
        let later = matches!(
            (self.run.decls.last(), decl),
            (Some(&(cur, _)), Some(s)) if s > cur
        );
        // While library packages are elaborated, a body in a package body
        // not elaborated yet: that body is elaborated first (LRM 14.2,
        // 14.4.2.1), unless its elaboration waits for this part, on a
        // cycle of parts that wait for each other.
        if let Some(library) = &self.library {
            match library.access(
                b.unit(),
                super::env::NeedKind::Call,
                super::env::Target::Body(b),
            ) {
                super::env::Access::Free => {}
                super::env::Access::Need => {
                    self.lack();
                    return Err(Stop::NotStatic(Why::Need));
                }
                super::env::Access::Report => {
                    let package = crate::resolve::unit_id(self.db, b.unit())
                        .map_or_else(|| "?".to_string(), |id| id.primary.to_string());
                    return self.fail(
                        at,
                        Fault::new(
                            code::EARLY,
                            format!(
                                "{} is called before its body is elaborated: the body is in the \
                                 body of package {package}, whose elaboration waits, before it \
                                 reaches the body, for the part that calls it, so the parts wait \
                                 for each other (LRM 14.2, 14.4.2.1)",
                                key.name
                            ),
                        ),
                    );
                }
            }
        }
        if (in_own_body || later || in_instance) && self.in_component() {
            return Ok((b, link));
        }
        if in_own_body || later {
            let what = if in_own_body {
                "in the body of the package being elaborated"
            } else {
                "declared after the declaration being elaborated"
            };
            return self.fail(
                at,
                Fault::new(
                    code::EARLY,
                    format!(
                        "{} is called before its body is elaborated: the body is {what}",
                        key.name
                    ),
                ),
            );
        }
        // Elaborated at the end of the package body (LRM 4.4, 4.9,
        // 14.4.2.2): evaluated as written, and reported under --strict.
        if in_instance {
            self.report(
                Some(Loc::Expr(at)),
                Fault::new(
                    crate::base::strict::INSTANCE_EARLY_CALL,
                    format!(
                        "{} is called before its body is elaborated: the body of an instance \
                         declared in a package is at the end of that package's body",
                        key.name
                    ),
                ),
                Severity::Error,
            );
        }
        Ok((b, link))
    }

    /// Whether `key` declares a foreign subprogram, whose body is neither
    /// elaborated nor executed (LRM 4.3, 14.4.1, 14.6).
    fn is_foreign(&mut self, key: &DeclKey) -> bool {
        let db = self.db;
        let may = self.run.may_be_foreign.entry(key.arena);
        *may.or_insert_with(|| crate::infer::may_be_foreign(db, key.arena))
            && crate::infer::is_foreign(db, self.project, key)
    }

    /// The foreign subprogram that a call of `key`, which has no body, calls:
    /// its parameters take their actuals as those of any other do (LRM 4.3,
    /// 9.3.4, 14.6). A subprogram that is not foreign needs its body.
    fn bodyless(&mut self, key: &DeclKey) -> R<(Lowered, Link)> {
        let t = self.target(key)?;
        if !self.is_foreign(key) && !self.is_foreign(&t.body) {
            return Err(Stop::NotStatic(Why::Call));
        }
        let declared = self.specification(&t.body)?;
        Ok((declared, link(&t, key, true)))
    }

    /// The subprogram that `key` declares, without its body.
    fn specification(&mut self, key: &DeclKey) -> R<Lowered> {
        let ir = ir::declared(self.db, key).ok_or(Stop::NotStatic(Why::Call))?;
        Ok((Arc::new(ir), Rc::from([]), self.cx_of(key.arena)))
    }

    /// The body of the subprogram `key` declares, the declaration of the
    /// root arena that encloses that body, if one does, and whether the
    /// body is in the package body of the root package.
    fn find_callee(&mut self, key: &DeclKey) -> R<Callee> {
        let t = self.target(key)?;
        let b = super::instance::body_of(self.db, self.project, &t)
            .map_err(|g| Stop::NotStatic(why(g)))?;
        let foreign = self.is_foreign(key) || self.is_foreign(&t.body);
        let link = link(&t, key, foreign);
        let root = self.root_arena();
        let scope = hir::body_scope(self.db, b);
        let parent = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let decl = if parent == root { scope.decl } else { None };
        let in_own_body = if let Arena::Unit(u) = root
            && b.unit() != u
            && let (Some(r), Some(c)) = (
                crate::resolve::unit_id(self.db, u),
                crate::resolve::unit_id(self.db, b.unit()),
            ) {
            r.kind == UnitKind::Package
                && c.kind == UnitKind::PackageBody
                && r.library == c.library
                && r.primary == c.primary
        } else {
            false
        };
        // The body of an instance declared in the package runs as the
        // generic-mapped body at the end of the package body (LRM 4.4,
        // 4.9), wherever the uninstantiated body is: elaborating that one
        // has no effect (LRM 14.4.2.2).
        match self.instance_body_in_root(t.bscope) {
            Some(report) => Ok((b, None, false, report, link)),
            None => Ok((b, decl, in_own_body, false, link)),
        }
    }

    /// Whether a body run under the instance `scope` is the body of a
    /// subprogram instance or package instance declared immediately in
    /// the package being evaluated or in the package whose body is being
    /// evaluated, or in an instance of a package being evaluated in its
    /// own arena: that body is at the end of the package's body (LRM 4.4,
    /// 4.9) and is elaborated there (LRM 14.4.2.2, 14.4.2.9). None when
    /// it is not; whether the package is elaborated, which an uninstantiated
    /// package is not, when it is.
    fn instance_body_in_root(&self, scope: u32) -> Option<bool> {
        let Arena::Unit(root) = self.root_arena() else {
            return None;
        };
        let r = crate::resolve::unit_id(self.db, root)?;
        let package = |a: Arena| match (r.kind, a) {
            (UnitKind::Package, a) => a == Arena::Unit(root),
            (UnitKind::PackageBody, Arena::Unit(u)) => crate::resolve::unit_id(self.db, u)
                .is_some_and(|p| {
                    p.kind == UnitKind::Package && p.library == r.library && p.primary == r.primary
                }),
            _ => false,
        };
        // The instance whose declarations the evaluated arena holds, if
        // the arena is evaluated under one.
        let root_site = self.inst.get(self.inst.root).map(|s| s.site.clone());
        let mut id = scope;
        while let Some(sc) = self.inst.get(id) {
            if let crate::resolve::Container::Decl(k) = &sc.site
                && let Some(shape) = sc.info.shape.as_ref()
                && package(k.arena)
            {
                let immediate = match &k.instance {
                    None => k.region.is_empty(),
                    Some(j) => {
                        k.region.len() == j.depth as usize
                            && root_site.as_ref() == Some(&j.container)
                    }
                };
                // A subprogram instance runs its own body; code that runs
                // under a package instance was reached through a call of one
                // of its subprograms, whose bodies are in its package body.
                let runs_its_body = shape.subprogram.is_none() || id == scope;
                if immediate && runs_its_body {
                    // An uninstantiated package is not elaborated.
                    let elaborated = k.instance.is_some()
                        || !matches!(k.arena, Arena::Unit(u)
                            if crate::resolve::uninstantiated_unit(self.db, u));
                    return Some(elaborated);
                }
            }
            if sc.parent >= id {
                break;
            }
            id = sc.parent;
        }
        None
    }

    /// Start a call evaluated from a declaration, with limits of its own.
    pub(super) fn open_site(&mut self, site: Site) {
        self.run.site = Some(site);
        self.run.steps = 0;
        self.run.counted = 0;
        self.run.elements = 0;
        self.meet_budget();
    }

    /// End the call under way.
    pub(super) fn close_site(&mut self) {
        self.count_steps();
        self.run.site = None;
    }

    /// Count the steps the call under way took since they were last counted in
    /// the budget of the elaboration.
    #[inline]
    pub(super) fn count_steps(&mut self) {
        if self.run.site.is_some()
            && let Some(m) = &self.meter
        {
            m.spend(self.run.steps.saturating_sub(self.run.counted));
            self.run.counted = self.run.steps;
        }
    }

    /// Let the call under way, whose steps are counted, take no more steps
    /// than the budget leaves: past them the budget is used up, and what is
    /// elaborated is given up.
    #[inline]
    pub(super) fn meet_budget(&mut self) {
        if let Some(m) = &self.meter {
            self.run.most = Most(STEPS.min(self.run.steps.saturating_add(m.left())));
        }
    }

    /// Count the steps of the call under way as a declaration it reads is
    /// evaluated.
    #[cold]
    pub(super) fn pause_budget(&mut self) {
        self.count_steps();
    }

    /// Go on with that call, whose steps are counted, with what the
    /// declaration left of the budget.
    #[cold]
    pub(super) fn resume_budget(&mut self) {
        self.run.counted = self.run.steps;
        self.meet_budget();
    }

    /// Count `n` units of work in the budget of the elaboration.
    #[inline]
    pub(crate) fn spend(&self, n: u64) {
        if let Some(m) = &self.meter {
            m.spend(n);
        }
    }

    /// Whether the budget of the elaboration is used up.
    #[inline]
    pub(crate) fn spent(&self) -> bool {
        self.meter.as_ref().is_some_and(|m| m.over())
    }

    /// Stop at a limit, with a warning at `at` or at the call under way.
    pub(super) fn limit<T>(&mut self, at: ExprId, what: String) -> R<T> {
        self.report(
            self.run.frames.is_empty().then_some(Loc::Expr(at)),
            Fault::new(code::LIMIT, format!("evaluation stopped: {what}")),
            Severity::Warning,
        );
        Err(Stop::NotStatic(Why::Limit))
    }

    /// Charge `n` steps for the array elements an operation at `at` reads,
    /// before it reads them. Outside a call evaluated from a declaration they
    /// count in the budget of the elaboration alone.
    pub(super) fn charge(&mut self, at: ExprId, n: u64) -> R<()> {
        if self.run.site.is_none() {
            return self.count(at, n);
        }
        self.run.steps = self.run.steps.saturating_add(n);
        if self.run.steps > self.run.most.0 {
            return self.limit(at, format!("more than {STEPS} steps"));
        }
        Ok(())
    }

    /// Count `n` array elements that `at` creates against the limit.
    pub(super) fn allocate(&mut self, at: ExprId, n: u128) -> R<()> {
        let total = u128::from(self.run.elements).saturating_add(n);
        if total > u128::from(ELEMENTS) {
            return self.limit(
                at,
                format!("more than {ELEMENTS} array elements would be created"),
            );
        }
        self.run.elements = total as u64;
        self.count(at, n as u64)
    }

    /// Count `n` elements or values that `at` reads or creates in the budget of
    /// the elaboration, with the steps taken so far, before it does.
    #[inline]
    pub(super) fn count(&mut self, at: ExprId, n: u64) -> R<()> {
        // Static evaluation has no budget: the rest is kept out of its way.
        if self.meter.is_none() || n == 0 {
            return Ok(());
        }
        self.count_metered(at, n)
    }

    #[inline(never)]
    fn count_metered(&mut self, at: ExprId, n: u64) -> R<()> {
        self.count_steps();
        self.spend(n);
        if self.spent() {
            return self.limit(at, "the work of the elaboration is at its limit".to_owned());
        }
        self.meet_budget();
        Ok(())
    }

    /// Go back to `steps` steps of the call under way, for work that is done
    /// again in another way. The budget of the elaboration keeps the steps
    /// given up: they were taken.
    pub(super) fn give_up_steps(&mut self, steps: u64) {
        self.count_steps();
        self.run.steps = steps;
        self.run.counted = steps;
        self.meet_budget();
    }

    /// What a call of the declared operator `key` at `e` in a chain of
    /// operators finds before it evaluates its actuals, as
    /// [`Self::call_decl`] finds it: the limit of nested calls, or the body
    /// that runs, with what asking library elaboration for that body
    /// gives. `None` when an intrinsic, the operation of a generic type, a
    /// native or a foreign subprogram answers the call, which happens after its
    /// actuals are evaluated. Asked once per call, outermost call first, so
    /// that a chain asks for the bodies of its operators in the order and
    /// number that calls evaluating their left operands themselves do.
    pub(super) fn chain_callee(&mut self, e: ExprId, key: &DeclKey) -> Option<R<(BodyId, Link)>> {
        if self.run.host >= HOST {
            return Some(self.host_limit(e));
        }
        if self.intrinsic_of(key).is_some()
            || self.implicit_actual(key).is_some()
            || self.homed_call(key).is_some()
        {
            return None;
        }
        match self.callee_body(e, key) {
            Err(Stop::NotStatic(Why::Call)) => None,
            r => Some(r),
        }
    }

    /// Start the run of a chain of declared operators at `e`, the outermost
    /// of them that runs a body, `body`, or an intrinsic, as
    /// [`Self::call_decl`] starts the run of that call: a failure in any
    /// call of the chain is reported at `e`, and the calls share one budget
    /// of steps and elements, as when each call evaluates the next as its
    /// left operand. Whether the run was started here.
    pub(super) fn chain_site(&mut self, e: ExprId, key: &DeclKey, body: Option<BodyId>) -> bool {
        if self.run.site.is_some() {
            return false;
        }
        let callee = match body {
            Some(b) => self.ir(b).name.clone(),
            None if self.intrinsic_of(key).is_some() => key.name.clone(),
            None => return false,
        };
        self.open_site(Site { expr: e, callee });
        true
    }

    fn host_limit<T>(&mut self, e: ExprId) -> R<T> {
        self.limit(
            e,
            format!("more than {HOST} calls nested through expressions evaluated outside the lowered body, such as parameter defaults"),
        )
    }

    /// A call of the declared subprogram `key` in expression `e`, from the
    /// direct evaluator: the actuals are evaluated here, then the body runs.
    /// The result is globally static (LRM 9.4.3 i), unless the function is
    /// an operation of one of the IEEE packages of LRM 9.4.2 e: then it is
    /// as static as its actuals, whatever the body reads.
    pub(super) fn call_decl(&mut self, e: ExprId, key: &DeclKey) -> R<Value> {
        self.call_decl_found(e, key, None)
    }

    /// [`Self::call_decl`], given what [`Self::chain_callee`] found before
    /// the actuals, when it found something.
    pub(super) fn call_decl_found(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        found: Option<R<(BodyId, Link)>>,
    ) -> R<Value> {
        // A hoisted call whose hole lacks its value because of a need is
        // not run again: it would lack it again.
        if self.library.is_some() && self.lacking(e) {
            return Err(Stop::NotStatic(Why::Need));
        }
        let listed = crate::infer::static_package(self.db, key);
        if !listed && self.open.is_some() && self.run.frames.is_empty() {
            return Err(Stop::NotStatic(Why::Call));
        }
        if !listed {
            self.global = true;
        }
        let found = match found {
            Some(r) => Some(r?),
            None if self.run.host >= HOST => return self.host_limit(e),
            None => None,
        };
        let actuals = match self.expr(e) {
            Expr::Binary { lhs, rhs, .. } => Ok(vec![Actual::Value(lhs), Actual::Value(rhs)]),
            Expr::Unary { operand, .. } => Ok(vec![Actual::Value(operand)]),
            Expr::Apply { args, .. } => {
                let src = self.cx.clone();
                ir::actuals(
                    self.db,
                    self.project,
                    key,
                    &args,
                    &|f| match src_expr(&src, f) {
                        Expr::Name(n) => Some(n),
                        _ => None,
                    },
                )
            }
            _ => ir::actuals(self.db, self.project, key, &[], &|_| None),
        };
        let actuals = actuals.map_err(|g| Stop::NotStatic(why(g)))?;
        let (callee, link) = match found {
            Some((b, link)) => (self.body(b), link),
            None => {
                if let Some(v) = self.intrinsic_call(e, key, &actuals)? {
                    return Ok(v);
                }
                if let Some(v) = self.home_call(e, key, &actuals)? {
                    return v.ok_or(Stop::NotStatic(Why::Typing));
                }
                if let Some(v) = self.implicit_generic(e, key, &actuals)? {
                    return Ok(v);
                }
                match self.callee_body(e, key) {
                    Ok((b, link)) => (self.body(b), link),
                    Err(Stop::NotStatic(Why::Call)) => match self.native_site(e, key, &actuals)? {
                        Some(Some(v)) => return Ok(v),
                        Some(None) => return Err(Stop::NotStatic(Why::Call)),
                        None => self.bodyless(key)?,
                    },
                    Err(s) => return Err(s),
                }
            }
        };
        let top = self.run.site.is_none();
        if top {
            self.open_site(Site {
                expr: e,
                callee: callee.0.name.clone(),
            });
        }
        let base = self.run.frames.len();
        let saved_cx = self.cx.clone();
        let saved_scope = self.inst.cur;
        let r = match self.enter(e, key, callee, &actuals, Dest::Hole, &link) {
            Ok(frame) => {
                let actuals_global = self.global;
                self.run.frames.push(frame);
                self.run.host += 1;
                let r = self.exec(base);
                self.run.host -= 1;
                if listed {
                    self.global = actuals_global;
                }
                r
            }
            Err(s) => Err(s),
        };
        self.run.frames.truncate(base);
        self.cx = saved_cx;
        self.inst.cur = saved_scope;
        if top {
            self.close_site();
        }
        match r? {
            Some(v) => Ok(v),
            None => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// Run a lowered expression ([`ir::thunk`]) in the arena being
    /// evaluated, for comparison with the direct evaluator.
    pub(crate) fn run_thunk(&mut self, ir: Arc<IrBody>, hint: Option<Sub>) -> R<Value> {
        let base = self.run.frames.len();
        let saved_cx = self.cx.clone();
        let frame = self.outermost(ir, Vec::new(), hint);
        self.run.frames.push(frame);
        let saved_scope = self.inst.cur;
        let r = self.exec(base);
        self.run.frames.truncate(base);
        self.cx = saved_cx;
        self.inst.cur = saved_scope;
        match r? {
            Some(v) => Ok(v),
            None => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// A frame that no call entered, with the objects `slots`.
    fn outermost(&self, ir: Arc<IrBody>, slots: Vec<Slot>, result: Option<Sub>) -> Frame {
        Frame {
            slots,
            ir,
            names: Rc::from(Vec::new()),
            cx: self.cx.clone(),
            pc: 0,
            holes: Holes::default(),
            conds: Holes::default(),
            link: None,
            result,
            call: ExprId(u32::MAX),
            dest: Dest::Hole,
            outs: Vec::new(),
            object: None,
            release: false,
            owns: Vec::new(),
            held: 0,
            scope: self.inst.cur,
            lacks: None,
        }
    }

    /// The frame of a call of `callee`, with its parameters bound: actuals
    /// are evaluated in the caller's arena, converted to the subtypes of
    /// the formals (LRM 4.2.2.1, 14.6), and defaults are evaluated where
    /// the subprogram is declared.
    fn enter(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        callee: Lowered,
        actuals: &[Actual],
        dest: Dest,
        via: &Link,
    ) -> R<Frame> {
        self.enter_with(e, key, callee, actuals, dest, via, None)
    }

    /// [`Self::enter`], with the values `given` of the actuals another
    /// evaluator evaluated instead of `actuals`.
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn enter_with(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        callee: Lowered,
        actuals: &[Actual],
        dest: Dest,
        via: &Link,
        mut given: Option<Given>,
    ) -> R<Frame> {
        if self.run.frames.len() >= DEPTH {
            return self.limit(e, format!("more than {DEPTH} nested calls"));
        }
        let (ir, names, cx) = callee;
        // The subtypes of the formals are those of the body's instance;
        // defaults are those of the declaration called, in its instance
        // (LRM 6.5.6.2).
        let caller_scope = std::mem::replace(&mut self.inst.cur, via.bscope);
        let formals = self.formals(&ir);
        self.inst.cur = caller_scope;
        let formals = formals?;
        let key = via.formal.as_deref().unwrap_or(key);
        let caller = self.cx.arena;
        let mut slots = vec![Slot::Empty; ir.slots.len()];
        let mut outs = Vec::new();
        // The parameters of a body that completes a declaration conform
        // to those of the declaration; actuals are matched by position.
        let spec_arena = key.arena;
        // Composite actuals of mode in that name variables, which a by
        // reference mechanism would share with a writable formal.
        let mut shared: Vec<Place> = Vec::new();
        for (i, p) in ir.params.iter().enumerate() {
            let actual = actuals.get(i).copied().unwrap_or(Actual::Default);
            let fsub = formals.params[i].clone();
            let known = given.as_mut().and_then(|g| g.get_mut(i)?.take());
            let (value, at) = match actual {
                _ if let Some(v) = known => v,
                Actual::Value(x) => {
                    if !matches!(fsub, Sub::Scalar(_))
                        && let Some(place) = self.within(caller, |ev| Ok(ev.named_place(x)))?
                    {
                        shared.push(place);
                    }
                    let v = match self.within(caller, |ev| ev.expr_in(x, Some(&fsub))) {
                        Ok(v) => v,
                        Err(s) => {
                            // The other actuals are evaluated whatever this
                            // one gives.
                            let rest: Vec<ExprId> = actuals[i + 1..]
                                .iter()
                                .filter_map(|a| match a {
                                    Actual::Value(x) => Some(*x),
                                    _ => None,
                                })
                                .collect();
                            return Err(self.within(caller, |ev| ev.probe_rest(s, rest)));
                        }
                    };
                    (v, x)
                }
                Actual::Place(x) => {
                    let place = self.within(caller, |ev| ev.place(x))?;
                    // A formal of mode out does not read its actual.
                    let v = if p.mode == hir::Mode::Out {
                        self.read(&place)
                    } else {
                        self.read_known(&place)?
                    };
                    outs.push((i as u32, place, x));
                    (v, x)
                }
                Actual::Default => {
                    let default = self.default_of(key, spec_arena, i)?;
                    let v = match default {
                        Some((arena, d)) => {
                            self.inst.cur = via.fscope;
                            let v = self.within(arena, |ev| ev.expr_in(d, Some(&fsub)));
                            self.inst.cur = caller_scope;
                            v?
                        }
                        None => return Err(Stop::NotStatic(Why::Typing)),
                    };
                    (v, e)
                }
            };
            // A formal of mode out starts from the default of its subtype;
            // an array formal takes only the index ranges of its actual
            // (LRM 4.2.2.2, note 2; 5.3.2.2).
            let (value, sub) = if p.mode == hir::Mode::Out {
                let sub = shape_of(&fsub, &value);
                (self.default_value(&sub)?, sub)
            } else {
                let bound = self.within(caller, |ev| ev.bind(at, value, fsub))?;
                if self.meter.is_some() && p.mode == hir::Mode::Inout {
                    self.count(e, super::direct::elements(&bound.0))?;
                }
                bound
            };
            slots[i] = Slot::Object {
                value,
                sub,
                writable: matches!(p.mode, hir::Mode::Out | hir::Mode::Inout),
            };
        }
        let result = formals.result.clone();
        let link = ir.enclosing.and_then(|b| {
            self.run
                .frames
                .iter()
                .rposition(|f| f.ir.arena == Arena::Body(b))
        });
        // Several access paths to one object make the result depend on
        // the order of copy-back or on the passing mechanism (LRM 4.2.2.2,
        // note 1): two writable actuals that overlap, a composite one that
        // overlaps a composite actual of mode in, or a composite one in a
        // frame that the called body reaches as its enclosing scope.
        let mut reach = Vec::new();
        let mut l = link;
        while let Some(f) = l {
            reach.push(f);
            l = self.run.frames[f].link;
        }
        overlap(&outs, &shared, &reach)?;
        // The actuals of a foreign subprogram are associated as those of any
        // other (LRM 14.6), but what it does then is not known, whatever its
        // body says (4.3): the call is one of a subprogram without a body.
        if via.foreign {
            return Err(Stop::NotStatic(Why::Call));
        }
        Ok(Frame {
            ir,
            names,
            cx,
            pc: 0,
            slots,
            holes: Holes::default(),
            conds: Holes::default(),
            link,
            result,
            call: e,
            dest,
            outs,
            object: None,
            release: false,
            owns: Vec::new(),
            held: 0,
            scope: via.bscope,
            lacks: None,
        })
    }

    /// The subtypes of the parameters and the result of `ir`, evaluated
    /// where the body is declared.
    #[inline(always)]
    fn formals(&mut self, ir: &IrBody) -> R<Rc<Formals>> {
        let key = (ir.parent, ir.spec, self.inst.cur);
        if let Some(f) = self.run.formals.get(&key) {
            return Ok(f.clone());
        }
        let lib = self.library_of_formals(ir);
        if let (Some(lib), Some((of, kept))) = (&lib, &self.run.library_formals)
            && same_library(lib, of)
            && let Some(f) = kept.get(&(ir.parent, ir.spec))
        {
            let f = f.clone();
            self.run.formals.insert(key, f.clone());
            return Ok(f);
        }
        self.db.note_steps("parameter subtypes", 1);
        let found = self.issues.len();
        let mut params = Vec::with_capacity(ir.params.len());
        for p in &ir.params {
            params.push(self.within(ir.parent, |ev| match ev.decl_data(p.decl) {
                Some(DeclData::Object { subtype, .. }) => ev.indication(subtype),
                _ => Err(Stop::NotStatic(Why::Typing)),
            })?);
        }
        let result = match (ir.function, ir.spec) {
            (true, Some(spec)) => Some(self.within(ir.parent, |ev| match ev.decl_data(spec) {
                Some(DeclData::Subprogram {
                    result: Some(m), ..
                }) => ev.indication(m),
                _ => Err(Stop::NotStatic(Why::Typing)),
            })?),
            _ => None,
        };
        let f = Rc::new(Formals { params, result });
        if matches!(ir.parent, Arena::Unit(_)) {
            self.run.formals.insert(key, f.clone());
        }
        // What evaluating them reports is reported in each block.
        if let Some(lib) = lib
            && self.issues.len() == found
        {
            let kept = &mut self.run.library_formals;
            if !matches!(kept, Some((of, _)) if same_library(of, &lib)) {
                *kept = None;
            }
            let (_, kept) = kept.get_or_insert_with(|| (lib, FastMap::default()));
            kept.insert((ir.parent, ir.spec), f.clone());
        }
        Ok(f)
    }

    /// The values of the library packages where the subtypes of the
    /// parameters and the result of `ir` are the same in every block that has
    /// them: it is declared in a library package that is elaborated, outside
    /// any instance. None where they can differ.
    fn library_of_formals(&self, ir: &IrBody) -> Option<Option<LibMap>> {
        let library = self.inst.cur == 0
            && self.library.is_none()
            && matches!(ir.parent, Arena::Unit(_))
            && ir.parent != self.root_arena()
            && super::packages::library_arena(self.db, ir.parent);
        let env = self.env.as_ref().filter(|_| library)?;
        Some(env.lib_values())
    }

    /// The default expression of parameter `i` of the subprogram `key`
    /// declares, with the arena that holds it.
    pub(super) fn default_of(
        &mut self,
        key: &DeclKey,
        arena: Arena,
        i: usize,
    ) -> R<Option<(Arena, ExprId)>> {
        let cx = self.cx_of(arena);
        let Some(d) = cx_table_find(&cx, key) else {
            return Ok(None);
        };
        let tree = cx_tree(&cx);
        let params = tree.parameters(d);
        let Some(&p) = params.get(i) else {
            return Ok(None);
        };
        Ok(match self.within(arena, |ev| ev.decl_data(p)) {
            Some(DeclData::Object { init: Some(x), .. }) => Some((arena, x)),
            _ => None,
        })
    }

    /// The value of an actual converted to the subtype of its formal: a
    /// constrained formal takes its own index ranges, an unconstrained one
    /// those of the actual.
    pub(super) fn bind(&mut self, at: ExprId, value: Value, formal: Sub) -> R<(Value, Sub)> {
        if let Sub::Scalar(_) = formal {
            let v = self.conform(at, value, &formal)?;
            return Ok((v, formal));
        }
        self.convert_to(at, value, &formal)
    }

    /// Run frames above `base` until the frame at `base` returns.
    fn exec(&mut self, base: usize) -> R<Option<Value>> {
        // The body of the innermost frame, fetched again only when a call
        // or a return changes that frame.
        let mut fi = self.run.frames.len() - 1;
        let mut ir = self.run.frames[fi].ir.clone();
        loop {
            if self.run.frames.len() - 1 != fi {
                fi = self.run.frames.len() - 1;
                ir = self.run.frames[fi].ir.clone();
            }
            let pc = self.run.frames[fi].pc;
            self.run.steps += 1;
            if self.run.steps > self.run.most.0 {
                return self.limit(self.run.frames[fi].call, format!("more than {STEPS} steps"));
            }
            if self.cx.arena != ir.arena {
                self.cx = self.run.frames[fi].cx.clone();
            }
            self.inst.cur = self.run.frames[fi].scope;
            let Some(op) = ir.code.get(pc) else {
                return Err(Stop::NotStatic(Why::Unsupported));
            };
            self.run.frames[fi].pc = pc + 1;
            #[cfg(debug_assertions)]
            let lacks = self.run.lacks.get();
            match self.op(base, fi, &ir, op) {
                Ok(done) => {
                    // A read that lacks a value because of a need ends its
                    // operation with that stop: no operation falls back on
                    // another reading and completes. Where an operation
                    // catches a stop, it is in a mode library elaboration
                    // does not use, of a stop a need cannot give, or the
                    // same name is read again and lacks again.
                    #[cfg(debug_assertions)]
                    debug_assert_eq!(
                        lacks,
                        self.run.lacks.get(),
                        "an operation completed after a read lacked a value"
                    );
                    if let Some(v) = done {
                        return Ok(v);
                    }
                }
                Err(s) => self.go_on(base, fi, op, s)?,
            }
        }
    }

    /// While library packages are elaborated, after operation `op` of
    /// frame `fi` stopped with `stop`: go on with the next operation when
    /// `op` lacked a value because of a need and leaves nothing unknown
    /// but what it would have written, so that the needs of the statements
    /// after it are found in the same evaluation. The objects and holes it
    /// would have written are unknown, a function whose returned value
    /// lacks one returns to its caller without it, and a call of a pure
    /// function that lacks an actual or its body has no result: such a
    /// function has no other effect (LRM 4.3). Any other operation, as a
    /// branch, case, loop or short-circuit operator on a value lacking,
    /// a procedure call, or a stop for another reason, decides on what it
    /// lacks or ends the call, so the evaluation goes on past no further
    /// statement: the evaluation done again once the parts are elaborated
    /// takes that decision.
    #[cold]
    fn go_on(&mut self, base: usize, fi: usize, op: &Op, stop: Stop) -> R<()> {
        let Some(library) = self.library.clone() else {
            return Err(stop);
        };
        if !library.may_go_on(&stop) || self.run.frames.len() != fi + 1 {
            library.halted.set(true);
            return Err(stop);
        }
        let known = match op {
            Op::Hole(e) => {
                self.run.frames[fi].lack_expr(*e);
                true
            }
            Op::Decl { slot, .. } => {
                self.run.frames[fi].set_unknown(*slot, true);
                true
            }
            Op::Store { target, .. } => self.lack_target(*target),
            Op::Call(c) if c.dest != Dest::Discard && self.pure_function(&c.callee) => {
                self.run.frames[fi].lack_expr(c.e);
                true
            }
            // The function returns without its value: its caller lacks it.
            Op::Return { value: Some(_), .. } if fi == base => return Err(stop),
            Op::Return { value: Some(_), .. }
                if !self.run.frames[fi].release && self.run.frames[fi].object.is_none() =>
            {
                let Some(frame) = self.run.frames.pop() else {
                    return Err(stop);
                };
                let (call, dest) = (frame.call, frame.dest);
                self.release_owned(frame.owns);
                let caller = self.run.frames.len() - 1;
                self.cx = self.run.frames[caller].cx.clone();
                self.inst.cur = self.run.frames[caller].scope;
                dest != Dest::Discard && {
                    self.run.frames[caller].lack_expr(call);
                    true
                }
            }
            _ => false,
        };
        if !known {
            library.halted.set(true);
            return Err(stop);
        }
        library.ahead.set(true);
        Ok(())
    }

    /// The variable a target that lacked its value names, as a whole, is
    /// unknown; false for a target that names no variable of a frame, as
    /// the object an access value designates.
    #[cold]
    fn lack_target(&mut self, mut e: ExprId) -> bool {
        loop {
            match self.expr(e) {
                Expr::Paren(x) => e = x,
                Expr::Apply { prefix, .. }
                    if matches!(self.fact(e).map(|t| &t.via), Some(Via::Index | Via::Slice)) =>
                {
                    e = prefix
                }
                Expr::Selected { prefix, .. }
                    if matches!(self.fact(e).map(|t| &t.via), Some(Via::Element(_))) =>
                {
                    e = prefix
                }
                Expr::Selected { .. }
                    if matches!(self.fact(e).map(|t| &t.via), Some(Via::Dereference)) =>
                {
                    return false;
                }
                Expr::Name(_) | Expr::Selected { .. } => {
                    let own = self.run.frames.last().and_then(|f| {
                        let s = *f.names.get(e.0 as usize)?;
                        (f.ir.arena == self.cx.arena && s != u32::MAX).then_some(s)
                    });
                    let found = match own {
                        Some(s) => Some((self.run.frames.len() - 1, s)),
                        None => self.decl_of(e).and_then(|k| self.find_slot(&k)),
                    };
                    let Some((f, s)) = found else {
                        return false;
                    };
                    let frame = &mut self.run.frames[f];
                    if !matches!(
                        frame.slots.get(s as usize),
                        Some(Slot::Object { writable: true, .. }) | Some(Slot::Empty)
                    ) {
                        return false;
                    }
                    frame.set_unknown(s, true);
                    return true;
                }
                _ => return false,
            }
        }
    }

    /// Whether `key` declares a function that is not impure (LRM 4.2.1).
    fn pure_function(&self, key: &DeclKey) -> bool {
        matches!(
            crate::resolve::decl_kind_query(self.db, key.arena.unit().file, key.clone()),
            Some(DeclKind::Subprogram {
                function: true,
                purity,
                ..
            }) if purity != Some(hir::Purity::Impure)
        )
    }

    /// Execute operation `op` of frame `fi`: Some with the value the frame
    /// at `base` returns once it returns.
    fn op(
        &mut self,
        base: usize,
        fi: usize,
        ir: &Arc<IrBody>,
        op: &Op,
    ) -> R<Option<Option<Value>>> {
        match op {
            Op::Hole(e) => {
                self.fill(*e, fi)?;
            }
            Op::Short { lhs, on, to } => {
                let f = &self.run.frames[fi];
                if f.holes.get(lhs).is_none()
                    && f.lacks.as_ref().is_some_and(|l| l.exprs.contains(lhs))
                {
                    // Whether the right operand is evaluated depends on
                    // the value the left one lacks.
                    self.lacked();
                    return Err(Stop::NotStatic(Why::Need));
                }
                let stop = self.run.frames[fi]
                    .holes
                    .get(lhs)
                    .is_some_and(|v| v.int() == Some(*on));
                if stop {
                    self.run.frames[fi].pc = *to as usize;
                }
            }
            Op::Call(c) => {
                let actuals = c.actuals.as_ref().map_err(|g| Stop::NotStatic(why(*g)))?;
                if let Some(v) = self.intrinsic_site(c.e, &c.callee, actuals)? {
                    let f = &mut self.run.frames[fi];
                    match c.dest {
                        Dest::Hole => f.holes.insert(c.e, v),
                        Dest::Cond => f.conds.insert(c.e, v),
                        Dest::Discard => {}
                    }
                    return Ok(None);
                }
                if let Some(v) = self.home_call(c.e, &c.callee, actuals)? {
                    if let Some(v) = v {
                        let f = &mut self.run.frames[fi];
                        match c.dest {
                            Dest::Hole => f.holes.insert(c.e, v),
                            Dest::Cond => f.conds.insert(c.e, v),
                            Dest::Discard => {}
                        }
                    }
                    return Ok(None);
                }
                if self.inst.cur != 0
                    && let Some(v) = self.implicit_generic(c.e, &c.callee, actuals)?
                {
                    let f = &mut self.run.frames[fi];
                    match c.dest {
                        Dest::Hole => f.holes.insert(c.e, v),
                        Dest::Cond => f.conds.insert(c.e, v),
                        Dest::Discard => {}
                    }
                    return Ok(None);
                }
                let (callee, link) = match self.site_body(ir.arena, c.e, &c.callee) {
                    Ok((b, link)) => (self.body(b), link),
                    // A subprogram of STD may have a native body.
                    Err(Stop::NotStatic(Why::Call)) => {
                        match self.native_site(c.e, &c.callee, actuals)? {
                            Some(v) => {
                                if let Some(v) = v {
                                    let f = &mut self.run.frames[fi];
                                    match c.dest {
                                        Dest::Hole => f.holes.insert(c.e, v),
                                        Dest::Cond => f.conds.insert(c.e, v),
                                        Dest::Discard => {}
                                    }
                                }
                                return Ok(None);
                            }
                            None => self.bodyless(&c.callee)?,
                        }
                    }
                    Err(Stop::NotStatic(Why::Protected)) => {
                        self.method_call(fi, c, actuals)?;
                        return Ok(None);
                    }
                    Err(s) => return Err(s),
                };
                let frame = self.enter(c.e, &c.callee, callee, actuals, c.dest, &link)?;
                self.run.frames.push(frame);
            }
            Op::Implicit(c) => self.implicit_call(c)?,
            Op::Store { target, value } => self.store(*target, *value)?,
            Op::Branch { cond, when, to } => {
                let v = match self.run.frames[fi].conds.remove(cond) {
                    Some(v) => v,
                    None => self.expr_in(*cond, None)?,
                };
                if (v.int() == Some(1)) == *when {
                    self.run.frames[fi].pc = *to as usize;
                }
            }
            Op::Jump(to) => self.run.frames[fi].pc = *to as usize,
            Op::Case {
                selector,
                matching,
                alternatives,
                ..
            } => {
                let v = self.expr_in(*selector, None)?;
                let to = self.select(*selector, &v, *matching, alternatives)?;
                self.run.frames[fi].pc = to as usize;
            }
            Op::ForStart { slot, range, exit } => {
                self.look(fi);
                let (r, ty) = self.range(*range)?;
                let kind = self.info(&ty)?.kind.ok_or(Stop::NotStatic(Why::Typing))?;
                if r.is_null() {
                    self.run.frames[fi].pc = *exit as usize;
                } else {
                    self.run.frames[fi].slots[*slot as usize] = Slot::Object {
                        value: r.left.value(),
                        sub: Sub::of_scalar(Scalar {
                            name: None,
                            ty,
                            kind,
                            range: r,
                        }),
                        writable: false,
                    };
                }
            }
            Op::ForNext { slot, body } => {
                self.look(fi);
                let next = match &self.run.frames[fi].slots[*slot as usize] {
                    Slot::Object {
                        value: Value::Int(i),
                        sub: Sub::Scalar(s),
                        ..
                    } => match s.range.bounds() {
                        Some(b) if *i != b.right => Some(match b.dir {
                            Dir::To => i + 1,
                            Dir::Downto => i - 1,
                        }),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(n) = next {
                    if let Slot::Object { value, .. } =
                        &mut self.run.frames[fi].slots[*slot as usize]
                    {
                        *value = Value::Int(n);
                    }
                    self.run.frames[fi].pc = *body as usize;
                }
            }
            Op::Return { value, .. } => {
                let v = match value {
                    Some(x) => {
                        let result = self.run.frames[fi].result.take();
                        let v = self.expr_in(*x, result.as_ref())?;
                        // The value is converted to the result subtype
                        // (LRM 10.13).
                        Some(match result {
                            Some(s) => self.conform(*x, v, &s)?,
                            None => v,
                        })
                    }
                    None => None,
                };
                let Some(frame) = self.run.frames.pop() else {
                    return Err(Stop::NotStatic(Why::Unsupported));
                };
                // A method called through the name of its object hands
                // the state of the object back.
                if frame.release
                    && let Some(state) = self.run.frames.pop()
                {
                    self.park(state);
                }
                if let Some(caller) = self.run.frames.last() {
                    self.cx = caller.cx.clone();
                    self.inst.cur = caller.scope;
                }
                self.copy_back(&frame)?;
                let (call, dest) = (frame.call, frame.dest);
                if frame.object.is_some() {
                    self.park(frame);
                } else {
                    self.release_owned(frame.owns);
                }
                if self.run.frames.len() == base {
                    return Ok(Some(v));
                }
                let caller = self.run.frames.len() - 1;
                if let Some(v) = v {
                    match dest {
                        Dest::Hole => {
                            self.run.frames[caller].holes.insert(call, v);
                        }
                        Dest::Cond => {
                            self.run.frames[caller].conds.insert(call, v);
                        }
                        Dest::Discard => {}
                    }
                }
            }
            Op::Report {
                message,
                severity,
                assertion,
                at,
            } => self.report_stmt(*message, *severity, *assertion, *at)?,
            Op::Decl { slot, decl } => {
                let s = self.elaborate(*decl)?;
                if let Slot::Object {
                    value: v @ (Value::Protected(_) | Value::File(_)),
                    ..
                } = &s
                {
                    self.run.frames[fi].owns.push(v.clone());
                }
                self.run.frames[fi].slots[*slot as usize] = s;
                self.run.frames[fi].set_unknown(*slot, false);
            }
            Op::Gap { why: g, .. } => return Err(Stop::NotStatic(why(*g))),
            Op::NoReturn => {
                let name = ir.name.clone();
                self.report(
                    None,
                    Fault::new(
                        code::NO_RETURN,
                        format!("function {name} completed without a return statement"),
                    ),
                    Severity::Error,
                );
                return Err(Stop::Failed);
            }
        }
        Ok(None)
    }

    /// Write the parameters of mode out and inout back to their actuals.
    fn copy_back(&mut self, frame: &Frame) -> R<()> {
        for (slot, place, at) in &frame.outs {
            if frame.unknown(*slot) {
                // The actual is unknown as well.
                self.lack_place(place)?;
                continue;
            }
            let Some(Slot::Object { value, .. }) = frame.slots.get(*slot as usize) else {
                continue;
            };
            let v = self.conform(*at, value.clone(), &place.sub)?;
            self.write_known(place, v);
        }
        Ok(())
    }

    /// The object at `p` is unknown after a statement that lacked a value:
    /// the whole variable, or, for an object an allocator created, the
    /// evaluation goes on past no further statement.
    #[cold]
    fn lack_place(&mut self, p: &Place) -> R<()> {
        match self.run.frames.get_mut(p.frame) {
            Some(f) if p.frame != HEAP_FRAME => {
                f.set_unknown(p.slot, true);
                Ok(())
            }
            _ => {
                if let Some(l) = &self.library {
                    l.halted.set(true);
                }
                Err(Stop::NotStatic(Why::Need))
            }
        }
    }

    /// Write `v` at `p`; a whole variable is known again.
    fn write_known(&mut self, p: &Place, v: Value) {
        self.write(p, v);
        if p.path.is_empty()
            && p.frame != HEAP_FRAME
            && let Some(f) = self.run.frames.get_mut(p.frame)
        {
            f.set_unknown(p.slot, false);
        }
    }

    /// The alternative of a case statement whose choices cover `v` (LRM
    /// 10.9). A value no choice covers is left unevaluated.
    fn select(
        &mut self,
        selector: ExprId,
        v: &Value,
        matching: bool,
        alternatives: &[(Vec<Choice>, u32)],
    ) -> R<u32> {
        let ty = self.fact(selector).map(|t| t.ty.clone());
        for (choices, to) in alternatives {
            for c in choices {
                let hit = match c {
                    Choice::Others => true,
                    Choice::Expr(x) => match self.choice(*x)? {
                        super::aggregate::ChoiceVal::Value(w) => {
                            if matching {
                                let ty = ty.clone().ok_or(Stop::NotStatic(Why::Typing))?;
                                self.matches(selector, &ty, v, &w)?
                            } else {
                                super::ops::equal(v, &w)
                            }
                        }
                        super::aggregate::ChoiceVal::Range(r) => r.contains(v),
                    },
                };
                if hit {
                    return Ok(*to);
                }
            }
        }
        Err(Stop::NotStatic(Why::Unsupported))
    }

    /// An assertion that failed, or a report statement. Execution continues
    /// after one of severity NOTE, WARNING or ERROR (LRM 10.3, 10.4); one
    /// of severity FAILURE stops it, and is reported.
    fn report_stmt(
        &mut self,
        message: Option<ExprId>,
        severity: Option<ExprId>,
        assertion: bool,
        at: StmtId,
    ) -> R<()> {
        let level = match severity {
            Some(s) => self.expr_in(s, None)?.int().unwrap_or(0),
            None if assertion => 2,
            None => 0,
        };
        // NOTE and WARNING mark no error of the model and give no
        // diagnostic; ERROR, the default of an assertion, gives a warning
        // and execution continues; FAILURE stops it (LRM 10.3, 10.4).
        if level < 2 {
            return Ok(());
        }
        let text = match message {
            Some(m) => {
                let v = self.expr_in(m, None)?;
                self.text_of(&v).ok_or(Stop::NotStatic(Why::Typing))?
            }
            None => "Assertion violation.".to_owned(),
        };
        let what = if assertion {
            "assertion violation"
        } else {
            "report"
        };
        if level == 2 {
            self.report(
                Some(Loc::Stmt(at)),
                Fault::new(
                    code::ERROR_REPORT,
                    format!(
                        "{what} of severity error: \"{}\"",
                        text.replace('\u{1}', "?")
                    ),
                ),
                Severity::Warning,
            );
            return Ok(());
        }
        self.report(
            Some(Loc::Stmt(at)),
            Fault::new(
                code::FAILURE,
                format!(
                    "{what} of severity failure: \"{}\"",
                    text.replace('\u{1}', "?")
                ),
            ),
            Severity::Error,
        );
        Err(Stop::Failed)
    }

    /// Elaborate a local declaration of the body being executed (LRM
    /// 14.4.2): the subtype of an object, its initial value converted to
    /// that subtype, or the default initial value (LRM 6.4.2.3).
    fn elaborate(&mut self, d: DeclId) -> R<Slot> {
        let decl = self.tree_decl(d).clone();
        let data = self.decl_data(d).unwrap_or_default();
        match (&decl.kind, &data) {
            (
                DeclKind::Constant { .. } | DeclKind::Variable { .. },
                DeclData::Object { subtype, init },
            ) => {
                let sub = self.indication(*subtype)?;
                let (value, sub) = match (init, &sub) {
                    (Some(x), _) => {
                        let v = self.expr_in(*x, Some(&sub))?;
                        // A variable holds a copy of its own.
                        if self.meter.is_some() && matches!(decl.kind, DeclKind::Variable { .. }) {
                            self.count(*x, super::direct::elements(&v))?;
                        }
                        self.convert_to(*x, v, &sub)?
                    }
                    // An object of a protected type is created by
                    // elaborating the declarations of the type's body
                    // (LRM 14.4.2.5).
                    (None, Sub::Other(o))
                        if self.class_of(&o.ty) == Some(crate::ty::Class::Protected) =>
                    {
                        let ty = o.ty.clone();
                        (self.new_object(*subtype, &ty)?, sub)
                    }
                    (None, _) => (self.default_value(&sub)?, sub),
                };
                Ok(Slot::Object {
                    value,
                    sub,
                    writable: matches!(decl.kind, DeclKind::Variable { .. }),
                })
            }
            (
                DeclKind::File,
                DeclData::File {
                    subtype,
                    open_kind,
                    name,
                },
            ) => {
                let sub = self.indication(*subtype)?;
                let value = self.file_decl(*subtype, *open_kind, *name)?;
                Ok(Slot::Object {
                    value,
                    sub,
                    writable: false,
                })
            }
            (DeclKind::Subtype, DeclData::Subtype(x)) => {
                let s = self.indication(*x)?;
                Ok(Slot::Subtype(super::direct::named(s, decl.name.clone())))
            }
            (DeclKind::Type(_), DeclData::Type(def)) => {
                let key = self.cx_key(d).ok_or(Stop::NotStatic(Why::Typing))?;
                let s = self.type_decl(&key, def, d)?;
                Ok(Slot::Subtype(super::direct::named(s, decl.name.clone())))
            }
            (
                DeclKind::Alias { .. },
                DeclData::Alias {
                    subtype, target, ..
                },
            ) => {
                // An alias of a constant denotes its value; one of a
                // variable is not followed, since the variable may change.
                if !self.constant_root(*target) {
                    return Err(Stop::NotStatic(Why::Alias));
                }
                let c = self.alias_value(*subtype, *target)?;
                if let Some(s) = subtype {
                    self.executed_alias(*s, &c.sub, *target)?;
                }
                Ok(Slot::Object {
                    value: c.value,
                    sub: c.sub,
                    writable: false,
                })
            }
            _ => Ok(Slot::Empty),
        }
    }

    /// Whether the object a name denotes is a constant: a constant, a
    /// constant parameter or a loop parameter, of this body or outside.
    pub(super) fn constant_root(&mut self, mut e: ExprId) -> bool {
        loop {
            match self.expr(e) {
                Expr::Apply { prefix, .. } => e = prefix,
                Expr::Selected { prefix, .. }
                    if matches!(self.fact(e).map(|t| &t.via), Some(Via::Element(_))) =>
                {
                    e = prefix
                }
                Expr::Paren(x) => e = x,
                Expr::Name(_) | Expr::Selected { .. } => {
                    let Some(k) = self.decl_of(e) else {
                        return false;
                    };
                    if let Some(p) = self.find_slot(&k) {
                        return matches!(
                            &self.run.frames[p.0].slots[p.1 as usize],
                            Slot::Object {
                                writable: false,
                                ..
                            }
                        ) && self.slot_is_constant(p);
                    }
                    return matches!(self.decl_val(&k), DeclVal::Constant(_))
                        || matches!(
                            crate::ty::decl_kind(self.db, &k),
                            Some(DeclKind::InterfaceObject {
                                class: hir::ObjectClass::Constant,
                                ..
                            })
                        );
                }
                _ => return false,
            }
        }
    }

    /// Whether a frame slot is a constant: a local constant, a constant
    /// parameter or a loop parameter, never a variable.
    fn slot_is_constant(&self, (f, s): (usize, u32)) -> bool {
        let frame = &self.run.frames[f];
        if (s as usize) < frame.ir.params.len() {
            return frame.ir.params[s as usize].class == hir::ObjectClass::Constant;
        }
        !matches!(
            frame
                .ir
                .slots
                .get(s as usize)
                .and_then(|k| self.local_kind(frame, k)),
            Some(DeclKind::Variable { .. })
        )
    }

    fn local_kind(&self, frame: &Frame, k: &DeclKey) -> Option<DeclKind> {
        let _ = frame;
        crate::resolve::decl_kind_query(self.db, k.arena.unit().file, k.clone())
    }

    /// The frame and slot of an object of an active body.
    fn find_slot(&self, key: &DeclKey) -> Option<(usize, u32)> {
        let mut i = self.run.frames.len().checked_sub(1)?;
        loop {
            let f = &self.run.frames[i];
            if let Some(&s) = f.ir.slot_of.get(key) {
                return Some((i, s));
            }
            i = f.link?;
        }
    }

    /// The default initial value of an object of subtype `sub`: the left
    /// bound of a scalar subtype, element by element for a composite one
    /// (LRM 6.4.2.3).
    pub(super) fn default_value(&mut self, sub: &Sub) -> R<Value> {
        match sub {
            Sub::Scalar(s) => Ok(s.range.left.value()),
            Sub::Array(a) => {
                let Some(dims) = &a.bounds else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let n: u128 = dims.iter().map(Bounds::len).product();
                self.allocate(ExprId(u32::MAX), n)?;
                let el = self.default_value(&a.element)?;
                let mut one = ArrayData::with_capacity(a.element.packing(), 1);
                one.push(el);
                let mut data = ArrayData::with_capacity(a.element.packing(), 0);
                data.extend_from(&one, 0, 1, n as usize)
                    .ok_or(Stop::NotStatic(Why::Typing))?;
                Ok(super::ops::array(ArrayVal {
                    dims: dims.clone(),
                    data,
                }))
            }
            Sub::Record(r) => {
                self.count(ExprId(u32::MAX), r.fields.len() as u64)?;
                let mut fields = Vec::with_capacity(r.fields.len());
                for (_, s) in &r.fields {
                    fields.push(self.default_value(s)?);
                }
                Ok(Value::Record(Arc::new(fields)))
            }
            Sub::Other(o) => self.opaque_default(&o.ty),
        }
    }

    /// A variable assignment (LRM 10.6.2.1): the value is converted to the
    /// subtype of the target, then replaces the target.
    fn store(&mut self, target: ExprId, value: ExprId) -> R<()> {
        // A scalar variable of the innermost frame, the common case, is
        // assigned in place, without building its place.
        let fi = self.run.frames.len() - 1;
        let own = {
            let f = &self.run.frames[fi];
            f.names
                .get(target.0 as usize)
                .copied()
                .filter(|&s| s != u32::MAX && f.ir.arena == self.cx.arena)
                .filter(|&s| {
                    matches!(
                        f.slots.get(s as usize),
                        Some(Slot::Object {
                            sub: Sub::Scalar(_),
                            writable: true,
                            ..
                        })
                    )
                })
        };
        if let Some(s) = own {
            let v = self.expr_in(value, None)?;
            if let Some(Slot::Object {
                value: cur,
                sub: Sub::Scalar(sc),
                ..
            }) = self.run.frames[fi].slots.get_mut(s as usize)
                && sc.range.contains(&v)
            {
                *cur = v;
                self.run.frames[fi].set_unknown(s, false);
                return Ok(());
            }
            let place = self.place(target)?;
            let v = self.conform(value, v, &place.sub)?;
            self.write_known(&place, v);
            return Ok(());
        }
        let place = self.place(target)?;
        let v = self.expr_in(value, Some(&place.sub))?;
        // Assigning a composite value copies each of its scalar elements.
        let n = super::direct::elements(&v);
        if n > 0 {
            self.charge(value, n)?;
        }
        let v = self.conform(value, v, &place.sub)?;
        self.write_known(&place, v);
        Ok(())
    }

    /// The variable, element, slice or record element a target names: the
    /// place of its innermost prefix, then that of each part of it, so that
    /// a chain of any length takes the stack of one link.
    pub(super) fn place(&mut self, e: ExprId) -> R<Place> {
        let cx = self.cx.clone();
        let mut links = Vec::new();
        let mut x = e;
        loop {
            x = match cx.expr_ref(x) {
                Expr::Paren(y) => *y,
                Expr::Apply { prefix, .. } => {
                    links.push((x, *prefix));
                    *prefix
                }
                Expr::Selected { prefix, .. }
                    if matches!(self.fact(x).map(|t| &t.via), Some(Via::Element(_))) =>
                {
                    links.push((x, *prefix));
                    *prefix
                }
                _ => break,
            };
        }
        let mut place = self.place_root(&cx, x);
        while let Some((e, prefix)) = links.pop() {
            place = match self.prefix_place(prefix, place) {
                Ok(p) => self.part_place(&cx, e, p),
                Err(s) => Err(s),
            };
        }
        place
    }

    /// The place of the indexed name, slice or record element `e` of the
    /// object at `p`.
    fn part_place(&mut self, cx: &Cx, e: ExprId, p: Place) -> R<Place> {
        match cx.expr_ref(e) {
            Expr::Apply { prefix, args } => {
                let via = match self.fact(e).map(|t| &t.via) {
                    Some(Via::Index) => Some(true),
                    Some(Via::Slice) => Some(false),
                    _ => None,
                };
                let cur = self.read_known(&p)?;
                let Value::Array(a) = cur else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let Sub::Array(asub) = &p.sub else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let asub = asub.clone();
                match via {
                    Some(true) => {
                        let mut idx = Vec::new();
                        for arg in args {
                            let hir::Actual::Expr(x) = arg.actual else {
                                return Err(Stop::NotStatic(Why::Typing));
                            };
                            let v = self.expr_in(x, None)?;
                            idx.push((x, v));
                        }
                        let offset = self.offset(*prefix, &a, &idx)?;
                        let mut path = p.path;
                        match path.last().copied() {
                            Some(Step::Slice { from, .. }) => {
                                path.pop();
                                path.push(Step::Elem(from + offset));
                            }
                            _ => path.push(Step::Elem(offset)),
                        }
                        let el = a.data.get(offset);
                        let sub = self.part_sub(&asub.element, &el);
                        Ok(Place {
                            frame: p.frame,
                            slot: p.slot,
                            path,
                            sub,
                        })
                    }
                    Some(false) => {
                        let [
                            hir::Assoc {
                                actual: hir::Actual::Expr(r),
                                ..
                            },
                        ] = args.as_slice()
                        else {
                            return Err(Stop::NotStatic(Why::Typing));
                        };
                        let (range, _) = self.range(*r)?;
                        let s = range.bounds().ok_or(Stop::NotStatic(Why::Typing))?;
                        let (from, len) = self.slice_of(*r, &a, s)?;
                        let mut path = p.path;
                        let base = match path.last().copied() {
                            Some(Step::Slice { from: f, .. }) => {
                                path.pop();
                                f
                            }
                            _ => 0,
                        };
                        path.push(Step::Slice {
                            from: base + from,
                            len,
                        });
                        Ok(Place {
                            frame: p.frame,
                            slot: p.slot,
                            path,
                            sub: Sub::constrained(&asub, vec![s]),
                        })
                    }
                    _ => Err(Stop::NotStatic(Why::Unsupported)),
                }
            }
            Expr::Selected { suffix, .. } => {
                let Sub::Record(r) = &p.sub else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let name = suffix.as_ref().ok_or(Stop::NotStatic(Why::Typing))?;
                let i = r.field(name).ok_or(Stop::NotStatic(Why::Typing))?;
                let fsub = r.fields[i].1.clone();
                let mut path = p.path;
                path.push(Step::Field(i));
                let mut place = Place {
                    frame: p.frame,
                    slot: p.slot,
                    path,
                    sub: fsub.clone(),
                };
                let cur = self.read_known(&place)?;
                place.sub = self.part_sub(&fsub, &cur);
                Ok(place)
            }
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// The place of a target that is no part of another: a variable, or
    /// the object an access value designates.
    fn place_root(&mut self, cx: &Cx, e: ExprId) -> R<Place> {
        match cx.expr_ref(e) {
            Expr::Selected { prefix, .. }
                if matches!(self.fact(e).map(|t| &t.via), Some(Via::Dereference)) =>
            {
                let v = self.expr_in(*prefix, None)?;
                self.heap_place(*prefix, &v)
            }
            Expr::Name(_) | Expr::Selected { .. } => {
                let own = self.run.frames.last().and_then(|f| {
                    let s = *f.names.get(e.0 as usize)?;
                    (f.ir.arena == self.cx.arena && s != u32::MAX).then_some(s)
                });
                let found = match own {
                    Some(s) => Some((self.run.frames.len() - 1, s)),
                    None => {
                        let k = self.decl_of(e).ok_or(Stop::NotStatic(Why::Typing))?;
                        self.find_slot(&k)
                    }
                };
                let Some((frame, slot)) = found else {
                    // A variable outside the body: a shared variable or one
                    // of a process.
                    return Err(Stop::NotStatic(Why::Object));
                };
                match &self.run.frames[frame].slots[slot as usize] {
                    Slot::Object {
                        sub,
                        writable: true,
                        ..
                    } => Ok(Place {
                        frame,
                        slot,
                        path: Vec::new(),
                        sub: sub.clone(),
                    }),
                    // A variable whose declaration lacked a value.
                    Slot::Empty if self.run.frames[frame].unknown(slot) => {
                        self.lacked();
                        Err(Stop::NotStatic(Why::Need))
                    }
                    _ => Err(Stop::NotStatic(Why::Alias)),
                }
            }
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// The place the prefix of an indexed name, slice or selected name
    /// target denotes: a variable or part of one, or, for a prefix of an
    /// access type, the object its value designates (LRM 8.1). That
    /// object may be written through any access value, also one held by a
    /// constant or a parameter of mode in. `place` is the place of the
    /// prefix as a target.
    fn prefix_place(&mut self, prefix: ExprId, place: R<Place>) -> R<Place> {
        match place {
            Ok(p) if matches!(p.sub, Sub::Other(_)) => {
                let v = self.read_known(&p)?;
                self.heap_place(prefix, &v)
            }
            Ok(p) => Ok(p),
            Err(Stop::NotStatic(w)) => {
                let access = self
                    .fact(prefix)
                    .map(|t| t.ty.clone())
                    .is_some_and(|t| self.class_of(&t) == Some(crate::ty::Class::Access));
                if !access {
                    return Err(Stop::NotStatic(w));
                }
                let v = self.expr_in(prefix, None)?;
                self.heap_place(prefix, &v)
            }
            Err(s) => Err(s),
        }
    }

    /// The object access value `v` of the prefix `at` designates.
    fn heap_place(&mut self, at: ExprId, v: &Value) -> R<Place> {
        let Value::Access(a) = v else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if let Some(p) = a {
            self.run.store.heap.settle(*p);
        }
        match self.run.store.heap.get(*a) {
            Ok(o) => Ok(Place {
                frame: HEAP_FRAME,
                slot: a.map_or(0, |p| p.slot),
                path: Vec::new(),
                sub: o.sub.clone(),
            }),
            Err(b) => self.bad_access(at, b),
        }
    }

    /// The variable, or record element of one, that `x` names without
    /// indexing; naming evaluates nothing that can fail.
    fn named_place(&mut self, x: ExprId) -> Option<Place> {
        match self.expr(x) {
            Expr::Paren(y) => self.named_place(y),
            Expr::Name(_) | Expr::Selected { .. } => self.place(x).ok(),
            _ => None,
        }
    }

    /// The subtype of an element or record element: its declared subtype,
    /// with the index ranges of its value when that is unconstrained.
    fn part_sub(&self, declared: &Sub, value: &Value) -> Sub {
        match (declared, value) {
            (Sub::Array(a), Value::Array(x)) if a.bounds.is_none() => {
                Sub::constrained(a, x.dims.clone())
            }
            _ => declared.clone(),
        }
    }

    /// The value at a place.
    pub(super) fn read(&self, p: &Place) -> Value {
        let value = if p.frame == HEAP_FRAME {
            match self.run.store.heap.at(p.slot) {
                Some(o) => &o.value,
                None => return Value::Int(0),
            }
        } else {
            match self
                .run
                .frames
                .get(p.frame)
                .and_then(|f| f.slots.get(p.slot as usize))
            {
                Some(Slot::Object { value, .. }) => value,
                _ => return Value::Int(0),
            }
        };
        let mut v = value.clone();
        for step in &p.path {
            v = match (step, &v) {
                (Step::Elem(o), Value::Array(a)) => a.data.get(*o),
                (Step::Slice { from, len }, Value::Array(a)) => {
                    self.spend(*len as u64);
                    let b = a.dims[0];
                    let start = match b.dir {
                        Dir::To => b.left + *from as i64,
                        Dir::Downto => b.left - *from as i64,
                    };
                    let end = match b.dir {
                        Dir::To => start + *len as i64 - 1,
                        Dir::Downto => start - *len as i64 + 1,
                    };
                    Value::array1(Bounds::new(start, b.dir, end), a.data.range(*from, *len))
                }
                (Step::Field(i), Value::Record(r)) => r[*i].clone(),
                _ => return Value::Int(0),
            };
        }
        v
    }

    /// Replace the value at a place; `v` fits the place's subtype.
    pub(super) fn write(&mut self, p: &Place, v: Value) {
        if p.frame == HEAP_FRAME {
            if let Some(o) = self.run.store.heap.at_mut(p.slot) {
                write_path(&mut o.value, &p.path, v);
            }
            return;
        }
        let Some(Slot::Object { value, .. }) = self
            .run
            .frames
            .get_mut(p.frame)
            .and_then(|f| f.slots.get_mut(p.slot as usize))
        else {
            return;
        };
        write_path(value, &p.path, v);
    }

    /// The offset of the element that index values select (LRM 8.4).
    fn offset(&mut self, prefix: ExprId, a: &ArrayVal, idx: &[(ExprId, Value)]) -> R<usize> {
        if idx.len() != a.dims.len() {
            return Err(Stop::NotStatic(Why::Typing));
        }
        let mut offset = 0usize;
        for (i, ((x, v), b)) in idx.iter().zip(a.dims.clone()).enumerate() {
            let v = v.int().ok_or(Stop::NotStatic(Why::Typing))?;
            let Some(o) = b.offset(v) else {
                return self.index_fault(prefix, *x, i, v, b);
            };
            let stride: usize = a.dims[i + 1..].iter().map(|d| d.len() as usize).product();
            offset += o * stride;
        }
        Ok(offset)
    }

    /// Whether `v` matches the choice `w` under `?=` (LRM 10.9).
    fn matches(&mut self, at: ExprId, ty: &crate::ty::Ty, v: &Value, w: &Value) -> R<bool> {
        let r = self.matching_eq(at, ty, v.clone(), w.clone())?;
        // '1' of STD_ULOGIC is position 3; TRUE and '1' of BIT are 1.
        Ok(match r {
            Value::Int(i) => i == 3 || (i == 1 && !self.is_ulogic_ty(ty)),
            _ => false,
        })
    }

    fn cx_key(&self, d: DeclId) -> Option<DeclKey> {
        cx_table_key(&self.cx, d)
    }
}

// Protected objects (LRM 5.6, 14.4.2.5). The state of an object is a frame
// that holds the objects its type's body declares. A method runs in a frame
// whose enclosing frame is that state, so the names of the body denote its
// objects. While no method of an object runs, its state is parked in
// [`Run::objects`]; a call through the object's name takes it, and the
// return of the method parks it again.
impl Ev<'_> {
    /// Park the state of a protected object.
    fn park(&mut self, state: Frame) {
        if let Some(i) = state.object
            && let Some(slot) = self.run.objects.get_mut(i as usize)
        {
            *slot = Some(state);
        }
    }

    /// Create an object of the protected type `ty`, declared at `at`:
    /// elaborate the declarations of the type's body in order (LRM
    /// 14.4.2.5).
    pub(super) fn new_object(&mut self, at: ExprId, ty: &crate::ty::Ty) -> R<Value> {
        let crate::ty::Ty::Decl(k) = ty else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let ir = match self.run.bodies.get(k) {
            Some(x) => x.clone(),
            None => {
                let x = ir::protected_body(self.db, self.project, k).map(|(arena, d)| {
                    Arc::new(ir::protected_object(self.db, self.project, arena, d))
                });
                self.run.bodies.insert(k.clone(), x.clone());
                x
            }
        };
        let ir = ir.ok_or(Stop::NotStatic(Why::Protected))?;
        if self.run.frames.len() >= DEPTH {
            return self.limit(at, format!("more than {DEPTH} nested calls"));
        }
        if self.run.host >= HOST {
            return self.limit(
                at,
                format!("more than {HOST} calls nested through expressions evaluated outside the lowered body, such as parameter defaults"),
            );
        }
        let index = match self.run.free_objects.pop() {
            Some(i) => i,
            None => {
                self.run.objects.push(None);
                (self.run.objects.len() - 1) as u32
            }
        };
        let cx = self.cx_of(ir.arena);
        let link = ir.enclosing.and_then(|b| {
            self.run
                .frames
                .iter()
                .rposition(|f| f.ir.arena == Arena::Body(b))
        });
        let base = self.run.frames.len();
        let saved_cx = self.cx.clone();
        let slots = vec![Slot::Empty; ir.slots.len()];
        self.run.frames.push(Frame {
            ir,
            names: Rc::from(Vec::new()),
            cx,
            pc: 0,
            slots,
            holes: Holes::default(),
            conds: Holes::default(),
            link,
            result: None,
            call: at,
            dest: Dest::Discard,
            outs: Vec::new(),
            object: Some(index),
            release: false,
            owns: Vec::new(),
            held: 0,
            scope: self.inst.cur,
            lacks: None,
        });
        let saved_scope = self.inst.cur;
        self.run.host += 1;
        let r = self.exec(base);
        self.run.host -= 1;
        self.run.frames.truncate(base);
        self.cx = saved_cx;
        self.inst.cur = saved_scope;
        r?;
        // The state holds an element of storage, and the scalar elements
        // of the objects it declares, until the scope of the object ends.
        let Some(Some(state)) = self.run.objects.get(index as usize) else {
            return Err(Stop::NotStatic(Why::Protected));
        };
        let held = state.slots.iter().fold(1u64, |n, s| match s {
            Slot::Object { value, .. } => n.saturating_add(super::store::scalars(value)),
            _ => n,
        });
        self.hold(at, held)?;
        self.run.store.heap.reserve(held);
        if let Some(Some(state)) = self.run.objects.get_mut(index as usize) {
            state.held = held;
        }
        Ok(Value::Protected(index))
    }

    /// Release the protected objects and file objects of a scope that has
    /// ended, and those their states declare: the storage they hold is
    /// given back and their indexes are free for reuse. No value names them
    /// afterwards: neither kind is the type of an element, of a designated
    /// object or of a function result (LRM 4.2.1, 5.3.1, 5.4.1), and an
    /// object of a protected type is no target of an assignment (LRM
    /// 10.6.2.1).
    fn release_owned(&mut self, mut owns: Vec<Value>) {
        while let Some(v) = owns.pop() {
            match v {
                Value::Protected(i) => {
                    let Some(state) = self.run.objects.get_mut(i as usize).and_then(Option::take)
                    else {
                        continue;
                    };
                    self.run.store.heap.unreserve(state.held);
                    owns.extend(state.owns);
                    self.run.free_objects.push(i);
                }
                Value::File(f) => self.release_file(f, true),
                _ => {}
            }
        }
    }

    /// A call of a method of a protected type (LRM 5.6.2): through the name
    /// of an object of the evaluation, or, from within a method, of the
    /// same object. The object of a shared variable is elaborated with the
    /// design, so a method call on one is left unevaluated.
    fn method_call(&mut self, fi: usize, c: &ir::Call, actuals: &[Actual]) -> R<()> {
        let foreign = self.is_foreign(&c.callee);
        let callee = match ir::method(self.db, self.project, &c.callee) {
            Some(b) => self.body(b),
            None if foreign => self.specification(&c.callee)?,
            None => return Err(Stop::NotStatic(Why::Protected)),
        };
        let name = match self.expr(c.e) {
            Expr::Apply { prefix, .. } => prefix,
            _ => c.e,
        };
        match self.expr(name) {
            Expr::Selected { prefix: o, .. } => {
                let v = match self.expr_in(o, None) {
                    Ok(v) => v,
                    Err(Stop::NotStatic(_)) => return Err(Stop::NotStatic(Why::Protected)),
                    Err(s) => return Err(s),
                };
                let Value::Protected(i) = v else {
                    return Err(Stop::NotStatic(Why::Protected));
                };
                let link = Link {
                    foreign,
                    bscope: self.inst.cur,
                    fscope: self.inst.cur,
                    formal: None,
                };
                let mut frame = self.enter(c.e, &c.callee, callee, actuals, c.dest, &link)?;
                // A method of an object whose method is running, such as
                // one the object passed itself to, is not evaluated.
                let state = self
                    .run
                    .objects
                    .get_mut(i as usize)
                    .and_then(Option::take)
                    .ok_or(Stop::NotStatic(Why::Protected))?;
                self.run.frames.push(state);
                frame.link = Some(self.run.frames.len() - 1);
                frame.release = true;
                self.run.frames.push(frame);
            }
            _ => {
                let mut l = Some(fi);
                while let Some(i) = l {
                    if self.run.frames[i].object.is_some() {
                        break;
                    }
                    l = self.run.frames[i].link;
                }
                let Some(state) = l else {
                    return Err(Stop::NotStatic(Why::Protected));
                };
                let link = Link {
                    foreign,
                    bscope: self.inst.cur,
                    fscope: self.inst.cur,
                    formal: None,
                };
                let mut frame = self.enter(c.e, &c.callee, callee, actuals, c.dest, &link)?;
                frame.link = Some(state);
                self.run.frames.push(frame);
            }
        }
        Ok(())
    }
}

/// Whether the writable actuals `outs` of a call overlap each other, the
/// composite actuals `shared` of mode in, or a frame in `reach`.
fn overlap(outs: &[(u32, Place, ExprId)], shared: &[Place], reach: &[usize]) -> R<()> {
    for (k, (_, a, _)) in outs.iter().enumerate() {
        let composite = !matches!(a.sub, Sub::Scalar(_));
        if outs[k + 1..].iter().any(|(_, b, _)| overlaps(a, b))
            || (composite && shared.iter().any(|b| overlaps(a, b)))
            || (composite && reach.contains(&a.frame))
        {
            return Err(Stop::NotStatic(Why::Overlap));
        }
    }
    Ok(())
}

/// Whether two places share an element: the same object, and paths that
/// do not part at different record elements or disjoint elements.
fn overlaps(a: &Place, b: &Place) -> bool {
    if a.frame != b.frame || a.slot != b.slot {
        return false;
    }
    for (x, y) in a.path.iter().zip(&b.path) {
        let (lo_a, n_a, lo_b, n_b) = match (x, y) {
            (Step::Field(i), Step::Field(j)) if i != j => return false,
            (Step::Field(_), Step::Field(_)) => continue,
            (Step::Elem(i), Step::Elem(j)) if i == j => continue,
            (Step::Elem(i), Step::Elem(j)) => (*i, 1, *j, 1),
            (Step::Elem(i), Step::Slice { from, len }) => (*i, 1, *from, *len),
            (Step::Slice { from, len }, Step::Elem(j)) => (*from, *len, *j, 1),
            (Step::Slice { from: f, len: n }, Step::Slice { from: g, len: m }) => (*f, *n, *g, *m),
            _ => return true,
        };
        return lo_a < lo_b + n_b && lo_b < lo_a + n_a;
    }
    true
}

/// `sub` with the index ranges of `value` wherever `sub` leaves them
/// open, for an array or record and their elements (LRM 5.3.2.2).
pub(super) fn shape_of(sub: &Sub, value: &Value) -> Sub {
    match (sub, value) {
        (Sub::Array(a), Value::Array(x)) => {
            let mut s = (**a).clone();
            if s.bounds.is_none() {
                s.bounds = Some(x.dims.clone());
            }
            if !x.data.is_empty() {
                s.element = shape_of(&s.element, &x.data.get(0));
            }
            Sub::Array(Arc::new(s))
        }
        (Sub::Record(r), Value::Record(f)) => {
            let mut s = (**r).clone();
            for ((_, fs), fv) in s.fields.iter_mut().zip(f.iter()) {
                *fs = shape_of(fs, fv);
            }
            Sub::Record(Arc::new(s))
        }
        _ => sub.clone(),
    }
}

fn write_path(value: &mut Value, path: &[Step], v: Value) {
    let Some((first, rest)) = path.split_first() else {
        *value = v;
        return;
    };
    match (first, value) {
        (Step::Elem(o), Value::Array(a)) => {
            let a = Arc::make_mut(a);
            if rest.is_empty() {
                a.data.set(*o, v);
            } else if let Some(el) = a.data.boxed_mut(*o) {
                write_path(el, rest, v);
            }
        }
        (Step::Slice { from, len }, Value::Array(a)) => {
            let a = Arc::make_mut(a);
            if let Value::Array(src) = &v {
                for i in 0..*len {
                    a.data.set(from + i, src.data.get(i));
                }
            }
        }
        (Step::Field(i), Value::Record(r)) => {
            let r = Arc::make_mut(r);
            write_path(&mut r[*i], rest, v);
        }
        _ => {}
    }
}

fn src_expr(cx: &super::direct::Cx, e: ExprId) -> Expr {
    cx.expr_at(e)
}

fn cx_table_find(cx: &super::direct::Cx, key: &DeclKey) -> Option<DeclId> {
    cx.table_find(key)
}

fn cx_table_key(cx: &super::direct::Cx, d: DeclId) -> Option<DeclKey> {
    cx.table_key(d)
}

fn cx_tree(cx: &super::direct::Cx) -> &hir::ItemTree {
    cx.tree()
}

/// The values hoisted calls and operands left in a frame, by expression.
/// A body has few, so a list is cheaper than a map.
#[derive(Default)]
pub(super) struct Holes(Vec<(ExprId, Value)>);

impl Holes {
    pub(super) fn get(&self, e: &ExprId) -> Option<&Value> {
        self.0.iter().find(|(x, _)| x == e).map(|(_, v)| v)
    }

    pub(super) fn insert(&mut self, e: ExprId, v: Value) {
        match self.0.iter_mut().find(|(x, _)| *x == e) {
            Some((_, old)) => *old = v,
            None => self.0.push((e, v)),
        }
    }

    pub(super) fn remove(&mut self, e: &ExprId) -> Option<Value> {
        let i = self.0.iter().position(|(x, _)| x == e)?;
        Some(self.0.swap_remove(i).1)
    }
}

impl Ev<'_> {
    /// Evaluate `e` into its hole in the frame `fi`.
    #[inline(never)]
    fn fill(&mut self, e: ExprId, fi: usize) -> R<()> {
        // Not what an earlier iteration of a loop left there.
        self.run.frames[fi].holes.remove(&e);
        let v = self.expr_in(e, None)?;
        self.run.frames[fi].holes.insert(e, v);
        Ok(())
    }
}

/// The subtypes of the parameters, by position, and of the result of a
/// body.
pub(super) struct Formals {
    params: Vec<Sub>,
    result: Option<Sub>,
}
