//! Aggregates (LRM 2008 9.3.3), with the contexts that give an aggregate
//! with others its index range (9.3.3.3 a to k), the rules of aggregate
//! targets (10.5.2.1, 10.6.2.1), and the
//! subtype of an allocator (9.3.7).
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
//! Two forms are deviations from the text (decisions 0020 and 0033): they
//! are typed and evaluated in every mode, and reported with codes of the
//! deviation table, which strict mode turns into errors:
//!
//! - an aggregate given as a positional element of an array of composites
//!   fits both the element type and the type of the aggregate (9.3.3.3), so
//!   the text leaves two interpretations and rejects it (9.3.3.1, 12.5 d,
//!   12.5); it is typed as an element (DT0900);
//! - an aggregate with others as the value of an element association of
//!   another aggregate is in no context of the exhaustive list of 9.3.3.3,
//!   whose item k covers only subaggregates of multidimensional arrays
//!   (DT0901).
//!
//! An aggregate with others as the default of a subprogram parameter of a
//! fully constrained subtype is not reported: items b and c of 9.3.3.3
//! name only port and generic defaults, but item a covers it when the
//! default is the actual, as 9.3.4 and 10.7 say it is, so the text is open.
use super::code;
use super::engine::{Engine, Want};
use super::model::{Deferral, Fact, Issue, Via};
use crate::base::Name;
use crate::base::strict;
use crate::hir::{
    BodyId, Choice, Constraint, DeclId, DeclKind, ElementAssoc, Expr, ExprId, ItemTree, ListKind,
    Literal, ObjectClass, StmtKind, Values, Waveform, Waveforms,
};
use crate::resolve::{Arena, DeclKey, Def, Defer, Res};
use crate::ty::{
    self, AliasTy, Class, ConstraintShape, DeclTy, Overload, Profile, Subtype, Ty, TypeDef,
    TypeKind,
};
use std::collections::HashMap;
use std::sync::Arc;

