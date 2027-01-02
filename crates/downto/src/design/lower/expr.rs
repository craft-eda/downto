//! Expressions as trees (LRM 8, 9): what is not a value is the names, calls,
//! conversions, attributes and aggregates it is made of, each after its
//! operands. A stack of its own holds what is left to do, so the native
//! stack does not grow with the expression.
use super::actual::Converted;
use super::actual::Named;
use super::stmt::Repeated;
use super::subprogram::ELSEWHERE;
use super::*;
use crate::hir::{Actual as HirActual, Assoc, Choice as HirChoice, Expr as HirExpr, ExprId as Hir};
use crate::infer::{Classes, StaticClass, Via};
use crate::ty::Overload;

/// How many expressions around each other are tried for a value in vain
/// before only literals and whole names are: a static expression without a
/// value has a part without one, which each expression around it reads
/// again.
const TRIES: u8 = 8;

/// The predefined attributes of a signal, whose values depend on the
/// simulation (LRM 16.2.4).
const SIGNAL_ATTRIBUTES: [&str; 11] = [
    "delayed",
    "stable",
    "quiet",
    "transaction",
    "event",
    "active",
    "last_event",
    "last_active",
    "last_value",
    "driving",
    "driving_value",
];

/// The predefined attributes of an array that are values (LRM 16.2.3).
pub(super) const ARRAY_ATTRIBUTES: [&str; 6] =
    ["left", "right", "high", "low", "length", "ascending"];

/// The predefined functions of a scalar type (LRM 16.2.2).
const TYPE_FUNCTIONS: [&str; 8] = [
    "image", "value", "pos", "val", "succ", "pred", "leftof", "rightof",
];

/// The expression being lowered with what is left to do for it.
struct Tree<'w> {
    what: &'w str,
    /// The place of the whole, for a part without a text.
    near: SpanId,
    whole: (Arena, Hir),
    /// Where evaluation of the whole stopped.
    stop: Stop,
    todo: Vec<Task>,
    done: Vec<Named>,
    /// The call of a procedure, which is no expression.
    procedure: Option<Call>,
}

/// The state before an expression, to go back to when it turns out unknown.
#[derive(Clone, Copy)]
struct Frame {
    tables: Mark,
    todo: usize,
    done: usize,
    span: SpanId,
    /// Whether it is the whole expression.
    whole: bool,
}

struct Node {
    arena: Arena,
    x: Hir,
    /// The subtype the context gives it (LRM 9.3.3.3).
    hint: Option<Sub>,
    tries: u8,
    /// Its place, where it has one already: that of the whole expression,
    /// which has no value.
    root: Option<SpanId>,
}

enum Task {
    Node(Node),
    /// An index value of the subtype of the index.
    Position(i64, TypeId, SpanId),
    /// The default of a parameter without an actual, in its declaration.
    Default(Frame, DeclKey, Hir, Option<Sub>, Ty),
    /// The element, slice or record element of the name before it.
    Part(Frame, Arena, Hir, u8),
    /// The same once its index values or bounds are there.
    Indexed(Frame, usize),
    Sliced(Frame, Pick),
    /// The alias of the name before it.
    View(Frame, DeclKey),
    /// The object that the access value before it designates.
    Dereference(Frame),
    Call(Frame, Box<Called>),
    Convert(Frame, Box<(Sub, Subtype)>),
    Qualify(Frame, Box<(Sub, Subtype)>),
    /// A conversion or qualification with a subtype of a callee that is known
    /// when it is called, and which of them it is.
    To(Frame, TypeId, bool),
    Attribute(Frame, Name, bool, Ty),
    /// An attribute that is a function of a type, and its result.
    Function(Frame, TypeId, Name, Ty),
    Aggregate(Frame, Box<Listed>),
}

/// A call whose arguments are being lowered.
struct Called {
    callee: SubActual,
    /// Whether it is that of another elaboration of the design entity.
    outside: bool,
    /// Whether it is a method, called with the protected object before the
    /// arguments (LRM 5.6.2).
    method: bool,
    /// The parameters that have an actual or a default.
    given: Vec<bool>,
    /// None for a procedure.
    result: Option<Subtype>,
    /// The type a universal result is converted to implicitly: that of a
    /// quotient of two physical values (LRM 9.3.6).
    converted: Option<Ty>,
    /// The operand types of the predefined operation, with which `&` tells
    /// an element from an array.
    params: Vec<Ty>,
}

/// What an argument of a call is written as.
enum Argument {
    Given(Hir),
    Default(Option<(DeclKey, Hir)>),
    /// `open` for a parameter without a default.
    Missing,
}

/// A parameter of the declaration that a call names.
struct Formal {
    name: Option<Name>,
    subtype: Subtype,
    /// The declaration and its subtype indication and default.
    data: Option<(DeclKey, Hir, Option<Hir>)>,
    default: bool,
}

/// An aggregate whose values are being lowered.
struct Listed {
    ty: Ty,
    /// The subtype of the context, or the first one of the type.
    sub: Sub,
    parts: Vec<Listing>,
}

struct Listing {
    choices: Vec<Pick>,
    /// Whether the value is of the type of the aggregate, and so gives
    /// several of its elements (LRM 9.3.3.3).
    several: bool,
}

/// A choice of an aggregate.
enum Pick {
    Known(Choice),
    Expr,
    Range(Direction),
    /// The range of an array that has none before the design runs: its
    /// dimension and whether it is reversed.
    Attribute(u32, bool),
}

/// How an operator takes its index range from its operands (LRM 9.2).
#[derive(PartialEq)]
enum Shaped {
    Operand,
    Concat,
    Free,
}

fn shaped(name: &str) -> Shaped {
    match name.trim_matches('"') {
        _ if !name.starts_with('"') => Shaped::Free,
        "and" | "or" | "nand" | "nor" | "xor" | "xnor" | "not" | "sll" | "srl" | "sla" | "sra"
        | "rol" | "ror" => Shaped::Operand,
        "&" => Shaped::Concat,
        _ => Shaped::Free,
    }
}

/// What an alias names.
#[derive(Clone)]
pub(super) struct AliasEnd {
    /// The alias that views it, where one gives it other index ranges.
    view: Option<DeclKey>,
    arena: Arena,
    name: Hir,
}

impl<'a> Build<'a> {
    /// The expression `x`, which has no value, as the tree of its parts.
    pub(super) fn tree(
        &mut self,
        arena: Arena,
        x: Hir,
        sub: Option<&Sub>,
        what: &str,
        span: SpanId,
    ) -> R<ExprId> {
        self.stopped_tree(arena, x, sub, Stop::NotStatic(Why::Object), what, span)
    }

    /// The same of one at which evaluation stopped as `stop` says.
    pub(super) fn stopped_tree(
        &mut self,
        arena: Arena,
        x: Hir,
        sub: Option<&Sub>,
        stop: Stop,
        what: &str,
        span: SpanId,
    ) -> R<ExprId> {
        let mut t = Tree {
            what,
            near: span,
            whole: (arena, x),
            stop,
            todo: Vec::new(),
            done: Vec::new(),
            procedure: None,
        };
        t.todo.push(Task::Node(Node {
            arena,
            x,
            hint: sub.cloned(),
            tries: 0,
            root: Some(span),
        }));
        self.run(t)
    }

    /// The condition `x` of the statements of the architecture.
    pub(super) fn condition(&mut self, x: Hir, what: &str) -> R<ExprId> {
        let arena = self.statement_arena();
        let place = self.at_expr(arena, x, self.label);
        match self.converted(arena, x, what, place)? {
            Some(c) => Ok(c),
            None => {
                self.places.pop();
                self.actual(x, None, None, what)
            }
        }
    }

    /// The choice `x` of a case statement or selected assignment, which is
    /// static (LRM 10.9).
    pub(super) fn case_choice(&mut self, arena: Arena, x: Hir) -> R<Result<Choice, Stop>> {
        let ev = self.replay()?.ev(arena);
        let found = ev.generate_choice(x);
        ev.take_issues();
        Ok(match found {
            Ok(eval::GenChoice::Value(v)) => match value(&v) {
                Some(v) => Ok(Choice::Value(v)),
                None => Err(Stop::NotStatic(Why::Unsupported)),
            },
            Ok(eval::GenChoice::Range(r)) => match r.bounds() {
                Some(b) => Ok(Choice::Range(range(&b))),
                None => Err(Stop::NotStatic(Why::Typing)),
            },
            Err(stop) => Err(stop),
        })
    }

    /// A condition with the condition operator applied to it where it is not
    /// of type BOOLEAN (LRM 9.2.9). None where none is.
    fn converted(&mut self, arena: Arena, x: Hir, what: &str, span: SpanId) -> R<Option<ExprId>> {
        let Some(o) = self.conditions(arena).get(&x).cloned() else {
            return Ok(None);
        };
        if self.can_know(arena, x)?
            && let Overload::Implicit(t, i) = &o
        {
            let ops = ty::implicit_ops(self.db, self.project, t);
            let result = ops.get(*i as usize).and_then(|o| o.result.clone());
            let ev = self.replay()?.ev(arena);
            let v = ev.expr_in(x, None);
            let v = v.and_then(|v| ev.apply_implicit(x, t, *i, vec![v]));
            ev.take_issues();
            if let (Ok(v), Some(result)) = (v, result)
                && let Some(v) = value(&v)
            {
                let ty = self.first(&result, what, span)?;
                return Ok(Some(self.expr(ty, ExprKind::Value(v), span)));
            }
        }
        let mut t = Tree {
            what,
            near: span,
            whole: (arena, x),
            stop: Stop::NotStatic(Why::Object),
            todo: Vec::new(),
            done: Vec::new(),
            procedure: None,
        };
        let frame = self.frame(&t, span, true);
        let args = [Assoc {
            formal: None,
            actual: HirActual::Expr(x),
        }];
        self.call(&mut t, frame, arena, (&o, None, None), &args, 0)?;
        self.run(t).map(Some)
    }

    /// The call `x` of a procedure, or why it is not known.
    pub(super) fn procedure_call(
        &mut self,
        arena: Arena,
        x: Hir,
        what: &str,
        span: SpanId,
    ) -> R<Result<Call, UnknownId>> {
        let before = self.mark();
        let mut t = Tree {
            what,
            near: span,
            whole: (arena, x),
            stop: Stop::NotStatic(Why::Object),
            todo: Vec::new(),
            done: Vec::new(),
            procedure: None,
        };
        t.todo.push(Task::Node(Node {
            arena,
            x,
            hint: None,
            tries: 0,
            root: Some(span),
        }));
        self.finish(&mut t)?;
        if let Some(call) = t.procedure {
            return Ok(Ok(call));
        }
        // The expression that stands for it goes, with its parts.
        let unknown = t
            .done
            .pop()
            .map(|e| self.exprs[e.expr.index()].kind.clone());
        Ok(Err(match unknown {
            Some(ExprKind::Unknown(u)) => self.undo_but(&before, u),
            // A call of a function, which is an error (LRM 10.7).
            _ => {
                self.undo(&before);
                let gap = self.read(arena, x, Stop::Failed, None);
                self.unknown(gap, what.to_owned(), span)
            }
        }))
    }

