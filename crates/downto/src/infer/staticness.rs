//! Static expressions (LRM 1076-2008 9.4): which expressions, ranges and
//! subtypes are locally static, globally static or not static, by the
//! rules of the language and independently of whether evaluation can
//! compute a value.
//!
//! Classification is demand-driven. [`Stat`] classifies the expressions of
//! one arena as a rule asks for them, and reads a declaration of another
//! arena through [`stat_decl_query`], keyed by the declaration, so an edit
//! of a package that leaves the class of a constant unchanged retypes none
//! of its users. Where typing deferred an expression, or a rule depends on
//! something this stage does not follow (an instance's actuals, a
//! user-defined attribute's specification, an external name), the class
//! is [`Static::Unknown`], which no rule ever reports.
//!
//! Static evaluation keeps its own rule for counting a value as globally
//! static and does not read this classification; a test checks that the
//! two agree on every constant evaluation computes.
use super::engine::Src;
use super::model::{Fact, Inferred, Via};
use super::stmt::{Tree, arena_tree, kind_of};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, BodyId, BodyKey, Constraint, DeclData, DeclId, DeclKind, Expr, ExprId, Index, ListKind,
    Literal, ObjectClass, Purity, TypeDef as HirTypeDef,
};
use crate::index::FileAstId;
use crate::resolve::{Arena, DeclKey, Def, Defer, Res};
use crate::ty::{self, Class, DeclTy, Lang, Overload, Ty};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::Arc;

#[cfg(test)]
pub(crate) mod agree;
mod call;
mod instance;
pub(crate) use call::Statics;
pub use call::{attribute_value_query, specified_query};
pub(crate) use instance::instance_static_query;

/// The static class of an expression, range or subtype. The order is that
/// of combination: an expression is as static as its least static part,
/// and a part that is not static makes it not static even where another
/// part is unknown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Static {
    /// Not static (LRM 9.4).
    None,
    /// Not decided here: typing deferred it, or a rule depends on what
    /// this stage does not follow. Never the reason for a diagnostic.
    #[default]
    Unknown,
    /// Globally but not locally static (LRM 9.4.3).
    Global,
    /// Locally static (LRM 9.4.2).
    Local,
}

impl Static {
    pub fn word(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Unknown => "unknown",
            Self::Global => "global",
            Self::Local => "local",
        }
    }

    /// The class `required` names in a message.
    pub(super) fn required(self) -> &'static str {
        match self {
            Self::Local => "locally static",
            _ => "static",
        }
    }
}

/// How far a subtype is from fully constrained (LRM 5.1). A subtype that
/// is not fully constrained is neither a locally nor a globally static
/// subtype (LRM 9.4.2, 9.4.3); an object of one takes its constraints from
/// elsewhere.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Open {
    #[default]
    Closed,
    /// An array type whose index ranges are not given.
    Index,
    /// A composite type with an element that is not fully constrained.
    Deep,
    /// An array type whose index ranges are not given and whose element
    /// is not fully constrained.
    Both,
}

/// The static class of a declaration.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct DeclStatic {
    /// Of its name as a primary: a constant, generic, alias, literal or
    /// unit, or of a call of the function it declares.
    pub value: Static,
    /// Of its subtype: for an object the subtype it has, its constraints
    /// taken from its initial value where its declared subtype leaves them
    /// open; for a type or subtype declaration the subtype it declares.
    pub subtype: Static,
    /// Whether the subtype a type or subtype declaration declares is fully
    /// constrained.
    pub open: Open,
    /// As the prefix of a predefined attribute: `Local` for a locally
    /// static subtype or an object of one (LRM 9.4.2 f, g), `Global` for
    /// another prefix appropriate for a globally static attribute (LRM
    /// 9.4.3), `Unknown` otherwise.
    pub prefix: Static,
    /// Whether it is on a cycle through an incomplete type (LRM 5.4.2), or
    /// is defined through a declaration that is: its class is unknown, and
    /// so is its class as a prefix, so that the cycle, reported once by
    /// typing, reports nothing more.
    pub cyclic: bool,
    /// The element subtypes of the array subtype it declares or has, which
    /// `'ELEMENT` denotes (LRM 16.2.3).
    pub elements: Elements,
}

/// The element subtypes of an array subtype, outermost first, each with
/// its class and how far it is from fully constrained, as many levels deep
/// as the array types nest. A level past the last, or of a subtype that is
/// no array, is unknown. The levels are shared: an array type's levels are
/// those of its element subtype behind one more, and the levels an object
/// or alias closes are those of its declared subtype with a [`Fill`] that
/// closes the open ones as they are read, so neither copies the list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Elements {
    list: Option<Arc<Level>>,
    fill: Fill,
}

/// How the open levels of [`Elements`] are closed: not at all, for a
/// subtype; to at most a class, for an object whose initial value or actual
/// constrains them; or by the levels of the object an alias denotes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
enum Fill {
    #[default]
    Open,
    Floor(Static),
    Object(Arc<Elements>),
}

thread_local! {
    /// How many levels of [`Elements`] were built, and how many levels of
    /// an aliased object were read, since the work was last noted, for
    /// the scaling tests.
    static LEVELS_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// One level of [`Elements`].
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Level {
    first: (Static, Open),
    rest: Elements,
    /// Whether this level or a deeper one is open.
    open: bool,
}

impl Elements {
    /// The element subtype, outermost.
    fn first(&self) -> (Static, Open) {
        let (class, open) = match &self.list {
            Some(l) => l.first,
            None => return (Static::Unknown, Open::Closed),
        };
        if open == Open::Closed {
            return (class, open);
        }
        match &self.fill {
            Fill::Open => (class, open),
            Fill::Floor(s) => (class.min(*s), Open::Closed),
            Fill::Object(o) => {
                LEVELS_BUILT.with(|n| n.set(n.get() + 1));
                (class.min(o.first().0), Open::Closed)
            }
        }
    }

    /// The element subtypes of the element subtype.
    fn inner(&self) -> Elements {
        let Some(l) = &self.list else {
            return Elements::default();
        };
        let rest = l.rest.clone();
        if !rest.open() {
            return rest;
        }
        let fill = match &self.fill {
            Fill::Open => Fill::Open,
            Fill::Floor(s) => Fill::Floor(*s),
            Fill::Object(o) => Fill::Object(Arc::new(o.inner())),
        };
        Elements { fill, ..rest }
    }

    /// Whether a level is open.
    fn open(&self) -> bool {
        self.fill == Fill::Open && self.list.as_ref().is_some_and(|l| l.open)
    }

    /// The element subtypes of an array whose element subtype is `first`,
    /// with the element subtypes `rest`.
    fn of(first: (Static, Open), rest: Elements) -> Elements {
        if first == (Static::Unknown, Open::Closed) && rest.list.is_none() {
            return Elements::default();
        }
        LEVELS_BUILT.with(|n| n.set(n.get() + 1));
        let open = first.1 != Open::Closed || rest.open();
        Elements {
            list: Some(Arc::new(Level { first, rest, open })),
            fill: Fill::Open,
        }
    }

    /// The element subtypes of an object whose declared subtype has these:
    /// an object has fully constrained element subtypes, each level that
    /// its declaration leaves open taking its constraints from `other`, as
    /// the initial value or actual gives them (LRM 5.3.2.2, 16.2.3).
    fn of_object(&self, other: Static) -> Elements {
        self.closed_by(Fill::Floor(other))
    }

    /// The element subtypes of an alias whose subtype indication gives
    /// these, of an object whose element subtypes are `object`: each level
    /// the indication leaves open takes its index ranges from the object
    /// (LRM 6.6.2), and is as static as both.
    /// An alias seen with the subtype of its object, as each alias of a
    /// chain written with the same type mark is, has the object's levels
    /// themselves, so that a chain of aliases does not nest.
    fn of_alias(&self, object: &Elements) -> Elements {
        let same = match (&self.list, &object.list) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        if same && !object.open() {
            return object.clone();
        }
        if !self.open() {
            return self.clone();
        }
        // An object that is itself an alias closed by another object is
        // read into levels of its own first, so that the levels of an alias
        // never close through more than one object.
        let object = match object.fill {
            Fill::Object(_) => object.flat(),
            _ => object.clone(),
        };
        self.closed_by(Fill::Object(Arc::new(object)))
    }

    /// These levels as read, built anew without a fill.
    fn flat(&self) -> Elements {
        let mut firsts = Vec::new();
        let mut at = self.clone();
        while at.list.is_some() {
            firsts.push(at.first());
            at = at.inner();
        }
        firsts
            .into_iter()
            .rev()
            .fold(Elements::default(), |rest, first| Elements::of(first, rest))
    }

    /// These levels with the open ones closed by `fill`, sharing the list.
    fn closed_by(&self, fill: Fill) -> Elements {
        if !self.open() {
            return self.clone();
        }
        Elements {
            list: self.list.clone(),
            fill,
        }
    }
}

/// The subtype a subtype indication, type mark or attribute denotes, as
/// far as classification follows it: its class, how far it is from fully
/// constrained, its element subtypes and, where typing tells, its base
/// type.
#[derive(Debug, Clone, Default)]
struct Shape {
    class: Static,
    open: Open,
    elements: Elements,
    base: Option<Ty>,
}

impl Shape {
    fn of(class: Static, open: Open) -> Self {
        Shape {
            class,
            open,
            ..Shape::default()
        }
    }

    /// The class of an attribute prefix that denotes this subtype: a
    /// locally static subtype (LRM 9.4.2 f, g), or another one, which is
    /// appropriate for a globally static attribute (LRM 9.4.3).
    fn prefix(&self) -> Static {
        match (self.class, self.open) {
            (Static::Unknown, _) => Static::Unknown,
            (Static::Local, Open::Closed) => Static::Local,
            _ => Static::Global,
        }
    }
}

impl DeclStatic {
    /// The class of a declaration whose classification needs itself, as
    /// the queries of types that name each other by way of an incomplete
    /// type (LRM 5.4.2) do.
    fn cycle() -> Self {
        DeclStatic {
            cyclic: true,
            prefix: Static::Unknown,
            ..DeclStatic::default()
        }
    }

    /// The subtype a type or subtype declaration declares, or an object
    /// has, as a [`Shape`].
    fn shape(&self) -> Shape {
        Shape {
            class: self.subtype,
            open: self.open,
            elements: self.elements.clone(),
            base: None,
        }
    }
}

/// The static classes of every expression and declaration of an arena,
/// for `downto static` and the tests.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ArenaStatic {
    pub exprs: Vec<Static>,
    pub decls: Vec<DeclStatic>,
}

/// The static classes of the expressions and ranges of one arena, computed
/// on demand, for the longest static prefixes of names (LRM 8.1) that
/// elaboration takes drivers and sensitivity sets from.
pub(crate) struct Classes<'a>(Stat<'a>);

impl<'a> Classes<'a> {
    pub(crate) fn new(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        Self(Stat::lazy(db, project, arena))
    }

    /// The class of expression `e`.
    pub(crate) fn expr(&mut self, e: ExprId) -> Static {
        self.0.expr(e)
    }

    /// The class of a discrete range `e`, of either form or a subtype.
    pub(crate) fn range(&mut self, e: ExprId) -> Static {
        self.0.range(e)
    }

    /// The class of the subtype of the object that name `e` denotes.
    pub(crate) fn object(&mut self, e: ExprId) -> Static {
        self.0.object_shape(e).0
    }

    /// The class of the subtype that type mark `e` denotes.
    pub(crate) fn mark(&mut self, e: ExprId) -> Static {
        self.0.mark(e)
    }

    /// The class of the subtype that the type or subtype declaration `k`
    /// declares.
    pub(crate) fn declared(&mut self, k: &DeclKey) -> Static {
        let s = self.0.decl(k);
        match s.open {
            Open::Closed => s.subtype,
            _ => Static::None,
        }
    }
}

/// Classify every expression and declaration of an arena.
pub fn arena_static(db: &dyn Db, project: Project, arena: Arena) -> ArenaStatic {
    let mut s = Stat::lazy(db, project, arena);
    let exprs = (0..s.src.len()).map(|i| s.expr(ExprId(i as u32))).collect();
    let decls = (0..s.tree.decls.len())
        .map(|i| s.own(DeclId(i as u32)))
        .collect();
    ArenaStatic { exprs, decls }
}

/// The class of one declaration of any arena. Its users depend on this
/// value alone, not on the rest of its arena.
#[salsa::tracked(returns(clone), cycle_result = stat_decl_cycle)]
pub fn stat_decl_query(db: &dyn Db, project: Project, key: DeclKey) -> DeclStatic {
    db.note_execution("stat_decl");
    classify_decl(db, project, key, Reading::Default)
}

/// [`stat_decl_query`] under the literal reading of LRM 9.4.2 i, j and
/// 9.4.3 n, o, where a qualified expression or a conversion with a type
/// mark that is not fully constrained is not static. Only strict mode asks for
/// it (decision 0033).
#[salsa::tracked(returns(clone), cycle_result = stat_decl_lit_cycle)]
pub fn stat_decl_lit_query(db: &dyn Db, project: Project, key: DeclKey) -> DeclStatic {
    db.note_execution("stat_decl_lit");
    classify_decl(db, project, key, Reading::Marks)
}

/// [`stat_decl_query`] under the literal reading of LRM 9.4.3, where an
/// external constant name is no globally static primary, nor an alias of
/// one (items e and f). Only strict mode asks for it (DT0912).
#[salsa::tracked(returns(clone), cycle_result = stat_decl_lit_cycle)]
pub fn stat_decl_ext_query(db: &dyn Db, project: Project, key: DeclKey) -> DeclStatic {
    db.note_execution("stat_decl_ext");
    classify_decl(db, project, key, Reading::External)
}

/// [`stat_decl_query`] under the literal reading of LRM 9.4.2 and 9.4.3
/// for composite subtypes, where an array or record constraint imposed on
/// a type mark whose subtype is not unconstrained forms no static subtype.
/// Only strict mode asks for it (DT0913).
#[salsa::tracked(returns(clone), cycle_result = stat_decl_lit_cycle)]
pub fn stat_decl_step_query(db: &dyn Db, project: Project, key: DeclKey) -> DeclStatic {
    db.note_execution("stat_decl_step");
    classify_decl(db, project, key, Reading::SecondStep)
}