impl Engine<'_> {
    /// An aggregate in a context requiring `want`.
    #[inline(never)]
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
                let before = self.out.issues.len();
                self.resolve_choice(x);
                // A parameter of the list the choice is in is reported as
                // that alone.
                let own = self.out.issues[before..]
                    .iter()
                    .any(|i| i.code == crate::resolve::code::OWN_LIST);
                if self.is_range(x) {
                    self.range(x, index.clone());
                } else {
                    self.check(x, &index_want);
                }
                if !single
                    && !own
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
        let mut nested = false;
        let want = match (as_element, as_whole, whole) {
            (false, true, Some(w)) => w.clone(),
            // A value that fits both only through a wildcard: an aggregate
            // in an array of composites. LRM 9.3.3.3 allows either type,
            // and its own type must come from the context alone (9.3.3.1,
            // 12.5 d), so the text leaves two interpretations (12.5). It is
            // typed as an element, a deviation (decision 0033).
            (true, true, _) if s.tys.is_empty() => {
                nested = true;
                element.clone()
            }
            (true, true, _) => {
                self.defer_tree(v, Deferral::Context);
                return;
            }
            _ => element.clone(),
        };
        self.mark_element(v);
        self.check(v, &Want::Ty(want));
        if nested
            && matches!(
                self.out.facts.get(v.0 as usize),
                Some(Fact::Typed(t)) if t.via == Via::Value
            )
        {
            self.deviation(
                strict::NESTED_AGGREGATE,
                v,
                "an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)"
                    .to_owned(),
            );
        }
        self.element_others(v);
    }

    /// A subaggregate of the array type `t` for index position `dim`, or a
    /// string literal in its place for the last position of an array of a
    /// character type (LRM 9.3.3.3).
    fn subaggregate(&mut self, v: ExprId, t: &Ty, dim: usize, element: &Ty) {
        let last = self.def(t).is_some_and(
            |d| matches!(d.kind, TypeKind::Array { ref indices, .. } if indices.len() == dim + 1),
        );
        let inner = self.unparen(v);
        match self.expr(inner) {
            Expr::Aggregate(list) => {
                self.set_fact(inner, Fact::typed(t.clone(), None, Via::Subaggregate));
                self.array_aggregate(&list, t, dim);
            }
            Expr::Literal(Literal::String(text) | Literal::BitString(text)) if last => {
                self.string_subaggregate(inner, &text, t, element);
            }
            _ => {
                self.defer_tree(v, Deferral::Aggregate);
                return;
            }
        }
        if inner != v {
            self.paren_subaggregate(v, inner);
        }
    }

    /// A subaggregate, or a string literal in its place, enclosed in the
    /// parentheses `v`: LRM 9.3.3.3 asks for an aggregate or a value of the
    /// (n-1)-dimensional array, and a parenthesised expression is neither,
    /// as an array type has no type of its rows. Typed as if the
    /// parentheses were absent, a deviation (decision 0033).
    fn paren_subaggregate(&mut self, v: ExprId, inner: ExprId) {
        let fact = self
            .out
            .facts
            .get(inner.0 as usize)
            .cloned()
            .unwrap_or_default();
        let mut e = v;
        while e != inner {
            self.set_fact(e, fact.clone());
            let Expr::Paren(x) = self.expr(e) else { break };
            e = x;
        }
        if matches!(fact, Fact::Typed(_)) {
            self.deviation(
                strict::PAREN_SUBAGGREGATE,
                v,
                "a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)"
                    .to_owned(),
            );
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
        self.mark_element(v);
        self.check(v, &Want::Ty(t.clone()));
        self.element_others(v);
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
        let visible =
            crate::resolve::resolve_name_query(self.db, self.project, scope, pos, n.clone());
        // The choice of an array aggregate is an expression or a discrete
        // range (LRM 9.3.3.1), so its name is reported as any other is.
        if let Some((code, message)) = crate::resolve::undenoted(self.db, &n, &visible) {
            self.out.issues.push(Issue {
                related: Vec::new(),
                code,
                expr: x,
                message,
            });
            return;
        }
        let defs = visible.candidates();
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
            // Only a use clause that failed might declare it, or a region
            // declares it twice: both are reported where they are.
            _ => return,
        };
        if let Res::Def(Def::Decl(k)) = &res {
            self.out.choices.push((x, k.clone()));
            // A deferred constant named here before its full declaration
            // (LRM 4.8), which name resolution left to typing.
            if let Some((code, message)) =
                crate::resolve::choice_issue(self.db, self.project, x, k, self.place, &n)
            {
                // The choice keeps its type: it is typed next, and the code
                // may be a deviation, which changes no fact.
                self.out.issues.push(Issue {
                    related: vec![(Def::Decl(k.clone()), "deferred here")],
                    code,
                    expr: x,
                    message,
                });
            }
            if let Some((code, message)) =
                crate::resolve::own_list_issue(self.db, k, self.place, &n)
            {
                self.out.issues.push(Issue {
                    related: Vec::new(),
                    code,
                    expr: x,
                    message,
                });
            }
        }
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

    /// What the subtype `s` tells about the index range of an aggregate
    /// with others in its place: whether it is a fully constrained array
    /// subtype (LRM 9.3.3.3, 5.1).
    fn array_bound(&mut self, s: &Subtype) -> Bound {
        if self.class(&s.base) != Some(Class::Array) {
            return Bound::Unknown;
        }
        match self.index_constrained(s) {
            Some(true) => match self.fully_constrained(s, 0) {
                Some(false) => {
                    let name = self.subtype_name(s);
                    Bound::Open(format!(
                        "the subtype of {name} here is not fully constrained"
                    ))
                }
                _ => Bound::Closed,
            },
            Some(false) => {
                let name = self.subtype_name(s);
                Bound::Open(format!("{name} has no index constraint"))
            }
            None => Bound::Unknown,
        }
    }

    /// Whether `e` is an aggregate, enclosed in any number of parentheses or
    /// none: the checks of the contexts of LRM 9.3.3.3 see through them.
    pub(super) fn is_aggregate(&self, e: ExprId) -> bool {
        matches!(self.expr(self.unparen(e)), Expr::Aggregate(_))
    }

    /// An aggregate with others in a context whose subtype is `bound`
    /// (LRM 9.3.3.3): reported where the subtype is not fully constrained,
    /// also when the aggregate is enclosed in parentheses, which give it no
    /// index range either.
    fn others_in(&mut self, e: ExprId, bound: Bound) {
        if let Bound::Open(why) = bound
            && self.is_aggregate(e)
        {
            self.others_without_range(e, &why);
        }
    }

    /// An aggregate with an others choice whose index range its context
    /// does not determine, for the reason `why` (LRM 9.3.3.3). The
    /// aggregate or the first of its subaggregates that has one is
    /// reported.
    fn others_without_range(&mut self, e: ExprId, why: &str) {
        if let Some(x) = self.others_at(e) {
            // With parentheses around it or without, the aggregate has no
            // index range here, so it is not also the deviation of an
            // aggregate in parentheses (DT0906).
            if !self.paren_others.insert(x) {
                self.out
                    .issues
                    .retain(|i| !(i.code == strict::PAREN_OTHERS && i.expr == x));
            }
            self.issue(
                code::AGGREGATE,
                x,
                format!(
                    "the index range of an aggregate with others is not determined here: {why}"
                ),
            );
        }
    }

    /// The typed aggregate `e`, or the first of its subaggregates, that has
    /// an others choice; either may be enclosed in parentheses.
    fn others_at(&mut self, e: ExprId) -> Option<ExprId> {
        let mut stack = vec![e];
        while let Some(x) = stack.pop() {
            let x = self.unparen(x);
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
                return Some(x);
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
        None
    }

    /// The value `v` of an element association of an aggregate, once
    /// typed: an aggregate with others there, or in one of its
    /// subaggregates, stands in no context of the exhaustive list of LRM
    /// 9.3.3.3 a to k, whose item k admits subaggregates only. Accepted as
    /// a deviation (decision 0033).
    fn element_others(&mut self, v: ExprId) {
        let v = self.unparen(v);
        if matches!(self.expr(v), Expr::Aggregate(_))
            && let Some(x) = self.others_at(v)
            && self.array_others(x)
        {
            self.deviation(
                strict::ELEMENT_OTHERS,
                x,
                "an aggregate with others as the value of an element association of another aggregate is in no context that determines its index range (LRM 9.3.3.3)"
                    .to_owned(),
            );
        }
    }

    /// The initial value or default `e` of the object declaration `d` of
    /// type `t`: an aggregate with others needs a constant, variable,
    /// signal, generic or port of a constrained array subtype (LRM 9.3.3.3
    /// b, c, f, g). A subprogram parameter is held to the same bound: no
    /// context of the list names its default, so whether a constrained one
    /// may take such an aggregate is open, but an unconstrained one never
    /// can.
    pub(super) fn object_aggregate(&mut self, d: DeclId, e: ExprId, t: &DeclTy) {
        if !self.is_aggregate(e) {
            return;
        }
        let DeclTy::Object(s) = t else { return };
        let Some(k) = self.table.key(d).cloned() else {
            return;
        };
        let object = match self.decl_kind(&k) {
            Some(
                DeclKind::Constant { .. }
                | DeclKind::Variable { .. }
                | DeclKind::Signal(_)
                | DeclKind::InterfaceObject {
                    list: ListKind::Generic | ListKind::Port,
                    ..
                },
            ) => true,
            // The body's copy of a declared subprogram's default is
            // checked at the declaration (LRM 4.10).
            Some(DeclKind::InterfaceObject {
                list: ListKind::Parameter,
                ..
            }) => {
                !super::static_rules::completes(self.db, self.project, self.arena, &self.table, d)
            }
            _ => false,
        };
        if object {
            let bound = self.array_bound(s);
            self.others_in(e, bound);
        }
    }

    /// The actual `x` associated in whole with a generic or port of the
    /// declared subtype `s` in a map: an aggregate with others needs a
    /// fully constrained array subtype there (LRM 9.3.3.3 a).
    pub(super) fn map_aggregate(&mut self, s: &Subtype, x: ExprId) {
        if self.is_aggregate(x) {
            let bound = self.array_bound(s);
            self.others_in(x, bound);
        }
    }

    /// The operand of the qualified expression `mark'operand`: an aggregate
    /// with others needs a constrained array subtype (LRM 9.3.3.3 i).
    pub(super) fn qualified_aggregate(&mut self, mark: ExprId, operand: ExprId) {
        if let Some(s) = self.mark_subtype(mark) {
            let bound = self.array_bound(&s);
            self.others_in(operand, bound);
        }
    }

    /// The actual `x` of parameter `p` of the call of `ov`: an aggregate
    /// with others needs a formal of a fully constrained array subtype, or a
    /// formal written as a slice (LRM 9.3.3.3 a). An array parameter of a
    /// predefined operation has the type it is declared for, whose base type
    /// has no index constraint, or STRING (LRM 5.1, 5.3.2.1, 5.3.2.4,
    /// 5.5.2, 16.3); only the VALUE parameter of READ and WRITE has the
    /// subtype of the file type's type mark (LRM 5.5.2).
    pub(super) fn actual_aggregate(
        &mut self,
        ov: &Overload,
        p: usize,
        formal: Option<ExprId>,
        x: ExprId,
    ) {
        if !self.is_aggregate(x) || formal.is_some_and(|f| !matches!(self.expr(f), Expr::Name(_))) {
            return;
        }
        let bound = match ov {
            Overload::Decl(k) => match ty::decl_type(self.db, self.project, k) {
                DeclTy::Subprogram(profile)
                | DeclTy::Alias(AliasTy::Subprogram { profile, .. }) => {
                    match profile.params.get(p) {
                        Some(param) => {
                            let s = param.subtype.clone();
                            self.array_bound(&s)
                        }
                        None => Bound::Unknown,
                    }
                }
                _ => Bound::Unknown,
            },
            Overload::Implicit(t, i) => {
                let op = ty::implicit_ops(self.db, self.project, t)
                    .get(*i as usize)
                    .cloned();
                let param = op.and_then(|op| {
                    op.params
                        .get(p)
                        .map(|q| (op.name.clone(), q.name, q.ty.clone()))
                });
                match param {
                    // READ and WRITE declare VALUE with the type mark of
                    // the file type (LRM 5.5.2).
                    Some((_, "value", _))
                        if let Some(TypeDef {
                            kind: TypeKind::File { of, .. },
                            ..
                        }) = self.def(t) =>
                    {
                        self.array_bound(&of)
                    }
                    Some((name, _, pt)) if self.class(&pt) == Some(Class::Array) => {
                        let tn = self.ty_name(&pt);
                        Bound::Open(format!(
                            "the parameters of the predefined {name} have the base type of {tn}, which has no index constraint"
                        ))
                    }
                    _ => Bound::Unknown,
                }
            }
        };
        self.others_in(x, bound);
    }

    /// The value `e` of a return statement: an aggregate with others needs
    /// a function whose result subtype is a constrained array subtype (LRM
    /// 9.3.3.3 d).
    pub(super) fn return_aggregate(&mut self, e: ExprId) {
        if !self.is_aggregate(e) {
            return;
        }
        let Arena::Body(id @ BodyId::Subprogram(u, _)) = self.arena else {
            return;
        };
        let scope = crate::hir::body_scope(self.db, id);
        let Some(d) = scope.decl else { return };
        let parent = scope.parent.map_or(Arena::Unit(u), Arena::Body);
        let (file, ast, key) = super::split(parent);
        let Some(k) = crate::resolve::table_query(self.db, file, ast, key)
            .key(d)
            .cloned()
        else {
            return;
        };
        if let DeclTy::Subprogram(Profile {
            result: Some(r), ..
        }) = ty::decl_type(self.db, self.project, &k)
        {
            let bound = self.array_bound(&r);
            self.others_in(e, bound);
        }
    }

    /// The value `e` of the attribute specification `d`: an aggregate with
    /// others needs an attribute of a constrained array subtype (LRM
    /// 9.3.3.3 h).
    pub(super) fn attribute_aggregate(&mut self, d: DeclId, e: ExprId) {
        if !self.is_aggregate(e) {
            return;
        }
        let Some(name) = self.table.key(d).map(|k| k.name.clone()) else {
            return;
        };
        let (scope, pos) = self.place;
        let v = crate::resolve::resolve_name_query(self.db, self.project, scope, pos, name);
        for def in v.candidates() {
            if let Def::Decl(k) = def
                && let DeclTy::Attribute(s) = ty::decl_type(self.db, self.project, &k)
            {
                let bound = self.array_bound(&s);
                self.others_in(e, bound);
                return;
            }
        }
    }

    /// The message `m` of an assertion or report, of type STRING: no place
    /// of LRM 9.3.3.3 a to k, so an aggregate with others there has no
    /// index range (LRM 10.3, 10.4).
    pub(super) fn message_aggregate(&mut self, m: ExprId) {
        if !self.is_aggregate(m) {
            return;
        }
        let s = Subtype::of(self.lang_ty(crate::ty::Lang::String));
        let bound = self.array_bound(&s);
        self.others_in(m, bound);
    }

    /// A choice `x` of the case selector `sel`: an aggregate with others
    /// needs a selector whose subtype is a locally static array subtype
    /// (LRM 9.3.3.3 j). Reported where the subtype has no index
    /// constraint, so it is not locally static.
    pub(super) fn choice_aggregate(&mut self, x: ExprId, sel: ExprId) {
        if !self.is_aggregate(x) {
            return;
        }
        let bound = self.selector_bound(sel);
        self.others_in(x, bound);
    }

    /// What a case selector tells about the index range of an aggregate
    /// with others among its choices (LRM 9.3.3.3 j). A slice qualifies
    /// only when its prefix is itself a selector that does.
    fn selector_bound(&mut self, sel: ExprId) -> Bound {
        let mut whole = sel;
        let mut slices = 0;
        loop {
            let mut e = whole;
            while let Expr::Paren(x) = self.src.expr(e) {
                e = *x;
            }
            match self.src.expr(e) {
                Expr::Apply { prefix, .. }
                    if matches!(
                        self.out.facts.get(e.0 as usize),
                        Some(Fact::Typed(t)) if matches!(t.via, Via::Slice)
                    ) =>
                {
                    whole = *prefix;
                    slices += 1;
                }
                _ => break,
            }
        }
        let bound = match self.designated_bound(whole) {
            Some(b) => b,
            None => self.expr_bound(whole),
        };
        match bound {
            b if slices == 0 => b,
            Bound::Open(why) => Bound::Open(format!(
                "{}{why}",
                "a slice gives its range only when its prefix does, and ".repeat(slices)
            )),
            _ => Bound::Closed,
        }
    }

    /// A case selector `p.all`, in parentheses or not, names the object an
    /// access value designates (LRM 8.3). Its subtype is locally static
    /// only when the designated subtype constrains its index range;
    /// otherwise the allocator that created the object gave the range, and
    /// an aggregate with others among the choices has none (LRM 9.3.3.3 j,
    /// 10.9). None for any other selector.
    fn designated_bound(&mut self, sel: ExprId) -> Option<Bound> {
        let mut e = sel;
        while let Expr::Paren(x) = self.expr(e) {
            e = x;
        }
        let Expr::Selected {
            prefix, all: true, ..
        } = self.expr(e)
        else {
            return None;
        };
        let Some(TypeDef {
            kind: TypeKind::Access { designated },
            ..
        }) = self.fact_ty(prefix).and_then(|t| self.def(&t))
        else {
            return Some(Bound::Unknown);
        };
        Some(match self.array_bound(&designated) {
            Bound::Open(why) => Bound::Open(format!(
                "the object a dereference designates takes its index range from its allocator: {why}"
            )),
            b => b,
        })
    }

    /// What the subtype of the typed name or expression `e` tells about the
    /// index range of an aggregate with others: an object, a record element
    /// or array element of one, a slice, a function call, or a qualified
    /// expression or conversion (LRM 9.3.3.3 e, j). Only an interface
    /// object, a function result and a type mark are known to leave the
    /// range open.
    fn expr_bound(&mut self, e: ExprId) -> Bound {
        let via = match self.out.facts.get(e.0 as usize) {
            Some(Fact::Typed(t)) => t.via.clone(),
            _ => return Bound::Unknown,
        };
        match (self.expr(e), via) {
            (Expr::Paren(x), _) => self.expr_bound(x),
            (Expr::Name(_) | Expr::Selected { .. }, Via::Value) => {
                match self.res.get(&e).cloned() {
                    Some(Res::Def(Def::Decl(k))) => {
                        let interface =
                            matches!(self.decl_kind(&k), Some(DeclKind::InterfaceObject { .. }));
                        match ty::decl_type(self.db, self.project, &k) {
                            DeclTy::Object(s) if interface => self.array_bound(&s),
                            DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s)) => {
                                self.array_bound(&s).closed()
                            }
                            _ => Bound::Unknown,
                        }
                    }
                    _ => Bound::Unknown,
                }
            }
            (Expr::Selected { prefix, .. }, Via::Element(name)) => {
                let Some(TypeDef {
                    kind: TypeKind::Record { fields },
                    ..
                }) = self.fact_ty(prefix).and_then(|t| self.def(&t))
                else {
                    return Bound::Unknown;
                };
                match fields.iter().find(|(f, _)| *f == name) {
                    Some((_, s)) => {
                        let s = s.clone();
                        self.array_bound(&s).closed()
                    }
                    None => Bound::Unknown,
                }
            }
            (Expr::Apply { .. }, Via::Slice) => Bound::Closed,
            (Expr::Apply { prefix, .. }, Via::Index) => {
                let Some(TypeDef {
                    kind: TypeKind::Array { element, .. },
                    ..
                }) = self.fact_ty(prefix).and_then(|t| self.def(&t))
                else {
                    return Bound::Unknown;
                };
                self.array_bound(&element).closed()
            }
            (Expr::Apply { prefix, .. }, Via::Conversion) => match self.mark_subtype(prefix) {
                Some(s) => self.array_bound(&s),
                None => Bound::Unknown,
            },
            (Expr::Qualified { mark, .. }, _) => match self.mark_subtype(mark) {
                Some(s) => self.array_bound(&s),
                None => Bound::Unknown,
            },
            (_, Via::Overload(Overload::Decl(k))) => match ty::decl_type(self.db, self.project, &k)
            {
                DeclTy::Subprogram(Profile {
                    result: Some(r), ..
                })
                | DeclTy::Alias(AliasTy::Subprogram {
                    profile:
                        Profile {
                            result: Some(r), ..
                        },
                    ..
                }) => self.array_bound(&r),
                _ => Bound::Unknown,
            },
            (_, Via::Overload(Overload::Implicit(_, _))) => {
                let t = self.fact_ty(e);
                match t {
                    Some(t) if self.class(&t) == Some(Class::Array) => {
                        let tn = self.ty_name(&t);
                        Bound::Open(format!(
                            "the result of a predefined operation has the base type of {tn}, which has no index constraint"
                        ))
                    }
                    _ => Bound::Unknown,
                }
            }
            _ => Bound::Unknown,
        }
    }

    fn fact_ty(&self, e: ExprId) -> Option<Ty> {
        match self.out.facts.get(e.0 as usize) {
            Some(Fact::Typed(t)) => Some(t.ty.clone()),
            _ => None,
        }
    }

    /// The subtype indication `x` of an allocator (LRM 9.3.7): its only
    /// constraints are array and record constraints, and an array or
    /// record subtype is fully constrained. The parser takes only a type mark
    /// and a constraint after `new`, so a resolution indication there is a
    /// syntax error.
    pub(super) fn allocated_subtype(&mut self, x: ExprId) {
        let (mark, constraint) = match self.expr(x) {
            Expr::Subtype(si) => (si.mark, si.constraint),
            Expr::Name(_) | Expr::Selected { .. } => (x, None),
            _ => return,
        };
        if matches!(constraint, Some(Constraint::Range(_))) {
            self.issue(
                code::ALLOCATOR,
                x,
                "the constraint of an allocator must be an array or record constraint, not a range constraint"
                    .to_owned(),
            );
            return;
        }
        let Some(mut s) = self.mark_subtype(mark) else {
            return;
        };
        s.constraint = constraint.as_ref().map(shape);
        if !matches!(self.class(&s.base), Some(Class::Array | Class::Record)) {
            return;
        }
        if self.fully_constrained(&s, 0) == Some(false) {
            let what = self.subtype_name(&s);
            self.issue(
                code::ALLOCATOR,
                x,
                format!("the subtype of an allocator must be fully constrained, and {what} is not"),
            );
        }
    }

    /// Whether a subtype is fully constrained (LRM 5.1): an array subtype
    /// with an index constraint, itself or through the marks it names,
    /// whose element subtype, with the element constraints the subtype
    /// imposes on it, is fully constrained; a record subtype each of whose
    /// elements, with the record constraints imposed, is (LRM 5.3.2.2,
    /// 5.3.3). None when this stage cannot tell, as for a constraint given
    /// by an attribute.
    pub(super) fn fully_constrained(&mut self, s: &Subtype, depth: u32) -> Option<bool> {
        if depth > 16 {
            return None;
        }
        let (db, project) = (self.db, self.project);
        match self.def(&s.base)?.kind {
            TypeKind::Array { .. } => {
                if !self.index_constrained(s)? {
                    return Some(false);
                }
                let el = ty::element_subtype(s, &mut |k| ty::decl_type(db, project, k))?;
                self.fully_constrained(&el, depth + 1)
            }
            TypeKind::Record { fields } => {
                let mut all = Some(true);
                for (n, _) in fields.iter() {
                    let f = ty::field_subtype(s, n, &mut |k| ty::decl_type(db, project, k));
                    match f.and_then(|f| self.fully_constrained(&f, depth + 1)) {
                        Some(false) => return Some(false),
                        None => all = None,
                        Some(true) => {}
                    }
                }
                all
            }
            _ => Some(true),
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

    /// The aggregates of an assignment statement: a target in the form of
    /// an aggregate, typed from the values (LRM 10.5.2.1, 10.6.2.1), and
    /// values with others, whose target must be an object or element of a
    /// constrained array subtype, or a slice (LRM 9.3.3.3 e).
    pub(super) fn assignment_aggregates(&mut self, kind: &StmtKind) {
        let (target, values, form) = match kind {
            StmtKind::SignalAssign { target, value, .. } => {
                (*target, waveform_values(value), Form::Signal)
            }
            StmtKind::VariableAssign { target, value } => {
                (*target, assigned_values(value), Form::Variable)
            }
            StmtKind::Force { target, value, .. } => (*target, assigned_values(value), Form::Force),
            StmtKind::Release { target, .. } => (*target, Vec::new(), Form::Release),
            _ => return,
        };
        if !matches!(self.expr(target), Expr::Aggregate(_)) {
            let bound = self.expr_bound(target);
            for v in values {
                self.others_in(v, bound.clone());
            }
            return;
        }
        match form {
            Form::Force | Form::Release => {
                let word = if form == Form::Force {
                    "force"
                } else {
                    "release"
                };
                self.forget(target);
                self.defer_tree(target, Deferral::Context);
                self.issue(
                    code::TARGET,
                    target,
                    format!("the target of a simple {word} assignment must not be an aggregate"),
                );
            }
            Form::Signal | Form::Variable => {
                if self.aggregate_target(target, &values) {
                    self.target_rules(target, form == Form::Signal);
                } else {
                    self.scalar_values(&values, form == Form::Signal);
                }
            }
        }
    }

    /// Report each of the values assigned to an aggregate target that can
    /// only be of a scalar or access type: the type of the target is that of
    /// the values, and must be composite (LRM 10.5.2.1, 10.6.2.1). A value of
    /// a type not known, or with an error of its own, is left alone.
    fn scalar_values(&mut self, values: &[ExprId], signal: bool) {
        for &v in values {
            // A null waveform element is no value (LRM 10.5.2.2), and a value
            // with an error has its report.
            if matches!(
                self.out.facts.get(v.0 as usize),
                None | Some(Fact::None | Fact::Error)
            ) || self.opaque(v).is_some()
            {
                continue;
            }
            let s = self.cands(v);
            if s.any || s.is_empty() || s.string || s.aggregate {
                continue;
            }
            if !s.tys.iter().all(|t| {
                self.class(t)
                    .is_some_and(|c| c.is_scalar() || c == Class::Access)
            }) {
                continue;
            }
            let found = self.set_words(&s);
            let related = self.type_sites(None, &s);
            let clause = if signal { "10.5.2.1" } else { "10.6.2.1" };
            self.issue_with(
                code::MISMATCH,
                v,
                format!(
                    "expression of type {found} where a composite type is required, as the target is an aggregate (LRM {clause})"
                ),
                related,
            );
        }
    }

    /// Type an aggregate target from the values assigned, typed without
    /// it, when they all have one composite type; otherwise it stays
    /// deferred. Returns whether it was typed.
    fn aggregate_target(&mut self, target: ExprId, values: &[ExprId]) -> bool {
        if values.is_empty() {
            return false;
        }
        let mut found: Option<Ty> = None;
        for v in values {
            match self.out.facts.get(v.0 as usize) {
                Some(Fact::Typed(t)) if found.as_ref().is_none_or(|f| *f == t.ty) => {
                    found = Some(t.ty.clone());
                }
                _ => return false,
            }
        }
        let Some(t) = found else { return false };
        if self.unknown(&t) || !matches!(self.class(&t), Some(Class::Array | Class::Record)) {
            return false;
        }
        self.forget(target);
        self.check(target, &Want::Ty(t)).is_some()
    }

    /// The rules of an aggregate target (LRM 10.5.2.1, 10.6.2.1): each
    /// element a locally static name of a signal, or of a variable; no
    /// others choice, and no discrete range choice with a value of the
    /// element type; no object identified by two associations, as far as
    /// the names tell without evaluating indices: a name identifies the
    /// object it denotes and every subelement and slice of it, so two
    /// names of one object overlap when one selects the same record
    /// elements as the other, or more after them.
    fn target_rules(&mut self, target: ExprId, signal: bool) {
        let Expr::Aggregate(list) = self.expr(target) else {
            return;
        };
        let whole = self.fact_ty(target);
        // For each object named so far: the paths its elements named.
        let mut roots: HashMap<DeclKey, Vec<Vec<Part>>> = HashMap::new();
        for a in &list {
            match a.choices.as_deref() {
                Some(c) if c.contains(&Choice::Others) => {
                    self.issue(
                        code::TARGET,
                        target,
                        "an aggregate target must not have an others choice".to_owned(),
                    );
                    return;
                }
                Some([Choice::Expr(x)])
                    if self.is_range(*x)
                        && whole.is_some()
                        && self.fact_ty(a.value).is_some()
                        && self.fact_ty(a.value) != whole =>
                {
                    self.issue(
                        code::TARGET,
                        a.value,
                        "an element of an aggregate target with a discrete range choice must be of the type of the aggregate"
                            .to_owned(),
                    );
                    continue;
                }
                _ => {}
            }
            if matches!(self.out.facts.get(a.value.0 as usize), Some(Fact::Error)) {
                continue;
            }
            match self.target_name(a.value, signal) {
                Err(Some(why)) => self.issue(code::TARGET, a.value, why),
                Err(None) => {}
                Ok((k, path)) => {
                    let n = k.name.clone();
                    let named = roots.entry(k).or_default();
                    if named.iter().any(|p| overlaps(p, &path)) {
                        self.issue(
                            code::TARGET,
                            a.value,
                            format!(
                                "{n} is identified by more than one element of the aggregate target"
                            ),
                        );
                    }
                    named.push(path);
                }
            }
        }
    }

    /// The object an element of an aggregate target names, and the path
    /// from the object to the part it names; or why it is not a locally
    /// static name of a signal (or variable), or None when this stage
    /// cannot tell (LRM 8.1).
    fn target_name(
        &mut self,
        x: ExprId,
        signal: bool,
    ) -> Result<(DeclKey, Vec<Part>), Option<String>> {
        // The object, then its parts from the outermost inwards.
        let mut links = Vec::new();
        let mut x = x;
        while let Some(prefix) = self.target_whole(x) {
            links.push(x);
            x = prefix;
        }
        let (k, mut path) = self.target_root(x, signal)?;
        for x in links.into_iter().rev() {
            match self.expr(x) {
                Expr::Selected { suffix, .. } => {
                    path.push(suffix.map_or(Part::Index, Part::Element));
                }
                Expr::Apply { args, .. } => {
                    for a in &args {
                        if let crate::hir::Actual::Expr(i) = a.actual
                            && let Some(what) = self.not_locally_static(i)
                        {
                            return Err(Some(format!(
                                "an element of an aggregate target must be a locally static name, and {what} is not locally static"
                            )));
                        }
                    }
                    path.push(Part::Index);
                }
                _ => {}
            }
        }
        Ok((k, path))
    }

    /// The prefix of `x` when `x` names an element, slice or record element
    /// of the object its prefix names.
    fn target_whole(&self, x: ExprId) -> Option<ExprId> {
        let via = match self.out.facts.get(x.0 as usize) {
            Some(Fact::Typed(t)) => Some(&t.via),
            _ => None,
        };
        match self.src.expr(x) {
            Expr::Selected {
                prefix,
                suffix,
                all: false,
            } if suffix.is_none() || matches!(via, Some(Via::Element(_))) => Some(*prefix),
            Expr::Apply { prefix, .. } if matches!(via, Some(Via::Index | Via::Slice)) => {
                Some(*prefix)
            }
            _ => None,
        }
    }

    /// [`Self::target_name`] of a name that names no part of an object.
    fn target_root(
        &mut self,
        x: ExprId,
        signal: bool,
    ) -> Result<(DeclKey, Vec<Part>), Option<String>> {
        let class = if signal { "signal" } else { "variable" };
        match self.expr(x) {
            Expr::Name(n) | Expr::Selected { suffix: Some(n), .. }
                if !matches!(
                    self.out.facts.get(x.0 as usize),
                    Some(Fact::Typed(t)) if matches!(t.via, Via::Element(_))
                ) =>
            {
                let k = match self.res.get(&x).cloned() {
                    Some(Res::Def(Def::Decl(k))) => k,
                    _ => {
                        return Err(Some(format!(
                            "an element of an aggregate target must be a {class} name, and {n} is not"
                        )));
                    }
                };
                match self.object_class(&k) {
                    Some(c) if c == class => Ok((k, Vec::new())),
                    Some(c) => Err(Some(format!(
                        "an element of an aggregate target must be a {class} name, and {n} is a {c}"
                    ))),
                    // An object alias stands for the object it denotes
                    // (LRM 6.6.2): all of it, or the part its name selects.
                    None if matches!(self.decl_kind(&k), Some(DeclKind::Alias { .. })) => {
                        let want = if signal {
                            super::stmt::ObjClass::Signal
                        } else {
                            super::stmt::ObjClass::Variable
                        };
                        match super::stmt::decl_denotes(self.db, self.project, &k) {
                            super::stmt::Denotes::Object(o) if o.class == want => match o.key {
                                Some(root) => {
                                    let path = super::stmt::alias_path(self.db, self.project, &k)
                                        .map_or_else(
                                            || vec![Part::Index],
                                            |steps| {
                                                steps
                                                    .into_iter()
                                                    .map(|s| match s {
                                                        super::stmt::AliasStep::Element(n) => {
                                                            Part::Element(n)
                                                        }
                                                        super::stmt::AliasStep::Index => Part::Index,
                                                    })
                                                    .collect()
                                            },
                                        );
                                    Ok((root, path))
                                }
                                None => Err(None),
                            },
                            _ => Err(None),
                        }
                    }
                    None => Err(Some(format!(
                        "an element of an aggregate target must be a {class} name, and {n} is not"
                    ))),
                }
            }
            Expr::Selected { all: true, .. } => Err(Some(
                "an element of an aggregate target must be a locally static name, and a dereference is not"
                    .to_owned(),
            )),
            _ if matches!(self.out.facts.get(x.0 as usize), Some(Fact::Typed(_))) => {
                Err(Some(format!(
                    "an element of an aggregate target must be a {class} name"
                )))
            }
            _ => Err(None),
        }
    }

    /// Whether a declaration is a signal or a variable, or another object.
    fn object_class(&mut self, k: &DeclKey) -> Option<&'static str> {
        Some(match self.decl_kind(k)? {
            DeclKind::Signal(_) | DeclKind::Guard => "signal",
            DeclKind::Variable { .. } => "variable",
            DeclKind::Constant { .. } => "constant",
            DeclKind::File => "file",
            DeclKind::InterfaceObject { class, .. } => match class {
                ObjectClass::Signal => "signal",
                ObjectClass::Variable => "variable",
                ObjectClass::Constant => "constant",
                ObjectClass::File => "file",
            },
            DeclKind::LoopParameter | DeclKind::GenerateParameter => "constant",
            _ => return None,
        })
    }
}

