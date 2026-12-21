//! Aggregates (LRM 2008 9.3.3), with the context rules for the aggregates
//! of qualified expressions (9.3.5), object declarations and assignment
//! targets (10.5.2.1, 10.6.2.1), and the subtype of an allocator (9.3.7).
//!
//! The type of an aggregate comes from its context alone, using only the
//! fact that it is composite (9.3.3.1, 12.5 d); the engine's bottom-up set
//! of an aggregate is a wildcard for any composite type. Here the type the
//! context chose types the parts:
//!
//! - a record aggregate (9.3.3.2) gives each element a value of the
//!   element's type, by position or by element name, once and only once;
//! - an array aggregate (9.3.3.3) types its choices with the index type and
//!   each value with the element type or, for a positional association or
//!   one whose choice is a discrete range, with the type of the aggregate
//!   itself; the associations of a multidimensional aggregate are
//!   subaggregates of the next dimension, or string literals for the last.
//!
//! The rules the text gives no answer to are typed as both reference tools
//! type them and never diagnosed: a positional value that is itself an
//! aggregate fits both the element type of an array of composites and the
//! type of the aggregate, and is typed as an element.
use super::code;
use super::engine::{Engine, Want};
use super::model::{Deferral, Fact, Via};
use crate::base::Name;
use crate::hir::{
    Choice, Constraint, DeclId, DeclKind, ElementAssoc, Expr, ExprId, ItemTree, ListKind, Literal,
    Values, Waveform, Waveforms,
};
use crate::resolve::{Arena, DeclKey, Def, Defer, Res};
use crate::ty::{self, AliasTy, Class, ConstraintShape, DeclTy, Subtype, Ty, TypeDef, TypeKind};
use std::collections::HashMap;
use std::sync::Arc;