/// [`stat_decl_query`] where the value of a user-defined attribute and the
/// actual of a generic in the header that maps it are followed
/// ([`Reading::Followed`]).
#[salsa::tracked(returns(clone), cycle_result = stat_decl_lit_cycle)]
pub fn stat_decl_followed_query(db: &dyn Db, project: Project, key: DeclKey) -> DeclStatic {
    db.note_execution("stat_decl_followed");
    classify_decl(db, project, key, Reading::Followed)
}

/// [`stat_decl_followed_query`] for what the instances of a generic package or
/// subprogram share ([`Reading::Shared`]).
#[salsa::tracked(returns(clone), cycle_result = stat_decl_lit_cycle)]
pub fn stat_decl_shared_query(db: &dyn Db, project: Project, key: DeclKey) -> DeclStatic {
    db.note_execution("stat_decl_shared");
    classify_decl(db, project, key, Reading::Shared)
}

/// The class of declaration `key` under `reading`.
fn decl_query_of(db: &dyn Db, project: Project, key: DeclKey, reading: Reading) -> DeclStatic {
    match reading {
        Reading::Default => stat_decl_query(db, project, key),
        Reading::Marks => stat_decl_lit_query(db, project, key),
        Reading::External => stat_decl_ext_query(db, project, key),
        Reading::SecondStep => stat_decl_step_query(db, project, key),
        Reading::Followed => stat_decl_followed_query(db, project, key),
        Reading::Shared => stat_decl_shared_query(db, project, key),
    }
}

/// Which reading of LRM 9.4 a classifier follows: downto's own, one of the
/// literal readings that strict mode checks (decision 0033), or its own with
/// what elaboration needs beyond typing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Reading {
    #[default]
    Default,
    /// A qualified expression or a conversion with a type mark that is not
    /// fully constrained is not static (LRM 9.4.2 i, j; 9.4.3 n, o; DT0903).
    Marks,
    /// An external constant name is not static (LRM 9.4.3; DT0912).
    External,
    /// A static array or record subtype is formed only by a constraint
    /// imposed on an unconstrained type (LRM 5.1, 9.4.2, 9.4.3), so one
    /// imposed on a mark whose subtype is already constrained, as `(open)`
    /// over a mark that gives the index ranges or a record constraint over
    /// a record subtype that has one, forms none (DT0913).
    SecondStep,
    /// A user-defined attribute has the class of the expression that gives its
    /// value (LRM 9.4.2 h, 9.4.3 m), a generic of a package or subprogram whose
    /// header maps it that of its actual (LRM 9.4.2 c). It reads the typing of
    /// the arena of the attribute, so only what comes after typing asks.
    Followed,
    /// [`Self::Followed`], with each generic of an uninstantiated package or
    /// subprogram as static as an instance can make it (LRM 9.4.2 c), so that
    /// only a class below `Local` holds in every instance.
    Shared,
}

impl Reading {
    fn slot(self) -> usize {
        match self {
            Self::Default => 0,
            Self::Marks => 1,
            Self::External => 2,
            Self::SecondStep => 3,
            Self::Followed => 4,
            Self::Shared => 5,
        }
    }

    /// Whether what typing leaves open is followed.
    fn follows(self) -> bool {
        matches!(self, Self::Followed | Self::Shared)
    }
}

fn stat_decl_lit_cycle(
    _db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _key: DeclKey,
) -> DeclStatic {
    DeclStatic::cycle()
}

fn classify_decl(db: &dyn Db, project: Project, key: DeclKey, literal: Reading) -> DeclStatic {
    // A declaration seen through an instance is classified in the
    // uninstantiated unit under the classes of the instance's generics.
    let (base, inst) = if key.instance.is_some() {
        match instance::scope(db, project, &key) {
            Ok((base, inst)) => (base, Some(inst)),
            // A declaration of an instance whose generics are not known
            // here, as one of a formal generic package, is on a cycle or
            // defined through one where its uninstantiated declaration is.
            Err(mut class) => {
                let base = key.uninstantiated();
                if !class.cyclic && base.instance.is_none() {
                    let of = decl_query_of(db, project, base, literal);
                    if of.cyclic {
                        class.cyclic = true;
                        class.prefix = Static::Unknown;
                    }
                }
                return class;
            }
        }
    } else {
        (key.clone(), None)
    };
    let (file, ast, body) = super::split(base.arena);
    let Some(d) = crate::resolve::table_query(db, file, ast, body).find(&base) else {
        return DeclStatic::default();
    };
    let out = nested(|| {
        let mut s = Stat::lazy(db, project, base.arena);
        s.query = true;
        s.literal = literal;
        s.inst = inst;
        s.own(d)
    });
    let Some(out) = out else {
        return DeclStatic::default();
    };
    mark_done(db, &key, literal);
    out
}

/// What `f` gives, a classification within others. Those that no preparation
/// ordered are bounded, so that a chain the preparation misses cannot exhaust
/// the stack: None past the bound.
fn nested<T>(f: impl FnOnce() -> T) -> Option<T> {
    let depth = NESTING.with(|n| n.get());
    if depth > MAX_NESTING {
        return None;
    }
    NESTING.with(|n| n.set(depth + 1));
    let out = f();
    NESTING.with(|n| n.set(depth));
    Some(out)
}

/// How many classifications of declarations deep [`stat_decl_query`] may
/// nest.
const MAX_NESTING: u32 = 64;

thread_local! {
    /// The classifications of declarations under way on this thread.
    static NESTING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The declarations [`stat_decl_query`] has classified on this thread,
    /// for one database and revision, whose class the query returns from
    /// its memo.
    /// The other sets hold those of [`stat_decl_lit_query`],
    /// [`stat_decl_ext_query`], [`stat_decl_step_query`],
    /// [`stat_decl_followed_query`] and [`stat_decl_shared_query`].
    static DONE: std::cell::RefCell<Done> =
        std::cell::RefCell::new((0, None, Default::default()));
}

type Done = (u64, Option<salsa::Revision>, [FastSet<DeclKey>; 6]);

/// The tag of the database and revision `DONE` holds entries for. The
/// database is told by its identity, not its address, which a later
/// database may reuse.
fn done_tag(db: &dyn Db) -> (u64, Option<salsa::Revision>) {
    (db.identity(), Some(salsa::plumbing::current_revision(db)))
}

fn mark_done(db: &dyn Db, key: &DeclKey, literal: Reading) {
    let (at, rev) = done_tag(db);
    DONE.with(|d| {
        let mut d = d.borrow_mut();
        if (d.0, d.1) != (at, rev) {
            *d = (at, rev, Default::default());
        }
        d.2[literal.slot()].insert(key.clone());
    });
}

fn is_done(db: &dyn Db, key: &DeclKey, literal: Reading) -> bool {
    let (at, rev) = done_tag(db);
    DONE.with(|d| {
        let d = d.borrow();
        (d.0, d.1) == (at, rev) && d.2[literal.slot()].contains(key)
    })
}

fn stat_decl_cycle(_db: &dyn Db, _id: salsa::Id, _project: Project, _key: DeclKey) -> DeclStatic {
    DeclStatic::cycle()
}

/// The resolution of each name expression of an arena, narrowed by
/// profile, as expression typing reads it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct StatRes(FastMap<ExprId, Res>);

#[salsa::tracked(returns(clone))]
pub fn stat_res_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<StatRes> {
    let arena = super::join(file, unit_ast, key);
    Arc::new(StatRes(super::resolution(db, project, arena)))
}

/// For each declaration of an arena, whether it is on a cycle of the
/// declarations of the arena, as types that name each other by way of an
/// incomplete type (LRM 5.4.2). A name of a type, a subtype, an object
/// or an alias in a subtype indication, a type definition, a record element,
/// an alias target or an initial value links the declarations; the
/// designated type of an access type does not, as it breaks such a cycle.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct StatCycles(Vec<bool>);