    /// Do what is left to do for `t`.
    fn finish(&mut self, t: &mut Tree<'_>) -> R<()> {
        while let Some(task) = t.todo.pop() {
            self.db.note_steps("design expression", 1);
            self.task(t, task)?;
        }
        Ok(())
    }

    fn run(&mut self, mut t: Tree<'_>) -> R<ExprId> {
        self.finish(&mut t)?;
        match t.done.pop() {
            Some(n) if t.done.is_empty() => Ok(n.expr),
            _ => broken(format!("{} is not one expression", t.what)),
        }
    }

    fn frame(&self, t: &Tree<'_>, span: SpanId, whole: bool) -> Frame {
        Frame {
            tables: self.mark(),
            todo: t.todo.len(),
            done: t.done.len(),
            span,
            whole,
        }
    }

    fn done(&mut self, t: &mut Tree<'_>, ty: Known<TypeId>, kind: ExprKind, span: SpanId) {
        let expr = self.expr(ty, kind, span);
        t.done.push(Named { expr, ty });
    }

    /// The operand lowered last.
    fn operand(&self, t: &mut Tree<'_>) -> R<Named> {
        match t.done.pop() {
            Some(n) => Ok(n),
            None => broken(format!("{} lacks an operand", t.what)),
        }
    }

    /// The expression of `f` is not known because of `u`: what was lowered
    /// of it has no user, and nothing of it is left to do.
    fn give_up(&mut self, t: &mut Tree<'_>, f: Frame, u: UnknownId) {
        t.todo.truncate(f.todo);
        t.done.truncate(f.done);
        let place = self.places[f.span.index()].clone();
        let u = self.undo_but(&f.tables, u);
        let span = match f.span.index() < f.tables.places {
            true => f.span,
            false => self.at(place),
        };
        self.done(t, Known::Unknown(u), ExprKind::Unknown(u), span);
    }

    /// The expression of `f` is not known for the reason `gap`.
    fn stop(&mut self, t: &mut Tree<'_>, f: Frame, gap: Gap) {
        let what = match f.whole {
            true => t.what.to_owned(),
            false => format!("a part of {}", t.what),
        };
        let u = self.unknown(gap, what, f.span);
        self.give_up(t, f, u);
    }

    fn task(&mut self, t: &mut Tree<'_>, task: Task) -> R<()> {
        match task {
            Task::Node(n) => self.node(t, n),
            Task::Position(v, ty, span) => {
                let v = ExprKind::Value(Value::Integer(v));
                self.done(t, Known::Known(ty), v, span);
                Ok(())
            }
            Task::Default(f, key, x, sub, ty) => self.default_argument(t, f, &key, x, sub, &ty),
            Task::Part(f, arena, l, tries) => self.link(t, f, arena, l, tries),
            Task::Indexed(f, n) => {
                let at = t.done.len().saturating_sub(n);
                let indexes = t.done.split_off(at).iter().map(|n| n.expr).collect();
                let prefix = self.operand(t)?;
                let Known::Known(p) = prefix.ty else {
                    return broken(format!("{} indexes no array", t.what));
                };
                let TypeKind::Array { element, .. } = &self.types[p.index()].kind else {
                    return broken(format!("{} indexes no array", t.what));
                };
                let ty = Known::Known(*element);
                let kind = ExprKind::Index {
                    prefix: prefix.expr,
                    indexes,
                };
                self.done(t, ty, kind, f.span);
                Ok(())
            }
            Task::Sliced(f, pick) => {
                let range = match pick {
                    Pick::Attribute(dimension, reverse) => {
                        let of = self.operand(t)?;
                        DynamicRange::Attribute {
                            prefix: self.through_access(of).expr,
                            dimension,
                            reverse,
                        }
                    }
                    Pick::Range(direction) => {
                        let right = self.operand(t)?.expr;
                        DynamicRange::Bounds {
                            left: self.operand(t)?.expr,
                            direction,
                            right,
                        }
                    }
                    _ => return broken(format!("{} is a slice without a range", t.what)),
                };
                let prefix = self.operand(t)?;
                let Known::Known(p) = prefix.ty else {
                    return broken(format!("{} is a slice of no array", t.what));
                };
                let ty = Known::Known(self.ranged(p, IndexRange::Open));
                let kind = ExprKind::Slice {
                    prefix: prefix.expr,
                    range: Bounds::Dynamic(range),
                };
                self.done(t, ty, kind, f.span);
                Ok(())
            }
            Task::View(f, alias) => {
                let n = self.operand(t)?;
                let what = t.what;
                if self.failed_alias(&alias)? {
                    let gap = Gap::Stopped {
                        key: alias,
                        stop: Stop::Failed,
                        subtype: false,
                        maps: None,
                    };
                    self.stop(t, f, gap);
                    return Ok(());
                }
                let n = self.view(&alias, n, what, f.span)?;
                t.done.push(n);
                Ok(())
            }
            Task::Dereference(f) => {
                let n = self.operand(t)?;
                match (self.dereference(n, f.span), n.ty) {
                    (Some(n), _) => t.done.push(n),
                    (None, Known::Unknown(u)) => self.give_up(t, f, u),
                    (None, Known::Known(_)) => {
                        return broken(format!("{} dereferences no access value", t.what));
                    }
                }
                Ok(())
            }
            Task::Call(f, c) => self.called(t, f, *c),
            Task::Convert(f, m) => {
                let n = self.operand(t)?;
                let ty = self.conversion_type(&m.0, &m.1, n.ty, t.what, f.span)?;
                self.done(t, ty, ExprKind::Convert(n.expr), f.span);
                Ok(())
            }
            Task::Qualify(f, m) => {
                let n = self.operand(t)?;
                let ty = match (closed(&m.0), n.ty) {
                    (false, Known::Known(p)) => {
                        let same = self.opened(p);
                        Known::Known(self.intern(same))
                    }
                    _ => self.shown(&m.0, &m.1, t.what, f.span)?,
                };
                self.done(t, ty, ExprKind::Qualify(n.expr), f.span);
                Ok(())
            }
            Task::To(f, to, qualified) => {
                let x = self.operand(t)?.expr;
                let kind = match qualified {
                    true => ExprKind::Qualify(x),
                    false => ExprKind::Convert(x),
                };
                self.done(t, Known::Known(to), kind, f.span);
                Ok(())
            }
            Task::Attribute(f, attribute, argued, ty) => {
                let argument = match argued {
                    true => Some(self.operand(t)?.expr),
                    false => None,
                };
                let prefix = self.operand(t)?;
                // The prefix is the object an access value designates (LRM 8.6).
                let prefix = self.through_access(prefix);
                // One with the value of a composite signal has its subtype.
                let composite = matches!(
                    self.definition(&ty),
                    Some(ty::TypeKind::Array { .. } | ty::TypeKind::Record { .. })
                );
                let ty = match composite {
                    true => prefix.ty,
                    false => self.first(&ty, t.what, f.span)?,
                };
                let kind = ExprKind::Attribute {
                    prefix: prefix.expr,
                    attribute,
                    argument,
                };
                self.done(t, ty, kind, f.span);
                Ok(())
            }
            Task::Function(f, of, attribute, ty) => {
                let x = self.operand(t)?.expr;
                let ty = self.first(&ty, t.what, f.span)?;
                let callee = Callee::Operation(Operation::Attribute { of, attribute });
                let call = Call {
                    callee,
                    object: None,
                    arguments: vec![Some(x)],
                };
                self.done(t, ty, ExprKind::Call(call), f.span);
                Ok(())
            }
            Task::Aggregate(f, l) => self.listed(t, f, *l),
        }
    }

    /// Whether elaboration stopped at the alias `key` of the architecture or
    /// entity, which then views no object.
    fn failed_alias(&mut self, key: &DeclKey) -> R<bool> {
        // In a callee the view can be known only when it is called.
        if self.is_inside() {
            return Ok(false);
        }
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        let has_none = ev.env_alias(key).is_none()
            && matches!(
                ev.decl_value(key),
                DeclVal::None | DeclVal::Object(Err(_)) | DeclVal::Deferred(_)
            )
            && !eval::library_key(self.db, key);
        // One of an external constant has its value in the hierarchy alone.
        Ok(has_none && {
            let target = self.alias_target(key)?.1;
            let bound = self.external_bound(key.arena, target)?;
            !bound.is_some_and(|b| matches!(b.what, eval::ExtWhat::Constant(_)))
        })
    }

    /// The static class of `x` (LRM 9.4).
    pub(super) fn class(&mut self, arena: Arena, x: Hir) -> StaticClass {
        let (db, project) = (self.db, self.project);
        let new = || Classes::new(db, project, arena);
        self.classes.entry(arena).or_insert_with(new).expr(x)
    }

    /// The static class of the discrete range `x`.
    pub(super) fn range_class(&mut self, arena: Arena, x: Hir) -> StaticClass {
        let (db, project) = (self.db, self.project);
        let new = || Classes::new(db, project, arena);
        self.classes.entry(arena).or_insert_with(new).range(x)
    }

    /// The conditions of `arena` that are not of type BOOLEAN.
    fn conditions(&mut self, arena: Arena) -> Rc<FastMap<Hir, Overload>> {
        let (db, project) = (self.db, self.project);
        let new = || {
            let typed = crate::infer::infer_arena(db, project, arena);
            Rc::new(typed.conditions.iter().cloned().collect())
        };
        self.conditions.entry(arena).or_insert_with(new).clone()
    }