/// What the context of an aggregate with others tells about its index
/// range (LRM 9.3.3.3).
#[derive(Debug, Clone)]
enum Bound {
    /// The subtype has no index constraint, for this reason.
    Open(String),
    Closed,
    Unknown,
}

impl Bound {
    /// The bound where the subtype is only one source of the index range:
    /// an object declared with an unconstrained array subtype takes its
    /// bounds from its initial value, or is reported where it is declared,
    /// and an element of an object or an object alias takes them from the
    /// object (LRM 5.3.2.2, 6.4.2.2, 6.6.2).
    fn closed(self) -> Self {
        match self {
            Bound::Closed => Bound::Closed,
            _ => Bound::Unknown,
        }
    }
}

/// One step from an object to the part of it an aggregate target element
/// names: a record element, or an index or slice whose value typing does
/// not compute.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Element(Name),
    Index,
}

/// Whether two names of one object identify a common part of it (LRM
/// 10.5.2.1, 10.6.2.1): their paths select the same record elements as far
/// as the shorter one goes, so one names the other's part or a part of it.
/// An index or slice on the way could name a different element; it is not
/// evaluated here, so such names are taken to be disjoint.
fn overlaps(a: &[Part], b: &[Part]) -> bool {
    a.iter()
        .zip(b)
        .all(|(x, y)| matches!((x, y), (Part::Element(p), Part::Element(q)) if p == q))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Signal,
    Variable,
    Force,
    Release,
}