#[salsa::tracked(returns(clone))]
pub fn stat_cycles_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<StatCycles> {
    let arena = super::join(file, unit_ast, key);
    let s = Stat::lazy(db, project, arena);
    let n = s.tree.decls.len();
    let links: Vec<Vec<DeclId>> = (0..n).map(|i| s.links(DeclId(i as u32))).collect();
    // Tarjan's strongly connected components, with a stack of its own; a
    // component is emitted after every component it links to.
    let mut index = vec![u32::MAX; n];
    let mut low = vec![0u32; n];
    let mut on = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut out = vec![false; n];
    let mut next = 0u32;
    for root in 0..n {
        if index[root] != u32::MAX {
            continue;
        }
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on[root] = true;
        while let Some(&(v, at)) = work.last() {
            if let Some(w) = links[v].get(at).map(|w| w.0 as usize) {
                if let Some(top) = work.last_mut() {
                    top.1 += 1;
                }
                if index[w] == u32::MAX {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on[w] = true;
                    work.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            work.pop();
            if let Some(&(p, _)) = work.last() {
                low[p] = low[p].min(low[v]);
            }
            if low[v] == index[v] {
                let mut members = Vec::new();
                loop {
                    let w = stack.pop().expect("a member of the component");
                    on[w] = false;
                    members.push(w);
                    if w == v {
                        break;
                    }
                }
                // A declaration cannot name itself, so a cycle has two
                // members at least.
                let cyclic = members.len() > 1;
                for m in members {
                    out[m] = cyclic;
                }
            }
        }
    }
    Arc::new(StatCycles(out))
}

fn stat_source(db: &dyn Db, arena: Arena) -> Src {
    match arena {
        Arena::Unit(u) => Src::Unit(hir::decl_exprs(db, u)),
        Arena::Body(b) => Src::Body(hir::body(db, b)),
    }
}

#[derive(Clone)]
enum Slot {
    Busy,
    Done(DeclStatic),
}

/// The predefined attributes that read a signal's history or drivers:
/// never static (LRM 9.4.2 g, 9.4.3 l).
const SIGNAL_ATTRIBUTES: &[&str] = &[
    "event",
    "active",
    "last_event",
    "last_active",
    "last_value",
    "driving",
    "driving_value",
    "stable",
    "quiet",
    "delayed",
    "transaction",
];

/// The IEEE packages whose operations count as implicitly defined ones for
/// local staticness (LRM 9.4.2 e).
const STATIC_PACKAGES: &[&str] = &[
    "std_logic_1164",
    "numeric_bit",
    "numeric_std",
    "numeric_bit_unsigned",
    "numeric_std_unsigned",
];

/// How deeply the classifier follows operands and prefixes by nested calls
/// before it classifies the rest of a chain deepest first.
const NATIVE_DEPTH: u32 = 64;

/// The classifier of one arena, which reads the typing and the resolution of
/// the arena once it needs them.
pub(super) struct Stat<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    pub(super) src: Src,
    /// Whether the typing of the arena is read for every expression, so that
    /// one typing deferred or rejected has no class.
    typed: bool,
    lazy_facts: OnceCell<Arc<Inferred>>,
    /// The simple names as array aggregate choices that typing resolved,
    /// read with the facts.
    lazy_choices: OnceCell<FastMap<ExprId, DeclKey>>,
    lazy_res: OnceCell<Arc<StatRes>>,
    tree: Tree,
    pub(super) table: Arc<crate::resolve::Table>,
    time: Option<Ty>,
    exprs: FastMap<ExprId, Static>,
    decls: FastMap<DeclId, Slot>,
    /// The subtypes the attributes `'BASE`, `'SUBTYPE` and `'ELEMENT` denote,
    /// each classified once, so that a chain of them is walked once.
    attribute_shapes: FastMap<ExprId, Option<Shape>>,
    /// The base types as subtypes, each classified once; a base type
    /// being classified is of unknown class to itself.
    base_shapes: FastMap<Ty, Shape>,
    /// The subtypes of the objects names denote, each classified once, so
    /// that a chain of elements of elements is walked once.
    object_shapes: FastMap<ExprId, (Static, Elements)>,
    /// How deeply [`Self::object_shape`] nests.
    shape_depth: u32,
    /// Whether the arena is elaborated dynamically: a subprogram body,
    /// whose declarations are elaborated at each call (LRM 14.6).
    dynamic: bool,
    depth: u32,
    /// Whether this classifier serves [`stat_decl_query`], which reads the
    /// other declarations of its arena through the query as well.
    query: bool,
    /// Whether the arena is the package STANDARD.
    standard: bool,
    /// The literal reading of LRM 9.4.2 i, j and 9.4.3 n, o, for strict
    /// mode: a qualified expression or a conversion with a type mark that is
    /// not fully constrained is not static (decision 0033).
    pub(super) literal: Reading,
    /// The instance whose declarations this classifier classifies: the
    /// classes of its generics, and the declarations of its unit seen
    /// through it.
    inst: Option<Arc<instance::InstanceStatic>>,
}

impl<'a> Stat<'a> {
    fn base(db: &'a dyn Db, project: Project, arena: Arena, src: Src) -> Self {
        let tree = arena_tree(db, arena);
        let (file, ast, key) = super::split(arena);
        let lang = ty::lang_items(db, project);
        Self {
            db,
            project,
            arena,
            src,
            typed: false,
            lazy_facts: OnceCell::new(),
            lazy_choices: OnceCell::new(),
            lazy_res: OnceCell::new(),
            tree,
            table: crate::resolve::table_query(db, file, ast, key),
            time: lang.key(Lang::Time).map(|k| Ty::Decl(k.clone())),
            exprs: FastMap::default(),
            attribute_shapes: FastMap::default(),
            base_shapes: FastMap::default(),
            object_shapes: FastMap::default(),
            shape_depth: 0,
            decls: FastMap::default(),
            dynamic: dynamic(db, arena),
            depth: 0,
            query: false,
            standard: is_standard(db, arena),
            literal: Reading::Default,
            inst: None,
        }
    }

    /// A classifier that reads the typing of its arena when it needs it.
    pub(super) fn lazy(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        Self::base(db, project, arena, stat_source(db, arena))
    }

    /// Read the typing of every expression, which is `typed`.
    pub(super) fn read_typing(&mut self, typed: Arc<Inferred>) {
        self.typed = true;
        self.lazy_facts = OnceCell::from(typed);
    }

    fn fact(&self, e: ExprId) -> &Fact {
        static NONE: Fact = Fact::None;
        self.lazy_facts
            .get_or_init(|| super::infer_arena(self.db, self.project, self.arena))
            .fact(e)
            .unwrap_or(&NONE)
    }

    pub(super) fn res(&self, e: ExprId) -> Option<&Res> {
        let (file, ast, key) = super::split(self.arena);
        self.lazy_res
            .get_or_init(|| stat_res_query(self.db, self.project, file, ast, key))
            .0
            .get(&e)
    }

    fn res_decl(&self, e: ExprId) -> Option<DeclKey> {
        match self.res(e) {
            Some(Res::Def(Def::Decl(k))) => Some(k.clone()),
            // A simple name as a choice of an array aggregate, which typing
            // resolves.
            Some(Res::Deferred(Defer::Choice)) => self
                .lazy_choices
                .get_or_init(|| {
                    let _ = self.fact(e);
                    self.lazy_facts
                        .get()
                        .map(|i| i.choices.iter().cloned().collect())
                        .unwrap_or_default()
                })
                .get(&e)
                .cloned(),
            _ => None,
        }
    }

    /// The static class of expression `e` of this arena.
    pub(super) fn expr(&mut self, e: ExprId) -> Static {
        if let Some(s) = self.exprs.get(&e) {
            return *s;
        }
        if self.depth > 200 {
            return Static::Unknown;
        }
        self.depth += 1;
        if self.depth > NATIVE_DEPTH {
            self.prepare_chain(e);
        }
        let s = self.compute(e);
        self.depth -= 1;
        self.exprs.insert(e, s);
        s
    }

    /// Classify the expressions below `e` that a chain of operators or
    /// names nests in one another, deepest first, so that each finds the
    /// one below it classified and a chain of any length takes the stack
    /// of one link. Chains shorter than [`NATIVE_DEPTH`] are classified
    /// without this walk.
    #[inline(never)]
    fn prepare_chain(&mut self, e: ExprId) {
        let mut links = Vec::new();
        let mut x = e;
        while let Some(y) = self.first_operand(x)
            && !self.exprs.contains_key(&y)
        {
            links.push(y);
            x = y;
        }
        self.db.note_steps("static class", links.len());
        for x in links.into_iter().rev() {
            let s = self.compute(x);
            self.exprs.insert(x, s);
        }
    }

    /// The operand whose class [`Self::compute`] reads first for `e`, where
    /// that operand can be another link of a chain.
    fn first_operand(&self, e: ExprId) -> Option<ExprId> {
        match self.src.expr(e) {
            Expr::Binary { lhs: x, .. } | Expr::Unary { operand: x, .. } | Expr::Paren(x) => {
                Some(*x)
            }
            Expr::Selected {
                prefix, all: false, ..
            }
            | Expr::Apply { prefix, .. }
                if matches!(self.fact(e), Fact::Typed(t)
                    if matches!(t.via, Via::Element(_) | Via::Index | Via::Slice)) =>
            {
                Some(*prefix)
            }
            _ => None,
        }
    }

    fn all(&mut self, list: impl IntoIterator<Item = ExprId>, start: Static) -> Static {
        let mut s = start;
        for x in list {
            s = s.min(self.expr(x));
            if s == Static::None {
                break;
            }
        }
        s
    }

    fn compute(&mut self, e: ExprId) -> Static {
        self.db.note_steps("static class", 1);
        let expr = self.src.expr(e).clone();
        // Another arena's facts are read only for the kinds of expression
        // whose class depends on how typing resolved them, so classifying
        // a declaration need not type its whole arena.
        let resolved = self.typed
            || match &expr {
                Expr::Literal(Literal::Char(_))
                | Expr::Name(_)
                | Expr::Selected { .. }
                | Expr::Apply { .. }
                | Expr::Aggregate(_) => true,
                Expr::Unary { .. } | Expr::Binary { .. } => !self.standard,
                _ => false,
            };
        let via = if resolved {
            if matches!(self.fact(e), Fact::Deferred(_) | Fact::Error) {
                return Static::Unknown;
            }
            match self.fact(e) {
                Fact::Typed(t) => Some(t.via.clone()),
                _ => None,
            }
        } else {
            None
        };
        match expr {
            Expr::Missing | Expr::Literal(Literal::Error) => Static::Unknown,
            // A literal other than of type TIME (LRM 9.4.2 a, 9.4.3 a).
            Expr::Literal(Literal::Char(_)) => match via {
                Some(Via::Overload(ov)) => self.call(&ov),
                _ => Static::Unknown,
            },
            Expr::Literal(_) => Static::Local,
            Expr::Physical { .. } => self.physical(e),
            Expr::Name(_) => self.name(e, via),
            Expr::Selected { prefix, all, .. } => {
                if all {
                    // The object an access value designates.
                    return Static::None;
                }
                match via {
                    // A selected name of a record element (LRM 9.4.2 p,
                    // 9.4.3 s).
                    Some(Via::Element(_)) => self.expr(prefix),
                    _ => self.name(e, via),
                }
            }
            Expr::Attribute { .. } => self.attribute(e, &[]),
            Expr::Apply { prefix, args } => {
                let params: Vec<ExprId> = args.iter().filter_map(|a| actual(&a.actual)).collect();
                if let Expr::Attribute { .. } = self.src.expr(prefix) {
                    let s = self.attribute(prefix, &params);
                    // 'VALUE of TIME, whose result is of type TIME, is not
                    // locally static (LRM 9.4.2 g).
                    if let Expr::Attribute {
                        designator: Some(n),
                        ..
                    } = self.src.expr(prefix)
                        && n.as_str() == "value"
                        && let Fact::Typed(t) = self.fact(e)
                        && Some(&t.ty) == self.time.as_ref()
                    {
                        return s.min(Static::Global);
                    }
                    return s;
                }
                match via {
                    // A function call, a method call included (LRM 9.4.2
                    // e, 9.4.3 i).
                    Some(Via::Overload(ov)) => {
                        let s = self.call(&ov);
                        self.all(params, s)
                    }
                    // An indexed name or slice of a static primary (LRM
                    // 9.4.2 n, o; 9.4.3 s).
                    Some(Via::Index | Via::Slice) => {
                        let s = self.expr(prefix);
                        self.all(params, s)
                    }
                    // A type conversion (LRM 9.4.2 j, 9.4.3 o).
                    Some(Via::Conversion) => {
                        let s = self.operand_mark(prefix);
                        self.all(params, s)
                    }
                    _ => Static::Unknown,
                }
            }
            // An external name is none of the primaries of LRM 9.4.2 and
            // 9.4.3. downto leaves an external constant name unclassified, so
            // that a place requiring a static expression accepts it; the
            // literal reading of strict mode makes it not static (DT0912).
            Expr::External {
                class: hir::ExternalClass::Constant,
                ..
            } if self.literal == Reading::External => Static::None,
            Expr::External { .. } => Static::Unknown,
            // A qualified expression (LRM 9.4.2 i, 9.4.3 n).
            Expr::Qualified { mark, operand } => {
                let s = self.operand_mark(mark);
                self.all([operand], s)
            }
            // An allocator is at best globally static (LRM 9.4.3 p, q).
            Expr::Allocator(x) => {
                let s = match self.src.expr(x) {
                    Expr::Qualified { .. } => self.expr(x),
                    _ => self.subtype(x),
                };
                s.min(Static::Global)
            }
            // Aggregates (LRM 9.4.2 l, m; 9.4.3 g, h).
            Expr::Aggregate(list) => {
                let mut parts = Vec::new();
                for a in &list {
                    parts.push(a.value);
                    for c in a.choices.iter().flatten() {
                        if let crate::hir::Choice::Expr(x) = c
                            && !matches!(self.fact(*x), Fact::None)
                        {
                            parts.push(*x);
                        }
                    }
                }
                self.all(parts, Static::Local)
            }
            Expr::Paren(x) => self.expr(x),
            Expr::Unary { operand, .. } => self.operator(via, &[operand]),
            Expr::Binary { lhs, rhs, .. } => self.operator(via, &[lhs, rhs]),
            // A range of the second form (LRM 9.4.2, 9.4.3).
            Expr::Range { left, right, .. } => self.all([left, right], Static::Local),
            Expr::Subtype(_) => self.subtype(e),
        }
    }

    /// A physical literal: of type TIME globally static, of another type
    /// locally static (LRM 9.4.2 a, 9.4.3 a).
    fn physical(&mut self, e: ExprId) -> Static {
        if !self.typed
            && let Expr::Physical { unit, .. } = self.src.expr(e)
        {
            // The class of the unit, which is that of its type.
            let unit = *unit;
            return match self.res_decl(unit) {
                Some(k) => self.decl(&k).value,
                None => Static::Unknown,
            };
        }
        match self.fact(e) {
            Fact::Typed(t) if Some(&t.ty) == self.time.as_ref() => Static::Global,
            Fact::Typed(_) => Static::Local,
            _ => Static::Unknown,
        }
    }

    fn operator(&mut self, via: Option<Via>, operands: &[ExprId]) -> Static {
        // STANDARD declares no operator of its own: each one it applies is
        // an implicit operation (LRM 16.3).
        if via.is_none() && self.standard && !self.typed {
            return self.all(operands.iter().copied(), Static::Local);
        }
        match via {
            Some(Via::Overload(ov)) => {
                let s = self.call(&ov);
                self.all(operands.iter().copied(), s)
            }
            _ => Static::Unknown,
        }
    }

    /// A call of a function or an operator, or an enumeration literal or
    /// unit: the class of the declaration it names.
    fn call(&mut self, ov: &Overload) -> Static {
        match ov {
            Overload::Implicit(..) => Static::Local,
            Overload::Decl(k) => self.decl(&k.clone()).value,
        }
    }

    /// A name: of an object, literal, unit or parameterless function call.
    fn name(&mut self, e: ExprId, via: Option<Via>) -> Static {
        if let Some(Via::Overload(ov)) = &via {
            return self.call(ov);
        }
        // A type mark as a discrete range: the range of its subtype (LRM
        // 9.4.2, 9.4.3).
        if let Some(Via::Range) = via {
            return self.mark(e);
        }
        match self.res_decl(e) {
            Some(k) => self.decl(&k).value,
            None => Static::Unknown,
        }
    }

    /// The class of the subtype a type mark denotes, and how far it is from
    /// fully constrained.
    fn mark_full(&mut self, e: ExprId) -> (Static, Open) {
        let s = self.mark_shape(e);
        (s.class, s.open)
    }

    /// The subtype a type mark denotes: a type or subtype, or the subtype
    /// an attribute `'BASE`, `'SUBTYPE` or `'ELEMENT` denotes.
    fn mark_shape(&mut self, e: ExprId) -> Shape {
        if let Some(s) = self.attribute_mark(e) {
            return s;
        }
        match self.res_decl(e) {
            Some(k) => {
                let mut s = self.decl(&k).shape();
                s.base = self.base_of(&k);
                s
            }
            None => Shape::default(),
        }
    }

    /// The base type of the type or subtype, or the type of the object,
    /// that declaration `k` declares, where typing tells it.
    fn base_of(&self, k: &DeclKey) -> Option<Ty> {
        match ty::decl_type(self.db, self.project, k) {
            DeclTy::Type(d) => Some(d.ty),
            t => t.subtype().map(|s| s.base.clone()),
        }
    }

    /// The subtype an attribute written as a type mark denotes, as
    /// [`Self::attribute_shape`] gives it, except that `'BASE` may only be
    /// the prefix of another attribute (LRM 16.2.2): as a type mark it is
    /// reported by typing (DT0330) and of unknown class here.
    fn attribute_mark(&mut self, e: ExprId) -> Option<Shape> {
        if let Expr::Attribute {
            designator: Some(d),
            ..
        } = self.src.expr(e)
            && d.as_str() == "base"
        {
            return Some(Shape::default());
        }
        self.attribute_shape(e)
    }

    /// The subtype a predefined attribute `'BASE`, `'SUBTYPE` or
    /// `'ELEMENT` denotes (LRM 16.2.2, 16.2.3); None for any other name.
    /// A static subtype is one of LRM 9.4.2 and 9.4.3 whatever names it, so
    /// the subtype is classified as itself, not by the class of its
    /// prefix: `'BASE` denotes a base type, of which a scalar, access or
    /// file type is a locally static subtype and an array type none;
    /// `'SUBTYPE` the fully constrained subtype of its object; `'ELEMENT`
    /// the element subtype of its array subtype or object, fully
    /// constrained for an object.
    fn attribute_shape(&mut self, e: ExprId) -> Option<Shape> {
        if let Some(s) = self.attribute_shapes.get(&e) {
            return s.clone();
        }
        let s = self.attribute_shape_new(e);
        self.attribute_shapes.insert(e, s.clone());
        s
    }

    /// [`Self::attribute_shape`] of an attribute not classified yet.
    fn attribute_shape_new(&mut self, e: ExprId) -> Option<Shape> {
        let Expr::Attribute {
            prefix, designator, ..
        } = self.src.expr(e).clone()
        else {
            return None;
        };
        let word = designator.as_ref().map(|d| d.as_str().to_owned())?;
        if !matches!(word.as_str(), "base" | "subtype" | "element") {
            return None;
        }
        self.db.note_steps("static attribute subtype", 1);
        let built = LEVELS_BUILT.with(|n| n.replace(0));
        self.db.note_steps("static element level", built);
        if !matches!(self.res(e), Some(Res::PredefinedAttribute)) {
            return Some(Shape::default());
        }
        let p = self.prefix_shape(prefix);
        Some(match word.as_str() {
            "subtype" => p,
            "element" => {
                let (class, open) = p.elements.first();
                let base = p
                    .base
                    .as_ref()
                    .and_then(|b| ty::type_def(self.db, self.project, b))
                    .and_then(|t| match t.kind {
                        ty::TypeKind::Array { element, .. } => Some(element.base),
                        _ => None,
                    });
                Shape {
                    class,
                    open,
                    elements: p.elements.inner(),
                    base,
                }
            }
            _ => match &p.base {
                Some(b) => self.base_shape(b),
                None => Shape::default(),
            },
        })
    }

    /// The subtype the prefix of `'BASE`, `'SUBTYPE` or `'ELEMENT`
    /// denotes, or for an object the subtype the object has, fully
    /// constrained by its initial value or actual where its declaration
    /// leaves it open (LRM 5.3.2.2, 16.2.2, 16.2.3).
    fn prefix_shape(&mut self, p: ExprId) -> Shape {
        if let Some(s) = self.attribute_shape(p) {
            return s;
        }
        match (self.src.expr(p), self.res_decl(p)) {
            (Expr::Name(_) | Expr::Selected { .. }, Some(k)) => {
                let d = self.decl(&k);
                if d.cyclic {
                    return Shape::default();
                }
                let mut s = d.shape();
                s.base = self.base_of(&k);
                s
            }
            _ => Shape::default(),
        }
    }

    /// Whether `e` is a selected name of a record element.
    fn record_element(&self, e: ExprId) -> bool {
        matches!(self.src.expr(e), Expr::Selected { all: false, .. })
            && matches!(self.fact(e), Fact::Typed(t) if matches!(t.via, Via::Element(_)))
    }

    /// The element declaration that the selected name `e` of a record
    /// element names, found among the element declarations of the record
    /// type of its prefix.
    fn field_key(&mut self, e: ExprId) -> Option<DeclKey> {
        let Expr::Selected { prefix, .. } = self.src.expr(e).clone() else {
            return None;
        };
        let Fact::Typed(t) = self.fact(e) else {
            return None;
        };
        let Via::Element(name) = t.via.clone() else {
            return None;
        };
        let Fact::Typed(p) = self.fact(prefix) else {
            return None;
        };
        let Ty::Decl(record) = p.ty.clone() else {
            return None;
        };
        self.field_decl(&record, &name)
    }

    /// The element declaration `name` of the record type `record`.
    fn field_decl(&self, record: &DeclKey, name: &Name) -> Option<DeclKey> {
        let (file, ast, key) = super::split(record.arena);
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let tree = arena_tree(self.db, record.arena);
        let r = tree.decl(table.find(record)?).region?;
        let f = tree.region(r).entries.iter().find_map(|x| match x.kind {
            hir::EntryKind::Decl(f)
                if tree.decl(f).kind == DeclKind::Field
                    && tree.decl(f).name == Some(name.clone()) =>
            {
                Some(f)
            }
            _ => None,
        })?;
        let mut k = table.key(f)?.clone();
        k.instance = record.instance.clone();
        Some(k)
    }

    /// The subtype of the object a name denotes, fully constrained, where
    /// classification follows it: its class and its element subtypes, or
    /// `unknown` where it is not followed. An alias of a name that is not
    /// followed keeps the class as a prefix that it had before names were
    /// followed (see [`Self::alias_prefix`]), so following a form can only
    /// raise a class to the one the text gives, never lose a report.
    /// - an object, alias, generic, port or parameter: as its declaration
    ///   is classified;
    /// - a slice: the class of its discrete range and of the element
    ///   subtype of its prefix (LRM 8.5); an indexed name: the element
    ///   subtype of its prefix (LRM 8.4);
    /// - a record element: see [`Self::field_shape`];
    /// - an external name: the subtype its subtype indication gives where
    ///   that is fully constrained (LRM 8.7), bounded as
    ///   [`Self::indication_bound`] says where typing does not visit its
    ///   expressions;
    /// - a dereference: the designated subtype of the access type where
    ///   that is fully constrained (LRM 5.3.2.2, 9.3.7);
    /// - another name: not followed.
    fn object_shape(&mut self, e: ExprId) -> (Static, Elements) {
        if let Some(s) = self.object_shapes.get(&e) {
            return s.clone();
        }
        self.shape_depth += 1;
        if self.shape_depth > NATIVE_DEPTH {
            // The parts of the object that `e` is a part of, outermost
            // part first.
            let mut links = Vec::new();
            let mut x = e;
            while let Some(y) = self.whole(x)
                && !self.object_shapes.contains_key(&y)
            {
                links.push(y);
                x = y;
            }
            for x in links.into_iter().rev() {
                let s = self.object_shape_new(x);
                self.object_shapes.insert(x, s);
            }
        }
        let s = self.object_shape_new(e);
        self.shape_depth -= 1;
        self.object_shapes.insert(e, s.clone());
        s
    }

    /// The prefix of `e` where `e` is an element, a slice or a record
    /// element of the object the prefix denotes.
    fn whole(&self, e: ExprId) -> Option<ExprId> {
        let (Expr::Selected {
            prefix, all: false, ..
        }
        | Expr::Apply { prefix, .. }) = self.src.expr(e)
        else {
            return None;
        };
        matches!(self.fact(e), Fact::Typed(t)
            if matches!(t.via, Via::Element(_) | Via::Index | Via::Slice))
        .then_some(*prefix)
    }

    /// [`Self::object_shape`] of a name not classified yet.
    fn object_shape_new(&mut self, e: ExprId) -> (Static, Elements) {
        self.db.note_steps("static class", 1);
        let unknown = (Static::Unknown, Elements::default());
        if self.record_element(e) {
            return self.field_shape(e);
        }
        match self.src.expr(e).clone() {
            Expr::Apply { prefix, args } => {
                let via = match self.fact(e) {
                    Fact::Typed(t) => Some(t.via.clone()),
                    _ => None,
                };
                let (_, mut elements) = self.object_shape(prefix);
                // The object an access value designates (LRM 8.1).
                if elements.list.is_none()
                    && let Some(s) = self.designated(prefix)
                {
                    elements = s.elements;
                }
                let (class, open) = elements.first();
                if open != Open::Closed {
                    return unknown;
                }
                match via {
                    Some(Via::Slice) => {
                        let mut c = class;
                        for r in args.iter().filter_map(|a| actual(&a.actual)) {
                            c = c.min(self.range(r));
                        }
                        (c, elements)
                    }
                    Some(Via::Index) => (class, elements.inner()),
                    _ => unknown,
                }
            }
            Expr::External { subtype, .. } => {
                let s = self.subtype_shape(subtype);
                if s.open != Open::Closed {
                    return unknown;
                }
                let c = match s.class {
                    Static::Unknown => self.indication_bound(subtype),
                    c => c,
                };
                (c, s.elements)
            }
            Expr::Selected {
                prefix, all: true, ..
            } => match self.designated(prefix) {
                Some(s) if s.open == Open::Closed => (s.class, s.elements),
                _ => unknown,
            },
            Expr::Name(_) | Expr::Selected { all: false, .. } => match self.res_decl(e) {
                Some(k) => {
                    let d = self.decl(&k);
                    if d.cyclic {
                        return unknown;
                    }
                    (d.subtype, d.elements)
                }
                None => unknown,
            },
            _ => unknown,
        }
    }

    /// The designated subtype of the access type of `p`, as its access
    /// type definition writes it, classified in the arena that declares
    /// it; None where that is not read.
    fn designated(&mut self, p: ExprId) -> Option<Shape> {
        let Fact::Typed(t) = self.fact(p) else {
            return None;
        };
        let Ty::Decl(k) = t.ty.clone() else {
            return None;
        };
        if k.instance.is_some() {
            // An access type of an instance of a generic package: its
            // definition classified in the uninstantiated package under
            // the classes of the instance's generics (LRM 4.9, 9.4.2 c).
            let (base, inst) = instance::scope(self.db, self.project, &k).ok()?;
            let mut s = Stat::lazy(self.db, self.project, base.arena);
            s.literal = self.literal;
            s.inst = Some(inst);
            let d = s.table.find(&base)?;
            return match s.src.decl(d).clone() {
                DeclData::Type(HirTypeDef::Access(e)) => Some(s.subtype_shape(e)),
                _ => None,
            };
        }
        if k.arena == self.arena && self.inst.is_none() {
            let d = self.table.find(&k)?;
            return match self.src.decl(d).clone() {
                DeclData::Type(HirTypeDef::Access(e)) => Some(self.subtype_shape(e)),
                _ => None,
            };
        }
        let mut s = Stat::lazy(self.db, self.project, k.arena);
        s.literal = self.literal;
        let d = s.table.find(&k)?;
        match s.src.decl(d).clone() {
            DeclData::Type(HirTypeDef::Access(e)) => Some(s.subtype_shape(e)),
            _ => None,
        }
    }

    /// The class as an attribute prefix of an alias of an object seen with
    /// subtype class `seen`. An alias whose subtype is not followed is
    /// globally static as a prefix, the class of a prefix whose subtype is
    /// not known to be locally static.
    /// The one exception is an alias of an attribute name, as `S'DELAYED`,
    /// whose subtype is that of `S` and may be locally static (LRM 16.2.4):
    /// `unknown`.
    fn alias_prefix(&mut self, seen: Static, target: ExprId) -> Static {
        match seen {
            Static::Local => Static::Local,
            Static::Unknown if matches!(self.src.expr(target), Expr::Attribute { .. }) => {
                Static::Unknown
            }
            _ => prefix_of(seen, self.literal),
        }
    }

    /// [`Self::object_shape`] of a selected name of a record element: the
    /// subtype its element declaration gives where that is fully
    /// constrained; otherwise that subtype with the element constraint
    /// that the record constraint in the declaration of the record object
    /// gives it (LRM 5.3.3, 8.3). Without one to read, a locally static
    /// record object has locally static element subtypes; another element
    /// is not followed.
    fn field_shape(&mut self, e: ExprId) -> (Static, Elements) {
        let unknown = (Static::Unknown, Elements::default());
        let Expr::Selected { prefix, .. } = self.src.expr(e).clone() else {
            return unknown;
        };
        let Some(k) = self.field_key(e) else {
            return unknown;
        };
        let field = self.decl(&k);
        if field.open == Open::Closed {
            return (field.subtype, field.elements);
        }
        if let Some(c) = self.record_constraint(prefix, &k.name)
            && closes(&c, field.open) == Open::Closed
        {
            let class = self.constraint(&c, field.subtype);
            let elements = self.constrain_elements(&c, field.elements, None);
            return (class, elements);
        }
        if self.object_shape(prefix).0 == Static::Local {
            return (field.subtype, field.elements.of_object(Static::Local));
        }
        unknown
    }

    /// The class of the fully constrained subtype indication `e` of an
    /// external name where its expressions, which typing does not visit,
    /// leave it `unknown`. The invariant: a form this does not handle is
    /// never `local`; it is at most `global` where it can never be locally
    /// static, and `unknown` where it could be.
    /// - a name or literal: its class;
    /// - an operator or a range: the least class of its operands, as an
    ///   operator with an operand that is not locally static is not
    ///   locally static either (LRM 9.4.2 e, 9.4.3 i);
    /// - a call or conversion: the least class of its actuals and of the
    ///   function, so at most `global` for a function that is not one of
    ///   LRM 9.4.2 e;
    /// - a selected name: the class of its prefix, or of the declaration
    ///   it names;
    /// - another form: its class where that is known, `unknown` otherwise.
    ///
    /// A bound of `local` is `unknown`, as the operators of locally static
    /// operands may be user-defined functions.
    fn indication_bound(&mut self, e: ExprId) -> Static {
        let b = self.bound(e);
        if b == Static::Local {
            Static::Unknown
        } else {
            b
        }
    }

    fn bound(&mut self, e: ExprId) -> Static {
        // The least class of the parts, in any order.
        let mut least = Static::Local;
        let mut stack = vec![e];
        while let Some(e) = stack.pop() {
            let s = match self.src.expr(e).clone() {
                Expr::Subtype(si) => {
                    if let Some(c) = &si.constraint {
                        constraint_exprs(c, &mut stack);
                    }
                    self.mark_shape(si.mark).class
                }
                Expr::Range { left, right, .. } => {
                    stack.extend([left, right]);
                    continue;
                }
                Expr::Binary { lhs, rhs, .. } => {
                    stack.extend([lhs, rhs]);
                    continue;
                }
                Expr::Unary { operand, .. } | Expr::Paren(operand) => {
                    stack.push(operand);
                    continue;
                }
                Expr::Apply { prefix, args } => {
                    stack.extend(args.iter().filter_map(|a| actual(&a.actual)));
                    match self.res_decl(prefix) {
                        Some(k) => match ty::decl_type(self.db, self.project, &k) {
                            DeclTy::Type(_) | DeclTy::Subtype(_) => Static::Local,
                            _ => self.decl(&k).value,
                        },
                        None => {
                            stack.push(prefix);
                            continue;
                        }
                    }
                }
                Expr::Selected { prefix, .. } => match self.res_decl(e) {
                    Some(k) => self.decl(&k).value,
                    None => {
                        stack.push(prefix);
                        continue;
                    }
                },
                _ => self.expr(e),
            };
            least = least.min(s);
        }
        least
    }

    /// The element constraint that the record constraint in the subtype
    /// indication of the declaration of record object `p`, of this arena,
    /// gives its element `name`; None where there is none or it cannot be
    /// read.
    fn record_constraint(&mut self, p: ExprId, name: &crate::base::Name) -> Option<Constraint> {
        if self.inst.is_some() || !matches!(self.src.expr(p), Expr::Name(_)) {
            return None;
        }
        let k = self.res_decl(p)?;
        if k.arena != self.arena || k.instance.is_some() {
            return None;
        }
        let d = self.table.find(&k)?;
        let DeclData::Object { subtype, .. } = self.src.decl(d).clone() else {
            return None;
        };
        let Expr::Subtype(si) = self.src.expr(subtype).clone() else {
            return None;
        };
        let Some(Constraint::Record(list)) = &si.constraint else {
            return None;
        };
        list.iter()
            .find(|(n, _)| n.as_ref() == Some(name))
            .and_then(|(_, c)| c.clone())
    }

    /// The base type `base` as a subtype (LRM 5.1): a scalar, access or
    /// file type is a locally static subtype (LRM 9.4.2); a record type is
    /// the subtype its declaration declares, open where the base type of a
    /// composite element is (LRM 5.3.3); an array type is not fully
    /// constrained. The element subtype of the base type of an array
    /// definition, constrained or unbounded, is the base type of a
    /// composite element subtype, and so again at every depth, and the
    /// element subtype as written otherwise (LRM 5.3.2.1).
    fn base_shape(&mut self, base: &Ty) -> Shape {
        if let Some(s) = self.base_shapes.get(base) {
            return s.clone();
        }
        // Only an erroneous type can be its own element type; it is of
        // unknown class to itself.
        self.base_shapes.insert(base.clone(), Shape::default());
        let s = self.base_shape_new(base);
        self.base_shapes.insert(base.clone(), s.clone());
        s
    }

    /// [`Self::base_shape`] of a base type not classified yet.
    fn base_shape_new(&mut self, base: &Ty) -> Shape {
        let Some(def) = ty::type_def(self.db, self.project, base) else {
            return Shape::default();
        };
        let class = def.class();
        let mut s = if class.is_scalar() || matches!(class, Class::Access | Class::File) {
            Shape::of(Static::Local, Open::Closed)
        } else if let (Class::Record | Class::Array, Ty::Decl(k)) = (class, base) {
            self.decl(k).shape()
        } else {
            return Shape::default();
        };
        s.base = Some(base.clone());
        // A record definition with a constrained composite element defines
        // an anonymous record type whose elements are of the base types of
        // the declared ones, and the type's name denotes a subtype of it
        // (LRM 5.3.3): the base type is fully constrained only where the
        // base type of each composite element is.
        if let ty::TypeKind::Record { fields } = &def.kind {
            let open = fields.iter().any(|(_, f)| {
                let composite = ty::type_def(self.db, self.project, &f.base)
                    .is_some_and(|t| matches!(t.class(), Class::Array | Class::Record));
                composite && self.base_shape(&f.base).open != Open::Closed
            });
            if open {
                s.open = Open::Deep;
            }
        }
        if let ty::TypeKind::Array { element, .. } = def.kind {
            s.open = Open::Index;
            let composite = ty::type_def(self.db, self.project, &element.base)
                .is_some_and(|t| matches!(t.class(), Class::Array | Class::Record));
            if composite {
                let e = self.base_shape(&element.base);
                s.elements = Elements::of((e.class, e.open), e.elements);
            }
        }
        s
    }

    /// The class of the subtype a type mark denotes: one that is not fully
    /// constrained is not a static subtype (LRM 9.4.2, 9.4.3).
    fn mark(&mut self, e: ExprId) -> Static {
        match self.mark_full(e) {
            (s, Open::Closed) => s,
            (_, _) => Static::None,
        }
    }

    /// The type mark of a qualified expression or conversion. One that is
    /// not fully constrained takes its constraints from the operand, and
    /// the operand decides: a deviation from LRM 9.4.2 i, j and 9.4.3 n,
    /// o, which ask for a static subtype (decisions 0027, 0033). Under the
    /// literal reading such a mark makes the expression not static.
    fn operand_mark(&mut self, e: ExprId) -> Static {
        if self.literal == Reading::Marks {
            return self.mark(e);
        }
        self.mark_full(e).0
    }

    /// The class, under the literal reading of DT0913, of the subtype that
    /// constraint `c` forms on a type mark whose subtype is `prior` as the
    /// type stage gives it, where the default reading gives it `class`. An
    /// array or record constraint imposed on a composite subtype that is
    /// not unconstrained forms no static subtype (LRM 5.1, 9.4.2, 9.4.3).
    /// An access subtype is no composite subtype, and is static whatever
    /// constrains it. Where the type stage gives no subtype, as for a mark
    /// written as an attribute, the constraint is taken to form one, as by
    /// the default reading.
    fn second_step_class(
        &self,
        c: &Constraint,
        prior: Option<&ty::Subtype>,
        class: Static,
    ) -> Static {
        if matches!(c, Constraint::Range(_)) || class < Static::Global {
            return class;
        }
        let (db, project) = (self.db, self.project);
        match prior {
            Some(p)
                if !ty::unconstrained(p, &mut Default::default(), &mut |k| {
                    ty::decl_type(db, project, k)
                }) =>
            {
                Static::None
            }
            _ => class,
        }
    }

    /// A subtype indication, type mark or discrete range written as a
    /// subtype, with how far it is from fully constrained.
    fn subtype_full(&mut self, e: ExprId) -> (Static, Open) {
        let s = self.subtype_shape(e);
        (s.class, s.open)
    }

    /// A subtype indication, type mark or discrete range written as a
    /// subtype, as a [`Shape`].
    fn subtype_shape(&mut self, e: ExprId) -> Shape {
        match self.src.expr(e).clone() {
            Expr::Name(_) | Expr::Selected { .. } => self.mark_shape(e),
            Expr::Subtype(si) => {
                let m = self.mark_shape(si.mark);
                let prior = self.mark_subtype(si.mark);
                match &si.constraint {
                    Some(c) => {
                        let mut class = self.constraint(c, m.class);
                        if self.literal == Reading::SecondStep {
                            class = self.second_step_class(c, prior.as_ref(), class);
                        }
                        Shape {
                            class,
                            open: self.close(c, m.open, &m.elements, prior.clone()),
                            elements: self.constrain_elements(c, m.elements, prior),
                            base: m.base,
                        }
                    }
                    None => m,
                }
            }
            Expr::Range { .. } => Shape::of(self.expr(e), Open::Closed),
            Expr::Attribute { .. } => match self.attribute_mark(e) {
                Some(s) => s,
                None => Shape::of(self.attribute(e, &[]), Open::Closed),
            },
            _ => Shape::default(),
        }
    }

    /// How far from fully constrained a subtype of shape `open`, with the
    /// element subtypes `elements`, is under constraint `c`; `mark` is the
    /// subtype the constraint applies to, as the type stage gives it,
    /// where known. An index constraint `(open)` keeps the index ranges of
    /// its mark (LRM 5.3.2.2): over a mark whose index ranges are given,
    /// the subtype is fully constrained where its element constraint
    /// closes the element subtype. A record constraint closes a record
    /// subtype only where every element is fully constrained, by its
    /// declaration, by the constraint or by one the mark imposes (LRM 5.1,
    /// 5.3.3).
    fn close(
        &mut self,
        c: &Constraint,
        open: Open,
        elements: &Elements,
        mark: Option<ty::Subtype>,
    ) -> Open {
        // `(open)` with an element constraint over a mark whose index ranges
        // are not given leaves them open (LRM 5.3.2.2): the subtype is at
        // best open in its index ranges alone, as `u(open)(3 downto 0)` is.
        let index_open = matches!(
            (c, open),
            (
                Constraint::Array {
                    index: None,
                    element: Some(_),
                },
                Open::Both
            )
        );
        let inner = self.close_elements(c, open, elements, mark);
        match (index_open, inner) {
            (false, o) => o,
            (true, Open::Closed) => Open::Index,
            (true, _) => Open::Both,
        }
    }

    /// [`Self::close`], with the index ranges of the outermost level taken
    /// as given where its constraint leaves them open over a mark that
    /// leaves them open too.
    fn close_elements(
        &mut self,
        c: &Constraint,
        open: Open,
        elements: &Elements,
        mark: Option<ty::Subtype>,
    ) -> Open {
        let (mut c, mut open, mut elements, mut mark) = (c, open, elements.clone(), mark);
        let mut nested = false;
        for _ in 0..64 {
            match c {
                // Below the outermost level, `(open)` over an element whose
                // index ranges are open leaves them open, so the subtype is
                // only partially constrained (LRM 5.1, 5.3.2.2).
                Constraint::Array {
                    index,
                    element: Some(ec),
                } if open == Open::Deep || (open == Open::Both && (index.is_some() || !nested)) => {
                    open = elements.first().1;
                    elements = elements.inner();
                    mark = mark.and_then(|m| self.element_of(&m));
                    c = ec;
                    nested = true;
                }
                Constraint::Record(list) if open != Open::Closed && mark.is_some() => {
                    let closed = mark.as_ref().is_some_and(|m| self.record_closed(list, m));
                    return if closed { Open::Closed } else { Open::Deep };
                }
                _ => {
                    return match closes(c, open) {
                        Open::Closed => Open::Closed,
                        _ if nested => Open::Deep,
                        o => o,
                    };
                }
            }
        }
        Open::Deep
    }

    /// The element subtype of the array subtype `s`, with the element
    /// constraints `s` imposes (LRM 5.3.2.2).
    fn element_of(&self, s: &ty::Subtype) -> Option<ty::Subtype> {
        let (db, project) = (self.db, self.project);
        ty::element_subtype(s, &mut |k| ty::decl_type(db, project, k))
    }

    /// The subtype the type mark `e` denotes, as the type stage gives it.
    fn mark_subtype(&self, e: ExprId) -> Option<ty::Subtype> {
        let k = self.res_decl(e)?;
        match ty::decl_type(self.db, self.project, &k) {
            DeclTy::Type(d) => Some(ty::Subtype {
                mark: Some(k),
                ..ty::Subtype::of(d.ty)
            }),
            t => t.subtype().cloned(),
        }
    }

    /// Whether the record constraint `list` makes the record subtype
    /// `mark` fully constrained: every element is fully constrained by its
    /// declaration, by its element constraint or by a record constraint
    /// `mark` already imposes (LRM 5.1, 5.3.3).
    fn record_closed(
        &mut self,
        list: &[(Option<Name>, Option<Constraint>)],
        mark: &ty::Subtype,
    ) -> bool {
        let Ty::Decl(record) = &mark.base else {
            return false;
        };
        let Some(def) = ty::type_def(self.db, self.project, &mark.base) else {
            return false;
        };
        let ty::TypeKind::Record { fields } = def.kind else {
            return false;
        };
        let (db, project) = (self.db, self.project);
        fields.iter().all(|(name, sub)| {
            let Some(k) = self.field_decl(record, name) else {
                return false;
            };
            let field = self.decl(&k);
            if field.open == Open::Closed {
                return true;
            }
            let given = list
                .iter()
                .find(|(n, _)| n.as_ref() == Some(name))
                .and_then(|(_, c)| c.as_ref());
            let earlier = ty::constrains_field(mark, name, &mut |k| ty::decl_type(db, project, k));
            match given {
                // The element constraint adds to the one the mark imposes
                // on the element (LRM 5.3.3, 6.3), as `f(0 to 1)` over
                // `rr(f(open)(3 downto 0))`.
                Some(fc) if earlier => {
                    let of_key = &mut |k: &DeclKey| ty::decl_type(db, project, k);
                    let full = ty::field_subtype(mark, name, of_key).and_then(|mut s| {
                        let new = super::aggregate::shape(fc);
                        s.constraint = Some(match s.constraint.take() {
                            Some(old) => ty::merge_constraint(old, new),
                            None => new,
                        });
                        ty::fully_constrained(&s, of_key)
                    });
                    match full {
                        Some(full) => full,
                        None => {
                            self.close(fc, field.open, &field.elements, Some(sub.clone()))
                                == Open::Closed
                        }
                    }
                }
                Some(fc) => {
                    self.close(fc, field.open, &field.elements, Some(sub.clone())) == Open::Closed
                }
                // Closed only where the mark's constraints close it.
                None if earlier => {
                    let of_key = &mut |k: &DeclKey| ty::decl_type(db, project, k);
                    ty::field_subtype(mark, name, of_key)
                        .and_then(|s| ty::fully_constrained(&s, of_key))
                        .unwrap_or(true)
                }
                None => false,
            }
        })
    }

    /// The element subtypes `elements` of the array subtype `mark`, where
    /// known, with the element constraints of array constraint `c` imposed
    /// on them (LRM 5.3.2.2).
    fn constrain_elements(
        &mut self,
        c: &Constraint,
        elements: Elements,
        mark: Option<ty::Subtype>,
    ) -> Elements {
        let Constraint::Array {
            element: Some(ec), ..
        } = c
        else {
            return elements;
        };
        let element = mark.and_then(|m| self.element_of(&m));
        let (class, open) = elements.first();
        let mut level = self.constraint(ec, class);
        if self.literal == Reading::SecondStep {
            level = self.second_step_class(ec, element.as_ref(), level);
        }
        let first = (
            level,
            self.close(ec, open, &elements.inner(), element.clone()),
        );
        let rest = self.constrain_elements(ec, elements.inner(), element);
        Elements::of(first, rest)
    }

    /// The class of a subtype indication as a subtype (LRM 9.4.2, 9.4.3).
    pub(super) fn subtype(&mut self, e: ExprId) -> Static {
        match self.subtype_full(e) {
            (s, Open::Closed) => s,
            _ => Static::None,
        }
    }

    fn constraint(&mut self, c: &Constraint, start: Static) -> Static {
        match c {
            Constraint::Range(r) => {
                let r = self.range(*r);
                start.min(r)
            }
            Constraint::Array { index, element } => {
                let mut s = start;
                for r in index.iter().flatten() {
                    s = s.min(self.range(*r));
                }
                match element {
                    Some(c) => self.constraint(c, s),
                    None => s,
                }
            }
            Constraint::Record(list) => {
                let mut s = start;
                for c in list.iter().filter_map(|(_, c)| c.as_ref()) {
                    s = self.constraint(c, s);
                }
                s
            }
        }
    }

    /// A range or discrete range: of the second form by its bounds, of the
    /// first form or a subtype by its prefix or subtype (LRM 9.4.2, 9.4.3).
    pub(super) fn range(&mut self, e: ExprId) -> Static {
        match self.src.expr(e) {
            Expr::Range { .. } => self.expr(e),
            Expr::Attribute { .. } => self.attribute(e, &[]),
            Expr::Apply { prefix, .. }
                if matches!(self.src.expr(*prefix), Expr::Attribute { .. }) =>
            {
                self.expr(e)
            }
            _ => self.subtype(e),
        }
    }

    /// A predefined attribute with its parameters (LRM 9.4.2 f to h, 9.4.3
    /// j to m).
    fn attribute(&mut self, a: ExprId, params: &[ExprId]) -> Static {
        let Expr::Attribute {
            prefix, designator, ..
        } = self.src.expr(a).clone()
        else {
            return Static::Unknown;
        };
        if !matches!(self.res(a), Some(Res::PredefinedAttribute)) {
            // A user-defined attribute: its specification's value decides
            // (LRM 9.4.2 h, 9.4.3 m), which only elaboration follows.
            return match self.literal.follows() {
                true => self.attribute_value(a, prefix),
                false => Static::Unknown,
            };
        }
        let Some(name) = designator else {
            return Static::Unknown;
        };
        let word = name.as_str();
        if SIGNAL_ATTRIBUTES.contains(&word) {
            return Static::None;
        }
        let p = self.prefix(prefix);
        match word {
            // Globally static whatever the prefix (LRM 9.4.3 j).
            "instance_name" | "path_name" => Static::Global,
            // A value attribute: locally static of a locally static prefix
            // (LRM 9.4.2 f), otherwise globally static (LRM 9.4.3 j).
            "simple_name" => {
                if p == Static::Local {
                    Static::Local
                } else {
                    Static::Global
                }
            }
            // Locally static of a locally static prefix (LRM 9.4.2 f, g),
            // globally static of another appropriate prefix (LRM 9.4.3 k,
            // l), with parameters of the same class.
            _ => self.all(params.iter().copied(), p),
        }
    }

    /// The prefix of a predefined attribute, as [`DeclStatic::prefix`]
    /// says.
    fn prefix(&mut self, p: ExprId) -> Static {
        // An element, a slice or a record element of an object is an
        // object name of the element subtype or of the slice's subtype
        // (LRM 8.3 to 8.5, 9.4.2 f, g), and is appropriate for a globally
        // static attribute where the object it is part of is (LRM 9.4.3).
        let mut parts = Vec::new();
        let mut root = p;
        while let Some(x) = self.whole(root) {
            parts.push(root);
            root = x;
        }
        let mut s = self.prefix_root(root);
        for p in parts.into_iter().rev() {
            if s == Static::Unknown {
                break;
            }
            s = match self.object_shape(p).0 {
                s @ (Static::Unknown | Static::Local) => s,
                _ => Static::Global,
            };
        }
        s
    }

    /// [`Self::prefix`] of a name that is no part of an object.
    fn prefix_root(&mut self, p: ExprId) -> Static {
        if let Some(s) = self.attribute_shape(p) {
            return s.prefix();
        }
        match (self.src.expr(p).clone(), self.res_decl(p)) {
            // The object an access value designates is a variable (LRM
            // 5.4.1): of a locally static designated subtype it is a
            // locally static prefix (LRM 9.4.2 f, g); not of an access
            // type, it is appropriate for a globally static attribute
            // (LRM 9.4.3).
            (
                Expr::Selected {
                    prefix, all: true, ..
                },
                _,
            ) => match self.designated(prefix) {
                Some(s)
                    if s.base.as_ref().is_some_and(|b| {
                        ty::type_def(self.db, self.project, b)
                            .is_some_and(|t| t.class() != Class::Access)
                    }) =>
                {
                    s.prefix()
                }
                _ => Static::Unknown,
            },
            (Expr::Name(_) | Expr::Selected { .. }, Some(k)) => self.decl(&k).prefix,
            _ => Static::Unknown,
        }
    }

    /// The class of declaration `k`, of this arena or another.
    fn decl(&mut self, k: &DeclKey) -> DeclStatic {
        if k.instance.is_some() {
            return self.decl_query(k.clone());
        }
        if let Some(i) = &self.inst {
            if let Some(mut g) = i.generic(k) {
                g.prefix = g.prefix.min(prefix_of(g.subtype, self.literal));
                return g;
            }
            if let Some(l) = i.lift(k) {
                return self.decl_query(l);
            }
            if self.literal.follows() && k.arena != self.arena && is_body(k.arena) {
                return self.around(k);
            }
        }
        if k.arena == self.arena {
            return match self.table.find(k) {
                Some(d) => self.same(d),
                None => DeclStatic::default(),
            };
        }
        self.decl_query(k.clone())
    }

    /// The class of `k`, a declaration of a body around this one of an
    /// instance. It is classified as one of no instance, so only what holds in
    /// all of them is known.
    fn around(&self, k: &DeclKey) -> DeclStatic {
        let of = |r| decl_query_of(self.db, self.project, k.clone(), r);
        let (one, all) = (of(Reading::Followed), of(Reading::Shared));
        let holds = |one: Static, all: Static| match (one, all) {
            (Static::Local, _) => one,
            (_, Static::Local) => Static::Unknown,
            _ => all,
        };
        DeclStatic {
            value: holds(one.value, all.value),
            subtype: holds(one.subtype, all.subtype),
            prefix: holds(one.prefix, all.prefix),
            elements: Elements::default(),
            ..one
        }
    }

    fn decl_query(&self, k: DeclKey) -> DeclStatic {
        decl_query_of(self.db, self.project, k, self.literal)
    }

    /// The class of declaration `d` of this arena. The declaration is
    /// marked busy before the preparation, so that declarations that name
    /// each other, as two types through an incomplete type (LRM 5.4.2),
    /// end at the first repeated one instead of preparing it again.
    pub(super) fn own(&mut self, d: DeclId) -> DeclStatic {
        match self.decls.get(&d) {
            Some(Slot::Done(s)) => return s.clone(),
            Some(Slot::Busy) => return DeclStatic::default(),
            None => {}
        }
        self.decls.insert(d, Slot::Busy);
        self.prepare(d);
        self.decls.remove(&d);
        self.own_one(d)
    }

    /// Another declaration of this arena: through the query when this
    /// classifier serves it, so that each is classified once.
    #[inline(never)]
    fn same(&mut self, d: DeclId) -> DeclStatic {
        if !self.query {
            return self.own(d);
        }
        if let Some(Slot::Done(s)) = self.decls.get(&d) {
            return s.clone();
        }
        let s = match (self.table.key(d), &self.inst) {
            (Some(k), Some(i)) => match i.generic(k) {
                Some(g) => g,
                None => {
                    let k = i.lift(k).unwrap_or_else(|| k.clone());
                    self.decl_query(k)
                }
            },
            (Some(k), None) => self.decl_query(k.clone()),
            (None, _) => DeclStatic::default(),
        };
        self.decls.insert(d, Slot::Done(s.clone()));
        s
    }

    /// Classify the declarations of this arena that `d` reads, deepest
    /// first and with a stack of its own, so that a chain of declarations
    /// of any length is classified without deep recursion. The walk stops
    /// at declarations classified already.
    #[inline(never)]
    fn prepare(&mut self, d: DeclId) {
        let mut seen: FastSet<DeclId> = FastSet::default();
        seen.insert(d);
        let mut stack = vec![(d, false)];
        while let Some((x, expanded)) = stack.pop() {
            if expanded {
                if x != d {
                    self.same(x);
                }
                continue;
            }
            stack.push((x, true));
            for y in self.reads(x) {
                if !self.classified(y) && seen.insert(y) {
                    stack.push((y, false));
                }
            }
        }
    }

    /// Whether declaration `d` of this arena is classified already, here
    /// or, for a classifier of the query, by the query.
    fn classified(&self, d: DeclId) -> bool {
        if matches!(self.decls.get(&d), Some(Slot::Done(_))) {
            return true;
        }
        self.query
            && self
                .table
                .key(d)
                .is_some_and(|k| match self.inst.as_ref().and_then(|i| i.lift(k)) {
                    Some(l) => is_done(self.db, &l, self.literal),
                    None => is_done(self.db, k, self.literal),
                })
    }

    /// The declarations of this arena that the expressions of declaration
    /// `d` name.
    fn reads(&self, d: DeclId) -> Vec<DeclId> {
        self.db.note_steps("static read", 1);
        let data = self.src.decl(d).clone();
        let mut todo: Vec<ExprId> = match &data {
            DeclData::Object { subtype, init } => std::iter::once(*subtype).chain(*init).collect(),
            DeclData::File { subtype, .. } | DeclData::Subtype(subtype) => vec![*subtype],
            DeclData::Alias {
                subtype, target, ..
            } => subtype.iter().copied().chain([*target]).collect(),
            DeclData::Type(def) => match def {
                HirTypeDef::Range(x) | HirTypeDef::Physical(x) => vec![*x],
                HirTypeDef::Array { indices, element } => indices
                    .iter()
                    .map(|i| match i {
                        hir::Index::Unbounded(x) | hir::Index::Constrained(x) => *x,
                    })
                    .chain([*element])
                    .collect(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let mut out = Vec::new();
        let mut steps = 0;
        while let Some(e) = todo.pop() {
            steps += 1;
            if steps > 10_000 {
                break;
            }
            if let Some(k) = self.res_decl(e)
                && k.arena == self.arena
                && k.instance.is_none()
                && let Some(x) = self.table.find(&k)
                && x != d
            {
                out.push(x);
            }
            stat_all_children(&self.src, e, &mut todo);
        }
        out
    }

    /// The declarations of this arena that declaration `d` is defined
    /// through ([`Self::link_keys`]).
    fn links(&self, d: DeclId) -> Vec<DeclId> {
        self.link_keys(d)
            .iter()
            .filter(|k| k.arena == self.arena && k.instance.is_none())
            .filter_map(|k| self.table.find(k))
            .collect()
    }

    /// The declarations, of any arena or instance, that declaration `d` is
    /// defined through: those named in the expressions [`Self::reads`]
    /// walks, and for a record type those named in the subtypes of its
    /// elements.
    fn link_keys(&self, d: DeclId) -> Vec<DeclKey> {
        let mut todo: Vec<ExprId> = match self.src.decl(d) {
            DeclData::Object { subtype, init } => std::iter::once(*subtype).chain(*init).collect(),
            DeclData::File { subtype, .. } | DeclData::Subtype(subtype) => vec![*subtype],
            DeclData::Alias {
                subtype, target, ..
            } => subtype.iter().copied().chain([*target]).collect(),
            DeclData::Type(def) => match def {
                HirTypeDef::Range(x) | HirTypeDef::Physical(x) => vec![*x],
                HirTypeDef::Array { indices, element } => indices
                    .iter()
                    .map(|i| match i {
                        hir::Index::Unbounded(x) | hir::Index::Constrained(x) => *x,
                    })
                    .chain([*element])
                    .collect(),
                HirTypeDef::Record => {
                    let fields = self.tree.decl(d).region.map(|r| {
                        self.tree
                            .region(r)
                            .entries
                            .iter()
                            .filter_map(|x| match x.kind {
                                hir::EntryKind::Decl(f) => Some(f),
                                _ => None,
                            })
                            .collect::<Vec<_>>()
                    });
                    fields
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(|f| match self.src.decl(f) {
                            DeclData::Object { subtype, .. } => Some(*subtype),
                            _ => None,
                        })
                        .collect()
                }
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let mut out = Vec::new();
        self.keys_in(&mut todo, &mut out);
        out
    }

    /// Add to `out` the declarations named in the expressions `todo`.
    fn keys_in(&self, todo: &mut Vec<ExprId>, out: &mut Vec<DeclKey>) {
        let mut steps = 0;
        while let Some(e) = todo.pop() {
            steps += 1;
            if steps > 10_000 {
                break;
            }
            if let Some(k) = self.res_decl(e) {
                out.push(k);
            }
            stat_all_children(&self.src, e, todo);
        }
    }

    /// Whether declaration `d` of this arena is on a cycle of the
    /// declarations of the arena ([`stat_cycles_query`]).
    fn on_cycle(&self, d: DeclId) -> bool {
        let (file, ast, key) = super::split(self.arena);
        stat_cycles_query(self.db, self.project, file, ast, key)
            .0
            .get(d.0 as usize)
            .copied()
            .unwrap_or(false)
    }

    fn own_one(&mut self, d: DeclId) -> DeclStatic {
        match self.decls.get(&d) {
            Some(Slot::Done(s)) => return s.clone(),
            Some(Slot::Busy) => return DeclStatic::default(),
            None => {
                self.decls.insert(d, Slot::Busy);
            }
        }
        self.db.note_steps("static declaration", 1);
        let mut s = self.compute_decl(d);
        let built = LEVELS_BUILT.with(|n| n.replace(0));
        self.db.note_steps("static element level", built);
        // Only a declaration of unknown class can be defined through a
        // cycle, as every declaration on one is of unknown class.
        if s.subtype == Static::Unknown && self.cyclic(d) {
            s.cyclic = true;
            s.prefix = Static::Unknown;
        }
        self.decls.insert(d, Slot::Done(s.clone()));
        s
    }

    /// Whether declaration `d` of this arena is on a cycle through an
    /// incomplete type, or is defined through a declaration of any arena
    /// or instance that is, a generic type of an instance whose actual is
    /// included.
    fn cyclic(&mut self, d: DeclId) -> bool {
        let keys = self.link_keys(d);
        if keys.is_empty() {
            return false;
        }
        if self.on_cycle(d) {
            return true;
        }
        let own = self.table.key(d).cloned();
        keys.into_iter()
            .any(|k| Some(&k) != own.as_ref() && self.decl(&k).cyclic)
    }

    /// Whether an expression names a declaration that is on a cycle or is
    /// defined through one ([`Self::cyclic`]), as the actual of a generic
    /// type.
    pub(super) fn names_cyclic(&mut self, e: ExprId) -> bool {
        let mut todo = vec![e];
        let mut keys = Vec::new();
        while let Some(x) = todo.pop() {
            if let Some(k) = self.res_decl(x) {
                keys.push(k);
            }
            stat_all_children(&self.src, x, &mut todo);
        }
        keys.iter().any(|k| self.decl(k).cyclic)
    }

    /// The subtype a declaration of this arena declares, as `DeclTy`.
    fn decl_ty(&self, d: DeclId) -> Option<DeclTy> {
        self.table
            .key(d)
            .map(|k| ty::decl_type(self.db, self.project, k))
    }

    /// Whether generic `d` belongs to a package or subprogram whose header
    /// maps its generics (LRM 4.2.1, 4.7).
    fn mapped(&self, d: DeclId) -> bool {
        let list = self.tree.region_of_decl(d);
        self.tree.has_generic_map(list)
            || self
                .tree
                .region(list)
                .parent
                .is_some_and(|p| self.tree.has_generic_map(p))
    }

    /// Whether an object declaration of this arena is of an access type.
    fn access(&self, d: DeclId) -> bool {
        let Some(t) = self.decl_ty(d) else {
            return false;
        };
        t.subtype()
            .and_then(|s| ty::type_def(self.db, self.project, &s.base))
            .is_some_and(|t| t.class() == Class::Access)
    }

    fn compute_decl(&mut self, d: DeclId) -> DeclStatic {
        let decl = self.tree.decl(d).clone();
        let data = self.src.decl(d).clone();
        let (shape, init) = match &data {
            DeclData::Object { subtype, init } => (self.subtype_shape(*subtype), *init),
            DeclData::File { subtype, .. } => (self.subtype_shape(*subtype), None),
            _ => (Shape::default(), None),
        };
        let (sub, open, els) = (shape.class, shape.open, shape.elements);
        let unknown = Static::Unknown;
        let reading = self.literal;
        // The prefix class of an object of subtype class `s`.
        let object = |s: Static| prefix_of(s, reading);
        match &decl.kind {
            // A constant explicitly declared (LRM 9.4.2 b, 9.4.3 e).
            DeclKind::Constant { deferred } => {
                let init = match init {
                    Some(x) if !deferred => self.expr(x),
                    _ => Static::None,
                };
                // The subtype the constant has: the declared one, or for a
                // declared subtype that is not fully constrained, the
                // constraints of its initial value too (LRM 6.4.2.2).
                let have = match (open, deferred) {
                    (Open::Closed, _) => sub,
                    (_, true) => unknown,
                    (_, false) => sub.min(init),
                };
                let value = if *deferred {
                    // At best globally static, with a globally static
                    // subtype (LRM 9.4.3 e).
                    if have >= Static::Global {
                        Static::Global
                    } else {
                        have
                    }
                } else if have == Static::Local && init == Static::Local {
                    Static::Local
                } else if self.dynamic {
                    // A constant of a subprogram is elaborated dynamically
                    // (LRM 14.6), so it is not globally static (LRM 9.4.3).
                    if have == Static::Unknown || init == Static::Unknown {
                        unknown
                    } else {
                        Static::None
                    }
                } else if have == Static::Local && init == Static::Unknown {
                    // Locally static or not, as the initial value is.
                    unknown
                } else if have >= Static::Global {
                    Static::Global
                } else {
                    have
                };
                DeclStatic {
                    cyclic: false,
                    value,
                    subtype: have,
                    open: Open::Closed,
                    prefix: object(have),
                    elements: els.of_object(if *deferred { unknown } else { init }),
                }
            }
            DeclKind::InterfaceObject { list, class, .. } => {
                // The subtype of an interface object that is not fully
                // constrained comes from its actual, not followed here.
                let have = if open == Open::Closed { sub } else { unknown };
                let generic = *list == ListKind::Generic && *class == ObjectClass::Constant;
                let value = if !generic {
                    Static::None
                } else if self.literal.follows() && open == Open::Closed && self.mapped(d) {
                    self.mapped_value(d, have)
                } else if self.literal == Reading::Shared && self.is_shared(d) {
                    // One whose declared subtype is not fully constrained has
                    // no static subtype.
                    match open {
                        Open::Closed => have,
                        _ => Static::None,
                    }
                } else if self.dynamic || self.mapped(d) || open != Open::Closed {
                    // A generic of a subprogram, or of a package or
                    // subprogram whose header maps it, has the class of its
                    // actual (LRM 9.4.2 c); one whose declared subtype is
                    // not fully constrained has its subtype from its
                    // actual. Neither is followed here.
                    unknown
                } else {
                    // A generic constant (LRM 9.4.3 c).
                    have.min(Static::Global)
                };
                let prefix = if *class == ObjectClass::File
                    || (*class == ObjectClass::Variable && self.access(d))
                {
                    unknown
                } else if open == Open::Closed {
                    object(have)
                } else {
                    Static::Global
                };
                DeclStatic {
                    cyclic: false,
                    value,
                    subtype: have,
                    open: Open::Closed,
                    prefix,
                    elements: els.of_object(unknown),
                }
            }
            DeclKind::Signal(_) | DeclKind::Variable { .. } => {
                let init = match init {
                    Some(x) if open != Open::Closed || els != Elements::default() => {
                        Some(self.expr(x))
                    }
                    _ => None,
                };
                let have = match (open, init) {
                    (Open::Closed, _) => sub,
                    (_, Some(i)) => sub.min(i),
                    (_, None) => unknown,
                };
                let init = init.unwrap_or(unknown);
                let prefix = if matches!(decl.kind, DeclKind::Variable { .. }) && self.access(d) {
                    unknown
                } else {
                    object(have)
                };
                DeclStatic {
                    cyclic: false,
                    value: Static::None,
                    subtype: have,
                    open: Open::Closed,
                    prefix,
                    elements: els.of_object(init),
                }
            }
            DeclKind::File => DeclStatic {
                cyclic: false,
                value: Static::None,
                subtype: sub,
                open: Open::Closed,
                prefix: unknown,
                elements: Elements::default(),
            },
            DeclKind::Guard | DeclKind::LoopParameter => DeclStatic {
                cyclic: false,
                value: Static::None,
                subtype: unknown,
                open: Open::Closed,
                prefix: Static::Global,
                elements: Elements::default(),
            },
            // A generate parameter (LRM 9.4.3 d).
            DeclKind::GenerateParameter => DeclStatic {
                cyclic: false,
                value: Static::Global,
                subtype: unknown,
                open: Open::Closed,
                prefix: Static::Global,
                elements: Elements::default(),
            },
            DeclKind::EnumLiteral => DeclStatic {
                cyclic: false,
                value: Static::Local,
                subtype: Static::Local,
                open: Open::Closed,
                prefix: unknown,
                elements: Elements::default(),
            },
            DeclKind::PhysicalUnit { .. } => {
                let value = match self.decl_ty(d) {
                    Some(DeclTy::Unit(t)) if Some(&t) == self.time.as_ref() => Static::Global,
                    Some(DeclTy::Unit(_)) => Static::Local,
                    _ => unknown,
                };
                DeclStatic {
                    cyclic: false,
                    value,
                    subtype: Static::Local,
                    open: Open::Closed,
                    prefix: unknown,
                    elements: Elements::default(),
                }
            }
            // A function: an implicitly defined operation or one of the
            // IEEE packages of LRM 9.4.2 e is locally static, a pure
            // function globally static (LRM 9.4.3 i), an impure function
            // not static. A method is a function like any other.
            DeclKind::Subprogram {
                function: true,
                purity,
                ..
            } => {
                let value = if self
                    .table
                    .key(d)
                    .is_some_and(|k| static_package(self.db, k))
                {
                    Static::Local
                } else if *purity == Some(Purity::Impure) {
                    Static::None
                } else if self.dynamic {
                    // Declared in a subprogram, so elaborated dynamically
                    // (LRM 9.4.3, 14.6). [`Statics`] tells what that means for
                    // a call and for an operator.
                    match self.literal.follows() {
                        true => Static::Global,
                        false => unknown,
                    }
                } else {
                    Static::Global
                };
                DeclStatic {
                    cyclic: false,
                    value,
                    ..DeclStatic::default()
                }
            }
            // An alias of an object (LRM 9.4.2 d, 9.4.3 f): locally static
            // when the aliased name is and the subtype it is seen with is;
            // globally static when the aliased name is.
            DeclKind::Alias { .. } => match &data {
                DeclData::Alias {
                    subtype, target, ..
                } => {
                    let object_alias =
                        matches!(self.decl_ty(d), Some(DeclTy::Alias(ty::AliasTy::Object(_))));
                    if !object_alias {
                        return DeclStatic::default();
                    }
                    // The subtype of the aliased object, which also gives
                    // the index ranges a subtype indication leaves open,
                    // at each level of element subtypes (LRM 6.6.2).
                    let (own, own_elements) = self.object_shape(*target);
                    let (seen, elements) = match subtype {
                        Some(s) => {
                            let s = self.subtype_shape(*s);
                            let c = match s.open {
                                Open::Closed => s.class,
                                _ => s.class.min(own),
                            };
                            (c, s.elements.of_alias(&own_elements))
                        }
                        None => (own, own_elements),
                    };
                    let prefix = self.alias_prefix(seen, *target);
                    let target = self.expr(*target);
                    let value = if target < Static::Global || seen == Static::Local {
                        target
                    } else if seen == Static::Unknown && target == Static::Local {
                        unknown
                    } else {
                        Static::Global
                    };
                    DeclStatic {
                        cyclic: false,
                        value,
                        subtype: seen,
                        open: Open::Closed,
                        prefix,
                        elements,
                    }
                }
                _ => DeclStatic::default(),
            },
            // A record element declaration: the subtype it gives, which the
            // record object constrains where it is not fully constrained
            // (LRM 5.3.3). It is no object, and no attribute prefix itself.
            DeclKind::Field => DeclStatic {
                cyclic: false,
                value: unknown,
                subtype: sub,
                open,
                prefix: unknown,
                elements: els,
            },
            // The actual of a generic type can be a locally static subtype.
            DeclKind::InterfaceType if self.literal == Reading::Shared => DeclStatic {
                subtype: Static::Local,
                prefix: Static::Local,
                ..DeclStatic::default()
            },
            DeclKind::Subtype | DeclKind::Type(_) => {
                let s = match &data {
                    DeclData::Subtype(e) => self.subtype_shape(*e),
                    DeclData::Type(def) => self.type_def(&decl, def),
                    _ => Shape::default(),
                };
                DeclStatic {
                    cyclic: false,
                    value: unknown,
                    subtype: s.class,
                    open: s.open,
                    prefix: if s.open == Open::Closed {
                        object(s.class)
                    } else {
                        Static::Global
                    },
                    elements: s.elements,
                }
            }
            _ => DeclStatic::default(),
        }
    }

    /// The class of the subtype a type declaration declares, and how far
    /// it is from fully constrained: a scalar type by its range, an array
    /// type by its index ranges and element subtype, a record type by its
    /// element subtypes; access and file types are static subtypes (LRM
    /// 9.4.2, 9.4.3).
    fn type_def(&mut self, decl: &hir::Decl, def: &HirTypeDef) -> Shape {
        let (class, open) = match def {
            HirTypeDef::Enumeration => (Static::Local, Open::Closed),
            HirTypeDef::Range(e) | HirTypeDef::Physical(e) => (self.range(*e), Open::Closed),
            HirTypeDef::Array { indices, element } => {
                let e = self.subtype_shape(*element);
                let (mut s, el) = (e.class, e.open);
                let mut open = if el == Open::Closed {
                    Open::Closed
                } else {
                    Open::Deep
                };
                for i in indices {
                    let r = match i {
                        Index::Unbounded(m) => {
                            open = match open {
                                Open::Closed => Open::Index,
                                Open::Deep => Open::Both,
                                o => o,
                            };
                            self.mark_full(*m).0
                        }
                        Index::Constrained(r) => self.range(*r),
                    };
                    s = s.min(r);
                }
                return Shape {
                    class: s,
                    open,
                    elements: Elements::of((e.class, e.open), e.elements),
                    base: None,
                };
            }
            HirTypeDef::Record => {
                let Some(r) = decl.region else {
                    return Shape::default();
                };
                let fields: Vec<DeclId> = self
                    .tree
                    .region(r)
                    .entries
                    .iter()
                    .filter_map(|x| match x.kind {
                        hir::EntryKind::Decl(f) => Some(f),
                        _ => None,
                    })
                    .collect();
                let mut s = Static::Local;
                let mut open = Open::Closed;
                for f in fields {
                    if let DeclData::Object { subtype, .. } = self.src.decl(f).clone() {
                        let (fs, fo) = self.subtype_full(subtype);
                        s = s.min(fs);
                        if fo != Open::Closed {
                            open = Open::Deep;
                        }
                    }
                }
                (s, open)
            }
            HirTypeDef::Access(_) | HirTypeDef::File(_) => (Static::Local, Open::Closed),
            HirTypeDef::Protected => (Static::None, Open::Closed),
            _ => (Static::Unknown, Open::Closed),
        };
        Shape::of(class, open)
    }

    /// A short description of why `e` is not as static as `want`: the
    /// first primary along it that is less static, as `"limit is a
    /// variable"`.
    pub(super) fn why(&mut self, e: ExprId, want: Static) -> Option<String> {
        let mut at = e;
        loop {
            // A call of a function that lowers the class by itself, as an
            // impure method, is the reason, not its prefix.
            let via = match self.fact(at) {
                Fact::Typed(t) => Some(t.via.clone()),
                _ => None,
            };
            if let Some(Via::Overload(ov)) = via {
                let c = self.call(&ov);
                if c < want && c != Static::Unknown {
                    break;
                }
            }
            let next = stat_children(&self.src, at)
                .into_iter()
                .find(|&c| self.expr(c) < want && self.expr(c) != Static::Unknown);
            match next {
                Some(c) => at = c,
                None => break,
            }
        }
        self.describe(at, want)
    }

    /// An attribute name written as a simple name followed by attribute
    /// designators, as `la'element`.
    fn attribute_text(&self, e: ExprId) -> Option<String> {
        match self.src.expr(e) {
            Expr::Name(n) => Some(n.to_string()),
            Expr::Attribute {
                prefix,
                designator: Some(d),
                ..
            } => Some(format!("{}'{d}", self.attribute_text(*prefix)?)),
            _ => None,
        }
    }

    /// Why the primary `e` is not as static as `want`: a constant falls
    /// short of the class required, locally static or static (LRM 9.4.1).
    fn describe(&mut self, e: ExprId, want: Static) -> Option<String> {
        let name = match self.src.expr(e) {
            Expr::Name(n) => n.clone(),
            Expr::Selected {
                suffix: Some(n), ..
            } => n.clone(),
            Expr::Apply { prefix, .. } => match self.src.expr(*prefix) {
                Expr::Name(n)
                | Expr::Selected {
                    suffix: Some(n), ..
                } => {
                    let n = n.clone();
                    return Some(match self.fact(e) {
                        Fact::Typed(t) if matches!(t.via, Via::Overload(_)) => match self.expr(e) {
                            Static::None => format!("{n} is an impure function"),
                            _ => format!("{n} is not a predefined or static IEEE function"),
                        },
                        _ => format!("{n} is not static"),
                    });
                }
                _ => return None,
            },
            // An operator the design declares is not one of LRM 9.4.2 e.
            Expr::Unary { .. } | Expr::Binary { .. } => {
                let Fact::Typed(t) = self.fact(e) else {
                    return None;
                };
                let Via::Overload(Overload::Decl(k)) = &t.via else {
                    return None;
                };
                let op = k.name.clone();
                return Some(match self.expr(e) {
                    Static::None => format!("operator {op} is an impure function"),
                    _ => format!(
                        "operator {op} is user-declared, not predefined or of a static IEEE package"
                    ),
                });
            }
            Expr::External { .. } => {
                return Some("an external name is not a globally static primary".into());
            }
            Expr::Physical { .. } => {
                return Some("a literal of type TIME is only globally static".into());
            }
            Expr::Qualified { mark, .. } => {
                return match self.src.expr(*mark) {
                    Expr::Name(n) => Some(format!("{n} is not a static subtype")),
                    _ => None,
                };
            }
            Expr::Attribute {
                prefix, designator, ..
            } => {
                let named = designator.as_ref().is_some_and(|d| {
                    matches!(d.as_str(), "simple_name" | "instance_name" | "path_name")
                });
                return match (self.src.expr(*prefix), designator) {
                    (Expr::Name(n), Some(d)) if named => Some(format!(
                        "{n} is not an object of a locally static subtype, so {n}'{d} is not locally static"
                    )),
                    (Expr::Name(n), _) => Some(format!("the subtype of {n} is not locally static")),
                    (
                        Expr::Selected {
                            prefix, all: true, ..
                        },
                        _,
                    ) => match self.src.expr(*prefix) {
                        Expr::Name(n) => Some(format!(
                            "the designated subtype of the type of {n} is not locally static"
                        )),
                        _ => None,
                    },
                    (Expr::Attribute { .. }, _) => {
                        let text = self.attribute_text(*prefix)?;
                        Some(format!("the subtype {text} denotes is not locally static"))
                    }
                    // An element, a slice or a record element of an object.
                    (Expr::Apply { .. } | Expr::Selected { .. }, _) => {
                        let prefix = *prefix;
                        let mut root = prefix;
                        loop {
                            root = match self.src.expr(root) {
                                Expr::Apply { prefix: p, .. } => *p,
                                Expr::Selected { prefix: p, .. } if self.record_element(root) => *p,
                                _ => break,
                            };
                        }
                        match self.src.expr(root) {
                            Expr::Name(n) if root != prefix => Some(format!(
                                "the subtype of this part of {n} is not locally static"
                            )),
                            _ => None,
                        }
                    }
                    _ => None,
                };
            }
            _ => return None,
        };
        if let Fact::Typed(t) = self.fact(e)
            && let Via::Overload(Overload::Decl(_)) = t.via
        {
            return Some(match self.expr(e) {
                Static::None => format!("{name} is an impure function"),
                _ => format!("{name} is not a predefined or static IEEE function"),
            });
        }
        let k = self.res_decl(e)?;
        let what = match kind_of(self.db, &k)? {
            DeclKind::Constant { deferred: true } => "a deferred constant",
            // Read with external names as not static, a constant explicitly
            // declared is globally static by its subtype alone (LRM 9.4.3 e).
            DeclKind::Constant { .. } if self.literal == Reading::External => {
                "a constant whose subtype is not globally static"
            }
            DeclKind::Constant { .. } if want == Static::Local => {
                "a constant that is not locally static"
            }
            DeclKind::Constant { .. } => "a constant that is not static",
            DeclKind::Signal(_) => "a signal",
            DeclKind::Variable { .. } => "a variable",
            DeclKind::File => "a file",
            DeclKind::LoopParameter => "a loop parameter",
            DeclKind::GenerateParameter => "a generate parameter",
            DeclKind::Guard => "the signal GUARD",
            DeclKind::InterfaceObject { list, .. } => match list {
                ListKind::Generic => "a generic",
                ListKind::Port => "a port",
                _ => "a parameter",
            },
            DeclKind::Alias { .. } => "an alias of a name that is not static",
            DeclKind::PhysicalUnit { .. } => "a unit of type TIME, only globally static",
            _ => return None,
        };
        Some(format!("{name} is {what}"))
    }
}

/// How far a subtype is from fully constrained once constraint `c` is
/// imposed on a type mark that is `open`.
fn closes(c: &Constraint, open: Open) -> Open {
    match (c, open) {
        (_, Open::Closed) => Open::Closed,
        (Constraint::Array { index: None, .. }, _) => open,
        (Constraint::Array { element: None, .. }, Open::Deep | Open::Both) => Open::Deep,
        _ => Open::Closed,
    }
}

/// The value expression of an actual.
fn actual(a: &crate::hir::Actual) -> Option<ExprId> {
    match a {
        crate::hir::Actual::Expr(x) | crate::hir::Actual::Inertial(x) => Some(*x),
        _ => None,
    }
}

/// The class of an object of a subtype of class `s` as the prefix of an
/// attribute: locally static, or else appropriate for a globally static one
/// (LRM 9.4.2 f, 9.4.3). [`Reading::Followed`] tells it from one of a subtype
/// that can be locally static.
fn prefix_of(s: Static, reading: Reading) -> Static {
    match s {
        Static::Local => s,
        Static::Unknown if reading.follows() => s,
        _ => Static::Global,
    }
}

/// The operands and parts of an expression whose class combines into its
/// own.
fn stat_children(src: &Src, e: ExprId) -> Vec<ExprId> {
    match src.expr(e) {
        // The class of an attribute is not that of its prefix: its
        // parameters are its parts.
        Expr::Attribute { .. } => Vec::new(),
        Expr::Selected { prefix, .. } => vec![*prefix],
        Expr::Apply { prefix, args } => {
            let mut v = vec![*prefix];
            v.extend(args.iter().filter_map(|a| actual(&a.actual)));
            v
        }
        Expr::Qualified { operand, .. } => vec![*operand],
        Expr::Allocator(x) | Expr::Paren(x) => vec![*x],
        Expr::Aggregate(list) => {
            let mut v = Vec::new();
            for a in list {
                for c in a.choices.iter().flatten() {
                    if let crate::hir::Choice::Expr(x) = c {
                        v.push(*x);
                    }
                }
                v.push(a.value);
            }
            v
        }
        Expr::Unary { operand, .. } => vec![*operand],
        Expr::Binary { lhs, rhs, .. } => vec![*lhs, *rhs],
        Expr::Range { left, right, .. } => vec![*left, *right],
        _ => Vec::new(),
    }
}

/// Whether an arena is elaborated dynamically, at each call of a
/// subprogram (LRM 14.6): a subprogram body or a body nested in one.
fn dynamic(db: &dyn Db, arena: Arena) -> bool {
    let mut a = arena;
    for _ in 0..64 {
        match a {
            Arena::Body(BodyId::Subprogram(..)) => return true,
            Arena::Body(_) => match crate::resolve::body_parent(db, a) {
                Some((p, _)) => a = p,
                None => return false,
            },
            Arena::Unit(_) => return false,
        }
    }
    false
}

/// Whether `arena` is that of a subprogram body.
fn is_body(arena: Arena) -> bool {
    matches!(arena, Arena::Body(BodyId::Subprogram(..)))
}

/// Whether `arena` is the package STD.STANDARD.
fn is_standard(db: &dyn Db, arena: Arena) -> bool {
    let Arena::Unit(u) = arena else {
        return false;
    };
    crate::resolve::unit_id(db, u).is_some_and(|id| {
        id.library.as_str() == "std" && id.primary.as_str() == "standard" && id.secondary.is_none()
    })
}

/// Whether `k` is declared in one of the IEEE packages whose operations
/// LRM 9.4.2 e names.
pub(crate) fn static_package(db: &dyn Db, k: &DeclKey) -> bool {
    let Arena::Unit(u) = k.arena else {
        return false;
    };
    let Some(id) = crate::resolve::unit_id(db, u) else {
        return false;
    };
    id.library.as_str() == "ieee"
        && id.secondary.is_none()
        && STATIC_PACKAGES.contains(&id.primary.as_str())
        && k.region.is_empty()
}

/// The report of `downto static`: the report of expression typing with
/// each unit's lines replaced by `START..END TEXT : CLASS` for every typed
/// expression, `KIND NAME : CLASS subtype CLASS` for every constant,
/// generic and object alias, and `KIND NAME : subtype CLASS` for every
/// type and subtype, in source order.
pub fn report(db: &dyn Db, project: Project) -> super::ExprsReport {
    use super::report::{Line, render};
    use crate::db::Origin;
    use crate::index::{UnitSource, file_units};
    let mut out = super::report_with(db, project, false, &[], false);
    let mut lines_of: HashMap<(crate::index::UnitId, Arc<str>), Vec<String>> = HashMap::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        let text = file.text(db);
        for s in file_units(db, file).units() {
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = crate::resolve::unit_id(db, unit) else {
                continue;
            };
            let mut lines: Vec<Line> = Vec::new();
            for arena in super::arenas(db, unit) {
                let classes = arena_static(db, project, arena);
                let inferred = super::infer_arena(db, project, arena);
                let map = match arena {
                    Arena::Unit(u) => hir::decl_exprs_with_source_map(db, u).1,
                    Arena::Body(b) => hir::body_with_source_map(db, b).1,
                };
                for (i, f) in inferred.facts.iter().enumerate() {
                    if !matches!(f, Fact::Typed(_)) {
                        continue;
                    }
                    let Some((start, end, _)) = map.expr_node(ExprId(i as u32)) else {
                        continue;
                    };
                    let class = classes.exprs.get(i).copied().unwrap_or_default();
                    lines.push(Line {
                        start,
                        end,
                        outer: false,
                        order: 0,
                        source: Some(""),
                        what: class.word().to_owned(),
                    });
                }
                let tree = arena_tree(db, arena);
                let (file, ast, key) = super::split(arena);
                let table = crate::resolve::table_query(db, file, ast, key);
                for (i, decl) in tree.decls.iter().enumerate() {
                    let Some(k) = table.key(DeclId(i as u32)) else {
                        continue;
                    };
                    let what = match decl.kind {
                        DeclKind::Constant { .. } => "constant",
                        DeclKind::InterfaceObject {
                            list: ListKind::Generic,
                            ..
                        } => "generic",
                        DeclKind::Alias { .. }
                            if matches!(
                                ty::decl_type(db, project, k),
                                DeclTy::Alias(ty::AliasTy::Object(_))
                            ) =>
                        {
                            "alias"
                        }
                        DeclKind::Subtype => "subtype",
                        DeclKind::Type(_) => "type",
                        _ => continue,
                    };
                    let Some(span) = crate::resolve::decl_span(db, k) else {
                        continue;
                    };
                    let c = classes.decls.get(i).cloned().unwrap_or_default();
                    let class = if matches!(what, "type" | "subtype") {
                        // A subtype that is not fully constrained is not a
                        // static subtype (LRM 9.4.2, 9.4.3).
                        let s = if c.open == Open::Closed {
                            c.subtype
                        } else {
                            Static::None
                        };
                        format!("subtype {}", s.word())
                    } else {
                        format!("{} subtype {}", c.value.word(), c.subtype.word())
                    };
                    lines.push(Line {
                        start: span.range.start,
                        end: span.range.end,
                        outer: false,
                        order: 1,
                        source: None,
                        what: format!("{what} {} : {class}", k.name),
                    });
                }
            }
            lines_of
                .entry((id, file.path(db)))
                .or_default()
                .extend(render(&text, lines));
        }
    }
    for u in &mut out.units {
        u.lines = lines_of
            .remove(&(u.id.clone(), u.path.clone()))
            .unwrap_or_default();
    }
    out
}

/// Push the expressions of constraint `c` onto `out`.
fn constraint_exprs(c: &Constraint, out: &mut Vec<ExprId>) {
    match c {
        Constraint::Range(x) => out.push(*x),
        Constraint::Array { index, element } => {
            out.extend(index.iter().flatten().copied());
            if let Some(c) = element {
                constraint_exprs(c, out);
            }
        }
        Constraint::Record(fields) => {
            for c in fields.iter().filter_map(|(_, c)| c.as_ref()) {
                constraint_exprs(c, out);
            }
        }
    }
}

/// Push every expression directly below `e` onto `out`, the type marks and
/// constraints of subtype indications included.
fn stat_all_children(src: &Src, e: ExprId, out: &mut Vec<ExprId>) {
    match src.expr(e) {
        Expr::Attribute { prefix, .. } => out.push(*prefix),
        Expr::Physical { unit, .. } => out.push(*unit),
        Expr::Qualified { mark, operand } => out.extend([*mark, *operand]),
        Expr::Range { left, right, .. } => out.extend([*left, *right]),
        Expr::Subtype(si) => {
            out.push(si.mark);
            if let Some(c) = &si.constraint {
                constraint_exprs(c, out);
            }
        }
        _ => out.extend(stat_children(src, e)),
    }
}