    fn node(&mut self, t: &mut Tree<'_>, n: Node) -> R<()> {
        let Node {
            arena,
            mut x,
            hint,
            mut tries,
            root,
        } = n;
        let ev = self.replay()?.ev(arena);
        let mut expr = ev.expr_of(x);
        while let HirExpr::Paren(y) = expr {
            x = y;
            expr = ev.expr_of(x);
        }
        let (ty, via) = (ev.seen_type(x), ev.seen_via(x));
        if let Some(v) = &self.port_value
            && v.at == (arena, x)
        {
            t.done.push(v.named);
            return Ok(());
        }
        let before = self.frame(t, t.near, root.is_some());
        let span = match root {
            Some(s) => s,
            None => self.at_expr(arena, x, t.near),
        };
        let f = Frame { span, ..before };
        let (Some(ty), Some(via)) = (ty, via) else {
            if root.is_some() && self.replay()?.ev(arena).is_untyped_object(x) {
                return self.names(t, f, arena, x, tries, Stop::NotStatic(Why::Typing));
            }
            // An error in the whole can leave a part of it without a type.
            let whole = (t.whole.0, Loc::Expr(t.whole.1));
            let gap = Gap::Read {
                at: vec![(arena, Loc::Expr(x)), whole],
                around: None,
                stop: Stop::NotStatic(Why::Typing),
                limit: None,
            };
            self.stop(t, f, gap);
            return Ok(());
        };
        let leaf = matches!(
            (&expr, &via),
            (HirExpr::Literal(_) | HirExpr::Physical { .. }, _)
                | (
                    HirExpr::Name(_) | HirExpr::Selected { .. },
                    Via::Value | Via::Overload(_)
                )
        );
        let mut stop = match root {
            Some(_) => t.stop,
            None => Stop::NotStatic(Why::Object),
        };
        if root.is_none()
            && (leaf || tries < TRIES)
            && !self.whole_constant(arena, x)?
            && self.can_know(arena, x)?
        {
            match self.known(arena, x, hint.as_ref())? {
                Ok((v, s)) => {
                    let ty = match &s {
                        Some(s) => self.shown(s, &Subtype::of(ty), t.what, span)?,
                        None => self.first(&ty, t.what, span)?,
                    };
                    self.done(t, ty, ExprKind::Value(v), span);
                    return Ok(());
                }
                Err(s) => stop = s,
            }
            tries += 1;
        }
        match (expr, via) {
            (HirExpr::External { .. }, _) => match self.external(arena, x, t.what, span)? {
                Ok(n) => t.done.push(n),
                Err(gap) => self.stop(t, f, gap),
            },
            (HirExpr::Name(_) | HirExpr::Selected { .. }, Via::Value)
            | (_, Via::Index | Via::Slice | Via::Element(_)) => {
                return self.names(t, f, arena, x, tries, stop);
            }
            // An enumeration literal is its position (LRM 5.2.2.1), also where
            // its type is not evaluated. One at which evaluation fails is an error.
            (_, Via::Overload(Overload::Decl(k)))
                if stop != Stop::Failed && matches!(self.decl_type(&k), DeclTy::Literal(_)) =>
            {
                let position = match self.definition(&ty) {
                    Some(ty::TypeKind::Enumeration { literals }) => {
                        literals.iter().position(|l| *l == k.name)
                    }
                    _ => None,
                };
                let shown = self.first(&ty, t.what, span)?;
                match (position, shown) {
                    (Some(n), Known::Known(_)) => {
                        let v = ExprKind::Value(Value::Integer(n as i64));
                        self.done(t, shown, v, span);
                    }
                    (_, Known::Unknown(u)) => self.give_up(t, f, u),
                    (None, _) => return broken(format!("{} is no literal of its type", k.name)),
                }
            }
            (HirExpr::Name(_) | HirExpr::Selected { .. }, Via::Overload(o)) => {
                return self.call(t, f, arena, (&o, Some(x), Some(ty)), &[], tries);
            }
            (HirExpr::Unary { operand, .. }, Via::Overload(o)) => {
                return self.call(
                    t,
                    f,
                    arena,
                    (&o, None, Some(ty)),
                    &[positional(operand)],
                    tries,
                );
            }
            (HirExpr::Binary { lhs, rhs, .. }, Via::Overload(o)) => {
                let args = [positional(lhs), positional(rhs)];
                return self.call(t, f, arena, (&o, None, Some(ty)), &args, tries);
            }
            (HirExpr::Apply { prefix, args }, Via::Overload(o)) => {
                return self.call(t, f, arena, (&o, Some(prefix), Some(ty)), &args, tries);
            }
            (HirExpr::Apply { prefix, args }, Via::Conversion) => {
                let operand = match args.as_slice() {
                    [
                        Assoc {
                            actual: HirActual::Expr(x),
                            ..
                        },
                    ] => *x,
                    _ => return broken(format!("{} converts no expression", t.what)),
                };
                match self.mark_of(arena, prefix)? {
                    Ok(m) => {
                        t.todo.push(Task::Convert(f, Box::new(m)));
                        t.todo.push(inner(arena, operand, None, tries));
                    }
                    Err(_) if let Some(to) = self.dynamic_mark(arena, prefix)? => {
                        t.todo.push(Task::To(f, to, false));
                        t.todo.push(inner(arena, operand, None, tries));
                    }
                    Err(stop) => {
                        let gap = self.read(arena, prefix, stop, None);
                        self.stop(t, f, gap);
                    }
                }
            }
            (HirExpr::Qualified { mark, operand }, _) => match self.mark_of(arena, mark)? {
                Ok(m) => {
                    let hint = Some(m.0.clone());
                    t.todo.push(Task::Qualify(f, Box::new(m)));
                    t.todo.push(inner(arena, operand, hint, tries));
                }
                Err(_) if let Some(to) = self.dynamic_mark(arena, mark)? => {
                    t.todo.push(Task::To(f, to, true));
                    t.todo.push(inner(arena, operand, None, tries));
                }
                Err(stop) => {
                    let gap = self.read(arena, mark, stop, None);
                    self.stop(t, f, gap);
                }
            },
            (HirExpr::Attribute { .. }, Via::Attribute(name)) => {
                return self.attribute(t, f, arena, (x, None), (name, ty), (tries, stop));
            }
            (HirExpr::Apply { prefix, args }, Via::Attribute(name)) => {
                let argument = match args.as_slice() {
                    [
                        Assoc {
                            actual: HirActual::Expr(x),
                            ..
                        },
                    ] => Some(*x),
                    _ => None,
                };
                return self.attribute(t, f, arena, (prefix, argument), (name, ty), (tries, stop));
            }
            (HirExpr::Aggregate(list), _) => {
                return self.aggregate(t, f, (arena, x), &list, ty, hint, tries);
            }
            (HirExpr::Literal(hir::Literal::Null), _) => match self.first(&ty, t.what, span)? {
                Known::Unknown(u) => self.give_up(t, f, u),
                ty => self.done(t, ty, ExprKind::Value(Value::Null), span),
            },
            (HirExpr::Selected { prefix, .. }, Via::Dereference) => {
                t.todo.push(Task::Dereference(f));
                t.todo.push(inner(arena, prefix, None, tries));
            }
            (HirExpr::Allocator(_), _) => {
                let gap = Gap::Unsupported("reads or makes an access value, which is not lowered");
                self.stop(t, f, gap);
            }
            _ => {
                let gap = match self.untyped(arena, &ty)? {
                    Some(gap) => gap,
                    None => self.read(arena, x, stop, None),
                };
                self.stop(t, f, gap);
            }
        }
        Ok(())
    }

    /// Why the type `ty` of an expression is not evaluated, if it is not.
    fn untyped(&mut self, arena: Arena, ty: &Ty) -> R<Option<Gap>> {
        let Ty::Decl(k) = ty else {
            return Ok(None);
        };
        let ev = self.replay()?.ev(arena);
        let first = ev.first_subtype(ty);
        ev.take_issues();
        Ok(first.err().map(|stop| self.stopped(k, stop, false)))
    }

    /// Whether `x` names a whole constant of a composite type, whose entry
    /// has the value once.
    fn whole_constant(&mut self, arena: Arena, x: Hir) -> R<bool> {
        let (db, project) = (self.db, self.project);
        let ev = self.replay()?.ev(arena);
        if ev.seen_via(x) != Some(Via::Value) {
            return Ok(false);
        }
        let constant = ev.seen_decl(x).is_some_and(|k| {
            matches!(
                ty::decl_kind(db, &k),
                Some(
                    DeclKind::Constant { .. }
                        | DeclKind::InterfaceObject {
                            class: hir::ObjectClass::Constant,
                            ..
                        }
                )
            )
        });
        Ok(constant
            && ev.seen_type(x).is_some_and(|t| {
                matches!(
                    ty::type_def(db, project, &t).map(|d| d.kind),
                    Some(ty::TypeKind::Array { .. } | ty::TypeKind::Record { .. })
                )
            }))
    }

    /// The value of `x` as one of the subtype `hint`, and its subtype unless
    /// that is the first one of its type. One that does not belong to `hint`
    /// is an error only where it is evaluated, and is the value it is.
    #[allow(clippy::type_complexity)]
    fn known(
        &mut self,
        arena: Arena,
        x: Hir,
        hint: Option<&Sub>,
    ) -> R<Result<(Value, Option<Sub>), Stop>> {
        let ev = self.replay()?.ev(arena);
        let found = (|| {
            let first = match ev.seen_type(x) {
                Some(t) => ev.first_subtype(&t)?,
                None => return Err(Stop::NotStatic(Why::Typing)),
            };
            let v = ev.expr_in(x, Some(hint.unwrap_or(&first)))?;
            let (v, s) = match hint.map(|h| ev.convert_to(x, v.clone(), h)) {
                Some(Ok((v, s))) => (v, s),
                _ => (v, first.clone()),
            };
            let s = match (&s, &first) {
                (Sub::Scalar(a), Sub::Scalar(b)) if a.range == b.range => None,
                (Sub::Other(_), _) => None,
                _ => Some(constrained(&s, &v)),
            };
            match value(&v) {
                Some(v) => Ok((v, s)),
                None => Err(Stop::NotStatic(Why::Unsupported)),
            }
        })();
        ev.take_issues();
        Ok(found)
    }

    /// The entry of the subtype of an expression: an index range that only
    /// its value gives is open.
    pub(super) fn shown(
        &mut self,
        s: &Sub,
        d: &Subtype,
        what: &str,
        span: SpanId,
    ) -> R<Known<TypeId>> {
        let mut holder = Holder::new(what, span);
        holder.free = true;
        self.subtype(s, d, &mut holder)
    }

    /// The entry of the first subtype of `t`.
    pub(super) fn first(&mut self, t: &Ty, what: &str, span: SpanId) -> R<Known<TypeId>> {
        self.marked(&Subtype::of(t.clone()), what, span)
    }

    /// The entry of the subtype `d`, a type or type mark.
    pub(super) fn marked(&mut self, d: &Subtype, what: &str, span: SpanId) -> R<Known<TypeId>> {
        let scope = self.scope.as_ref().map_or(0, |s| Arc::as_ptr(s) as usize);
        let key = (scope, d.clone());
        let library = match (&d.mark, &d.base) {
            // What a callee of an instance declares is another type in each.
            (Some(k), _) | (None, Ty::Decl(k)) => {
                self.held_by(k) == 0 && eval::library_key(self.db, k)
            }
            _ => true,
        };
        let marks = match library {
            true => &self.marks,
            false => &self.own_marks,
        };
        if let Some((_, t)) = marks.get(&key) {
            return Ok(Known::Known(*t));
        }
        let known = self.unknowns.len();
        let ty = match self.sub_of(d)? {
            Ok(s) => self.shown(&s, d, what, span)?,
            Err(_) if (d.mark.as_ref()).is_some_and(|k| self.dynamics.contains_key(k)) => {
                match d.mark.as_ref().and_then(|k| self.dynamics.get(k)) {
                    Some(t) => return Ok(Known::Known(*t)),
                    None => return broken("a subtype has no entry"),
                }
            }
            Err(stop) => {
                let gap = match (&d.mark, &d.base) {
                    (Some(k), _) | (None, Ty::Decl(k)) => self.stopped(k, stop, false),
                    _ => Gap::Unsupported("is of a type that is not evaluated"),
                };
                let what = format!("the subtype of {what}");
                Known::Unknown(self.unknown(gap, what, span))
            }
        };
        if let Known::Known(t) = ty
            && self.unknowns.len() == known
        {
            let marks = match library {
                true => &mut self.marks,
                false => &mut self.own_marks,
            };
            marks.insert(key.clone(), (self.scope.clone(), t));
            self.log.push(Logged::Mark(Box::new(key)));
        }
        Ok(ty)
    }

    /// The evaluated subtype `d`, a type or type mark.
    pub(super) fn sub_of(&mut self, d: &Subtype) -> R<Result<Sub, Stop>> {
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        let sub = match &d.mark {
            None => ev.first_subtype(&d.base),
            Some(k) => match ev.decl_value(k) {
                DeclVal::Subtype(s) => s,
                DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
                _ => Err(Stop::NotStatic(Why::Typing)),
            },
        };
        ev.take_issues();
        Ok(sub)
    }