/// The shape of a constraint written in a subtype indication.
pub(super) fn shape(c: &Constraint) -> ConstraintShape {
    match c {
        Constraint::Range(_) => ConstraintShape::Range,
        Constraint::Array { index, element } => ConstraintShape::Array {
            indices: index.as_ref().map(|i| i.len() as u32),
            element: element.as_deref().map(|e| Box::new(shape(e))),
        },
        Constraint::Record(list) => ConstraintShape::Record(
            list.iter()
                .filter_map(|(n, c)| Some((n.clone()?, shape(c.as_ref()?))))
                .collect(),
        ),
    }
}

/// The values of a variable assignment or force.
fn assigned_values(v: &Values) -> Vec<ExprId> {
    match v {
        Values::Simple(e) => vec![*e],
        Values::Conditional(list) => list.iter().map(|(e, _)| *e).collect(),
        Values::Selected { alternatives, .. } => alternatives.iter().map(|(e, _)| *e).collect(),
    }
}

/// The values of the waveform elements of a signal assignment.
fn waveform_values(w: &Waveforms) -> Vec<ExprId> {
    let mut out = Vec::new();
    let mut add = |w: &Waveform| {
        if let Waveform::Elements(list) = w {
            out.extend(list.iter().map(|(v, _)| *v));
        }
    };
    match w {
        Waveforms::Simple(x) => add(x),
        Waveforms::Conditional(list) => list.iter().for_each(|(x, _)| add(x)),
        Waveforms::Selected { alternatives, .. } => alternatives.iter().for_each(|(x, _)| add(x)),
    }
    out
}

