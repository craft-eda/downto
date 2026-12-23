//! The values of aggregates (LRM 9.3.3) and of choices.
//!
//! A record aggregate gives each element of its record type a value by
//! position, by element name or by others (9.3.3.2). An array aggregate
//! (9.3.3.3) gives its index range from the context subtype, when the
//! context is one that has one, or else from its choices or the number of
//! its positional elements; a multidimensional aggregate is written as
//! subaggregates of the next dimension. Evaluation checks that the index
//! values of choices belong to the index subtype, that each element belongs
//! to the element subtype, and that the subaggregates of a dimension have
//! the same bounds.
//!
//! The subtype passed down as `hint` stands for the context subtype of
//! 9.3.3.3: the subtype of the constant, formal, target, result or type
//! mark the aggregate is the value of. The element subtype is passed to an
//! aggregate that is an element of another aggregate, which is no context
//! of that list; both reference tools take it as one (decision 0020).
//!
//! Choice coverage, overlapping choices and the direction of a discrete
//! range choice against a direction the context gives are not checked:
//! an aggregate whose choices do not cover its index range exactly once,
//! or whose range choice runs against the aggregate, is left unevaluated.
use super::direct::Ev;
use super::instance::same_ty;
use super::ops::{self, Fault, code};
use super::subtype::{ArraySub, Num, Range, Sub};
use super::value::{ArrayData, ArrayVal, Bounds, Dir, Value};
use super::{Stop, Why};
use crate::hir::{Choice, ElementAssoc, Expr, ExprId, Literal};
use crate::infer::Via;
use crate::ty::Ty;
use std::sync::Arc;

type R<T> = Result<T, Stop>;

/// The value of a choice: one value, or a discrete range.
pub(super) enum ChoiceVal {
    Value(Value),
    Range(Range),
}

/// The elements one association of an array aggregate gives: per index
/// position, `stride` values in row-major order.
enum Part {
    /// The same elements at each position it covers.
    Each(ArrayData),
    /// Consecutive elements, `stride` per position, for a positional
    /// association or a range choice with a value of the aggregate type.
    Run(ArrayData),
}

/// Positions `start..start + count` of the aggregate's index range come
/// from part `part`, from its position `from` on.
struct Span {
    start: usize,
    count: usize,
    part: usize,
    from: usize,
    /// The choice, or the positional value, that gives these positions.
    at: ExprId,
}