    /// The subtype the type mark `m` denotes, evaluated and as typing has
    /// it.
    #[allow(clippy::type_complexity)]
    pub(super) fn mark_of(&mut self, arena: Arena, m: Hir) -> R<Result<(Sub, Subtype), Stop>> {
        let ev = self.replay()?.ev(arena);
        let sub = ev.indication(m);
        ev.take_issues();
        let named = ev.seen_decl(m);
        let sub = match sub {
            Ok(s) => s,
            Err(stop) => return Ok(Err(stop)),
        };
        let d = match named {
            Some(k) => match self.decl_type(&k) {
                DeclTy::Type(_) => Subtype {
                    mark: Some(k.clone()),
                    ..Subtype::of(Ty::Decl(k))
                },
                DeclTy::Subtype(s) => Subtype {
                    mark: Some(k),
                    ..Subtype::of(s.base)
                },
                DeclTy::Alias(AliasTy::Type { subtype, .. }) => subtype,
                _ => return Ok(Err(Stop::NotStatic(Why::Typing))),
            },
            // The base type of a type mark.
            None => Subtype::of(sub.ty().clone()),
        };
        Ok(Ok((sub, d)))
    }

    /// The entry of the subtype that `m` denotes, where it is declared in a
    /// callee and known only when that is called.
    fn dynamic_mark(&mut self, arena: Arena, m: Hir) -> R<Option<TypeId>> {
        let named = self.replay()?.ev(arena).seen_decl(m);
        Ok(named.and_then(|k| self.dynamics.get(&k).copied()))
    }

    /// The array subtype `t` with another range of its first index.
    fn ranged(&mut self, t: TypeId, range: IndexRange) -> TypeId {
        let mut ty = self.types[t.index()].clone();
        if let TypeKind::Array { indexes, .. } = &mut ty.kind
            && let Some(i) = indexes.first_mut()
            && i.range != range
        {
            i.range = range;
            ty.mark = None;
        }
        self.intern(ty)
    }

    /// The same in place of `t`, whose entry goes if it came last and after
    /// `before`: nothing else has it then.
    fn replaced(&mut self, before: &Mark, t: TypeId, range: IndexRange) -> TypeId {
        let mut ty = self.types[t.index()].clone();
        match &mut ty.kind {
            TypeKind::Array { indexes, .. } if indexes[0].range != range => {
                indexes[0].range = range;
                ty.mark = None;
            }
            _ => return t,
        }
        self.drop_last(before, t);
        self.intern(ty)
    }

    /// Take out the types that came after `before`: what they were made for has
    /// others in their place.
    pub(super) fn drop_types(&mut self, before: &Mark) {
        if self.types.len() == before.types {
            return;
        }
        self.differ.clear();
        self.accesses.forget(
            before.types,
            self.types.get(before.types..).unwrap_or_default(),
        );
        for t in self.types.drain(before.types..) {
            unlist(&mut self.interned, t, before.types);
        }
        for k in self.kept.drain(before.subtypes..) {
            self.subtypes.remove(&k);
        }
        let later = self.log.split_off(before.log);
        for l in later {
            match l {
                Logged::Mark(k) => {
                    self.marks.remove(&k);
                    self.own_marks.remove(&k);
                }
                l => self.log.push(l),
            }
        }
    }

    /// Take out the entry `t` if it came last and after `before`: what it was
    /// made for has another in its place.
    fn drop_last(&mut self, before: &Mark, t: TypeId) {
        if t.index() >= before.types && t.index() + 1 == self.types.len() {
            self.differ.clear();
            if let Some(old) = self.types.pop() {
                self.accesses.forget(t.index(), std::slice::from_ref(&old));
                unlist(&mut self.interned, old, t.index());
            }
            while self.log.len() > before.log
                && let Some(Logged::Mark(k)) = self.log.last()
                && (self.marks.get(k).or_else(|| self.own_marks.get(k))).is_some_and(|m| m.1 == t)
            {
                self.marks.remove(k);
                self.own_marks.remove(k);
                self.log.pop();
            }
            while self.kept.len() > before.subtypes
                && let Some(k) = self.kept.last()
                && self.subtypes.get(k).is_some_and(|s| s.2 == t)
            {
                self.subtypes.remove(k);
                self.kept.pop();
            }
        }
    }

    /// The range of the first index of an array subtype.
    pub(super) fn array_type(&self, t: &Known<TypeId>) -> Option<IndexRange> {
        let Known::Known(t) = t else {
            return None;
        };
        match &self.types[t.index()].kind {
            TypeKind::Array { indexes, .. } => indexes.first().map(|i| i.range),
            _ => None,
        }
    }

    /// The index range of `len` elements from the left bound of the index
    /// subtype of the array type `t` on, or from that of `of`.
    fn counted(&mut self, t: &Ty, of: Option<Range>, len: u128) -> R<IndexRange> {
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        let found = (|| {
            let first = ev.first_subtype(t).ok()?;
            let index = first.array()?.index.first()?.clone();
            let base = ev.base_scalar(&index.ty).ok()?.range.bounds()?;
            let own = index.range.bounds()?;
            let (left, dir) = match of {
                Some(r) if r.direction == Direction::To => (r.left, Dir::To),
                Some(r) => (r.left, Dir::Downto),
                None => (own.left, own.dir),
            };
            let len = usize::try_from(len).ok()?;
            eval::ops::positional(left, dir, len, (base.left, base.right)).ok()
        })();
        Ok(found.map_or(IndexRange::Open, |b| IndexRange::Static(range(&b))))
    }

    /// The names of `x`: an object or value and its parts, through the
    /// aliases on the way (LRM 6.6.2, 8). Each alias stands after what it
    /// names, so the names end.
    fn names(
        &mut self,
        t: &mut Tree<'_>,
        f: Frame,
        arena: Arena,
        x: Hir,
        tries: u8,
        stop: Stop,
    ) -> R<()> {
        // The parts of each name, the outermost name first, and the alias
        // that is its prefix.
        let mut aliases: Vec<(Arena, Vec<Hir>, Option<DeclKey>)> = Vec::new();
        let (mut arena, mut x, whole) = (arena, x, (arena, x));
        let (root, links) = loop {
            let ev = self.replay()?.ev(arena);
            let (root, links) = ev.parts(x);
            let key = match ev.seen_via(root) {
                Some(Via::Value) if !matches!(ev.expr_of(root), HirExpr::External { .. }) => {
                    ev.seen_decl(root)
                }
                None if ev.is_untyped_object(root) => ev.seen_decl(root),
                _ => None,
            };
            let Some(key) = key else {
                if (arena, root) == whole {
                    let gap = self.read(arena, root, stop, None);
                    self.stop(t, f, gap);
                    return Ok(());
                }
                let outside = matches!(ev.expr_of(root), HirExpr::External { .. });
                if !outside && !aliases.is_empty() {
                    let gap = self.read(arena, root, stop, None);
                    self.stop(t, f, gap);
                    return Ok(());
                }
                break (Err(root), links);
            };
            if !matches!(ty::decl_kind(self.db, &key), Some(DeclKind::Alias { .. })) {
                break (Ok(key), links);
            }
            self.db.note_steps("design alias", 1);
            if key.instance.is_some() {
                let gap =
                    Gap::Unsupported("is an alias of a package instance, which is not followed");
                self.stop(t, f, gap);
                return Ok(());
            }
            let end = match self.is_inside() {
                true => self.alias_end(&key)?,
                false => AliasEnd {
                    view: Some(key.clone()),
                    arena: key.arena,
                    name: self.alias_target(&key)?.1,
                },
            };
            aliases.push((arena, links, end.view));
            (arena, x) = (end.arena, end.name);
        };
        let mut ops: Vec<Task> = Vec::with_capacity(links.len());
        ops.extend(links.into_iter().map(|l| Task::Part(f, arena, l, tries)));
        while let Some((arena, links, alias)) = aliases.pop() {
            ops.extend(alias.map(|a| Task::View(f, a)));
            ops.extend(links.into_iter().map(|l| Task::Part(f, arena, l, tries)));
        }
        t.todo.extend(ops.into_iter().rev());
        match root {
            Ok(key) => {
                let object = match ty::decl_type(self.db, self.project, &key) {
                    DeclTy::Object(_) => true,
                    DeclTy::Untyped(_) => matches!(self.decl_type(&key), DeclTy::Object(_)),
                    _ => false,
                };
                if !object {
                    let gap = self.read(arena, x, stop, None);
                    self.stop(t, f, gap);
                    return Ok(());
                }
                let n = self.object_name(&key, f.span)?;
                t.done.push(n);
            }
            Err(root) => {
                let ev = self.replay()?.ev(arena);
                if !matches!(ev.expr_of(root), HirExpr::External { .. }) {
                    t.todo.push(inner(arena, root, None, tries));
                    return Ok(());
                }
                match self.external(arena, root, t.what, f.span)? {
                    Ok(n) => t.done.push(n),
                    Err(gap) => self.stop(t, f, gap),
                }
            }
        }
        Ok(())
    }

    /// The subtype indication and the name of the alias `key` of an object.
    pub(super) fn alias_target(&mut self, key: &DeclKey) -> R<(Option<Hir>, Hir)> {
        let (source, d) = self.declaration_of(key)?;
        match source.data().get(d.0 as usize) {
            Some(DeclData::Alias {
                subtype, target, ..
            }) => Ok((*subtype, *target)),
            _ => broken(format!("alias {} names nothing", key.name)),
        }
    }

    /// What the alias `key` names, past the aliases on the way that have no
    /// part in how it views that: an index range that a subtype indication
    /// defines takes the place of the one before, and one it leaves open or
    /// does not have is that of the object (LRM 6.6.2). Each alias is looked
    /// at once.
    fn alias_end(&mut self, key: &DeclKey) -> R<AliasEnd> {
        let mut way = Vec::new();
        let mut next = Some(key.clone());
        let mut end: Option<AliasEnd> = None;
        while let Some(k) = next.take() {
            if let Some(e) = self.alias_ends.get(&k) {
                end = Some(e.clone());
                break;
            }
            self.db.note_steps("design alias", 1);
            let (subtype, name) = self.alias_target(&k)?;
            let ev = self.replay()?.ev(k.arena);
            let (root, links) = ev.parts(name);
            if links.is_empty() && ev.seen_via(root) == Some(Via::Value) {
                next = ev.seen_decl(root).filter(|o| {
                    o.instance.is_none()
                        && matches!(ty::decl_kind(self.db, o), Some(DeclKind::Alias { .. }))
                });
            }
            way.push((k, subtype, name));
        }
        while let Some((k, subtype, name)) = way.pop() {
            let whole = |view| AliasEnd {
                view,
                arena: k.arena,
                name,
            };
            let own = Some(k.clone());
            let e = match (
                end.take(),
                subtype.map(|x| self.defines(&k, x)).transpose()?,
            ) {
                (Some(e), None | Some(Some(false))) => e,
                (None, None | Some(Some(false))) => whole(None),
                (Some(e), Some(Some(true))) => AliasEnd { view: own, ..e },
                (_, Some(_)) => whole(own),
            };
            self.alias_ends.insert(k, e.clone());
            end = Some(e);
        }
        match end {
            Some(e) => Ok(e),
            None => broken(format!("alias {} has no end", key.name)),
        }
    }

