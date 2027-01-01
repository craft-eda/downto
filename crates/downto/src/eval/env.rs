//! Evaluation in the environment of an instance being elaborated (LRM
//! 14.3, 14.4).
//!
//! Static evaluation leaves every value that depends on a generic deferred
//! (`generic`). Elaboration knows the value of each generic of an instance,
//! so it evaluates those declarations again in an environment that maps each
//! generic, and each declaration already elaborated with it, to its value.
//! The evaluator reads that environment before anything else. Declarations
//! whose static value does not depend on a generic keep their static value:
//! they are neither evaluated nor reported again, so an error that static
//! evaluation found is reported once, by the eval stage.
use super::direct::{Cx, Ev, Own, Slot};
use super::instance::InNested;
use super::subtype::{Pairs, Sub};
use super::value::Value;
use super::{DeclVal, Issue, Stop, Why, arena_values};
use crate::db::{Db, Project};
use crate::hir::{DeclId, Expr, ExprId};
use crate::index::UnitSource;
use crate::infer::Via;
use crate::ir::FastMap;
use crate::resolve::{Arena, DeclKey};
use std::rc::Rc;

type R<T> = Result<T, Stop>;

/// The values elaboration has given the generics of one instance and the
/// declarations that depend on them.
#[derive(Debug, Clone, Default)]
pub(crate) struct Env {
    pub(crate) decls: FastMap<DeclKey, DeclVal>,
    /// The subtype each object alias of a signal views its object with
    /// (LRM 6.6.2 c), for an alias named as a port actual.
    pub(crate) aliases: FastMap<DeclKey, Sub>,
    /// The environment of the enclosing block, consulted after this one:
    /// a block nested in another shares its environment instead of
    /// copying it.
    pub(crate) parent: Option<Rc<Env>>,
    /// What elaboration bound the external names of this block, and of
    /// the blocks around it, to (LRM 8.7), by arena and expression.
    pub(crate) ext: Option<Rc<ExtMap>>,
    /// The objects of the instance, and of the instances below it, that
    /// elaboration has reached so far: an external name bound to one of
    /// them reads it here, in the order of elaboration (LRM 14.2).
    pub(crate) local: Option<Rc<dyn LocalObjects>>,
    /// The values elaboration gave the declarations of library packages
    /// that static evaluation left to it: those that read an external
    /// name, directly or through another declaration (LRM 8.7, 14.2).
    /// Consulted after the declarations of every enclosing block.
    pub(crate) lib: Option<LibMap>,
    /// While library packages are elaborated, the progress of their
    /// elaboration (LRM 14.2).
    pub(crate) library: Option<Rc<Library>>,
    /// The package instances elaborated here, and what each generic package
    /// denotes (LRM 14.3.3.5, 14.4.2.9).
    pub(crate) packages: FastMap<crate::resolve::Container, super::packages::PackageActual>,
    /// For the body of a subprogram of a package instance that is entered,
    /// the instance: what the body declares is of it too (LRM 4.9).
    pub(crate) holder: Option<(Arena, crate::resolve::Container)>,
    /// Whether one of them has a home ([`super::home`]).
    pub(crate) homes: bool,
    /// For code that runs in the home of a package, the blocks there,
    /// consulted after every enclosing one.
    pub(crate) around: Option<std::sync::Arc<super::home::Layer>>,
    /// What a home made of this block shares.
    pub(crate) layer: super::home::Layered,
    /// While the instances of the libraries are elaborated, their table.
    pub(crate) instances: Option<Rc<super::instances::Instances>>,
}

/// The progress of the elaboration of the library packages, shared by the
/// evaluators of their parts: each part, a package declaration or body, is
/// elaborated when elaboration first needs it (LRM 14.2), and the values
/// elaborated so far are read here.
#[derive(Debug, Default)]
pub(crate) struct Library {
    /// The state of each part, by its design unit.
    pub(crate) parts: std::cell::RefCell<crate::base::FastMap<UnitSource, Part>>,
    /// The declaration of each package body among the parts.
    pub(crate) decl_of: crate::base::FastMap<UnitSource, UnitSource>,
    /// The values elaboration gave declarations of the parts so far.
    pub(crate) live: std::cell::RefCell<crate::base::FastMap<DeclKey, DeclVal>>,
    /// The declarations of the parts elaborated so far, whatever their
    /// values, and the subprogram bodies among them.
    pub(crate) elaborated: std::cell::RefCell<crate::base::FastSet<DeclKey>>,
    pub(crate) bodies: std::cell::RefCell<crate::base::FastSet<crate::hir::BodyId>>,
    /// The part being elaborated.
    pub(crate) current: std::cell::Cell<Option<UnitSource>>,
    /// The needs met by the evaluation of the declaration being
    /// elaborated, in the order met: every one the evaluation reaches.
    pub(crate) needs: std::cell::RefCell<Vec<Need>>,
    /// What `needs` names, to find each once.
    pub(crate) needed: std::cell::RefCell<crate::base::FastSet<Target>>,
    /// The reads and calls of the declaration being elaborated that close
    /// a cycle no order resolves: they are reported and have no value when
    /// it is evaluated again.
    pub(crate) give_up: std::cell::RefCell<Vec<Target>>,
    /// How many reads and calls were reported as closing a cycle.
    pub(crate) reports: std::cell::Cell<u32>,
    /// How many reads of declarations, and reads and calls checked
    /// against the parts, the evaluations of the parts made: a measure of
    /// their work.
    pub(crate) accesses: std::cell::Cell<usize>,
    /// How many reads and calls that closed a cycle were given up.
    pub(crate) given: std::cell::Cell<usize>,
    /// The library package instances the parts read (LRM 14.4.2.9).
    pub(crate) instances: Rc<super::instances::Instances>,
    /// How many reads and calls met something not elaborated yet.
    pub(crate) unsettled: std::cell::Cell<usize>,
    /// Whether an interpreted call of the declaration being elaborated
    /// went on past a statement that lacked a value, so that the needs
    /// met since are found ahead of the statement that lacked one.
    pub(crate) ahead: std::cell::Cell<bool>,
    /// Whether the evaluation of the declaration being elaborated met
    /// what a statement that lacked a value would decide, so that it goes
    /// on past no further statement.
    pub(crate) halted: std::cell::Cell<bool>,
}

#[cfg(test)]
thread_local! {
    /// A fault for the tests of the bound on elaboration without
    /// progress: a read or call that closes a cycle is never given up.
    pub(crate) static NEVER_GIVE_UP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The state of a part of a library package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Waiting,
    /// On the stack of the parts being elaborated.
    Running,
    /// Set aside, with what it waits for, until it is needed again or the
    /// parts before it are elaborated.
    Paused,
    Done,
}

