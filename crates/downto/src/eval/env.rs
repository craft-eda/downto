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
use super::subtype::Sub;
use super::value::Value;
use super::{DeclVal, Issue, Stop, Why, arena_values};
use crate::db::{Db, Project};
use crate::hir::{DeclId, Expr, ExprId};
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
}

impl Env {
    /// An empty environment inside `parent`.
    pub(crate) fn inside(parent: Rc<Env>) -> Self {
        Self {
            parent: Some(parent),
            ..Self::default()
        }
    }

    /// The value of declaration `key`, here or in an enclosing block.
    pub(crate) fn decl(&self, key: &DeclKey) -> Option<&DeclVal> {
        let mut env = self;
        loop {
            if let Some(v) = env.decls.get(key) {
                return Some(v);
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
            env = env.parent.as_deref()?;
        }
    }
}

/// The subtype `view` with each index range it leaves open taken from the
/// object `object`, at every level of arrays and records: how an
/// interface object takes the ranges its declaration leaves undefined
/// from its actual (LRM 5.3.2.2 e 1 and e 3), and how an alias with a
/// subtype indication views its object (6.6.2 c 2).
pub(crate) fn fill(view: &Sub, object: &Sub) -> Sub {
    match (view, object) {
        (Sub::Array(v), Sub::Array(o)) => {
            let bounds = match (&v.bounds, &o.bounds) {
                (Some(b), _) => Some(b.clone()),
                (None, Some(b)) if b.len() == v.index.len() => Some(b.clone()),
                (None, _) => None,
            };
            let element = fill(&v.element, &o.element);
            if bounds == v.bounds && element == v.element {
                return view.clone();
            }
            Sub::Array(std::sync::Arc::new(super::subtype::ArraySub {
                name: None,
                ty: v.ty.clone(),
                index: v.index.clone(),
                bounds,
                element,
            }))
        }
        (Sub::Record(v), Sub::Record(o)) if v.fields.len() == o.fields.len() => {
            let fields: Vec<_> = v
                .fields
                .iter()
                .zip(&o.fields)
                .map(|((n, x), (_, y))| (n.clone(), fill(x, y)))
                .collect();
            if fields == v.fields {
                return view.clone();
            }
            Sub::Record(std::sync::Arc::new(super::subtype::RecordSub {
                name: None,
                ty: v.ty.clone(),
                fields,
            }))
        }
        _ => view.clone(),
    }
}

/// Whether a static value is one that elaboration must compute again: one
/// that waits for the value of a generic, or for an attribute of an object
/// whose subtype an instance fixes, such as the index range of an
/// unconstrained port (LRM 5.3.2.2 e).
pub(crate) fn needs_instance(v: &DeclVal) -> bool {
    let waits = |s: &Stop| matches!(s, Stop::NotStatic(Why::Generic | Why::Attribute));
    match v {
        DeclVal::Constant(Err(s))
        | DeclVal::Subtype(Err(s))
        | DeclVal::Object(Err(s))
        | DeclVal::Unit(Err(s)) => waits(s),
        _ => false,
    }
}

/// The contexts of the arenas an elaboration evaluates, built once each
/// and shared by the evaluators of every instance of one query.
#[derive(Default)]
pub(crate) struct Contexts {
    cxs: FastMap<Arena, Rc<Cx>>,
}

impl Contexts {
    fn get(&mut self, db: &dyn Db, project: Project, arena: Arena) -> Rc<Cx> {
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
        let slots = (0..n)
            .map(|i| match values.decls.get(i) {
                Some(v) if !needs_instance(v) => Slot::Shared,
                _ => Slot::Todo,
            })
            .collect();
        let mut ev = Self::with_cx(db, project, cx, Own::Lazy(slots));
        ev.shared = Some(values);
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
        Ok(Some(match view {
            Sub::Scalar(_) => view,
            _ => fill(&view, &object),
        }))
    }

    /// The elaborated declaration `d` of the evaluator's arena.
    pub(crate) fn decl(&mut self, d: DeclId) -> DeclVal {
        self.own_decl(d)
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
    fn object_sub(&mut self, e: ExprId, constants: bool) -> R<Option<Sub>> {
        let via = match self.fact(e) {
            Some(t) => t.via.clone(),
            None => return Err(self.untyped(e)),
        };
        match (self.expr(e), via) {
            (Expr::Paren(x), _) => self.object_sub(x, constants),
            (Expr::Name(_) | Expr::Selected { .. }, Via::Value) => {
                let Some(k) = self.decl_of(e) else {
                    return Ok(None);
                };
                if let Some(s) = self.env.as_ref().and_then(|env| env.alias(&k)) {
                    return Ok(Some(s.clone()));
                }
                // A constant is an expression, whose value is checked.
                match self.decl_val(&k) {
                    DeclVal::Object(s) => s.map(Some),
                    DeclVal::Constant(c) if constants => c.map(|c| Some(c.sub)),
                    DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
                    _ => Ok(None),
                }
            }
            (Expr::Selected { prefix, suffix, .. }, Via::Element(name)) => {
                let _ = suffix;
                match self.object_sub(prefix, constants)? {
                    Some(Sub::Record(r)) => Ok(r.field(&name).map(|i| r.fields[i].1.clone())),
                    _ => Ok(None),
                }
            }
            // Each index value must belong to the prefix's index range
            // (LRM 8.4).
            (Expr::Apply { prefix, args }, Via::Index) => {
                match self.object_sub(prefix, constants)? {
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
                }
            }
            // A slice has the bounds of its discrete range, which must
            // have the prefix's direction and, unless null, lie in its
            // index range (LRM 8.5).
            (Expr::Apply { prefix, args }, Via::Slice) => {
                let Some(Sub::Array(a)) = self.object_sub(prefix, constants)? else {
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
}

impl Ev<'_> {
    /// How typing took expression `e`: as a value, a call, a conversion.
    pub(crate) fn fact_via(&self, e: ExprId) -> Option<Via> {
        self.fact(e).map(|t| t.via.clone())
    }
}