    /// Whether the subtype indication `x` of the alias `key` defines every
    /// index range, or none; None for one that defines some.
    fn defines(&mut self, key: &DeclKey, x: Hir) -> R<Option<bool>> {
        let DeclTy::Alias(AliasTy::Object(s)) = self.decl_type(key) else {
            return Ok(None);
        };
        let ev = self.replay()?.ev(key.arena);
        let named = match ev.expr_of(x) {
            HirExpr::Subtype(_) => None,
            _ => ev.seen_decl(x),
        };
        if let Some(k) = named
            && let DeclTy::Type(t) = self.decl_type(&k)
            && let ty::TypeKind::Array {
                constrained: false, ..
            } = t.kind
        {
            return Ok(Some(false));
        }
        let mut of_key = |k: &DeclKey| self.decl_type(k);
        let all = match ty::fully_constrained(&s, &mut of_key) {
            // The index range is an attribute.
            None => ty::element_subtype(&s, &mut of_key)
                .and_then(|e| ty::fully_constrained(&e, &mut of_key)),
            known => known,
        };
        Ok(all.filter(|all| *all))
    }

    /// The part `l` of the name before it.
    fn link(&mut self, t: &mut Tree<'_>, f: Frame, arena: Arena, l: Hir, tries: u8) -> R<()> {
        let Some(prefix) = t.done.pop() else {
            return broken(format!("{} is a part of nothing", t.what));
        };
        let prefix = self.through_access(prefix);
        t.done.push(prefix);
        let prefix = prefix.ty;
        let Known::Known(p) = prefix else {
            let Known::Unknown(u) = prefix else {
                return Ok(());
            };
            self.give_up(t, f, u);
            return Ok(());
        };
        let ev = self.replay()?.ev(arena);
        let args = match ev.expr_of(l) {
            HirExpr::Apply { args, .. } => args,
            _ => Vec::new(),
        };
        let args: Vec<Hir> = args
            .iter()
            .filter_map(|a| match a.actual {
                HirActual::Expr(x) => Some(x),
                _ => None,
            })
            .collect();
        let via = ev.seen_via(l);
        // Evaluation of one that has no value could copy a large constant.
        let fixed: Vec<bool> = args
            .iter()
            .map(|x| self.has_class(arena, *x))
            .collect::<R<_>>()?;
        let ev = self.replay()?.ev(arena);
        match via {
            Some(Via::Index) => {
                let values: Vec<Result<i64, Stop>> = args
                    .iter()
                    .zip(&fixed)
                    .map(|(x, fixed)| {
                        if !fixed {
                            return Err(Stop::NotStatic(Why::Object));
                        }
                        let v = ev.expr_in(*x, None)?;
                        v.int().ok_or(Stop::NotStatic(Why::Typing))
                    })
                    .collect();
                ev.take_issues();
                if values.iter().all(Result::is_ok) {
                    return self.fixed(t, f, arena, l);
                }
                let mut tasks = Vec::with_capacity(args.len());
                let indexes = match &self.types[p.index()].kind {
                    TypeKind::Array { indexes, .. } if indexes.len() == args.len() => {
                        indexes.iter().map(|i| i.ty).collect::<Vec<_>>()
                    }
                    _ => return broken(format!("{} indexes no array", t.what)),
                };
                for ((x, v), ty) in args.iter().zip(values).zip(indexes) {
                    tasks.push(match v {
                        Ok(v) => Task::Position(v, ty, self.at_expr(arena, *x, f.span)),
                        Err(stop) if self.runs(arena, *x, stop)? => inner(arena, *x, None, tries),
                        Err(stop) => {
                            let gap = self.read(arena, l, stop, None);
                            self.stop(t, f, gap);
                            return Ok(());
                        }
                    });
                }
                t.todo.push(Task::Indexed(f, args.len()));
                t.todo.extend(tasks.into_iter().rev());
                Ok(())
            }
            Some(Via::Slice) => {
                let [x] = args.as_slice() else {
                    return broken(format!(
                        "{} is a slice of an array of more dimensions",
                        t.what
                    ));
                };
                let bounds = match fixed.as_slice() {
                    [true] => ev.discrete_range(*x).and_then(|s| {
                        let bounds = s.range.bounds().map(|_| ());
                        bounds.ok_or(Stop::NotStatic(Why::Typing))
                    }),
                    _ => Err(Stop::NotStatic(Why::Object)),
                };
                let written = ev.expr_of(*x);
                ev.take_issues();
                let moving = match written {
                    HirExpr::Range { left, right, .. } => {
                        !self.can_know(arena, left)? || !self.can_know(arena, right)?
                    }
                    _ => false,
                };
                // Also with the attribute of an array of an open index range
                // as a bound or as the range.
                let runs = match bounds {
                    Ok(()) => false,
                    // The range of what an access value designates is that of an
                    // object that only the run has.
                    Err(Stop::NotStatic(
                        Why::Attribute | Why::Unsupported | Why::Subprogram | Why::Object,
                    )) => self.running,
                    Err(Stop::NotStatic(Why::Typing)) => self.is_inside(),
                    Err(stop) => self.no_value(stop).is_some(),
                };
                let range = match moving || runs {
                    true => self.loop_range(arena, *x)?.ok(),
                    false => None,
                };
                match range {
                    Some(Repeated::Bounds(left, direction, right)) => {
                        t.todo.push(Task::Sliced(f, Pick::Range(direction)));
                        t.todo.push(inner(arena, right, None, tries));
                        t.todo.push(inner(arena, left, None, tries));
                        Ok(())
                    }
                    Some(Repeated::Attribute {
                        prefix,
                        dimension,
                        reverse,
                    }) => {
                        let pick = Pick::Attribute(dimension, reverse);
                        t.todo.push(Task::Sliced(f, pick));
                        t.todo.push(inner(arena, prefix, None, tries));
                        Ok(())
                    }
                    _ => self.fixed(t, f, arena, l),
                }
            }
            _ => self.fixed(t, f, arena, l),
        }
    }

    /// The object or value that the name `x` starts from, and the names of the
    /// parts of it and of the objects that access values designate, the
    /// innermost name first.
    pub(super) fn steps(&mut self, arena: Arena, x: Hir) -> R<(Hir, Vec<Hir>)> {
        let ev = self.replay()?.ev(arena);
        let (mut root, mut links) = ev.parts(x);
        while ev.seen_via(root) == Some(Via::Dereference)
            && let HirExpr::Selected { prefix, .. } = ev.expr_of(root)
        {
            let (inner, mut before) = ev.parts(prefix);
            before.push(root);
            before.append(&mut links);
            (root, links) = (inner, before);
        }
        Ok((root, links))
    }

    /// The subtype of the object that the prefix of the name `l` stands for,
    /// `sub` being that of the prefix: what an access value designates (LRM
    /// 8.1) has the designated subtype, also where nothing else is known.
    pub(super) fn prefix_sub(
        &mut self,
        arena: Arena,
        l: Hir,
        sub: Result<Option<Sub>, Stop>,
    ) -> R<Result<Option<Sub>, Stop>> {
        let sub = match sub {
            Ok(Some(s @ (Sub::Array(_) | Sub::Record(_)))) => return Ok(Ok(Some(s))),
            sub => sub,
        };
        let ev = self.replay()?.ev(arena);
        let (HirExpr::Selected { prefix, .. } | HirExpr::Apply { prefix, .. }) = ev.expr_of(l)
        else {
            return Ok(sub);
        };
        let Some(ty) = ev.seen_type(prefix) else {
            return Ok(sub);
        };
        if !matches!(self.definition(&ty), Some(ty::TypeKind::Access { .. })) {
            return Ok(sub);
        }
        let s = match sub {
            Ok(Some(s @ Sub::Other(_))) => s,
            _ => Sub::opaque(ty),
        };
        Ok(self.sub_through(arena, s)?.map(Some))
    }

    /// The subtype of the object that the name `x` denotes, also of an
    /// element whose index has no value; none for what names no object.
    pub(super) fn object_sub(&mut self, arena: Arena, x: Hir) -> R<Result<Option<Sub>, Stop>> {
        let (root, links) = self.steps(arena, x)?;
        let mut sub = self.replay()?.ev(arena).actual_sub(root);
        for l in links {
            sub = self.prefix_sub(arena, l, sub)?;
            let ev = self.replay()?.ev(arena);
            let via = ev.seen_via(l);
            if via == Some(Via::Dereference) {
                continue;
            }
            let whole = match sub {
                Ok(Some(s)) => s,
                // The parts after it can lead through an access value.
                _ => continue,
            };
            let args = match ev.expr_of(l) {
                HirExpr::Apply { args, .. } => args,
                _ => Vec::new(),
            };
            let mut fixed = true;
            for a in &args {
                if let HirActual::Expr(x) = a.actual {
                    fixed &= self.has_class(arena, x)?;
                }
            }
            sub = match (via, &whole) {
                (Some(Via::Index), Sub::Array(a)) if !fixed && args.len() == a.index.len() => {
                    Ok(Some(a.element.clone()))
                }
                (Some(Via::Slice), _) if !fixed => Err(Stop::NotStatic(Why::Object)),
                _ => (self.replay()?.ev(arena)).part_sub_of(l, false, Some(whole)),
            };
        }
        self.replay()?.ev(arena).take_issues();
        Ok(sub)
    }

    /// Whether the index value or range `x` can have a value, which one
    /// without a static class has not.
    pub(super) fn has_class(&mut self, arena: Arena, x: Hir) -> R<bool> {
        let ev = self.replay()?.ev(arena);
        Ok(match (ev.is_typed(x), ev.expr_of(x)) {
            (_, HirExpr::Range { left, right, .. }) => {
                self.can_know(arena, left)? && self.can_know(arena, right)?
            }
            (true, _) => self.can_know(arena, x)?,
            (false, _) => true,
        })
    }

    /// Whether the value of `x`, at which evaluation stopped, is known only
    /// when the design runs.
    pub(super) fn runs(&mut self, arena: Arena, x: Hir, stop: Stop) -> R<bool> {
        Ok(match stop {
            Stop::NotStatic(Why::Object) => true,
            Stop::NotStatic(Why::External) => false,
            // An error only where the statement is executed.
            Stop::Failed => self.running && self.replay()?.ev(arena).is_typed(x),
            Stop::NotStatic(Why::Typing) if !self.replay()?.ev(arena).is_typed(x) => false,
            // A statement gets its value where it is executed.
            Stop::NotStatic(_) => self.running || self.class(arena, x) == StaticClass::None,
        })
    }

    /// The part `l` of the name before it, whose index values are static.
    fn fixed(&mut self, t: &mut Tree<'_>, f: Frame, arena: Arena, l: Hir) -> R<()> {
        let n = self.operand(t)?;
        match self.part(arena, l, n, t.what, f.span)? {
            Ok(n) => t.done.push(n),
            Err(u) => self.give_up(t, f, u),
        }
        Ok(())
    }