/// How a part needs another: it reads a declaration of it, reads a
/// deferred constant whose full declaration it holds (LRM 4.8), or calls a
/// subprogram whose body it holds (LRM 14.4.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NeedKind {
    Decl,
    Deferred,
    Call,
}

/// What a read or call needs elaborated: a declaration, the full
/// declaration of a deferred constant, or the body of a subprogram.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Target {
    Decl(DeclKey),
    Body(crate::hir::BodyId),
}

/// A need of one part: the declaration or body that must be elaborated,
/// in the part `of`, and how it is needed. A need found `ahead`, past a
/// statement that lacked a value, is one the evaluation reaches only if
/// that statement completes once it has its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Need {
    pub(crate) of: UnitSource,
    pub(crate) kind: NeedKind,
    pub(crate) target: Target,
    pub(crate) ahead: bool,
}

/// What a read or call of a part may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    /// What it needs is elaborated, or it is of the part being elaborated.
    Free,
    /// It needs a declaration not elaborated yet: the declaration being
    /// evaluated waits for it and is evaluated again once it is.
    Need,
    /// It closes a cycle: it is reported, and has no value.
    Report,
}

impl Library {
    pub(crate) fn state(&self, u: UnitSource) -> Option<Part> {
        self.parts.borrow().get(&u).copied()
    }

    /// Whether what `target` names is elaborated: the declaration or body
    /// itself, or the whole part `of` that holds it (LRM 4.8, 14.2).
    pub(crate) fn satisfied(&self, need: &Need) -> bool {
        let here = match &need.target {
            Target::Decl(k) => self.elaborated.borrow().contains(k),
            Target::Body(b) => self.bodies.borrow().contains(b),
        };
        here || !matches!(
            self.state(need.of),
            Some(Part::Waiting | Part::Running | Part::Paused)
        )
    }

    /// Whether the declaration `k` of the part `u` being elaborated is not
    /// elaborated yet.
    pub(crate) fn unfinished(&self, u: UnitSource, k: &DeclKey) -> bool {
        self.current.get() == Some(u) && !self.elaborated.borrow().contains(k)
    }

    /// The part to elaborate next for `need`: a body after its declaration
    /// (LRM 14.2).
    pub(crate) fn part_for(&self, need: &Need) -> UnitSource {
        match self.decl_of.get(&need.of) {
            Some(&d) if self.state(d) != Some(Part::Done) => d,
            _ => need.of,
        }
    }

    /// Whether the evaluation of the declaration being elaborated met a
    /// need, so that it is undone: what it evaluates after that only finds
    /// further needs.
    pub(crate) fn probing(&self) -> bool {
        !self.needs.borrow().is_empty()
    }

    /// A read or call, of `kind`, of `target` in part `of`, by the part
    /// being elaborated.
    pub(crate) fn access(&self, of: UnitSource, kind: NeedKind, target: Target) -> Access {
        self.accesses.set(self.accesses.get() + 1);
        let need = Need {
            of,
            kind,
            target,
            ahead: self.ahead.get(),
        };
        let settled = self.satisfied(&need);
        if !settled {
            self.unsettled.set(self.unsettled.get() + 1);
        }
        #[cfg(test)]
        let faulty = NEVER_GIVE_UP.with(std::cell::Cell::get);
        #[cfg(not(test))]
        let faulty = false;
        if !faulty {
            // It stays given up for every read of the declaration being
            // elaborated: an instance may be elaborated again for it.
            if self.give_up.borrow().contains(&need.target) {
                self.given.set(self.given.get() + 1);
                self.reports.set(self.reports.get() + 1);
                return Access::Report;
            }
        }
        if settled || Some(self.part_for(&need)) == self.current.get() {
            return Access::Free;
        }
        if self.needed.borrow_mut().insert(need.target.clone()) {
            self.needs.borrow_mut().push(need);
        }
        Access::Need
    }

    /// Start the evaluation of the next declaration: it has met no need
    /// and gone on past no statement.
    pub(crate) fn begin(&self) {
        self.ahead.set(false);
        self.halted.set(false);
    }

    /// Whether an interpreted call may go on past a statement that stopped
    /// with `stop`: it lacked a value because of a need, and the
    /// evaluation has met nothing that a statement lacking a value would
    /// decide.
    pub(crate) fn may_go_on(&self, stop: &super::Stop) -> bool {
        *stop == super::Stop::NotStatic(super::Why::Need) && !self.halted.get()
    }
}

/// The objects of an instance and of those below it, as elaboration
/// reaches them.
pub(crate) trait LocalObjects: std::fmt::Debug {
    /// What the object `local` names is bound to, once it is elaborated.
    fn object(&self, db: &dyn Db, local: &Local) -> Option<ExtWhat>;
}

/// An object of the instance being elaborated or of an instance below it:
/// the instances to descend through, each by its path relative to the one
/// before, from the instance being elaborated, then the region of the
/// object in the last and its name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Local {
    pub hops: Vec<std::sync::Arc<str>>,
    pub rel: std::sync::Arc<str>,
    pub name: crate::base::Name,
}

/// What elaboration bound one external name to in the design hierarchy
/// (LRM 8.7): the path of the object, when it was found, and what
/// evaluation can read of it.
impl Env {
    /// What the external name `e` of `arena` is bound to, here or in an
    /// enclosing block.
    pub(crate) fn external(&self, name: &ExtKey) -> Option<&ExtBind> {
        let mut env = self;
        for _ in 0..4096 {
            if let Some(b) = env.ext.as_ref().and_then(|m| m.get(name)) {
                return Some(b);
            }
            env = env.parent.as_deref()?;
        }
        None
    }
}

/// The bindings of external names.
pub(crate) type ExtMap = FastMap<ExtKey, ExtBind>;

/// One external name as code evaluated in an instance reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtKey {
    pub arena: Arena,
    pub expr: ExprId,
    /// How many instances above that one the code belongs to: 0 but for
    /// what runs in the home of a passed package instance.
    pub up: u32,
    /// The package instance the code belongs to, for what runs in a home:
    /// the concurrent region of a relative pathname (LRM 8.7).
    pub within: Option<crate::resolve::Container>,
}

impl ExtKey {
    /// The name `expr` of `arena`, in code of the instance itself.
    pub(crate) fn here(arena: Arena, expr: ExprId) -> Self {
        Self {
            arena,
            expr,
            up: 0,
            within: None,
        }
    }
}

