//! Access values in evaluated calls: allocators, dereference and
//! DEALLOCATE (LRM 5.4, 8.1, 9.3.7).
//!
//! The objects allocators create live in the storage of the evaluation of
//! one declaration ([`super::store`]). Dereferencing the null value is an
//! error (LRM 8.1). An access value kept after DEALLOCATE of its object
//! designates storage the language calls invalid (LRM 5.4.3, note); a use
//! of it defers the evaluation with reason `dangling` and no diagnostic.
use super::direct::Ev;
use super::ops::{Fault, code};
use super::store::{Bad, HEAP, scalars};
use super::subtype::{Opaque, Sub};
use super::value::Value;
use super::{Loc, Severity, Stop, Why};
use crate::hir::{Constraint, DeclData, Expr, ExprId, TypeDef as HirTypeDef};
use crate::infer::Via;
use crate::resolve::DeclKey;
use crate::ty::{self, Class, DeclTy, Overload, Ty, TypeKind};
use std::sync::Arc;

type R<T> = Result<T, Stop>;

impl Ev<'_> {
    /// The class of the type of a subtype that evaluation keeps opaque.
    pub(super) fn class_of(&mut self, ty: &Ty) -> Option<Class> {
        ty::type_def(self.db, self.project, ty).map(|d| d.class())
    }

    /// The object access value `v` designates, read at `at`.
    pub(super) fn designated(&mut self, at: ExprId, v: &Value) -> R<(Value, Sub)> {
        let Value::Access(p) = v else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if let Some(p) = p {
            self.run.store.heap.settle(*p);
        }
        match self.run.store.heap.get(*p) {
            Ok(o) => Ok((o.value.clone(), o.sub.clone())),
            Err(b) => self.bad_access(at, b),
        }
    }

    /// The subtype of the object access value `v` designates, read at
    /// `at`, without settling a line READ has consumed from.
    pub(super) fn designated_subtype(&mut self, at: ExprId, v: &Value) -> R<Sub> {
        let Value::Access(p) = v else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        match self.run.store.heap.get(*p) {
            Ok(o) => Ok(o.sub.clone()),
            Err(b) => self.bad_access(at, b),
        }
    }

    /// The dereference at `at` of an access value that designates no
    /// object: an error for null (LRM 8.1); for an object DEALLOCATE has
    /// returned the evaluation defers (LRM 5.4.3).
    pub(super) fn bad_access<T>(&mut self, at: ExprId, b: Bad) -> R<T> {
        match b {
            Bad::Null => self.fail(
                at,
                Fault::new(
                    code::NULL_ACCESS,
                    "the access value is null, so it designates no object",
                ),
            ),
            Bad::Gone => Err(Stop::NotStatic(Why::Dangling)),
        }
    }

    /// `v`, or the object it designates when it is an access value: the
    /// prefix of an indexed name, slice, selected name or attribute name
    /// that is of an access type denotes that object (LRM 8.1).
    pub(super) fn through(&mut self, at: ExprId, v: Value) -> R<(Value, Option<Sub>)> {
        match v {
            Value::Access(_) => {
                let (v, s) = self.designated(at, &v)?;
                Ok((v, Some(s)))
            }
            v => Ok((v, None)),
        }
    }

    /// The designated subtype of the access type `ty` (LRM 5.4.1).
    pub(crate) fn designated_sub(&mut self, ty: &Ty) -> R<Sub> {
        // The declaration of a package is another type in each instance.
        let key = (self.inst.cur, ty.clone());
        if let Some(s) = self.run.designated.get(&key) {
            return s.clone();
        }
        let s = self.compute_designated(ty);
        // The designated subtype of a type declared in a body may depend
        // on the call that elaborated it.
        if matches!(ty, Ty::Decl(k) if matches!(k.arena, crate::resolve::Arena::Unit(_))) {
            self.run.designated.insert(key, s.clone());
        }
        s
    }

    fn compute_designated(&mut self, ty: &Ty) -> R<Sub> {
        let Ty::Decl(k) = ty else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let Some(def) = ty::type_def(self.db, self.project, ty) else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let TypeKind::Access { designated } = &def.kind else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        // A designated type mark without a constraint denotes the subtype
        // the mark declares; through an incomplete type declaration, the
        // first subtype of the full type (LRM 5.4.2).
        if designated.constraint.is_none() {
            if let Some(m) = &designated.mark
                && let super::DeclVal::Subtype(s) = self.decl_val(m)
            {
                return s;
            }
            let base = designated.base.clone();
            return self
                .info(&base)?
                .first
                .clone()
                .ok_or(Stop::NotStatic(Why::Typing));
        }
        let Some(x) = self.access_indication(k) else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        self.within(k.arena, |ev| ev.indication(x))
    }

    /// The access subtype `o` with the constraint `c`, which applies to the
    /// designated subtype (LRM 5.4.1). A fault in it is not reported, and one
    /// that calls a function is not evaluated but in a call that the design
    /// stage follows: no other rule reads it here.
    pub(super) fn constrain_access(&mut self, o: Arc<Opaque>, c: &Constraint) -> Arc<Opaque> {
        if self.class_of(&o.ty) != Some(Class::Access) {
            return o;
        }
        let designated = if !self.views && self.calls(c) {
            Err(Stop::NotStatic(Why::Unsupported))
        } else {
            let (issues, global) = (self.issues.len(), self.global);
            let early = self.early.take();
            let whole = match &o.designated {
                Some(s) => s.clone(),
                None => self.designated_sub(&o.ty),
            };
            let s = whole.and_then(|s| self.constrain(s, c));
            self.issues.truncate(issues);
            (self.global, self.early) = (global, early);
            s
        };
        Arc::new(Opaque {
            ty: o.ty.clone(),
            designated: Some(designated),
        })
    }

    /// Whether the constraint `c` calls a declared subprogram or reads an
    /// external name.
    fn calls(&mut self, c: &Constraint) -> bool {
        fn ranges(c: &Constraint, out: &mut Vec<ExprId>) {
            let mut todo = vec![c];
            while let Some(c) = todo.pop() {
                match c {
                    Constraint::Range(x) => out.push(*x),
                    Constraint::Array { index, element } => {
                        out.extend(index.iter().flatten());
                        todo.extend(element.as_deref());
                    }
                    Constraint::Record(list) => {
                        todo.extend(list.iter().filter_map(|f| f.1.as_ref()));
                    }
                }
            }
        }
        let mut todo = Vec::new();
        ranges(c, &mut todo);
        while let Some(x) = todo.pop() {
            let e = self.expr(x);
            if let Expr::Subtype(s) = &e {
                s.constraint.iter().for_each(|c| ranges(c, &mut todo));
            }
            let called = match self.via_ref(x) {
                Some(Via::Overload(Overload::Decl(k))) => {
                    !matches!(ty::decl_type(self.db, self.project, k), DeclTy::Literal(_))
                }
                _ => false,
            };
            if called || matches!(e, Expr::External { .. } | Expr::Allocator(_)) {
                return true;
            }
            crate::hir::expr_children(&e, &mut todo);
        }
        false
    }

    /// The subtype indication of the access type declaration `k`.
    fn access_indication(&mut self, k: &DeclKey) -> Option<ExprId> {
        let cx = self.cx_of(k.arena);
        let d = cx.table_find(k)?;
        match self.within(k.arena, |ev| ev.decl_data(d)) {
            Some(DeclData::Type(HirTypeDef::Access(x))) => Some(x),
            _ => None,
        }
    }

    /// An allocator `e` of the access type `ty` (LRM 9.3.7).
    pub(super) fn allocator(&mut self, e: ExprId, x: ExprId, ty: &Ty) -> R<Value> {
        let designated = self.designated_sub(ty)?;
        let (value, sub) = match self.expr(x) {
            Expr::Qualified { .. } => {
                let v = self.expr_in(x, None)?;
                // An array or record object takes the bounds of its
                // initial value; any other object the designated subtype.
                match &designated {
                    Sub::Scalar(_) => (self.conform(x, v, &designated)?, designated),
                    _ => self.convert_to(x, v, &designated)?,
                }
            }
            _ => {
                let sub = match self.indication(x)? {
                    s @ (Sub::Array(_) | Sub::Record(_)) => s,
                    _ => designated,
                };
                (self.default_value(&sub)?, sub)
            }
        };
        self.hold(e, scalars(&value))?;
        let p = self.run.store.heap.alloc(value, sub);
        Ok(Value::Access(Some(p)))
    }

    /// Charge `n` more scalar elements held by allocated objects, protected
    /// and file objects or effects, before they are created, against
    /// [`HEAP`].
    pub(super) fn hold(&mut self, at: ExprId, n: u64) -> R<()> {
        if self.run.store.heap.fits(n) {
            return Ok(());
        }
        self.report(
            Some(Loc::Expr(at)),
            Fault::new(
                code::LIMIT,
                format!(
                    "evaluation stopped: allocated objects, protected and file objects and effects would hold more than {HEAP} scalar elements"
                ),
            ),
            Severity::Warning,
        );
        Err(Stop::NotStatic(Why::Limit))
    }

    /// DEALLOCATE of the access value `v` (LRM 5.4.3): the object it
    /// designates is returned; the null value has no effect; the variable
    /// becomes null, which the caller writes.
    pub(super) fn deallocate(&mut self, at: ExprId, v: &Value) -> R<()> {
        match v {
            Value::Access(None) => Ok(()),
            Value::Access(Some(p)) => match self.run.store.heap.get(Some(*p)) {
                Ok(_) => {
                    self.run.store.heap.dealloc(*p);
                    Ok(())
                }
                Err(b) => self.bad_access(at, b),
            },
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// The default value of an object of an access, file or protected
    /// subtype: null for an access type (LRM 6.4.2.4); objects of the
    /// other two are created where they are declared.
    pub(super) fn opaque_default(&mut self, ty: &Ty) -> R<Value> {
        match self.class_of(ty) {
            Some(Class::Access) => Ok(Value::Access(None)),
            Some(Class::Protected) => Err(Stop::NotStatic(Why::Protected)),
            Some(Class::File) => Err(Stop::NotStatic(Why::File)),
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }
}