    /// The protected object that the name `x` of a method has as its prefix
    /// (LRM 5.6.2, 8.3).
    fn method_object(&mut self, arena: Arena, x: Option<Hir>) -> R<Option<Hir>> {
        let Some(x) = x else {
            return Ok(None);
        };
        let ev = self.replay()?.ev(arena);
        let HirExpr::Selected { prefix, .. } = ev.expr_of(x) else {
            return Ok(None);
        };
        let ty = ev.seen_type(prefix);
        Ok(ty
            .and_then(|t| self.definition(&t))
            .filter(|d| matches!(d, ty::TypeKind::Protected))
            .map(|_| prefix))
    }

    /// A call of `o`, or an operation of it, by `name` if it has one, with
    /// the arguments `args` (LRM 9.3.4), as an expression of the type `ty`.
    fn call(
        &mut self,
        t: &mut Tree<'_>,
        f: Frame,
        arena: Arena,
        (o, name, ty): (&Overload, Option<Hir>, Option<Ty>),
        args: &[Assoc],
        tries: u8,
    ) -> R<()> {
        let (db, project) = (self.db, self.project);
        let seen = |site: &Container, k: &mut DeclKey| {
            if let Some(s) = self.subst(site) {
                s.given(k);
            }
        };
        let callee = elab::denoted(db, project, o, self.scope.as_ref(), &self.denotes, &seen);
        let signature = match o {
            Overload::Implicit(t, i) => ty::implicit_ops(db, project, t)
                .get(*i as usize)
                .map(predefined),
            Overload::Decl(k) => self.declared_signature(k)?,
        };
        let outside = self.is_outside(o, callee.as_ref());
        let (Some(callee), Some((formals, result))) = (callee, signature) else {
            let gap = match o {
                Overload::Decl(k)
                    if matches!(
                        ty::decl_kind(db, k),
                        Some(DeclKind::InterfaceSubprogram { .. })
                    ) =>
                {
                    Gap::Calls(k.clone())
                }
                _ => Gap::Unsupported(NOT_CALLED),
            };
            self.stop(t, f, gap);
            return Ok(());
        };
        let Some(arguments) = self.associate(arena, &formals, args)? else {
            self.stop(
                t,
                f,
                Gap::Unsupported("has a parameter associated by parts, which is not lowered"),
            );
            return Ok(());
        };
        let object = self.method_object(arena, name)?;
        let mut tasks = Vec::with_capacity(arguments.len() + 1);
        tasks.extend(object.map(|x| inner(arena, x, None, tries)));
        let mut given = Vec::with_capacity(arguments.len());
        for (a, p) in arguments.into_iter().zip(&formals) {
            given.push(!matches!(a, Argument::Missing));
            tasks.push(match a {
                Argument::Missing => continue,
                Argument::Given(x) => {
                    let hint = self.parameter(p)?;
                    inner(arena, x, hint, tries)
                }
                Argument::Default(Some((k, x))) => {
                    let hint = self.parameter(p)?;
                    Task::Default(f, k, x, hint, p.subtype.base.clone())
                }
                Argument::Default(None) => {
                    let ty = match o {
                        Overload::Implicit(..) => {
                            Some(self.first(&p.subtype.base, t.what, f.span)?)
                        }
                        Overload::Decl(_) => None,
                    };
                    let Some(Known::Known(ty)) = ty else {
                        let gap = Gap::Unsupported("takes a default that is not followed");
                        self.stop(t, f, gap);
                        return Ok(());
                    };
                    // The one default of a predefined operation: READ_MODE,
                    // the first value of FILE_OPEN_KIND (LRM 5.5.2).
                    Task::Position(0, ty, self.at(self.places[f.span.index()].clone()))
                }
            });
        }
        let params = formals.iter().map(|p| p.subtype.base.clone()).collect();
        let universal = |t: &Ty| matches!(t, Ty::UniversalInteger | Ty::UniversalReal);
        let converted = ty.filter(|t| {
            let own = result.as_ref().map(|r| &r.base);
            own.is_some_and(|own| universal(own) && own != t)
        });
        t.todo.push(Task::Call(
            f,
            Box::new(Called {
                callee,
                outside,
                method: object.is_some(),
                given,
                result,
                converted,
                params,
            }),
        ));
        t.todo.extend(tasks.into_iter().rev());
        Ok(())
    }

    /// The parameters and the result of the declared subprogram `k`, or of
    /// what the alias `k` names.
    #[allow(clippy::type_complexity)]
    fn declared_signature(&mut self, k: &DeclKey) -> R<Option<(Vec<Formal>, Option<Subtype>)>> {
        let (db, project) = (self.db, self.project);
        let mut key = k.clone();
        let profile = loop {
            match self.decl_type(&key) {
                DeclTy::Subprogram(p) => break p,
                // An alias stands after what it names.
                DeclTy::Alias(AliasTy::Subprogram { target, .. }) => match target {
                    Overload::Decl(k) => key = k,
                    Overload::Implicit(t, i) => {
                        let ops = ty::implicit_ops(db, project, &t);
                        return Ok(ops.get(i as usize).map(predefined));
                    }
                },
                _ => return Ok(None),
            }
        };
        let mut data = Vec::new();
        let own = key.uninstantiated();
        let source = self.source(own.arena);
        if let Some(d) = source.table.find(&own) {
            for p in source.tree().interface_decls(d, hir::ListKind::Parameter) {
                let found = (source.data().get(p.0 as usize), source.table.key(p));
                data.push(match found {
                    (Some(DeclData::Object { subtype, init }), Some(k)) => {
                        let k = DeclKey {
                            instance: key.instance.clone(),
                            ..k.clone()
                        };
                        Some((k, *subtype, *init))
                    }
                    _ => None,
                });
            }
        }
        if data.len() != profile.params.len() {
            data = vec![None; profile.params.len()];
        }
        let formals = profile
            .params
            .into_iter()
            .zip(data)
            .map(|(p, data)| Formal {
                name: p.name,
                subtype: p.subtype,
                default: data.as_ref().is_none_or(|d| d.2.is_some()),
                data,
            });
        Ok(Some((formals.collect(), profile.result)))
    }

    /// The argument of each of the parameters `formals`; none where one is
    /// associated by parts or through a conversion.
    fn associate(
        &mut self,
        arena: Arena,
        formals: &[Formal],
        args: &[Assoc],
    ) -> R<Option<Vec<Argument>>> {
        let mut out: Vec<Option<Hir>> = vec![None; formals.len()];
        for (at, a) in args.iter().enumerate() {
            let i = match a.formal {
                None => at,
                Some(x) => {
                    let ev = self.replay()?.ev(arena);
                    let HirExpr::Name(n) = ev.expr_of(x) else {
                        return Ok(None);
                    };
                    match formals.iter().position(|p| p.name.as_ref() == Some(&n)) {
                        Some(i) => i,
                        None => return Ok(None),
                    }
                }
            };
            let Some(slot) = out.get_mut(i) else {
                return Ok(None);
            };
            match a.actual {
                HirActual::Expr(x) => *slot = Some(x),
                HirActual::Open => {}
                _ => return Ok(None),
            }
        }
        let argument = |(x, p): (Option<Hir>, &Formal)| match (x, &p.data) {
            (Some(x), _) => Argument::Given(x),
            (None, Some((k, _, Some(x)))) => Argument::Default(Some((k.clone(), *x))),
            (None, _) if p.default => Argument::Default(None),
            (None, _) => Argument::Missing,
        };
        Ok(Some(out.into_iter().zip(formals).map(argument).collect()))
    }

    /// The subtype of a parameter, which an argument is converted to (LRM
    /// 4.2.2.2); none where it depends on the call.
    fn parameter(&mut self, p: &Formal) -> R<Option<Sub>> {
        if p.subtype.constraint.is_none() {
            return Ok(self.sub_of(&p.subtype)?.ok());
        }
        let Some((k, x, _)) = &p.data else {
            return Ok(None);
        };
        Ok(self
            .evaluate(k, |ev| ev.indication(*x))?
            .and_then(Result::ok))
    }

    /// The default `x` of the parameter `key` of the type `ty`.
    fn default_argument(
        &mut self,
        t: &mut Tree<'_>,
        f: Frame,
        key: &DeclKey,
        x: Hir,
        sub: Option<Sub>,
        ty: &Ty,
    ) -> R<()> {
        let found = self.evaluate(key, |ev| {
            let sub = match sub {
                Some(s) => s,
                None => ev.first_subtype(ty)?,
            };
            let v = ev.expr_in(x, Some(&sub))?;
            ev.convert_to(x, v, &sub)
        })?;
        let found = found.unwrap_or(Err(Stop::NotStatic(Why::Instance)));
        let known = found.and_then(|(v, s)| match value(&v) {
            Some(known) => Ok((known, constrained(&s, &v))),
            None => Err(Stop::NotStatic(Why::Unsupported)),
        });
        let span = self.at_expr(key.arena, x, f.span);
        match known {
            Ok((v, s)) => {
                let ty = self.shown(&s, &Subtype::of(ty.clone()), t.what, span)?;
                self.done(t, ty, ExprKind::Value(v), span);
            }
            Err(stop) => {
                let what = format!("the default of parameter {}", key.name);
                let gap = self.read(key.arena, x, stop, None);
                let u = self.unknown(gap, what, span);
                self.done(t, Known::Unknown(u), ExprKind::Unknown(u), span);
            }
        }
        Ok(())
    }

    /// The call whose arguments are the last expressions.
    fn called(&mut self, t: &mut Tree<'_>, f: Frame, c: Called) -> R<()> {
        let count = c.given.iter().filter(|g| **g).count();
        let operands = t.done.split_off(t.done.len().saturating_sub(count));
        let object = match c.method {
            true => Some(self.operand(t)?.expr),
            false => None,
        };
        let mut list = operands.iter();
        let arguments = c
            .given
            .iter()
            .map(|g| g.then(|| list.next().map(|n| n.expr)).flatten())
            .collect();
        let ty = match (&c.converted, &c.result) {
            (Some(to), _) => Some(self.first(to, t.what, f.span)?),
            (None, Some(r)) => Some(self.result(&c, r, &operands, t.what, f.span)?),
            (None, None) => None,
        };
        let callee = self.callee((&c.callee, c.outside), &c.given, &operands, f.span)?;
        if let Some(v) = &mut self.port_value {
            v.converted = Some(Converted::Call {
                callee: c.callee,
                outside: c.outside,
                made: callee.clone(),
                shaped: v.shaped.take(),
            });
        }
        let call = Call {
            callee,
            object,
            arguments,
        };
        match ty {
            Some(ty) => self.done(t, ty, ExprKind::Call(call), f.span),
            None if f.whole => t.procedure = Some(call),
            // A procedure within an expression, which is an error.
            None => {
                let gap = Gap::Unsupported("calls a procedure in an expression");
                self.stop(t, f, gap);
            }
        }
        Ok(())
    }