impl Engine<'_> {
    /// An aggregate in a context requiring `want`.
    pub(super) fn aggregate(
        &mut self,
        e: ExprId,
        list: &[ElementAssoc],
        want: &Want,
    ) -> Option<Ty> {
        let t = match want {
            Want::Ty(t) => t.clone(),
            Want::Deferred(d) => {
                self.defer_tree(e, *d);
                return None;
            }
            // The context does not determine the type (LRM 9.3.3.1).
            Want::Any | Want::Unknown => {
                self.defer_tree(e, Deferral::Context);
                return None;
            }
        };
        if self.unknown(&t) {
            self.defer_tree(e, Deferral::Aggregate);
            return self.typed(e, t, want, Via::Value);
        }
        match self.def(&t).map(|d| d.kind) {
            Some(TypeKind::Array { .. }) => {
                let r = self.typed(e, t.clone(), want, Via::Value);
                self.array_aggregate(list, &t, 0);
                r
            }
            Some(TypeKind::Record { fields }) => {
                let r = self.typed(e, t.clone(), want, Via::Value);
                self.record_aggregate(e, list, &t, &fields);
                r
            }
            _ => {
                let s = self.cands(e);
                self.mismatch(e, &s, want);
                None
            }
        }
    }

    /// The associations of an aggregate of the array type `t`, or of a
    /// subaggregate for its index position `dim` (LRM 9.3.3.3).
    fn array_aggregate(&mut self, list: &[ElementAssoc], t: &Ty, dim: usize) {
        let Some(TypeDef {
            kind: TypeKind::Array {
                indices, element, ..
            },
            ..
        }) = self.def(t)
        else {
            return;
        };
        let n = indices.len();
        let index = indices
            .get(dim)
            .and_then(|i| i.subtype.as_ref())
            .map(|s| s.base.clone())
            .filter(|i| !self.unknown(i));
        let index_want = index.clone().map_or(Want::Unknown, Want::Ty);
        // Apart from a final others, all positional or all named. A
        // positional association after a named one is reported when the
        // aggregate is lowered.
        let positional = list.iter().any(|a| a.choices.is_none());
        let named = list.iter().find_map(|a| {
            a.choices
                .as_ref()
                .filter(|c| !matches!(c.as_slice(), [Choice::Others]))
                .map(|c| first_choice(c).unwrap_or(a.value))
        });
        // A choice that is not locally static only as the single choice of
        // the single association.
        let single = matches!(list, [a] if a.choices.as_ref().is_some_and(|c| c.len() == 1));
        let mut reported = false;
        for a in list {
            for c in a.choices.iter().flatten() {
                let Choice::Expr(x) = c else { continue };
                let x = *x;
                self.resolve_choice(x);
                if self.is_range(x) {
                    self.range(x, index.clone());
                } else {
                    self.check(x, &index_want);
                }
                if !single
                    && !reported
                    && !matches!(self.out.facts.get(x.0 as usize), Some(Fact::Error))
                    && let Some(what) = self.not_locally_static(x)
                {
                    reported = true;
                    self.issue(
                        code::AGGREGATE,
                        x,
                        format!(
                            "a choice that is not locally static, as {what}, is allowed only as the single choice of an array aggregate with one element association"
                        ),
                    );
                }
            }
            if dim + 1 < n {
                self.subaggregate(a.value, t, dim + 1, &element.base);
                continue;
            }
            // A value of the type of the aggregate is allowed for a
            // positional association, or for a choice that is a discrete
            // range, of a one-dimensional aggregate.
            let slice = n == 1
                && match a.choices.as_deref() {
                    None => true,
                    Some([Choice::Expr(x)]) => self.is_range(*x),
                    Some(_) => false,
                };
            self.element_value(a.value, &element.base, slice.then_some(t));
        }
        if positional
            && let Some(at) = named
            && !matches!(self.out.facts.get(at.0 as usize), Some(Fact::Error))
        {
            self.issue(
                code::AGGREGATE,
                at,
                "the element associations of an array aggregate must be all positional or all named, apart from a final others"
                    .to_owned(),
            );
        }
    }

    /// The value of an association of an array aggregate: of the element
    /// type, or of the type of the aggregate where `whole` is given.
    fn element_value(&mut self, v: ExprId, element: &Ty, whole: Option<&Ty>) {
        let s = self.cands(v);
        if let Some(d) = self.opaque(v) {
            self.defer_tree(v, d);
            return;
        }
        let as_element = self.accepts(&s, element);
        let as_whole = whole.is_some_and(|w| self.accepts(&s, w));
        let want = match (as_element, as_whole, whole) {
            (false, true, Some(w)) => w.clone(),
            // A value that fits both only through a wildcard: an aggregate
            // in an array of composites. Both tools take it as an element
            // (LRM 9.3.3.3 allows either; 12.5 d gives no unique type).
            (true, true, _) if s.tys.is_empty() => element.clone(),
            (true, true, _) => {
                self.defer_tree(v, Deferral::Context);
                return;
            }
            _ => element.clone(),
        };
        self.check(v, &Want::Ty(want));
    }

    /// A subaggregate of the array type `t` for index position `dim`, or a
    /// string literal in its place for the last position of an array of a
    /// character type (LRM 9.3.3.3).
    fn subaggregate(&mut self, v: ExprId, t: &Ty, dim: usize, element: &Ty) {
        let last = self.def(t).is_some_and(
            |d| matches!(d.kind, TypeKind::Array { ref indices, .. } if indices.len() == dim + 1),
        );
        match self.expr(v) {
            Expr::Aggregate(list) => {
                self.set_fact(v, Fact::typed(t.clone(), None, Via::Subaggregate));
                self.array_aggregate(&list, t, dim);
            }
            Expr::Literal(Literal::String(text) | Literal::BitString(text)) if last => {
                self.string_subaggregate(v, &text, t, element);
            }
            _ => self.defer_tree(v, Deferral::Aggregate),
        }
    }

    /// A string or bit string literal as the last subaggregate: each
    /// character a literal of the element type, visible here (LRM 9.3.2).
    fn string_subaggregate(&mut self, v: ExprId, text: &str, t: &Ty, element: &Ty) {
        let literals = match self.def(element) {
            Some(TypeDef {
                kind: TypeKind::Enumeration { literals },
                ..
            }) if literals.iter().any(|l| l.as_str().starts_with('\'')) => literals,
            _ => {
                self.defer_tree(v, Deferral::Aggregate);
                return;
            }
        };
        let name = self.ty_name(element);
        let mut seen: Vec<char> = Vec::new();
        for c in text.chars() {
            if seen.contains(&c) {
                continue;
            }
            seen.push(c);
            let n = Name::character(&format!("'{c}'"));
            if !literals.contains(&n) {
                self.issue(
                    code::LITERAL,
                    v,
                    format!(
                        "'{c}' is not a literal of {name}, the element type of {}",
                        { self.ty_name(t) }
                    ),
                );
                return;
            }
            // As for a string literal of a one-dimensional array: only a
            // character visible as a literal of two other types and not of
            // the element type is diagnosed (decision 0016).
            let (visible, others) = self.literal_visibility(&n, element);
            if !visible && others >= 2 {
                self.issue(
                    code::LITERAL,
                    v,
                    format!("'{c}' of {name} is not visible here"),
                );
                return;
            }
        }
        self.set_fact(v, Fact::typed(t.clone(), None, Via::Subaggregate));
    }

    /// The associations of an aggregate of the record type `t` (LRM
    /// 9.3.3.1, 9.3.3.2).
    fn record_aggregate(
        &mut self,
        e: ExprId,
        list: &[ElementAssoc],
        t: &Ty,
        fields: &[(Name, Subtype)],
    ) {
        let record = self.ty_name(t);
        let mut given = vec![false; fields.len()];
        let mut next = 0usize;
        let by_name: HashMap<&Name, usize> = fields
            .iter()
            .enumerate()
            .map(|(i, (f, _))| (f, i))
            .collect();
        let mut broken = false;
        for a in list {
            let mut targets: Vec<usize> = Vec::new();
            match &a.choices {
                None => {
                    if next < fields.len() {
                        targets.push(next);
                        next += 1;
                    } else {
                        broken = true;
                        self.check(a.value, &Want::Unknown);
                        self.issue(
                            code::AGGREGATE,
                            a.value,
                            format!(
                                "record type {record} has {} elements, and the aggregate gives more",
                                fields.len()
                            ),
                        );
                        continue;
                    }
                }
                Some(choices) => {
                    for c in choices {
                        match c {
                            Choice::Others => {
                                let rest: Vec<usize> = (0..fields.len())
                                    .filter(|i| !given[*i] && !targets.contains(i))
                                    .collect();
                                if rest.is_empty() {
                                    broken = true;
                                    self.issue(
                                        code::AGGREGATE,
                                        e,
                                        format!(
                                            "others stands for no element of record type {record}"
                                        ),
                                    );
                                }
                                targets.extend(rest);
                            }
                            Choice::Expr(x) => {
                                let x = *x;
                                let found = match self.expr(x) {
                                    Expr::Name(n) => by_name.get(&n).copied().ok_or(n),
                                    _ => {
                                        broken = true;
                                        self.issue(
                                            code::AGGREGATE,
                                            x,
                                            "a choice of a record aggregate must be an element name or others"
                                                .to_owned(),
                                        );
                                        continue;
                                    }
                                };
                                match found {
                                    Ok(i) if given[i] || targets.contains(&i) => {
                                        broken = true;
                                        self.issue(
                                            code::AGGREGATE,
                                            x,
                                            format!(
                                                "element {} of record type {record} is given more than once",
                                                fields[i].0
                                            ),
                                        );
                                    }
                                    Ok(i) => targets.push(i),
                                    Err(n) => {
                                        broken = true;
                                        self.issue(
                                            code::NO_ELEMENT,
                                            x,
                                            format!(
                                                "record type {record} has no element named {n}"
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for &i in &targets {
                given[i] = true;
            }
            let mut types: Vec<Ty> = Vec::new();
            for &i in &targets {
                if !types.contains(&fields[i].1.base) {
                    types.push(fields[i].1.base.clone());
                }
            }
            match types.as_slice() {
                [one] => {
                    let one = one.clone();
                    self.record_value(a.value, &one);
                }
                [] => {
                    self.check(a.value, &Want::Unknown);
                }
                _ => {
                    let names: Vec<String> =
                        targets.iter().map(|&i| fields[i].0.to_string()).collect();
                    broken = true;
                    let at = a.choices.as_deref().and_then(first_choice).unwrap_or(e);
                    self.issue(
                        code::AGGREGATE,
                        at,
                        format!(
                            "one association gives elements {} of record type {record}, which are not all of one type",
                            names.join(", ")
                        ),
                    );
                    self.check(a.value, &Want::Unknown);
                }
            }
        }
        // Each element once and only once (LRM 9.3.3.1).
        let missing: Vec<String> = fields
            .iter()
            .zip(&given)
            .filter(|(_, g)| !**g)
            .map(|((f, _), _)| f.to_string())
            .collect();
        if !broken && !missing.is_empty() {
            let (word, list) = if missing.len() == 1 {
                ("element", missing[0].clone())
            } else {
                ("elements", missing.join(", "))
            };
            self.issue(
                code::AGGREGATE,
                e,
                format!("the aggregate of record type {record} gives no value for {word} {list}"),
            );
        }
    }

    fn record_value(&mut self, v: ExprId, t: &Ty) {
        self.cands(v);
        if let Some(d) = self.opaque(v) {
            self.defer_tree(v, d);
            return;
        }
        self.check(v, &Want::Ty(t.clone()));
    }

    /// A simple name as a choice of an array aggregate, which name
    /// resolution leaves to typing: it denotes an index value or a discrete
    /// subtype visible at the place.
    fn resolve_choice(&mut self, x: ExprId) {
        let Expr::Name(n) = self.expr(x) else { return };
        if !matches!(self.res.get(&x), Some(Res::Deferred(Defer::Choice))) {
            return;
        }
        let (scope, pos) = self.place;
        let defs =
            crate::resolve::resolve_name_query(self.db, self.project, scope, pos, n).candidates();
        let overloadable = |d: &Def, e: &mut Self| match d {
            Def::Implicit(_) => true,
            Def::Decl(k) => matches!(
                ty::decl_type(e.db, e.project, k),
                DeclTy::Literal(_)
                    | DeclTy::Subprogram(_)
                    | DeclTy::Alias(AliasTy::Subprogram { .. })
            ),
            _ => false,
        };
        let mut single = Vec::new();
        let mut over = Vec::new();
        for d in defs {
            if overloadable(&d, self) {
                over.push(d);
            } else {
                single.push(d);
            }
        }
        let res = match (single.as_slice(), over.is_empty()) {
            ([d], true) => Res::Def(d.clone()),
            ([], false) if over.len() == 1 => Res::Def(over.remove(0)),
            ([], false) => Res::Overloaded(Arc::from(over)),
            // Not declared, or not one meaning: name resolution reports
            // neither in a choice; typing leaves it.
            _ => return,
        };
        self.res.insert(x, res);
    }

    /// Why a choice is certainly not a locally static expression, if it is
    /// not: it names a signal, variable, file, port, subprogram parameter
    /// or loop or generate parameter outside the prefix of an attribute
    /// (LRM 9.4.2). Other choices are taken as static.
    fn not_locally_static(&mut self, x: ExprId) -> Option<String> {
        let mut stack = vec![x];
        let mut guard = 0usize;
        while let Some(y) = stack.pop() {
            guard += 1;
            if guard > 10_000 {
                return None;
            }
            match self.expr(y) {
                Expr::Name(n) => {
                    if let Some(Res::Def(Def::Decl(k))) = self.res.get(&y).cloned()
                        && let Some(what) = self.dynamic_object(&k)
                    {
                        return Some(format!("{what} {n}"));
                    }
                }
                Expr::Attribute { .. } | Expr::Subtype(_) => {}
                Expr::Apply { prefix, args } => {
                    if !matches!(self.expr(prefix), Expr::Attribute { .. }) {
                        stack.push(prefix);
                    }
                    for a in &args {
                        if let crate::hir::Actual::Expr(v) = a.actual {
                            stack.push(v);
                        }
                    }
                }
                ref other => super::engine::children(other, &mut stack),
            }
        }
        None
    }

    /// The kind of object a declaration is, if its name is never a locally
    /// static primary (LRM 9.4.2).
    fn dynamic_object(&mut self, k: &DeclKey) -> Option<&'static str> {
        match self.decl_kind(k)? {
            DeclKind::Signal(_) | DeclKind::Guard => Some("the signal"),
            DeclKind::Variable { .. } => Some("the variable"),
            DeclKind::File => Some("the file"),
            DeclKind::InterfaceObject {
                list: ListKind::Port,
                ..
            } => Some("the port"),
            DeclKind::InterfaceObject {
                list: ListKind::Parameter,
                ..
            } => Some("the parameter"),
            DeclKind::LoopParameter | DeclKind::GenerateParameter => Some("the parameter"),
            _ => None,
        }
    }

    /// The kind of a declaration, wherever it is declared.
    fn decl_kind(&mut self, k: &DeclKey) -> Option<DeclKind> {
        let base = k.uninstantiated();
        let (file, ast, key) = super::split(base.arena);
        let table = crate::resolve::table_query(self.db, file, ast, key);
        let d = table.find(&base)?;
        let read = |tree: &ItemTree| tree.decl(d).kind.clone();
        Some(match base.arena {
            Arena::Unit(u) => read(&crate::hir::item_tree(self.db, u)),
            Arena::Body(b) => read(&crate::hir::body(self.db, b).locals),
        })
    }

    /// Whether the subtype `s` of an array type has an index constraint,
    /// itself or through the marks it names: None when that is not known
    /// here, as for a subtype given by an attribute.
    fn index_constrained(&mut self, s: &Subtype) -> Option<bool> {
        let mut constraint = s.constraint.clone();
        let mut mark = s.mark.clone();
        let mut base = s.base.clone();
        for _ in 0..32 {
            match &constraint {
                Some(ConstraintShape::Array {
                    indices: Some(_), ..
                }) => return Some(true),
                Some(ConstraintShape::Attribute) => return None,
                _ => {}
            }
            let Some(k) = mark.take() else {
                return match self.def(&base) {
                    Some(TypeDef {
                        kind: TypeKind::Array { constrained, .. },
                        ..
                    }) => Some(constrained),
                    _ => None,
                };
            };
            match ty::decl_type(self.db, self.project, &k) {
                DeclTy::Type(TypeDef {
                    kind: TypeKind::Array { constrained, .. },
                    ..
                }) => return Some(constrained),
                DeclTy::Subtype(sub) | DeclTy::Alias(AliasTy::Type { subtype: sub, .. }) => {
                    constraint = sub.constraint;
                    mark = sub.mark;
                    base = sub.base;
                }
                _ => return None,
            }
        }
        None
    }

    /// An aggregate with an others choice whose index range its context
    /// does not determine: `what` is the subtype that leaves it open (LRM
    /// 9.3.3.3). The aggregate or the first of its subaggregates that has
    /// one is reported.
    fn others_without_range(&mut self, e: ExprId, what: &str) {
        let mut stack = vec![e];
        while let Some(x) = stack.pop() {
            let Expr::Aggregate(list) = self.expr(x) else {
                continue;
            };
            if !matches!(
                self.out.facts.get(x.0 as usize),
                Some(Fact::Typed(t)) if matches!(t.via, Via::Value | Via::Subaggregate)
            ) {
                continue;
            }
            if list.iter().any(|a| {
                a.choices
                    .as_ref()
                    .is_some_and(|c| c.contains(&Choice::Others))
            }) {
                self.issue(
                    code::AGGREGATE,
                    x,
                    format!(
                        "the index range of an aggregate with others is not determined here: {what} is not constrained"
                    ),
                );
                return;
            }
            for a in list.iter().rev() {
                if matches!(
                    self.out.facts.get(a.value.0 as usize),
                    Some(Fact::Typed(t)) if t.via == Via::Subaggregate
                ) {
                    stack.push(a.value);
                }
            }
        }
    }

    /// The initial value or default `e` of the object declaration `d` of
    /// type `t`: an aggregate with others needs a constant, variable,
    /// signal, generic or port of a constrained array subtype (LRM 9.3.3.3
    /// b, c, f, g).
    pub(super) fn object_aggregate(&mut self, d: DeclId, e: ExprId, t: &DeclTy) {
        if !matches!(self.expr(e), Expr::Aggregate(_)) {
            return;
        }
        let DeclTy::Object(s) = t else { return };
        let Some(k) = self.table.key(d).cloned() else {
            return;
        };
        let object = matches!(
            self.decl_kind(&k),
            Some(
                DeclKind::Constant { .. }
                    | DeclKind::Variable { .. }
                    | DeclKind::Signal(_)
                    | DeclKind::InterfaceObject {
                        list: ListKind::Generic | ListKind::Port,
                        ..
                    }
            )
        );
        if !object || self.class(&s.base) != Some(Class::Array) {
            return;
        }
        if self.index_constrained(s) == Some(false) {
            let what = self.subtype_name(s);
            self.others_without_range(e, &what);
        }
    }

    /// The operand of the qualified expression `mark'operand`: an aggregate
    /// with others needs a constrained array subtype (LRM 9.3.3.3 i).
    pub(super) fn qualified_aggregate(&mut self, mark: ExprId, operand: ExprId) {
        if !matches!(self.expr(operand), Expr::Aggregate(_)) {
            return;
        }
        let Some(s) = self.mark_subtype(mark) else {
            return;
        };
        if self.class(&s.base) == Some(Class::Array) && self.index_constrained(&s) == Some(false) {
            let what = self.subtype_name(&s);
            self.others_without_range(operand, &what);
        }
    }

    /// The subtype indication `x` of an allocator: an array subtype must be
    /// constrained (LRM 9.3.7). Only a missing index constraint is reported;
    /// the constraints of elements are not checked.
    pub(super) fn allocated_subtype(&mut self, x: ExprId) {
        let (mark, constraint) = match self.expr(x) {
            Expr::Subtype(si) => (si.mark, si.constraint),
            Expr::Name(_) | Expr::Selected { .. } => (x, None),
            _ => return,
        };
        if matches!(constraint, Some(Constraint::Array { index: Some(_), .. })) {
            return;
        }
        let Some(s) = self.mark_subtype(mark) else {
            return;
        };
        if self.class(&s.base) == Some(Class::Array) && self.index_constrained(&s) == Some(false) {
            let what = self.subtype_name(&s);
            self.issue(
                code::ALLOCATOR,
                x,
                format!("the subtype of an allocator must be constrained, and {what} is not"),
            );
        }
    }

    /// The subtype a type mark denotes.
    fn mark_subtype(&mut self, mark: ExprId) -> Option<Subtype> {
        let base = self.mark(mark)?;
        let k = match self.res.get(&mark)? {
            Res::Def(Def::Decl(k)) => k.clone(),
            _ => return None,
        };
        Some(Subtype {
            base,
            mark: Some(k),
            resolution: None,
            constraint: None,
        })
    }

    fn subtype_name(&self, s: &Subtype) -> String {
        s.mark
            .as_ref()
            .map_or_else(|| self.ty_name(&s.base), |m| m.name.to_string())
    }

    /// An assignment target in the form of an aggregate: its type is the
    /// type of the values assigned, typed without it (LRM 10.5.2.1,
    /// 10.6.2.1). Left deferred unless they all have one composite type.
    pub(super) fn aggregate_target(&mut self, target: ExprId, values: &[ExprId]) {
        if !matches!(self.expr(target), Expr::Aggregate(_)) || values.is_empty() {
            return;
        }
        let mut found: Option<Ty> = None;
        for v in values {
            match self.out.facts.get(v.0 as usize) {
                Some(Fact::Typed(t)) if found.as_ref().is_none_or(|f| *f == t.ty) => {
                    found = Some(t.ty.clone());
                }
                _ => return,
            }
        }
        let Some(t) = found else { return };
        if self.unknown(&t) || !matches!(self.class(&t), Some(Class::Array | Class::Record)) {
            return;
        }
        self.forget(target);
        self.check(target, &Want::Ty(t));
    }

    /// The values of a variable assignment or force.
    pub(super) fn assigned_values(v: &Values) -> Vec<ExprId> {
        match v {
            Values::Simple(e) => vec![*e],
            Values::Conditional(list) => list.iter().map(|(e, _)| *e).collect(),
            Values::Selected { alternatives, .. } => alternatives.iter().map(|(e, _)| *e).collect(),
        }
    }

    /// The values of the waveform elements of a signal assignment.
    pub(super) fn waveform_values(w: &Waveforms) -> Vec<ExprId> {
        let mut out = Vec::new();
        let mut add = |w: &Waveform| {
            if let Waveform::Elements(list) = w {
                out.extend(list.iter().map(|(v, _)| *v));
            }
        };
        match w {
            Waveforms::Simple(x) => add(x),
            Waveforms::Conditional(list) => list.iter().for_each(|(x, _)| add(x)),
            Waveforms::Selected { alternatives, .. } => {
                alternatives.iter().for_each(|(x, _)| add(x))
            }
        }
        out
    }
}

/// The first choice expression of an association.
fn first_choice(choices: &[Choice]) -> Option<ExprId> {
    choices.iter().find_map(|c| match c {
        Choice::Expr(x) => Some(*x),
        Choice::Others => None,
    })
}