/// The first choice expression of an association.
fn first_choice(choices: &[Choice]) -> Option<ExprId> {
    choices.iter().find_map(|c| match c {
        Choice::Expr(x) => Some(*x),
        Choice::Others => None,
    })
}

impl Engine<'_> {
    /// `e` without the parentheses around it.
    pub(super) fn unparen(&self, mut e: ExprId) -> ExprId {
        while let Expr::Paren(x) = self.expr(e) {
            e = x;
        }
        e
    }

    /// Whether `x` is a typed array aggregate with an `others` choice.
    fn array_others(&mut self, x: ExprId) -> bool {
        let Expr::Aggregate(list) = self.expr(x) else {
            return false;
        };
        let Some(Fact::Typed(t)) = self.out.facts.get(x.0 as usize).cloned() else {
            return false;
        };
        matches!(t.via, Via::Value | Via::Subaggregate)
            && matches!(
                self.def(&t.ty).map(|d| d.kind),
                Some(TypeKind::Array { .. })
            )
            && list.iter().any(|a| {
                a.choices
                    .as_ref()
                    .is_some_and(|c| c.contains(&Choice::Others))
            })
    }

    /// An array aggregate with `others` enclosed in the parentheses `x`
    /// stands for: LRM 9.3.3.3 lists the places where the aggregate itself
    /// determines its index range, and a parenthesised expression is none
    /// of them (decision 0033). An element of another aggregate is
    /// reported by DT0901 instead.
    pub(super) fn paren_others_check(&mut self, x: ExprId) {
        let inner = self.unparen(x);
        if self.array_others(inner) && self.paren_others.insert(inner) {
            self.deviation(
                strict::PAREN_OTHERS,
                inner,
                "an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it"
                    .to_owned(),
            );
        }
    }
}

impl Engine<'_> {
    /// The element value `v` of another aggregate: an aggregate with
    /// `others` in parentheses there is reported by DT0901, not DT0906.
    fn mark_element(&mut self, v: ExprId) {
        let inner = self.unparen(v);
        if inner != v {
            self.paren_others.insert(inner);
        }
    }
}

impl Engine<'_> {
    /// The operand `x` of a qualified expression: in `T'((others => v))`
    /// the outer parentheses belong to the qualified expression, whose
    /// operand is the aggregate itself (LRM 9.3.3.3 i).
    pub(super) fn qualified_operand(&mut self, x: ExprId) {
        if let Expr::Paren(y) = self.expr(x)
            && matches!(self.expr(y), Expr::Aggregate(_))
        {
            self.paren_others.insert(y);
        }
    }
}