    /// The subtype of the call `c`: of an operator with an array result,
    /// with the index range it takes from its operands (LRM 9.2).
    fn result(
        &mut self,
        c: &Called,
        result: &Subtype,
        operands: &[Named],
        what: &str,
        span: SpanId,
    ) -> R<Known<TypeId>> {
        let shape = match &c.callee {
            SubActual::Predefined { name, .. } => shaped(name.as_str()),
            SubActual::Declared(_) => Shaped::Free,
        };
        if shape == Shaped::Operand {
            // The other operand of `and` can be an element.
            let mut both = operands.iter().zip(&c.params);
            let of = both.find(|(n, p)| **p == result.base && self.array_type(&n.ty).is_some());
            if let Some((_, Known::Known(o))) = of.map(|(n, p)| (p, n.ty)) {
                let same = self.opened(o);
                return Ok(Known::Known(self.intern(same)));
            }
        }
        let before = self.mark();
        let ty = self.marked(result, what, span)?;
        match (shape, ty, self.array_type(&ty)) {
            (Shaped::Concat, Known::Known(whole), Some(_)) => {
                let range = self.concatenated(c, result, operands)?;
                Ok(Known::Known(self.replaced(&before, whole, range)))
            }
            _ => Ok(ty),
        }
    }

    /// The index range of a concatenation (LRM 9.2.5).
    fn concatenated(&mut self, c: &Called, result: &Subtype, operands: &[Named]) -> R<IndexRange> {
        let mut total = 0;
        let mut arrays = 0;
        for (n, p) in operands.iter().zip(&c.params) {
            if *p != result.base {
                total += 1;
                continue;
            }
            arrays += 1;
            match self.array_type(&n.ty) {
                Some(IndexRange::Static(r)) => total += length(&r),
                _ => return Ok(IndexRange::Open),
            }
        }
        match operands.last().and_then(|n| self.array_type(&n.ty)) {
            // Both are null arrays: the result is the right one.
            Some(r) if total == 0 && arrays == 2 => Ok(r),
            _ => self.counted(&result.base, None, total),
        }
    }

    /// What a call of `s`, which is `outside` if it is that of another
    /// elaboration of the design entity, calls (DS-11).
    pub(super) fn callee(
        &mut self,
        (s, outside): (&SubActual, bool),
        given: &[bool],
        operands: &[Named],
        span: SpanId,
    ) -> R<Callee> {
        let k = match s {
            SubActual::Predefined { name, params, .. } => {
                return Ok(Callee::Operation(operation(name, *params)));
            }
            SubActual::Declared(k) => k,
        };
        match self.library_of(k) {
            Some("std.standard") => {
                return Ok(Callee::Operation(Operation::Predefined(k.name.clone())));
            }
            Some(_) => {
                if let Some(o) = self.package_operation(k)? {
                    return Ok(Callee::Operation(o));
                }
            }
            None => {}
        }
        if outside {
            return Ok(self.not_lowered(k, ELSEWHERE, span));
        }
        self.declared_callee(k, given, operands, span)
    }

    /// `ieee` for a declaration of a bundled package of that library, also
    /// one of an instance made there, and `std.standard` for one of that
    /// package.
    pub(super) fn library_of(&self, k: &DeclKey) -> Option<&'static str> {
        let mut k = k;
        loop {
            let unit = k.arena.unit();
            if !matches!(unit.file.origin(self.db), crate::db::Origin::Bundled(_)) {
                return None;
            }
            let id = resolve::unit_id(self.db, unit)?;
            match (id.library.as_str(), &k.instance) {
                ("std", None) if id.primary.as_str() == "standard" => return Some("std.standard"),
                ("ieee", None) => return Some("ieee"),
                ("ieee", Some(i)) => match &i.container {
                    Container::Decl(c) => k = c,
                    Container::Unit(u) => {
                        let bundled =
                            matches!(u.file.origin(self.db), crate::db::Origin::Bundled(_));
                        return bundled.then_some("ieee");
                    }
                },
                _ => return None,
            }
        }
    }

    /// The operation that the subprogram `k` of a bundled package is.
    fn package_operation(&mut self, k: &DeclKey) -> R<Option<Operation>> {
        let DeclTy::Subprogram(p) = ty::decl_type(self.db, self.project, k) else {
            return Ok(None);
        };
        let marks: Option<Vec<DeclKey>> = p.params.iter().map(|p| p.subtype.mark.clone()).collect();
        let (Some(marks), result) = (marks, p.result.map(|r| r.mark)) else {
            return Ok(None);
        };
        if result == Some(None) {
            return Ok(None);
        }
        let declaration = self.declaration(k)?;
        let parameters = marks
            .iter()
            .map(|m| self.declaration(m))
            .collect::<R<Vec<_>>>()?;
        let result = result.flatten().map(|m| self.declaration(&m)).transpose()?;
        Ok(Some(Operation::Package {
            declaration,
            parameters,
            result,
        }))
    }

    /// The subtype of a conversion of an operand of the subtype `from` to
    /// the subtype `s` that `d` denotes (LRM 9.3.6).
    fn conversion_type(
        &mut self,
        s: &Sub,
        d: &Subtype,
        from: Known<TypeId>,
        what: &str,
        span: SpanId,
    ) -> R<Known<TypeId>> {
        let before = self.mark();
        let ty = self.ranged_type(s, d, None, what, span)?;
        let range = match (ty, from) {
            (Known::Known(to), Known::Known(from)) if !closed(s) => {
                self.conversion_range(d, from, to, what)?
            }
            _ => None,
        };
        if let Some(v) = &mut self.port_value {
            v.converted = Some(Converted::Type(s.clone(), d.clone(), range));
        }
        Ok(match (ty, range) {
            (Known::Known(to), Some(r)) => Known::Known(self.replaced(&before, to, r)),
            _ => ty,
        })
    }

    /// The subtype `s` that `d` denotes, or where it leaves an index range open
    /// that of its type with the index range `range`.
    pub(super) fn ranged_type(
        &mut self,
        s: &Sub,
        d: &Subtype,
        range: Option<IndexRange>,
        what: &str,
        span: SpanId,
    ) -> R<Known<TypeId>> {
        if closed(s) {
            return self.shown(s, d, what, span);
        }
        let before = self.mark();
        let ty = self.shown(s, &Subtype::of(d.base.clone()), what, span)?;
        Ok(match (ty, range) {
            (Known::Known(t), Some(r)) => Known::Known(self.replaced(&before, t, r)),
            _ => ty,
        })
    }

    /// The index range that a conversion to the type `d`, whose entry `to`
    /// leaves it open, takes from its operand of the subtype `from`.
    fn conversion_range(
        &mut self,
        d: &Subtype,
        from: TypeId,
        to: TypeId,
        what: &str,
    ) -> R<Option<IndexRange>> {
        if self.array_type(&Known::Known(to)) != Some(IndexRange::Open) {
            return Ok(None);
        }
        let (a, b) = (&self.types[from.index()].kind, &self.types[to.index()].kind);
        let (TypeKind::Array { indexes: a, .. }, TypeKind::Array { indexes: b, .. }) = (a, b)
        else {
            return broken(format!("{what} converts what is no array"));
        };
        let ([a], [b]) = (a.as_slice(), b.as_slice()) else {
            return Ok(None);
        };
        let of = |i: &Index| &self.types[i.ty.index()];
        let integers = |i: &Index| matches!(of(i).kind, TypeKind::Integer { .. });
        let related = of(a).base == of(b).base || (integers(a) && integers(b));
        let range = match a.range {
            IndexRange::Static(r) if !related => self.counted(&d.base, None, length(&r))?,
            IndexRange::Dynamic(_) => IndexRange::Open,
            r => r,
        };
        Ok(Some(range))
    }

    /// The attribute `name` of the type `ty`, written as `x` with an
    /// argument (LRM 16.2).
    fn attribute(
        &mut self,
        t: &mut Tree<'_>,
        f: Frame,
        arena: Arena,
        (x, argument): (Hir, Option<Hir>),
        (name, ty): (Name, Ty),
        (tries, stop): (u8, Stop),
    ) -> R<()> {
        let ev = self.replay()?.ev(arena);
        let HirExpr::Attribute { prefix, .. } = ev.expr_of(x) else {
            return broken(format!("{} is no attribute", t.what));
        };
        let word = name.as_str();
        let object = ev.is_typed(prefix);
        let user = ev.seen_decl(x).is_some();
        let known = !user
            && object
            && (SIGNAL_ATTRIBUTES.contains(&word) || ARRAY_ATTRIBUTES.contains(&word));
        if known {
            t.todo
                .push(Task::Attribute(f, name, argument.is_some(), ty));
            if let Some(a) = argument {
                t.todo.push(inner(arena, a, None, tries));
            }
            t.todo.push(inner(arena, prefix, None, tries));
            return Ok(());
        }
        if let Some(a) = argument
            && !object
            && TYPE_FUNCTIONS.contains(&word)
        {
            return self.type_function(t, f, arena, (prefix, a), (name, ty), tries);
        }
        let gap = self.read(arena, x, stop, None);
        self.stop(t, f, gap);
        Ok(())
    }

    /// The function `name` of the type that `mark` denotes, applied to `x`
    /// (LRM 16.2.2).
    fn type_function(
        &mut self,
        t: &mut Tree<'_>,
        f: Frame,
        arena: Arena,
        (mark, x): (Hir, Hir),
        (name, ty): (Name, Ty),
        tries: u8,
    ) -> R<()> {
        let (s, d) = match self.mark_of(arena, mark)? {
            Ok(m) => m,
            Err(stop) => {
                let gap = self.read(arena, mark, stop, None);
                self.stop(t, f, gap);
                return Ok(());
            }
        };
        match self.shown(&s, &d, t.what, f.span)? {
            Known::Known(of) => {
                t.todo.push(Task::Function(f, of, name, ty));
                t.todo.push(inner(arena, x, None, tries));
            }
            Known::Unknown(u) => self.give_up(t, f, u),
        }
        Ok(())
    }

    /// An aggregate of the type `ty` (LRM 9.3.3).
    #[allow(clippy::too_many_arguments)]
    fn aggregate(
        &mut self,
        t: &mut Tree<'_>,
        f: Frame,
        (arena, whole): (Arena, Hir),
        list: &[hir::ElementAssoc],
        ty: Ty,
        hint: Option<Sub>,
        tries: u8,
    ) -> R<()> {
        let hint = hint.filter(|h| *h.ty() == ty);
        let sub = match hint {
            Some(h) => Ok(h),
            None => self.sub_of(&Subtype::of(ty.clone()))?,
        };
        let sub = match sub {
            Ok(s) => s,
            Err(stop) => {
                // What gives it its type is around it.
                let gap = self.read(t.whole.0, t.whole.1, stop, None);
                self.stop(t, f, gap);
                return Ok(());
            }
        };
        let mut parts = Vec::with_capacity(list.len());
        // The values and choices, each before what is made of them.
        let mut tasks: Vec<Task> = Vec::with_capacity(list.len());
        if let Sub::Array(a) = &sub
            && a.index.len() > 1
        {
            let gap =
                Gap::Unsupported("is an aggregate of several dimensions, which is not lowered");
            self.stop(t, f, gap);
            return Ok(());
        }
        let mut given = 0u32;
        let mut covered = match &sub {
            Sub::Record(r) => vec![false; r.fields.len()],
            _ => Vec::new(),
        };
        // Whether the elements of a record are not each given once.
        let mut wrong = false;
        for a in list {
            let mut choices = Vec::new();
            // The element of a record the value is for.
            let mut field = given;
            for c in a.choices.iter().flatten() {
                choices.push(match (c, &sub) {
                    (HirChoice::Others, _) => Pick::Known(Choice::Others),
                    (HirChoice::Expr(x), Sub::Record(r)) => {
                        let ev = self.replay()?.ev(arena);
                        let i = match ev.expr_of(*x) {
                            HirExpr::Name(n) => r.field(&n),
                            _ => None,
                        };
                        // An error, reported at the choice.
                        let Some(i) = i else {
                            let gap = self.read(arena, *x, Stop::NotStatic(Why::Typing), None);
                            self.stop(t, f, gap);
                            return Ok(());
                        };
                        field = i as u32;
                        wrong |= std::mem::replace(&mut covered[i], true);
                        Pick::Known(Choice::Field(field))
                    }
                    (HirChoice::Expr(x), _) => match self.choice(arena, *x, tries, &mut tasks)? {
                        Ok(c) => c,
                        Err(stop) => {
                            let gap = self.read(arena, *x, stop, None);
                            self.stop(t, f, gap);
                            return Ok(());
                        }
                    },
                });
            }
            if a.choices.is_none() {
                given += 1;
                if matches!(sub, Sub::Record(_)) {
                    let slot = covered.get_mut(field as usize);
                    wrong |= slot.is_none_or(|c| std::mem::replace(c, true));
                }
            }
            let ev = self.replay()?.ev(arena);
            let several =
                matches!(sub, Sub::Array(_)) && ev.seen_type(a.value).as_ref() == Some(&ty);
            let hint = match &sub {
                Sub::Array(s) => (!several).then(|| s.element.clone()),
                Sub::Record(r) => r.fields.get(field as usize).map(|(_, s)| s.clone()),
                _ => None,
            };
            tasks.push(inner(arena, a.value, hint, tries));
            parts.push(Listing { choices, several });
        }
        let others = |p: &Listing| matches!(p.choices.as_slice(), [Pick::Known(Choice::Others)]);
        if wrong || (covered.contains(&false) && !parts.iter().any(others)) {
            let gap = self.read(arena, whole, Stop::NotStatic(Why::Typing), None);
            self.stop(t, f, gap);
            return Ok(());
        }
        t.todo
            .push(Task::Aggregate(f, Box::new(Listed { ty, sub, parts })));
        t.todo.extend(tasks.into_iter().rev());
        Ok(())
    }

    /// A choice of an array aggregate, with what is left to do for one that
    /// is not static.
    fn choice(
        &mut self,
        arena: Arena,
        x: Hir,
        tries: u8,
        tasks: &mut Vec<Task>,
    ) -> R<Result<Pick, Stop>> {
        let stop = match self.case_choice(arena, x)? {
            Ok(c) => return Ok(Ok(Pick::Known(c))),
            Err(stop) => stop,
        };
        if !self.runs(arena, x, stop)? {
            return Ok(Err(stop));
        }
        Ok(match self.loop_range(arena, x)? {
            Ok(Repeated::Static(r, _)) => Ok(Pick::Known(Choice::Range(r))),
            Ok(Repeated::Bounds(left, direction, right)) => {
                tasks.push(inner(arena, left, None, tries));
                tasks.push(inner(arena, right, None, tries));
                Ok(Pick::Range(direction))
            }
            Ok(Repeated::Attribute {
                prefix,
                dimension,
                reverse,
            }) => {
                tasks.push(inner(arena, prefix, None, tries));
                Ok(Pick::Attribute(dimension, reverse))
            }
            Err(_) if self.replay()?.ev(arena).is_typed(x) => {
                tasks.push(inner(arena, x, None, tries));
                Ok(Pick::Expr)
            }
            Err(stop) => Err(stop),
        })
    }

    /// The aggregate whose choices and values are the last expressions.
    fn listed(&mut self, t: &mut Tree<'_>, f: Frame, l: Listed) -> R<()> {
        let of = |c: &Pick| match c {
            Pick::Known(_) => 0,
            Pick::Expr | Pick::Attribute(..) => 1,
            Pick::Range(_) => 2,
        };
        let choices: usize = l.parts.iter().flat_map(|p| &p.choices).map(of).sum();
        let count = choices + l.parts.len();
        let mut list = t
            .done
            .split_off(t.done.len().saturating_sub(count))
            .into_iter();
        let mut next = || match list.next() {
            Some(n) => Ok(n),
            None => broken("an aggregate lacks a value"),
        };
        let mut out = Vec::with_capacity(l.parts.len());
        let mut index = Indexes {
            positions: Some(0),
            ..Indexes::default()
        };
        for p in l.parts {
            let mut choices = Vec::with_capacity(p.choices.len());
            for c in p.choices {
                let c = match c {
                    Pick::Known(c) => c,
                    Pick::Expr => Choice::Expr(next()?.expr),
                    Pick::Attribute(dimension, reverse) => {
                        Choice::Dynamic(DynamicRange::Attribute {
                            prefix: self.through_access(next()?).expr,
                            dimension,
                            reverse,
                        })
                    }
                    Pick::Range(direction) => Choice::Dynamic(DynamicRange::Bounds {
                        left: next()?.expr,
                        direction,
                        right: next()?.expr,
                    }),
                };
                index.note(&c, p.several);
                choices.push(c);
            }
            let v = next()?;
            if choices.is_empty() {
                let more = match (p.several, self.array_type(&v.ty)) {
                    (false, _) => Some(1),
                    (true, Some(IndexRange::Static(r))) => Some(length(&r)),
                    _ => None,
                };
                index.positions = index.positions.zip(more).map(|(a, b)| a + b);
            }
            out.push(Association {
                choices,
                value: v.expr,
            });
        }
        let before = self.mark();
        let ty = self.shown(&l.sub, &Subtype::of(l.ty.clone()), t.what, f.span)?;
        let ty = match (ty, self.array_type(&ty)) {
            (Known::Known(whole), Some(context)) if !index.others => {
                let range = self.aggregate_range(&l.ty, context, &index)?;
                Known::Known(self.replaced(&before, whole, range))
            }
            _ => ty,
        };
        self.done(t, ty, ExprKind::Aggregate(out), f.span);
        Ok(())
    }

    /// The index range of an aggregate of the array type `t` without the
    /// choice `others`, `context` being that of its context, if that has one
    /// (LRM 9.3.3.3).
    fn aggregate_range(&mut self, t: &Ty, context: IndexRange, index: &Indexes) -> R<IndexRange> {
        let context = match context {
            IndexRange::Static(r) => Some(r),
            _ => None,
        };
        if index.moving {
            return Ok(IndexRange::Open);
        }
        let Some((low, high)) = index.span else {
            return match (index.null, index.positions) {
                (Some(r), _) => Ok(IndexRange::Static(r)),
                (None, Some(n)) => self.counted(t, context, n),
                (None, None) => Ok(IndexRange::Open),
            };
        };
        let own = match self.counted(t, None, 1)? {
            IndexRange::Static(r) => Some(r.direction),
            _ => None,
        };
        let direction = context.map(|r| r.direction).or(index.direction).or(own);
        Ok(direction.map_or(IndexRange::Open, |direction| {
            let (left, right) = match direction {
                Direction::To => (low, high),
                Direction::Downto => (high, low),
            };
            IndexRange::Static(Range {
                left,
                direction,
                right,
            })
        }))
    }

    /// Give the aggregate `x` the direction of the slice `target` that it is
    /// assigned to, where that has bounds that are not static (LRM 9.3.3.3).
    /// The choices tell the bounds. Where the range of the slice is that of an
    /// array its direction is not known, and the index range is left open. By
    /// position only the number of elements matters. `before` is from before the
    /// aggregate.
    pub(super) fn directed(&mut self, before: &Mark, target: ExprId, x: ExprId) {
        let ExprKind::Slice {
            range: Bounds::Dynamic(slice),
            ..
        } = &self.exprs[target.index()].kind
        else {
            return;
        };
        let direction = match slice {
            DynamicRange::Bounds { direction, .. } => Some(*direction),
            DynamicRange::Attribute { .. } => None,
        };
        let ExprKind::Aggregate(list) = &self.exprs[x.index()].kind else {
            return;
        };
        let Known::Known(ty) = self.exprs[x.index()].ty else {
            return;
        };
        let Some(IndexRange::Static(r)) = self.array_type(&Known::Known(ty)) else {
            return;
        };
        // A part with the other direction is an error.
        let base = |t: TypeId| self.types[t.index()].base;
        let is_part = |a: &Association| match self.exprs[a.value.index()].ty {
            Known::Known(t) => base(t) == base(ty),
            Known::Unknown(_) => true,
        };
        if Some(r.direction) == direction
            || list.iter().any(|a| a.choices.is_empty() || is_part(a))
            || length(&r) == 0
        {
            return;
        }
        let range = direction.map_or(IndexRange::Open, |direction| {
            IndexRange::Static(Range {
                left: r.right,
                direction,
                right: r.left,
            })
        });
        let ty = self.replaced(before, ty, range);
        self.exprs[x.index()].ty = Known::Known(ty);
    }
}