impl Ev<'_> {
    /// The value of a choice of a case statement or aggregate.
    pub(super) fn choice(&mut self, x: ExprId) -> R<ChoiceVal> {
        if self.is_range_choice(x) {
            return Ok(ChoiceVal::Range(self.range(x)?.0));
        }
        Ok(ChoiceVal::Value(self.expr_in(x, None)?))
    }

    /// Whether choice `x` is a discrete range rather than an expression.
    fn is_range_choice(&self, x: ExprId) -> bool {
        match self.expr(x) {
            Expr::Range { .. } | Expr::Subtype(_) => true,
            Expr::Attribute {
                designator: Some(d),
                ..
            } => matches!(d.as_str(), "range" | "reverse_range"),
            Expr::Apply { prefix, .. } => matches!(
                self.expr(prefix),
                Expr::Attribute { designator: Some(d), .. }
                    if matches!(d.as_str(), "range" | "reverse_range")
            ),
            Expr::Name(_) | Expr::Selected { .. } => {
                matches!(self.fact(x).map(|t| &t.via), Some(Via::Range))
            }
            _ => false,
        }
    }

    /// The value of aggregate `e` of type `ty`.
    pub(super) fn aggregate(
        &mut self,
        e: ExprId,
        list: &[ElementAssoc],
        ty: &Ty,
        hint: Option<&Sub>,
    ) -> R<Value> {
        // Typing already reported this aggregate, one of its choices or an
        // association that names no element: it has no value.
        if !self.cx.bad_aggregates().is_empty() {
            let bad = |x: &ExprId| self.cx.bad_aggregates().contains(x);
            let choice_bad = list.iter().any(|a| {
                a.choices.iter().flatten().any(|c| match c {
                    Choice::Expr(x) => bad(x),
                    _ => false,
                })
            });
            if bad(&e) || choice_bad {
                return Err(Stop::Failed);
            }
        }
        let first = self.info(ty)?.first.clone();
        match first {
            Some(Sub::Record(r)) => {
                let r = match hint {
                    Some(Sub::Record(h)) if same_ty(&h.ty, ty) => h.clone(),
                    _ => r,
                };
                self.record_aggregate(e, list, &r)
            }
            Some(Sub::Array(a)) => {
                let ctx = match hint {
                    Some(Sub::Array(h)) if same_ty(&h.ty, ty) => h.bounds.clone(),
                    _ => None,
                }
                .filter(|b| b.len() == a.index.len());
                let (dims, items) = self.array_aggregate(e, list, ty, &a, 0, ctx.as_deref())?;
                Ok(ops::array(ArrayVal { dims, data: items }))
            }
            _ => Err(Stop::NotStatic(Why::Aggregate)),
        }
    }

    /// A record aggregate (LRM 9.3.3.2): each element's value, converted
    /// to the element's subtype.
    fn record_aggregate(
        &mut self,
        e: ExprId,
        list: &[ElementAssoc],
        r: &super::subtype::RecordSub,
    ) -> R<Value> {
        let n = r.fields.len();
        let mut values: Vec<Option<Value>> = vec![None; n];
        let mut next = 0usize;
        for (ai, a) in list.iter().enumerate() {
            let targets: Vec<usize> = match &a.choices {
                None => {
                    next += 1;
                    vec![next - 1]
                }
                Some(choices) => {
                    let mut t = Vec::new();
                    for c in choices {
                        match c {
                            Choice::Others => {
                                let rest: Vec<usize> = (0..n)
                                    .filter(|i| values[*i].is_none() && !t.contains(i))
                                    .collect();
                                t.extend(rest);
                            }
                            Choice::Expr(x) => match self.expr(*x) {
                                Expr::Name(name) => {
                                    t.push(r.field(&name).ok_or(Stop::NotStatic(Why::Typing))?);
                                }
                                _ => return Err(Stop::NotStatic(Why::Typing)),
                            },
                        }
                    }
                    t
                }
            };
            for i in targets {
                let Some((_, sub)) = r.fields.get(i) else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let sub = sub.clone();
                let v = match self.expr_in(a.value, Some(&sub)) {
                    Ok(v) => v,
                    Err(s) => {
                        return Err(self.probe_rest(s, list[ai + 1..].iter().map(|a| a.value)));
                    }
                };
                // Each element belongs to the subtype of its element.
                let v = self.conform(a.value, v, &sub)?;
                values[i] = Some(v);
            }
        }
        let mut out = Vec::with_capacity(n);
        for v in values {
            out.push(v.ok_or(Stop::NotStatic(Why::Typing))?);
        }
        let _ = e;
        Ok(Value::Record(Arc::new(out)))
    }

    /// An array aggregate, or a subaggregate for index position `dim`, of
    /// array type `ty` whose first subtype is `a`; `ctx` gives the index
    /// ranges of the context subtype for positions `dim` and on. Returns
    /// the index ranges for positions `dim` and on, and the elements in
    /// row-major order.
    fn array_aggregate(
        &mut self,
        e: ExprId,
        list: &[ElementAssoc],
        ty: &Ty,
        a: &ArraySub,
        dim: usize,
        ctx: Option<&[Bounds]>,
    ) -> R<(Vec<Bounds>, ArrayData)> {
        let n = a.index.len();
        let idx = a
            .index
            .get(dim)
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        let here = ctx.and_then(|c| c.first().copied());
        let inner_ctx = ctx.map(|c| &c[1..]);
        let last = dim + 1 == n;
        let mut parts: Vec<Part> = Vec::new();
        // Per association: its part, how many positions it covers if it is
        // positional, and its choices.
        let mut positional: Vec<(usize, usize, ExprId)> = Vec::new();
        let mut named: Vec<(usize, ExprId, ChoiceVal)> = Vec::new();
        let mut others: Option<&ElementAssoc> = None;
        let mut inner: Option<Vec<Bounds>> = None;
        // The direction a range choice with a value of the aggregate type
        // gives, without a context (LRM 9.3.3.3).
        let mut run_dir: Option<Dir> = None;
        for (ai, assoc) in list.iter().enumerate() {
            let rest = || list[ai + 1..].iter().map(|a| a.value);
            if let Some(choices) = &assoc.choices
                && matches!(choices.as_slice(), [Choice::Others])
            {
                others = Some(assoc);
                continue;
            }
            let whole = last && n == 1 && self.fact(assoc.value).is_some_and(|t| t.ty == *ty);
            let part = if last {
                if whole {
                    let v = match self.expr_in(assoc.value, None) {
                        Ok(v) => v,
                        Err(s) => return Err(self.probe_rest(s, rest())),
                    };
                    let Value::Array(x) = v else {
                        return Err(Stop::NotStatic(Why::Typing));
                    };
                    let mut items = ArrayData::with_capacity(a.element.packing(), x.len());
                    for item in x.data.iter() {
                        items.push(self.element(assoc.value, item, &a.element)?);
                    }
                    Part::Run(items)
                } else {
                    match self.element_of(assoc.value, &a.element) {
                        Ok(v) => Part::Each(one(a, v)),
                        Err(s) => return Err(self.probe_rest(s, rest())),
                    }
                }
            } else {
                let (dims, items) = match self.subaggregate(assoc.value, ty, a, dim + 1, inner_ctx)
                {
                    Ok(x) => x,
                    Err(s) => return Err(self.probe_rest(s, rest())),
                };
                self.same_bounds(assoc.value, &mut inner, dims)?;
                Part::Each(items)
            };
            let p = parts.len();
            let count = match &part {
                Part::Run(items) => items.len(),
                Part::Each(_) => 1,
            };
            parts.push(part);
            match &assoc.choices {
                None => positional.push((p, count, assoc.value)),
                Some(choices) => {
                    for c in choices {
                        let Choice::Expr(x) = c else {
                            return Err(Stop::NotStatic(Why::Typing));
                        };
                        let cv = self.choice(*x)?;
                        // A null range choice only as the one choice of the
                        // one association (LRM 9.3.3.3).
                        if let ChoiceVal::Range(r) = &cv
                            && r.bounds().is_some_and(|b| b.is_null())
                            && (list.len() != 1 || choices.len() != 1)
                        {
                            let msg = format!(
                                "null range choice {} is allowed only as the single choice of an aggregate with one element association",
                                self.show_range(r, &idx.ty)?
                            );
                            return self.fail(*x, Fault::new(code::NULL_CHOICE, msg));
                        }
                        if let (ChoiceVal::Range(r), true) = (&cv, whole) {
                            run_dir = Some(r.dir);
                            let len = r.bounds().map_or(0, |b| b.len());
                            if len != count as u128 {
                                return self.fail(
                                    assoc.value,
                                    Fault::new(
                                        code::LENGTH,
                                        format!(
                                            "value of length {count} does not match the length {len} of its choice"
                                        ),
                                    ),
                                );
                            }
                        }
                        named.push((p, *x, cv));
                    }
                }
            }
        }
        let base = self.info(&idx.ty)?.base;
        let s_left = match idx.range.left {
            Num::I(l) => l,
            Num::R(_) => return Err(Stop::NotStatic(Why::Typing)),
        };
        let mut spans: Vec<Span> = Vec::new();
        let bounds = if others.is_some() {
            // The index range comes from the context.
            let Some(b) = here else {
                return Err(Stop::NotStatic(Why::Aggregate));
            };
            b
        } else if named.is_empty() {
            let count: usize = positional.iter().map(|(_, c, _)| c).sum();
            let (left, dir) = match here {
                Some(b) => (b.left, b.dir),
                None => (s_left, idx.range.dir),
            };
            let b = match ops::positional(left, dir, count, base) {
                Ok(b) => b,
                Err(f) => return self.fail(e, f),
            };
            if here.is_none() && !b.is_null() && !idx.range.contains(&Value::Int(b.right)) {
                let msg = format!(
                    "the aggregate of {count} elements has index range {} {} {}, outside the index subtype {}",
                    b.left,
                    b.dir.word(),
                    b.right,
                    self.index_text(&idx)
                );
                return self.fail(e, Fault::new(code::RANGE, msg));
            }
            b
        } else {
            let dir = here.map(|b| b.dir).or(run_dir).unwrap_or(idx.range.dir);
            let mut low = i64::MAX;
            let mut high = i64::MIN;
            for (_, _, cv) in &named {
                match cv {
                    ChoiceVal::Value(v) => {
                        let i = v.int().ok_or(Stop::NotStatic(Why::Typing))?;
                        low = low.min(i);
                        high = high.max(i);
                    }
                    ChoiceVal::Range(r) => {
                        let Some(b) = r.bounds() else {
                            return Err(Stop::NotStatic(Why::Typing));
                        };
                        if b.is_null() {
                            // The single choice, checked above: the
                            // aggregate is a null array.
                            let inner_dims = self.inner_dims(&inner, inner_ctx, n - dim - 1)?;
                            let mut dims = vec![b];
                            dims.extend(inner_dims);
                            return Ok((dims, ArrayData::with_capacity(a.element.packing(), 0)));
                        }
                        low = low.min(b.low());
                        high = high.max(b.high());
                    }
                }
            }
            match dir {
                Dir::To => Bounds::new(low, dir, high),
                Dir::Downto => Bounds::new(high, dir, low),
            }
        };
        // The index values of the choices belong to the index subtype.
        for (_, x, cv) in &named {
            let (lo, hi) = match cv {
                ChoiceVal::Value(v) => {
                    let i = v.int().ok_or(Stop::NotStatic(Why::Typing))?;
                    (i, i)
                }
                ChoiceVal::Range(r) => match r.bounds() {
                    Some(b) if !b.is_null() => (b.low(), b.high()),
                    _ => continue,
                },
            };
            for v in [lo, hi] {
                if !idx.range.contains(&Value::Int(v)) {
                    let shown = self.show(&Value::Int(v), &idx.ty)?;
                    let msg = format!(
                        "choice {shown} is outside the index subtype {}",
                        self.index_text(&idx)
                    );
                    return self.fail(*x, Fault::new(code::RANGE, msg));
                }
            }
        }
        let len = usize::try_from(bounds.len()).map_err(|_| Stop::NotStatic(Why::Limit))?;
        // A range choice whose value has the type of the aggregate takes
        // the direction the context gives, and every other range choice
        // takes the direction of such a choice (LRM 9.3.3.3).
        let mut whole_dir: Option<Dir> = None;
        for (p, x, cv) in &named {
            if let (ChoiceVal::Range(r), Part::Run(_)) = (cv, &parts[*p]) {
                if let Some(h) = here
                    && r.dir != h.dir
                {
                    let msg = format!(
                        "range choice {} runs {}, but the index range that the context gives the aggregate runs {}",
                        self.show_range(r, &idx.ty)?,
                        r.dir.word(),
                        h.dir.word()
                    );
                    return self.fail(*x, Fault::new(code::DIRECTION, msg));
                }
                whole_dir.get_or_insert(r.dir);
            }
        }
        if let Some(d) = whole_dir {
            for (_, x, cv) in &named {
                if let ChoiceVal::Range(r) = cv
                    && r.dir != d
                {
                    let msg = format!(
                        "range choice {} runs {}, but a range choice whose value has the type of the aggregate runs {}",
                        self.show_range(r, &idx.ty)?,
                        r.dir.word(),
                        d.word()
                    );
                    return self.fail(*x, Fault::new(code::DIRECTION, msg));
                }
            }
        }
        // Positions covered by positional associations, then by choices.
        let mut at = 0usize;
        let total: usize = positional.iter().map(|(_, c, _)| c).sum();
        for (p, count, x) in &positional {
            if at + count > len {
                let msg = format!(
                    "the aggregate has {total} positional elements, but the index range {} {} {} that the context gives it holds {len}",
                    self.show(&Value::Int(bounds.left), &idx.ty)?,
                    bounds.dir.word(),
                    self.show(&Value::Int(bounds.right), &idx.ty)?
                );
                return self.fail(*x, Fault::new(code::OUTSIDE, msg));
            }
            spans.push(Span {
                start: at,
                count: *count,
                part: *p,
                from: 0,
                at: *x,
            });
            at += count;
        }
        for (p, x, cv) in &named {
            let (lo, hi) = match cv {
                ChoiceVal::Value(v) => {
                    let i = v.int().ok_or(Stop::NotStatic(Why::Typing))?;
                    (i, i)
                }
                ChoiceVal::Range(r) => {
                    let b = r.bounds().ok_or(Stop::NotStatic(Why::Typing))?;
                    (b.low(), b.high())
                }
            };
            let (Some(o1), Some(o2)) = (bounds.offset(lo), bounds.offset(hi)) else {
                // Only an index range from the context can leave out a
                // choice (LRM 9.3.3.1, 9.3.3.3).
                let v = if bounds.offset(lo).is_none() { lo } else { hi };
                let msg = format!(
                    "choice {} is outside the index range {} {} {} that the context gives the aggregate",
                    self.show(&Value::Int(v), &idx.ty)?,
                    self.show(&Value::Int(bounds.left), &idx.ty)?,
                    bounds.dir.word(),
                    self.show(&Value::Int(bounds.right), &idx.ty)?
                );
                return self.fail(*x, Fault::new(code::OUTSIDE, msg));
            };
            let start = o1.min(o2);
            spans.push(Span {
                start,
                count: o1.max(o2) - start + 1,
                part: *p,
                from: 0,
                at: *x,
            });
        }
        spans.sort_by_key(|s| s.start);
        let index_at = |o: usize| match bounds.dir {
            Dir::To => bounds.left + o as i64,
            Dir::Downto => bounds.left - o as i64,
        };
        // Each position once and only once (LRM 9.3.3.1); others covers
        // the rest.
        let mut filled = Vec::new();
        let mut pos = 0usize;
        for s in spans {
            if s.start < pos {
                let msg = format!(
                    "index {} is given by more than one choice",
                    self.show(&Value::Int(index_at(s.start)), &idx.ty)?
                );
                return self.fail(s.at, Fault::new(code::COVERAGE, msg));
            }
            if s.start > pos {
                filled.push(Span {
                    start: pos,
                    count: s.start - pos,
                    part: usize::MAX,
                    from: 0,
                    at: e,
                });
            }
            pos = s.start + s.count;
            filled.push(s);
        }
        if pos < len {
            filled.push(Span {
                start: pos,
                count: len - pos,
                part: usize::MAX,
                from: 0,
                at: e,
            });
        }
        if pos > len {
            return Err(Stop::NotStatic(Why::Aggregate));
        }
        let gap = filled.iter().find(|s| s.part == usize::MAX && s.count > 0);
        let mut others_part = None;
        if let Some(g) = gap {
            let Some(o) = others else {
                let msg = format!(
                    "index {} is given by no choice",
                    self.show(&Value::Int(index_at(g.start)), &idx.ty)?
                );
                return self.fail(e, Fault::new(code::COVERAGE, msg));
            };
            let items = if last {
                one(a, self.element_of(o.value, &a.element)?)
            } else {
                let (dims, items) = self.subaggregate(o.value, ty, a, dim + 1, inner_ctx)?;
                self.same_bounds(o.value, &mut inner, dims)?;
                items
            };
            others_part = Some(Part::Each(items));
        }
        let inner_dims = self.inner_dims(&inner, inner_ctx, n - dim - 1)?;
        let stride: u128 = inner_dims.iter().map(Bounds::len).product();
        let total = (len as u128).saturating_mul(stride);
        self.allocate(e, total)?;
        let stride = stride as usize;
        let mut items = ArrayData::with_capacity(a.element.packing(), total as usize);
        for s in filled {
            let part = if s.part == usize::MAX {
                match &others_part {
                    Some(p) => p,
                    None => continue,
                }
            } else {
                &parts[s.part]
            };
            let done = match part {
                Part::Each(chunk) if chunk.len() == stride => {
                    items.extend_from(chunk, 0, stride, s.count)
                }
                Part::Each(_) => None,
                Part::Run(run) => items.extend_from(run, s.from * stride, s.count * stride, 1),
            };
            done.ok_or(Stop::NotStatic(Why::Typing))?;
        }
        let mut dims = vec![bounds];
        dims.extend(inner_dims);
        Ok((dims, items))
    }

    /// The index ranges of the subaggregates of a dimension, or of the
    /// context when there is none.
    fn inner_dims(
        &mut self,
        inner: &Option<Vec<Bounds>>,
        ctx: Option<&[Bounds]>,
        n: usize,
    ) -> R<Vec<Bounds>> {
        if n == 0 {
            return Ok(Vec::new());
        }
        match (inner, ctx) {
            (Some(d), _) => Ok(d.clone()),
            (None, Some(c)) if c.len() == n => Ok(c.to_vec()),
            _ => Err(Stop::NotStatic(Why::Aggregate)),
        }
    }

    /// Check that a subaggregate has the bounds of the ones before it
    /// (LRM 9.3.3.3).
    fn same_bounds(
        &mut self,
        at: ExprId,
        seen: &mut Option<Vec<Bounds>>,
        dims: Vec<Bounds>,
    ) -> R<()> {
        match seen {
            None => {
                *seen = Some(dims);
                Ok(())
            }
            Some(d) if *d == dims => Ok(()),
            Some(d) => {
                let show = |b: &[Bounds]| {
                    b.iter()
                        .map(|x| format!("{} {} {}", x.left, x.dir.word(), x.right))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let msg = format!(
                    "subaggregate has index range {}, but an earlier one has {}",
                    show(&dims),
                    show(d)
                );
                self.fail(at, Fault::new(code::BOUNDS, msg))
            }
        }
    }

    /// A subaggregate for index position `dim`, or a string literal in its
    /// place for the last position (LRM 9.3.3.3).
    fn subaggregate(
        &mut self,
        v: ExprId,
        ty: &Ty,
        a: &ArraySub,
        dim: usize,
        ctx: Option<&[Bounds]>,
    ) -> R<(Vec<Bounds>, ArrayData)> {
        match self.expr(v) {
            Expr::Paren(x) => self.subaggregate(x, ty, a, dim, ctx),
            Expr::Aggregate(list) => self.array_aggregate(v, &list, ty, a, dim, ctx),
            Expr::Literal(Literal::String(s) | Literal::BitString(s))
                if dim + 1 == a.index.len() =>
            {
                let el = self.info(a.element.ty())?;
                let mut items = ArrayData::with_capacity(a.element.packing(), s.len());
                for c in s.chars() {
                    let d = crate::base::Name::character(&format!("'{c}'"));
                    match el.position(&d) {
                        Some(p) => {
                            items.push(self.element(v, Value::Int(i64::from(p)), &a.element)?)
                        }
                        None => return Err(Stop::Failed),
                    }
                }
                let idx = a.index[dim].clone();
                let (left, dir) = match ctx.and_then(|c| c.first()) {
                    Some(b) => (b.left, b.dir),
                    None => match idx.range.left {
                        Num::I(l) => (l, idx.range.dir),
                        Num::R(_) => return Err(Stop::NotStatic(Why::Typing)),
                    },
                };
                let base = self.info(&idx.ty)?.base;
                let b = match ops::positional(left, dir, items.len(), base) {
                    Ok(b) => b,
                    Err(f) => return self.fail(v, f),
                };
                Ok((vec![b], items))
            }
            _ => Err(Stop::NotStatic(Why::Aggregate)),
        }
    }

    /// The value of an element association, as an element of subtype
    /// `sub`.
    fn element_of(&mut self, x: ExprId, sub: &Sub) -> R<Value> {
        let v = self.expr_in(x, Some(sub))?;
        self.element(x, v, sub)
    }

    /// An element converted to the element subtype, which it must belong
    /// to (LRM 9.3.3.3).
    fn element(&mut self, x: ExprId, v: Value, sub: &Sub) -> R<Value> {
        self.conform(x, v, sub)
    }

    fn index_text(&mut self, idx: &super::subtype::Scalar) -> String {
        match &idx.name {
            Some(n) => n.to_string(),
            None => {
                let ty = self.ty_name(&idx.ty);
                let l = self
                    .show(&idx.range.left.value(), &idx.ty)
                    .unwrap_or_default();
                let r = self
                    .show(&idx.range.right.value(), &idx.ty)
                    .unwrap_or_default();
                format!("{ty} range {l} {} {r}", idx.range.dir.word())
            }
        }
    }
}

/// One element, packed as the elements of `a`.
fn one(a: &ArraySub, v: Value) -> ArrayData {
    let mut d = ArrayData::with_capacity(a.element.packing(), 1);
    d.push(v);
    d
}