/// An external name met in the home of a package instance passed to the
/// block being elaborated.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct HomeName {
    pub home: std::sync::Arc<super::home::Home>,
    pub key: ExtKey,
    pub place: u32,
}

/// The elaboration under way that a call in a home is part of.
pub(super) struct Lent {
    /// The environment of the block being elaborated.
    pub env: Option<Rc<Env>>,
    pub home: std::sync::Arc<super::home::Home>,
    /// How many instances above that block the home is in.
    pub up: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ExtBind {
    /// The path of the object, `:root:label:name`.
    pub target: Option<std::sync::Arc<str>>,
    pub what: ExtWhat,
    /// The object, when it is in the instance that reads it or below it:
    /// read there as elaboration reaches it.
    pub local: Option<std::sync::Arc<Local>>,
    /// Whether a read of the name during elaboration comes before its
    /// object (LRM 14.2), so that it has no value.
    pub late: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum ExtWhat {
    /// A constant with its value, of the subtype of the object.
    Constant(super::Const),
    /// A signal, a variable or a constant whose value is not known: the
    /// subtype of the object, and the declaration that declares it.
    Object { sub: Sub, key: DeclKey },
    /// A constant of a package, or of a package instance, whose value the
    /// evaluator computes as for its name.
    Decl(DeclKey),
    /// No object: a fault reported for the name, or one not bound.
    None(Stop),
}

impl Env {
    /// An empty environment inside `parent`.
    pub(crate) fn inside(parent: Rc<Env>) -> Self {
        Self {
            parent: Some(parent),
            ..Self::default()
        }
    }

    /// The objects elaboration has reached, here or in an enclosing block.
    pub(crate) fn local_objects(&self) -> Option<&Rc<dyn LocalObjects>> {
        let mut env = self;
        loop {
            if let Some(l) = &env.local {
                return Some(l);
            }
            env = env.parent.as_deref()?;
        }
    }

    /// The value of declaration `key`, here or in an enclosing block.
    pub(crate) fn decl(&self, key: &DeclKey) -> Option<&DeclVal> {
        let mut env = self;
        loop {
            if let Some(v) = env.decls.get(key) {
                return Some(v);
            }
            if let Some(v) = env.lib.as_ref().and_then(|l| l.get(key)) {
                return Some(v);
            }
            match env.parent.as_deref() {
                Some(p) => env = p,
                None => return env.around.as_ref()?.decl(key),
            }
        }
    }

    /// The package instance that the body `arena` of a subprogram is of,
    /// where the call entered is of one.
    pub(crate) fn holder(&self, arena: Arena) -> Option<&crate::resolve::Container> {
        let mut env = self;
        loop {
            match &env.holder {
                Some((a, c)) if *a == arena => return Some(c),
                _ => env = env.parent.as_deref()?,
            }
        }
    }

    /// The progress of the elaboration of the library packages, here or
    /// in an enclosing environment, while they are elaborated.
    pub(crate) fn library(&self) -> Option<Rc<Library>> {
        let mut env = self;
        loop {
            if let Some(p) = &env.library {
                return Some(p.clone());
            }
            env = env.parent.as_deref()?;
        }
    }

    /// The table of the library instances being elaborated, here or in an
    /// enclosing environment.
    pub(crate) fn instances(&self) -> Option<&Rc<super::instances::Instances>> {
        let mut env = self;
        loop {
            if let Some(t) = &env.instances {
                return Some(t);
            }
            env = env.parent.as_deref()?;
        }
    }

    /// The values of library packages, here or in an enclosing block.
    pub(crate) fn lib_values(&self) -> Option<LibMap> {
        let mut env = self;
        loop {
            if let Some(l) = &env.lib {
                return Some(l.clone());
            }
            env = env.parent.as_deref()?;
        }
    }

    /// The subtype of the object alias `key`, here or in an enclosing
    /// block.
    pub(crate) fn alias(&self, key: &DeclKey) -> Option<&Sub> {
        let mut env = self;
        loop {
            if let Some(s) = env.aliases.get(key) {
                return Some(s);
            }
            match env.parent.as_deref() {
                Some(p) => env = p,
                None => return env.around.as_ref()?.alias(key),
            }
        }
    }
}

/// The subtype `view` with each index range it leaves open taken from the
/// object `object`, at every level of arrays and records: how an
/// interface object takes the ranges its declaration leaves undefined
/// from its actual (LRM 5.3.2.2 e 1 and e 3), and how an alias with a
/// subtype indication views its object (6.6.2 c 2).
pub(crate) fn fill(db: &dyn Db, view: &Sub, object: &Sub) -> Sub {
    let mut known = FastMap::default();
    let out = filled(view, object, &mut known);
    db.note_steps("filled subtype", 1 + known.len());
    out
}

/// [`fill`], with the result for each pair of subtypes met.
fn filled(view: &Sub, object: &Sub, known: &mut FastMap<(usize, usize), Sub>) -> Sub {
    // The object leaves open what the view does.
    if view.address() == object.address() {
        return view.clone();
    }
    let pair = Pairs::key(view, object);
    if let Some(s) = pair.and_then(|p| known.get(&p)) {
        return s.clone();
    }
    let out = match (view, object) {
        (Sub::Array(v), Sub::Array(o)) => {
            let bounds = match (&v.bounds, &o.bounds) {
                (Some(b), _) => Some(b.clone()),
                (None, Some(b)) if b.len() == v.index.len() => Some(b.clone()),
                (None, _) => None,
            };
            let element = filled(&v.element, &o.element, known);
            if bounds == v.bounds && element == v.element {
                view.clone()
            } else {
                Sub::Array(std::sync::Arc::new(super::subtype::ArraySub {
                    name: None,
                    ty: v.ty.clone(),
                    index: v.index.clone(),
                    bounds,
                    element,
                    levels: v.levels,
                }))
            }
        }
        (Sub::Record(v), Sub::Record(o)) if v.fields.len() == o.fields.len() => {
            let fields: Vec<_> = v
                .fields
                .iter()
                .zip(&o.fields)
                .map(|((n, x), (_, y))| (n.clone(), filled(x, y, known)))
                .collect();
            if fields == v.fields {
                view.clone()
            } else {
                Sub::Record(std::sync::Arc::new(super::subtype::RecordSub {
                    name: None,
                    ty: v.ty.clone(),
                    fields,
                    levels: v.levels,
                }))
            }
        }
        _ => view.clone(),
    };
    if let Some(p) = pair {
        known.insert(p, out.clone());
    }
    out
}

/// Whether a static value stopped at an object or an alias, which may be
/// an external name or an alias of one (LRM 8.7).
pub(crate) fn waits_for_object(v: &DeclVal) -> bool {
    let object = |s: &Stop| matches!(s, Stop::NotStatic(Why::Object | Why::Alias));
    match v {
        DeclVal::Constant(Err(s))
        | DeclVal::Subtype(Err(s))
        | DeclVal::Object(Err(s))
        | DeclVal::Unit(Err(s)) => object(s),
        DeclVal::Deferred(w) => matches!(w, Why::Object | Why::Alias),
        _ => false,
    }
}

/// Whether a static value is one that elaboration must compute again: one
/// that waits for the value of a generic, for an attribute of an object
/// whose subtype an instance fixes, such as the index range of an
/// unconstrained port (LRM 5.3.2.2 e), or for an external name (8.7).
pub(crate) fn needs_instance(v: &DeclVal) -> bool {
    let waits = |s: &Stop| {
        matches!(
            s,
            Stop::NotStatic(Why::Generic | Why::Attribute | Why::External)
        )
    };
    match v {
        DeclVal::Constant(Err(s))
        | DeclVal::Subtype(Err(s))
        | DeclVal::Object(Err(s))
        | DeclVal::Unit(Err(s)) => waits(s),
        _ => false,
    }
}

/// Whether the elaboration of library packages computes a static value
/// again: one that waits for an object or elaboration, or one static
/// evaluation could not give, as on a cycle of the units (LRM 14.2).
pub(crate) fn left_to_elaboration(v: &DeclVal) -> bool {
    let open = |w: &Why| matches!(w, Why::Instance | Why::Typing);
    waits_for_object(v)
        || needs_elaboration(v)
        || match v {
            DeclVal::Deferred(w) => open(w),
            DeclVal::Constant(Err(Stop::NotStatic(w)))
            | DeclVal::Subtype(Err(Stop::NotStatic(w)))
            | DeclVal::Object(Err(Stop::NotStatic(w))) => open(w),
            _ => false,
        }
}

/// Whether elaboration must compute a static value again: one that waits
/// for what [`needs_instance`] names, or for a deferred constant, which
/// has the value of its full declaration once its package body is
/// elaborated (LRM 4.8, 14.2), or one that reads a package instance of a
/// subprogram or one without end, which elaboration reports, or one of
/// library packages whose static evaluation leads back to them.
pub(crate) fn needs_elaboration(v: &DeclVal) -> bool {
    let open = |w: &Why| {
        matches!(
            w,
            Why::DeferredConstant | Why::Local | Why::Endless | Why::Parts
        )
    };
    let deferred = |s: &Stop| matches!(s, Stop::NotStatic(w) if open(w));
    needs_instance(v)
        || match v {
            DeclVal::Constant(Err(s))
            | DeclVal::Subtype(Err(s))
            | DeclVal::Object(Err(s))
            | DeclVal::Unit(Err(s)) => deferred(s),
            DeclVal::Deferred(w) => open(w),
            _ => false,
        }
}

/// The contexts of the arenas an elaboration evaluates, built once each
/// and shared by the evaluators of every instance of one query.
#[derive(Default)]
pub(crate) struct Contexts {
    cxs: FastMap<Arena, Rc<Cx>>,
    /// The aliases of external names elaboration watches the reads of.
    pub(crate) watch: Rc<std::cell::RefCell<crate::base::FastSet<DeclKey>>>,
    /// Whether the project has an external name, once asked.
    externals: Option<bool>,
    /// The budget of the elaboration, where one is.
    pub(crate) meter: Option<Rc<Meter>>,
}

/// The work one elaboration does and the most it may do. A unit is a step of a
/// call, an array element created, or a declaration, statement or block
/// elaborated: what is counted depends on what is elaborated alone, never on
/// what the database holds already.
#[derive(Debug)]
pub(crate) struct Meter {
    spent: std::cell::Cell<u64>,
    /// The part of it that other elaborations did, of instances below.
    below: std::cell::Cell<u64>,
    most: u64,
}

impl Meter {
    pub(crate) fn new(most: u64) -> Rc<Self> {
        Rc::new(Self {
            spent: std::cell::Cell::new(0),
            below: std::cell::Cell::new(0),
            most,
        })
    }

    pub(crate) fn spend(&self, n: u64) {
        self.spent.set(self.spent.get().saturating_add(n));
    }

    /// Count the work of an instance below, elaborated on its own.
    pub(crate) fn spend_below(&self, n: u64) {
        self.below.set(self.below.get().saturating_add(n));
        self.spend(n);
    }

    /// The work done. Past the limit it is one unit more, whatever was done:
    /// nothing is elaborated then.
    pub(crate) fn spent(&self) -> u64 {
        self.spent.get().min(self.most.saturating_add(1))
    }

    /// Note the work done here, that of instances below not included, where
    /// there is a limit.
    pub(crate) fn note(&self, db: &dyn Db) {
        if self.most != u64::MAX {
            let own = self.spent.get().saturating_sub(self.below.get());
            db.note_steps("elab work", own as usize);
        }
    }

    pub(crate) fn left(&self) -> u64 {
        self.most.saturating_sub(self.spent.get())
    }

    /// Whether more was done than may be.
    pub(crate) fn over(&self) -> bool {
        self.spent.get() > self.most
    }
}

impl Contexts {
    /// Contexts whose evaluators count their work in `meter`.
    pub(crate) fn metered(meter: Rc<Meter>) -> Self {
        Self {
            meter: Some(meter),
            ..Self::default()
        }
    }

    pub(crate) fn get(&mut self, db: &dyn Db, project: Project, arena: Arena) -> Rc<Cx> {
        self.cxs
            .entry(arena)
            .or_insert_with(|| Rc::new(Cx::new(db, project, arena)))
            .clone()
    }
}

impl<'a> Ev<'a> {
    /// An evaluator of `arena` in the environment `env` of an instance.
    /// The declarations of the arena whose static value does not wait for a
    /// generic start with that value.
    pub(crate) fn elaborating(
        db: &'a dyn Db,
        project: Project,
        arena: Arena,
        env: Rc<Env>,
        contexts: &mut Contexts,
    ) -> Self {
        let cx = contexts.get(db, project, arena);
        let values = arena_values(db, project, arena);
        let n = cx.tree().decls.len();
        // Static evaluation stops at an external name as at any object; in
        // an arena that has one, such a declaration is evaluated again with
        // the names bound.
        let external = *contexts
            .externals
            .get_or_insert_with(|| super::reaches_externals(db, project, arena));
        let slots = (0..n)
            .map(|i| match values.decls.get(i) {
                Some(v) if external && left_to_elaboration(v) => Slot::Todo,
                Some(v) if !needs_elaboration(v) => Slot::Shared,
                _ => Slot::Todo,
            })
            .collect();
        let mut ev = Self::with_cx(db, project, cx, Own::Lazy(slots));
        ev.meter = contexts.meter.clone();
        ev.shared = Some(values);
        if external {
            ev.watch = Some(contexts.watch.clone());
        }
        ev.replace_env(Some(env));
        ev
    }

    /// Give declaration `key` its elaborated value, as each generic and
    /// port of an instance is elaborated in turn (LRM 14.3.2, 14.3.4).
    pub(crate) fn bind_instance(&mut self, key: DeclKey, v: DeclVal) {
        let mut env = self.env.take().unwrap_or_default();
        if Rc::strong_count(&env) > 1 {
            self.db.note_steps("elab environment copy", env.decls.len());
        }
        Rc::make_mut(&mut env).decls.insert(key, v);
        self.replace_env(Some(env));
    }

    /// Give the object alias `key` the subtype it views its signal with.
    pub(crate) fn bind_alias(&mut self, key: DeclKey, sub: Sub) {
        let mut env = self.env.take().unwrap_or_default();
        if Rc::strong_count(&env) > 1 {
            self.db.note_steps("elab environment copy", env.decls.len());
        }
        Rc::make_mut(&mut env).aliases.insert(key, sub);
        self.replace_env(Some(env));
    }

    /// The subtype an object alias of a signal views it with (LRM 6.6.2
    /// c): without a subtype indication, that of the object, slice or
    /// element its name denotes; with a composite one, the indication's
    /// index ranges where it defines them and the object's elsewhere; with
    /// a scalar one, the indication's. None when the name denotes no
    /// signal, as for an alias of a constant, whose value is checked as an
    /// expression.
    pub(crate) fn alias_view(&mut self, subtype: Option<ExprId>, target: ExprId) -> R<Option<Sub>> {
        let Some(object) = self.actual_sub(target)? else {
            return Ok(None);
        };
        let Some(s) = subtype else {
            return Ok(Some(object));
        };
        let view = self.indication(s)?;
        if self.env.is_some() {
            self.elaborated_alias(s, &view, target);
        }
        Ok(Some(match view {
            Sub::Scalar(_) => view,
            _ => fill(self.db, &view, &object),
        }))
    }

    /// The elaborated declaration `d` of the evaluator's arena.
    pub(crate) fn decl(&mut self, d: DeclId) -> DeclVal {
        self.own_decl(d)
    }

    /// What elaboration bound the external name `e` of the arena being
    /// evaluated to, if anything; the name is noted as met, so that
    /// elaboration can bind it (LRM 8.7).
    pub(super) fn external_bind(&mut self, e: ExprId) -> Option<ExtBind> {
        let arena = self.cx.arena;
        let (env, key) = match &self.lent {
            None => {
                let met = (arena, e, self.place);
                if self.externals.last() != Some(&met) {
                    self.externals.push(met);
                }
                (self.env.as_ref()?, ExtKey::here(arena, e))
            }
            Some(l) => {
                let key = ExtKey {
                    arena,
                    expr: e,
                    up: l.up,
                    within: self.inst.get(self.inst.cur).map(|s| s.site.clone()),
                };
                let met = HomeName {
                    home: l.home.clone(),
                    key: key.clone(),
                    place: self.place,
                };
                if self.home_names.last() != Some(&met) {
                    self.home_names.push(met);
                }
                (l.env.as_ref()?, key)
            }
        };
        let mut b = env.external(&key).cloned()?;
        // An object elaborated already in this instance or below it is
        // read as elaboration left it; a read before it has no value.
        if !b.late
            && let Some(l) = &b.local
            && let Some(objects) = env.local_objects()
            && let Some(w) = objects.object(self.db, l)
        {
            b.what = w;
        }
        Some(b)
    }

    /// The subtype the object alias `key` views its object with, if it is
    /// bound in the environment.
    pub(crate) fn env_alias(&self, key: &DeclKey) -> Option<Sub> {
        self.env.as_ref()?.alias(key).cloned()
    }

    /// The database, and the arena being evaluated.
    pub(crate) fn db(&self) -> &'a dyn Db {
        self.db
    }

    pub(crate) fn project(&self) -> Project {
        self.project
    }

    pub(crate) fn arena(&self) -> Arena {
        self.cx.arena
    }

    /// The reads of watched aliases met since the last call: the alias,
    /// the arena and name that read it, and the place.
    pub(crate) fn take_alias_reads(&mut self) -> Vec<(DeclKey, Arena, ExprId, u32)> {
        std::mem::take(&mut self.alias_reads)
    }

    /// Whether elaboration watches the reads of any alias.
    pub(crate) fn watching(&self) -> bool {
        self.watch.as_ref().is_some_and(|w| !w.borrow().is_empty())
    }

    /// Watch the reads of alias `key` of an external name.
    pub(crate) fn watch_alias(&mut self, key: DeclKey) {
        if let Some(w) = &self.watch {
            w.borrow_mut().insert(key);
        }
    }

    /// The external names met since the last call, by arena, each once
    /// per place, in the order they were first met.
    pub(crate) fn take_externals(&mut self) -> Vec<(Arena, ExprId, u32)> {
        let mut v = std::mem::take(&mut self.externals);
        let mut seen = crate::base::FastSet::default();
        v.retain(|x| seen.insert(*x));
        v
    }

    /// The external names met since the last call in the homes that calls
    /// ran in, as [`Self::take_externals`] gives the others.
    pub(crate) fn take_home_names(&mut self) -> Vec<HomeName> {
        let mut v = std::mem::take(&mut self.home_names);
        let mut seen = crate::base::FastSet::default();
        v.retain(|x| seen.insert(x.clone()));
        v
    }

    /// The subtype an external name with the subtype indication `subtype`
    /// views an object of subtype `object` with (LRM 8.7): a scalar one as
    /// the indication's, a composite one with the indication's index ranges
    /// where it defines them and the object's elsewhere.
    pub(crate) fn external_view(&mut self, subtype: ExprId, object: &Sub) -> R<Sub> {
        let view = self.indication(subtype)?;
        Ok(match view {
            Sub::Scalar(_) => view,
            _ => fill(self.db, &view, object),
        })
    }

    /// The value of the external constant name `e` with subtype
    /// indication `subtype`, viewed with that subtype (LRM 8.7).
    pub(super) fn external_value(&mut self, e: ExprId, subtype: ExprId) -> R<Value> {
        // An external name is never locally static (LRM 9.4.2).
        self.global = true;
        match self.external_bind(e).map(|b| b.what) {
            Some(ExtWhat::Constant(c)) => {
                let view = self.external_view(subtype, &c.sub)?;
                self.convert_to(e, c.value, &view).map(|(v, _)| v)
            }
            Some(ExtWhat::Decl(k)) => match self.decl_val_at(&k, e) {
                DeclVal::Constant(Ok(c)) => {
                    let view = self.external_view(subtype, &c.sub)?;
                    self.convert_to(e, c.value, &view).map(|(v, _)| v)
                }
                DeclVal::Constant(Err(s)) => Err(s),
                _ => Err(Stop::NotStatic(Why::Object)),
            },
            Some(ExtWhat::Object { .. }) => Err(Stop::NotStatic(Why::Object)),
            Some(ExtWhat::None(s)) => Err(s),
            // Outside elaboration an external name denotes an object no
            // static evaluation knows; during elaboration, one the walk has
            // not bound yet.
            None if self.env.is_none() => Err(Stop::NotStatic(Why::Object)),
            None => Err(Stop::NotStatic(Why::External)),
        }
    }

    /// What elaboration bound the external name `e` to, if anything, with the
    /// subtype that the name views the object with (LRM 8.7).
    pub(crate) fn external_object(&mut self, e: ExprId) -> Option<(ExtBind, R<Sub>)> {
        let Expr::External { subtype, .. } = self.expr(e) else {
            return None;
        };
        let b = self.external_bind(e)?;
        let own = match &b.what {
            ExtWhat::Constant(c) => Ok(c.sub.clone()),
            ExtWhat::Object { sub, .. } => Ok(sub.clone()),
            ExtWhat::Decl(k) => match self.decl_val_at(k, e) {
                DeclVal::Constant(c) => c.map(|c| c.sub),
                DeclVal::Object(s) => s,
                _ => Err(Stop::NotStatic(Why::External)),
            },
            ExtWhat::None(stop) => Err(*stop),
        };
        let view = own.and_then(|own| self.external_view(subtype, &own));
        Some((b, view))
    }

    /// The issues found since the last call.
    pub(crate) fn take_issues(&mut self) -> Vec<Issue> {
        std::mem::take(&mut self.issues)
    }

    /// The value a host gives a generic of subtype `sub` as text: a
    /// scalar as `'VALUE` reads it (LRM 16.2.2), a one-dimensional array of
    /// a character type as the characters of the text. None when the text
    /// is no value of the type.
    pub(crate) fn host_value(&mut self, text: &str, sub: &Sub) -> R<Option<Value>> {
        match sub {
            Sub::Scalar(s) => {
                let v = self.parse_value(text, &s.ty)?;
                // The host form of a physical value may omit the space
                // between the number and the unit, as in `10ns`.
                let t = text.trim();
                match t.find(|c: char| c.is_ascii_alphabetic()) {
                    Some(i)
                        if v.is_none()
                            && i > 0
                            && t[..i].ends_with(|c: char| c.is_ascii_digit()) =>
                    {
                        self.parse_value(&format!("{} {}", &t[..i], &t[i..]), &s.ty)
                    }
                    _ => Ok(v),
                }
            }
            Sub::Array(a) if a.index.len() == 1 => {
                let Sub::Scalar(el) = &a.element else {
                    return Err(Stop::NotStatic(Why::Unsupported));
                };
                let info = self.info(&el.ty)?;
                let mut items = Vec::with_capacity(text.len());
                for c in text.chars() {
                    let lit = crate::base::Name::character(&format!("'{c}'"));
                    match info.position(&lit) {
                        Some(p) => items.push(Value::Int(i64::from(p))),
                        None => return Ok(None),
                    }
                }
                // The bounds a string literal of these characters has:
                // from the left bound of the index subtype, in its
                // direction (LRM 9.3.2, 9.3.3.3).
                let index = &a.index[0];
                let left = match index.range.left {
                    super::Num::I(i) => i,
                    super::Num::R(_) => return Err(Stop::NotStatic(Why::Unsupported)),
                };
                let base = self.info(&index.ty)?.base;
                let Ok(b) = super::ops::positional(left, index.range.dir, items.len(), base) else {
                    return Ok(None);
                };
                self.spend(items.len() as u64);
                let dims = vec![b];
                Ok(Some(super::ops::array(super::value::ArrayVal {
                    dims,
                    data: super::value::ArrayData::pack(a.element.packing(), items),
                })))
            }
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    /// The subtype of the object a port actual names (LRM 5.3.2.2 e): a
    /// signal or port, an element or a slice of one. An expression has the
    /// subtype of its value, given by [`Ev::convert_to`] instead.
    pub(crate) fn actual_sub(&mut self, e: ExprId) -> R<Option<Sub>> {
        self.object_sub(e, false)
    }

    /// The subtype of the object a name `e` denotes: a constant, a signal,
    /// a variable or an alias, an element or a slice of one, with or
    /// without parentheses; by LRM 6.4.1 each subelement and each slice of
    /// an object is an object too. Any other expression has none here.
    pub(crate) fn name_sub(&mut self, e: ExprId) -> R<Option<Sub>> {
        self.object_sub(e, true)
    }

    /// [`Ev::actual_sub`], or [`Ev::name_sub`] with `constants`.
    pub(super) fn object_sub(&mut self, e: ExprId, constants: bool) -> R<Option<Sub>> {
        if self.open.is_some() {
            return self.opened_object_sub(e, constants);
        }
        let (root, links) = self.parts(e);
        let mut sub = self.part_sub_of(root, constants, None)?;
        for x in links {
            sub = self.part_sub_of(x, constants, sub)?;
        }
        Ok(sub)
    }

    /// The subtype of the object the name `e` denotes, given the subtype
    /// `whole` of the object its prefix denotes.
    pub(crate) fn part_sub_of(
        &mut self,
        e: ExprId,
        constants: bool,
        whole: Option<Sub>,
    ) -> R<Option<Sub>> {
        let via = match self.fact(e) {
            Some(t) => t.via.clone(),
            None => return Err(self.untyped(e)),
        };
        match (self.expr(e), via) {
            // The object an external name denotes, viewed with the name's
            // subtype (LRM 8.7).
            (Expr::External { subtype, .. }, _) => match self.external_bind(e).map(|b| b.what) {
                Some(ExtWhat::Object { sub, .. }) => self.external_view(subtype, &sub).map(Some),
                Some(ExtWhat::Constant(c)) if constants => {
                    self.external_view(subtype, &c.sub).map(Some)
                }
                Some(ExtWhat::Constant(_)) => Ok(None),
                Some(ExtWhat::Decl(k)) => match self.decl_val_at(&k, e) {
                    DeclVal::Constant(Ok(c)) if constants => {
                        self.external_view(subtype, &c.sub).map(Some)
                    }
                    DeclVal::Constant(Err(s)) if constants => Err(s),
                    _ => Ok(None),
                },
                Some(ExtWhat::None(s)) => Err(s),
                None if self.env.is_none() => Ok(None),
                None => Err(Stop::NotStatic(Why::External)),
            },
            (Expr::Name(_) | Expr::Selected { .. }, Via::Value) => {
                let Some(k) = self.decl_of(e) else {
                    return Ok(None);
                };
                self.note_alias(&k, e);
                if let Some(s) = self.env.as_ref().and_then(|env| env.alias(&k)) {
                    return Ok(Some(s.clone()));
                }
                // A constant is an expression, whose value is checked.
                match self.decl_val_at(&k, e) {
                    DeclVal::Object(s) => s.map(Some),
                    DeclVal::Constant(c) if constants => c.map(|c| Some(c.sub)),
                    DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
                    _ => Ok(self.opened_alias(&k)),
                }
            }
            (Expr::Selected { .. }, Via::Element(name)) => match whole {
                Some(Sub::Record(r)) => Ok(r.field(&name).map(|i| r.fields[i].1.clone())),
                _ => Ok(None),
            },
            // Each index value must belong to the prefix's index range
            // (LRM 8.4).
            (Expr::Apply { prefix, args }, Via::Index) => match whole {
                Some(Sub::Array(a)) if args.len() == a.index.len() => {
                    if let Some(dims) = &a.bounds {
                        for (i, (arg, b)) in args.iter().zip(dims.clone()).enumerate() {
                            let crate::hir::Actual::Expr(x) = arg.actual else {
                                continue;
                            };
                            let v = match self.expr_in(x, None) {
                                Ok(v) => v.int(),
                                Err(Stop::Failed) => return Err(Stop::Failed),
                                Err(_) => None,
                            };
                            if let Some(v) = v
                                && !b.contains(v)
                            {
                                return self.index_fault(prefix, x, i, v, b);
                            }
                        }
                    }
                    Ok(Some(a.element.clone()))
                }
                _ => Ok(None),
            },
            // A slice has the bounds of its discrete range, which must
            // have the prefix's direction and, unless null, lie in its
            // index range (LRM 8.5).
            (Expr::Apply { args, .. }, Via::Slice) => {
                let Some(Sub::Array(a)) = whole else {
                    return Ok(None);
                };
                let [arg] = args.as_slice() else {
                    return Ok(None);
                };
                let crate::hir::Actual::Expr(r) = arg.actual else {
                    return Ok(None);
                };
                let (range, _) = self.range(r)?;
                let Some(s) = range.bounds() else {
                    return Ok(None);
                };
                if let Some([b]) = a.bounds.as_deref() {
                    self.slice_in(r, *b, s)?;
                }
                Ok(Some(Sub::constrained(&a, vec![s])))
            }
            _ => Ok(None),
        }
    }

    /// Whether typing typed `e`; an actual it deferred has no value here.
    pub(crate) fn is_typed(&self, e: ExprId) -> bool {
        self.fact(e).is_some()
    }
}

/// The value of one choice of a case generate statement: a value, or a
/// discrete range standing for each of its values (LRM 11.8).
#[derive(Debug, Clone)]
pub(crate) enum GenChoice {
    Value(Value),
    Range(super::subtype::Range),
}

impl Ev<'_> {
    /// Forget the elaborated values of `decls`, the declarations of a block
    /// that a generate statement represents, so that each is evaluated again
    /// in the environment of the next block it represents (LRM 14.5.3). They
    /// are evaluated here, not deferred as static evaluation defers them.
    pub(crate) fn forget(&mut self, decls: &[DeclId]) {
        if let Own::Lazy(slots) = &mut self.own {
            for d in decls {
                if let Some(s) = slots.get_mut(d.0 as usize) {
                    *s = Slot::Todo;
                }
            }
        }
        for d in decls {
            if let Some(c) = self.conditional.get_mut(d.0 as usize) {
                *c = None;
            }
        }
    }

    /// Replace the environment: that of the block being elaborated.
    pub(crate) fn set_env(&mut self, env: Rc<Env>) {
        self.replace_env(Some(env));
    }

    /// The environment of the instance being elaborated.
    pub(crate) fn env_rc(&self) -> Option<Rc<Env>> {
        self.env.clone()
    }

    /// A discrete range as a scalar subtype of the type of its bounds, as a
    /// generate parameter specification gives it (LRM 11.8, 14.5.3).
    pub(crate) fn discrete_range(&mut self, e: ExprId) -> R<super::subtype::Scalar> {
        self.discrete(e)
    }

    /// The value of a choice of a case generate alternative.
    pub(crate) fn generate_choice(&mut self, x: ExprId) -> R<GenChoice> {
        Ok(match self.choice(x)? {
            super::aggregate::ChoiceVal::Value(v) => GenChoice::Value(v),
            super::aggregate::ChoiceVal::Range(r) => GenChoice::Range(r),
        })
    }

    /// The scalar subtype of type `ty` that is its whole base range, with
    /// the class of its values (LRM 5.2.1).
    pub(crate) fn base_scalar(&mut self, ty: &crate::ty::Ty) -> R<super::subtype::Scalar> {
        let info = self.info(ty)?;
        let kind = info.kind.ok_or(Stop::NotStatic(Why::Typing))?;
        Ok(super::subtype::Scalar {
            name: None,
            ty: ty.clone(),
            kind,
            range: super::subtype::Range::ints(info.base.0, super::value::Dir::To, info.base.1),
        })
    }

    /// The first subtype of type `ty`: its range for a scalar type.
    pub(crate) fn first_subtype(&mut self, ty: &crate::ty::Ty) -> R<Sub> {
        self.info(ty)?
            .first
            .clone()
            .ok_or(Stop::NotStatic(Why::Typing))
    }

    /// The type typing gave expression `e`.
    pub(crate) fn type_of(&self, e: ExprId) -> Option<crate::ty::Ty> {
        self.fact(e).map(|t| t.ty.clone())
    }

    /// The expression `e` of the evaluator's arena.
    pub(crate) fn expr_of(&self, e: ExprId) -> Expr {
        self.expr(e)
    }

    /// The value of declaration `k` in the environment.
    pub(crate) fn decl_value(&mut self, k: &DeclKey) -> DeclVal {
        self.decl_val(k)
    }

    /// The declaration name `e` of the evaluator's arena denotes, if any.
    pub(crate) fn denotes(&self, e: ExprId) -> Option<DeclKey> {
        self.decl_of(e)
    }
}

impl Ev<'_> {
    /// How typing took expression `e`: as a value, a call, a conversion.
    pub(crate) fn fact_via(&self, e: ExprId) -> Option<Via> {
        self.fact(e).map(|t| t.via.clone())
    }

    /// [`Ev::type_of`] as the instance the body is of has the type.
    pub(crate) fn seen_type(&self, e: ExprId) -> Option<crate::ty::Ty> {
        let mut t = self.type_of(e)?;
        if let Some(s) = &self.seen {
            s.ty(&mut t);
        }
        Some(t)
    }

    /// [`Ev::denotes`] as the instance the body is of has the declaration.
    pub(crate) fn seen_decl(&self, e: ExprId) -> Option<DeclKey> {
        let mut k = self.denotes(e)?;
        if let Some(s) = &self.seen {
            s.key(&mut k);
        }
        Some(k)
    }

    /// [`Ev::fact_via`] as the instance the body is of has the subprogram.
    pub(crate) fn seen_via(&self, e: ExprId) -> Option<Via> {
        let mut v = self.fact_via(e)?;
        if let (Some(s), Via::Overload(o)) = (&self.seen, &mut v) {
            s.operation(o)?;
        }
        Some(v)
    }

    /// The declarations of the evaluator's own arena with what they are
    /// here, but those without a value.
    pub(crate) fn declared(&mut self) -> Vec<(DeclKey, DeclVal)> {
        let mut out = Vec::new();
        // The declarations of a generic package are elaborated with each of
        // its instances alone (LRM 14.4.2.9).
        let nested = InNested::of(self.db, self.project, self.root_arena());
        for i in (0..self.decl_count()).filter(|&i| !nested.has(i)) {
            let Some(k) = self.root_cx.table_key(DeclId(i as u32)) else {
                continue;
            };
            let v = self.decl_val(&k);
            if !matches!(v, DeclVal::None | DeclVal::Deferred(_)) {
                out.push((k, v));
            }
        }
        self.take_issues();
        out
    }

    /// Evaluate every declaration of the arena anew, as those of a
    /// subprogram body are for each call (LRM 14.6).
    pub(crate) fn forget_all(&mut self) {
        let all: Vec<DeclId> = (0..self.decl_count()).map(|i| DeclId(i as u32)).collect();
        self.forget(&all);
    }
}

/// The values of the declarations of library packages that elaboration
/// computed, by declaration.
pub(crate) type LibMap = std::sync::Arc<LibElaborated>;

/// The values elaboration gave declarations of library packages, and the
/// library package instances elaborated with them.
#[derive(Debug, Default)]
pub(crate) struct LibElaborated {
    decls: FastMap<DeclKey, DeclVal>,
    pub(crate) instances: super::instances::LibraryInstances,
    /// Another with the same values, as comparing the two found, so that
    /// the headers of a walk after an edit are compared with those before it
    /// at the cost of one comparison of the values.
    same: std::sync::OnceLock<std::sync::Weak<LibElaborated>>,
}

impl LibElaborated {
    fn get(&self, key: &DeclKey) -> Option<&DeclVal> {
        self.decls.get(key)
    }