/// What the choices and positions of an array aggregate say of its index
/// range.
#[derive(Default)]
struct Indexes {
    others: bool,
    /// The elements given by position; none where their number is not known.
    positions: Option<u128>,
    /// The smallest and the largest choice.
    span: Option<(i64, i64)>,
    /// The one choice, a null range.
    null: Option<Range>,
    /// The direction of a range whose value has the type of the aggregate.
    direction: Option<Direction>,
    /// Whether a choice is not static.
    moving: bool,
}

impl Indexes {
    fn note(&mut self, c: &Choice, several: bool) {
        let (low, high) = match c {
            Choice::Value(Value::Integer(i)) => (*i, *i),
            Choice::Range(r) if length(r) == 0 => {
                self.null = Some(*r);
                return;
            }
            Choice::Range(r) => {
                if several {
                    self.direction = Some(r.direction);
                }
                (r.left.min(r.right), r.left.max(r.right))
            }
            Choice::Expr(_) | Choice::Dynamic(_) => {
                self.moving = true;
                return;
            }
            Choice::Others => {
                self.others = true;
                return;
            }
            Choice::Field(_) | Choice::Value(_) => return,
        };
        let (a, b) = self.span.unwrap_or((low, high));
        self.span = Some((a.min(low), b.max(high)));
    }
}

/// The parameters and the result of a predefined operation.
fn predefined(o: &ty::ImplicitOp) -> (Vec<Formal>, Option<Subtype>) {
    let formal = |p: &ty::OpParam| Formal {
        name: Some(Name::new(p.name)),
        subtype: Subtype::of(p.ty.clone()),
        data: None,
        default: p.default,
    };
    let formals = o.params.iter().map(formal).collect();
    (formals, o.result.clone().map(Subtype::of))
}

fn positional(x: Hir) -> Assoc {
    Assoc {
        formal: None,
        actual: HirActual::Expr(x),
    }
}

/// A part of the expression being lowered.
fn inner(arena: Arena, x: Hir, hint: Option<Sub>, tries: u8) -> Task {
    Task::Node(Node {
        arena,
        x,
        hint,
        tries,
        root: None,
    })
}

/// The number of values of a range.
pub(super) fn length(r: &Range) -> u128 {
    let (low, high) = match r.direction {
        Direction::To => (r.left, r.right),
        Direction::Downto => (r.right, r.left),
    };
    match low > high {
        true => 0,
        false => (i128::from(high) - i128::from(low)) as u128 + 1,
    }
}