    fn same(&self, other: &LibMap) -> bool {
        let other = std::sync::Arc::as_ptr(other);
        self.same.get().is_some_and(|m| m.as_ptr() == other)
    }
}

/// The values elaboration gave the declarations of library packages, as
/// every header of one walk shares them: hashed once, and equal at the
/// cost of a pointer comparison for the headers of one walk, so that
/// giving them to every instance costs nothing per value.
#[derive(Debug, Clone, Default)]
pub(crate) struct LibValues {
    list: std::sync::Arc<[(DeclKey, DeclVal)]>,
    pub(crate) map: LibMap,
    hash: u64,
}

impl LibValues {
    /// The values `list`, with the library package instances elaborated
    /// with them; `last`, when it has the same values.
    pub(crate) fn new(
        db: &dyn Db,
        project: Project,
        list: Vec<(DeclKey, DeclVal)>,
        last: &Self,
    ) -> Self {
        use std::hash::{Hash, Hasher};
        if list.is_empty() || *last.list == *list {
            return if list.is_empty() {
                Self::default()
            } else {
                last.clone()
            };
        }
        let mut h = std::hash::DefaultHasher::new();
        list.hash(&mut h);
        let decls: FastMap<DeclKey, DeclVal> = list.iter().cloned().collect();
        let values = std::sync::Arc::new(LibElaborated {
            decls: decls.clone(),
            ..LibElaborated::default()
        });
        let instances = super::instances::library_instances(db, project, Some(values));
        Self {
            hash: {
                instances.hash_packages(&mut h);
                h.finish()
            },
            map: std::sync::Arc::new(LibElaborated {
                decls,
                instances,
                ..LibElaborated::default()
            }),
            list: list.into(),
        }
    }

    /// The failures of elaborating the library package instances of the
    /// project, which static evaluation, that leaves their deferred
    /// constants without a value, does not find (LRM 4.8, 14.4.2.9).
    pub(crate) fn instance_issues(
        &self,
        db: &dyn Db,
        project: Project,
    ) -> Vec<(Arena, super::Issue)> {
        if self.is_empty() {
            super::instances::library_instances_query(db, project)
                .issues
                .clone()
        } else {
            self.map.instances.issues.clone()
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

impl PartialEq for LibValues {
    fn eq(&self, other: &Self) -> bool {
        // The map holds the values of `list` and, computed from them and
        // from the text, those of the library package instances, which an
        // edit of an instance changes while `list` stays.
        let (a, b) = (&self.map, &other.map);
        if std::sync::Arc::ptr_eq(a, b) || a.same(b) || b.same(a) {
            return true;
        }
        let equal = self.hash == other.hash
            && self.list == other.list
            && a.instances.packages == b.instances.packages;
        if equal {
            let _ = a.same.set(std::sync::Arc::downgrade(b));
        }
        equal
    }
}

impl Eq for LibValues {}

impl std::hash::Hash for LibValues {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}
