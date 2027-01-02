//! Assignments to slices with bounds that are not static (WS-8).
//!
//! The item replaces the slice as a part of the value that the target had. Its
//! bounds stay those of the source, and the value has the number of elements in
//! its subtype. That number is the distance between the bounds where these are
//! one value plus static offsets, or else the length of the value assigned. In
//! every execution without an error the two are the same: the value has a
//! matching element for each element of the target (LRM 10.5.2.2, 10.6.2.2).
use super::{Call, Callee, Entries, Faults, Lower, later};
use crate::design::{
    self, BinaryOp, Bounds, Choice, Direction, DynamicRange, ExprId, Operation, Range, SpanId,
    TypeId, TypeKind, UnaryOp, Value,
};
use crate::word::model::{ExprKind, Reason, Step};
use crate::word::names::{Shape, at, length, position};
use std::collections::BTreeMap;

/// How many expressions the bounds of a slice are taken apart to. Statements can
/// share a long sum, which each of them would walk.
const TERMS: usize = 256;

/// The message for a slice with bounds of which nothing tells the distance.
const NO_COUNT: &str = "an assignment to a slice with a number of elements that is not known";

/// The direction in the words of the source.
fn word(d: Direction) -> &'static str {
    match d {
        Direction::To => "to",
        Direction::Downto => "downto",
    }
}

/// The message for a part that an aggregate for a slice with the direction `d` has.
pub(super) fn other_part(d: Direction) -> String {
    format!(
        "a slice with the direction {} has an aggregate with a part of the other direction as its \
         value, which is an error (LRM 9.3.3.3)",
        word(d)
    )
}

/// The message for a value with `own` elements for a slice with `n`.
pub(super) fn other_count(own: i128, n: i128) -> String {
    format!(
        "a value with {own} elements is assigned to a slice with {n}, which is an error (LRM \
         10.5.2.2, 10.6.2.2)"
    )
}

/// Look at the direction `own` of a slice whose prefix has the direction `of`.
/// False if they differ.
pub(super) fn check_direction(
    own: Direction,
    of: Direction,
    span: SpanId,
    faults: &mut Faults<'_>,
) -> bool {
    if own != of {
        let message = format!(
            "the slice has the direction {} and its prefix the direction {}, which is an error \
             (LRM 8.5)",
            word(own),
            word(of)
        );
        faults.add(Reason::Unknown, span, message);
    }
    own == of
}

/// The fault of a slice with `count` elements of an array with the range `of`.
fn outside(faults: &mut Faults<'_>, span: SpanId, count: i128, of: &Range) {
    let message = format!(
        "a slice with {count} elements has a bound outside the index range of its prefix, which \
         has {} (LRM 8.5)",
        length(of)
    );
    faults.add(Reason::Unknown, span, message);
}

impl<'a> Lower<'a> {
    /// How many elements the slice `r` that the value `x` is assigned to has in
    /// every execution without an error. None with a fault.
    pub(super) fn elements_of(
        &self,
        entries: &Entries,
        r: &Bounds,
        x: ExprId,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<i128> {
        let between = match r {
            Bounds::Static(r) => Some(length(r)),
            Bounds::Dynamic(r) => self.between(r),
        };
        let own = self.count_of(entries, x);
        match (between, own) {
            (Some(n), Some(own)) if n != own => {
                faults.add(Reason::Unknown, span, other_count(own, n));
                None
            }
            (Some(n), _) | (None, Some(n)) => Some(n),
            (None, None) => {
                later(faults, span, NO_COUNT);
                None
            }
        }
    }

    /// The values that tell the number of elements of the slice `r` or of the
    /// value `x` that is assigned to it, if these are not known to have the same
    /// number in every execution.
    pub(super) fn lengths_of(&self, entries: &Entries, r: &Bounds, x: ExprId) -> Vec<ExprId> {
        let mut out = Vec::new();
        if let Bounds::Dynamic(r) = r
            && self.between(r).is_none()
        {
            crate::word::expr::range_operands(r, &mut out);
        }
        if self.count_of(entries, x).is_none() {
            out.push(x);
        }
        out
    }

    /// How many elements the array `x` has, if that is the same in every execution
    /// without an error.
    pub(super) fn count_of(&self, entries: &Entries, x: ExprId) -> Option<i128> {
        match &self.out.exprs[x.index()].kind {
            ExprKind::Design(design::ExprKind::Slice {
                range: Bounds::Dynamic(r),
                ..
            }) => self.between(r),
            _ => self.extent(entries, x).length(),
        }
    }

    /// How many elements the range `r` has, if that is the same in every
    /// execution without an error.
    fn between(&self, r: &DynamicRange) -> Option<i128> {
        let DynamicRange::Bounds {
            left,
            direction,
            right,
        } = *r
        else {
            return None;
        };
        let (high, low) = match direction {
            Direction::To => (right, left),
            Direction::Downto => (left, right),
        };
        // With the bounds in the wrong order it is a null range.
        let n = self.distance(high, low)?.checked_add(1)?;
        Some(n.max(0))
    }

    /// The value of `a - b`, if it is the same in every execution in which the
    /// evaluation of both is no error.
    ///
    /// The difference is a sum of expressions with factors. An expression uses
    /// only ones with lower numbers, so once the one with the highest number is
    /// taken out its factor is complete. If that is zero nothing below it
    /// matters. No more than [`TERMS`] are taken out.
    fn distance(&self, a: ExprId, b: ExprId) -> Option<i128> {
        let mut sum = 0i128;
        let mut terms: BTreeMap<ExprId, i128> = BTreeMap::new();
        let add = |terms: &mut BTreeMap<ExprId, i128>, x: ExprId, factor: i128| {
            let f = terms.entry(x).or_default();
            *f = f.checked_add(factor)?;
            Some(())
        };
        add(&mut terms, a, 1)?;
        add(&mut terms, b, -1)?;
        for _ in 0..TERMS {
            let Some((x, factor)) = terms.pop_last() else {
                return Some(sum);
            };
            if factor == 0 {
                continue;
            }
            if let Some(Value::Integer(i)) = self.constant(x) {
                sum = sum.checked_add(factor.checked_mul(i128::from(*i))?)?;
                continue;
            }
            let ExprKind::Design(kind) = &self.out.exprs[x.index()].kind else {
                return None;
            };
            if !self.is_integer(x) {
                return None;
            }
            match kind {
                // The value stays (LRM 9.3.5, 9.3.6).
                design::ExprKind::Convert(y) | design::ExprKind::Qualify(y)
                    if self.is_integer(*y) =>
                {
                    add(&mut terms, *y, factor)?;
                }
                design::ExprKind::Call(Call {
                    callee: Callee::Operation(o),
                    arguments,
                    ..
                }) => match (o, arguments.as_slice()) {
                    (Operation::Unary(UnaryOp::Plus), [Some(y)]) => {
                        add(&mut terms, *y, factor)?;
                    }
                    (Operation::Unary(UnaryOp::Minus), [Some(y)]) => {
                        add(&mut terms, *y, factor.checked_neg()?)?;
                    }
                    (Operation::Binary(BinaryOp::Add), [Some(y), Some(z)]) => {
                        add(&mut terms, *y, factor)?;
                        add(&mut terms, *z, factor)?;
                    }
                    (Operation::Binary(BinaryOp::Sub), [Some(y), Some(z)]) => {
                        add(&mut terms, *y, factor)?;
                        add(&mut terms, *z, factor.checked_neg()?)?;
                    }
                    (Operation::Binary(BinaryOp::Mul), [Some(y), Some(z)]) => {
                        let (k, y) = match (self.constant(*y), self.constant(*z)) {
                            (Some(Value::Integer(k)), _) => (*k, *z),
                            (_, Some(Value::Integer(k))) => (*k, *y),
                            _ => return None,
                        };
                        add(&mut terms, y, factor.checked_mul(i128::from(k))?)?;
                    }
                    _ => return None,
                },
                _ => return None,
            }
        }
        None
    }

    /// Look at the value of an assignment to the slice `target` for an aggregate
    /// with a part that has the other direction. Both are expressions of the
    /// design. A target in which the bounds of each slice are static is not
    /// looked at.
    pub(super) fn check_parts(&self, target: ExprId, value: ExprId, faults: &mut Faults<'_>) {
        let exprs = &self.unit.exprs;
        let (design::ExprKind::Slice { prefix, range }, design::ExprKind::Aggregate(list)) =
            (&exprs[target.index()].kind, &exprs[value.index()].kind)
        else {
            return;
        };
        let direction = match range {
            Bounds::Dynamic(DynamicRange::Bounds { direction, .. }) => direction,
            Bounds::Static(Range { direction, .. }) if self.has_moving_slice(*prefix) => direction,
            _ => return,
        };
        let base = |x: ExprId| Some(self.types.get(*exprs[x.index()].ty.known()?).base);
        let is_other = |c: &Choice| match c {
            Choice::Range(Range { direction: d, .. })
            | Choice::Dynamic(DynamicRange::Bounds { direction: d, .. }) => d != direction,
            _ => false,
        };
        let mut parts = list.iter().filter(|a| base(a.value) == base(value));
        if parts.any(|a| a.choices.iter().any(is_other)) {
            let span = exprs[value.index()].span;
            faults.add(Reason::Unknown, span, other_part(*direction));
        }
    }

    /// Whether the name `x` of the design has a slice in it with bounds that are
    /// not static there.
    fn has_moving_slice(&self, mut x: ExprId) -> bool {
        loop {
            x = match &self.unit.exprs[x.index()].kind {
                design::ExprKind::Slice {
                    range: Bounds::Dynamic(_),
                    ..
                } => return true,
                design::ExprKind::Slice { prefix, .. }
                | design::ExprKind::Index { prefix, .. }
                | design::ExprKind::Field { prefix, .. } => *prefix,
                _ => return false,
            };
        }
    }

    /// Whether the expression is of an integer type.
    fn is_integer(&self, x: ExprId) -> bool {
        let ty = self.out.exprs[x.index()].ty;
        matches!(self.types.get(ty).kind, TypeKind::Integer { .. })
    }

    /// The array that the last step of `part` is a place in, a part of a value of
    /// the shape `of`, once the direction of each slice and its bounds, if they are
    /// static, have been looked at. None with a fault.
    pub(super) fn prefix(
        &self,
        of: Shape,
        part: &[Step],
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<Shape> {
        let mut prefix = of;
        let mut shape = prefix;
        for step in part {
            prefix = shape;
            shape = match (step, &self.types.get(shape.ty).kind) {
                (Step::Index(_), TypeKind::Array { element, .. }) => (*element).into(),
                (Step::Field(f), TypeKind::Record { fields }) => fields.get(*f as usize)?.ty.into(),
                (Step::Slice(bounds), _) => {
                    let (own, range) = match bounds {
                        Bounds::Static(r) => (Some(r.direction), Some(*r)),
                        // Its index values are among those of the array.
                        Bounds::Dynamic(DynamicRange::Bounds { direction, .. }) => {
                            (Some(*direction), shape.range)
                        }
                        Bounds::Dynamic(DynamicRange::Attribute { .. }) => (None, shape.range),
                    };
                    if let (Some(own), Some(of)) = (own, self.types.range(shape))
                        && !check_direction(own, of.direction, span, faults)
                    {
                        return None;
                    }
                    if let (Bounds::Static(r), Some(of)) = (bounds, self.types.range(shape))
                        && length(r) > 0
                        && (position(&of, r.left).is_none() || position(&of, r.right).is_none())
                    {
                        outside(faults, span, length(r), &of);
                        return None;
                    }
                    Shape { range, ..shape }
                }
                _ => shape,
            };
        }
        Some(prefix)
    }

    /// The value `x` as one for a slice with `count` elements of an array with the
    /// shape `of`. It has as many elements in its subtype: the last ones of the
    /// index range of the array, so that the subtype has index values that this
    /// has. None with a fault.
    pub(super) fn in_slice(
        &mut self,
        entries: &mut Entries,
        x: ExprId,
        count: i128,
        of: Shape,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let Some(range) = self.types.range(of) else {
            later(faults, span, NO_COUNT);
            return None;
        };
        if count > length(&range) {
            outside(faults, span, count, &range);
            return None;
        }
        let to = self.types.of(Shape {
            range: Some(Range {
                left: at(&range, length(&range) - count)?,
                ..range
            }),
            ..of
        });
        let place = self.out.exprs[x.index()].span;
        let x = self.aggregate_in(entries, x, to, span, faults)?;
        Some(self.fitted(entries, x, to, place))
    }

    /// The value `x`, if it is an aggregate whose subtype leaves its index range
    /// open, with the one it has as the value for a slice (LRM 9.3.3.3): that of
    /// the slice, for which `to` stands. The choices of any other one tell it.
    fn aggregate_in(
        &mut self,
        entries: &mut Entries,
        x: ExprId,
        to: TypeId,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let e = &self.out.exprs[x.index()];
        let ExprKind::Design(design::ExprKind::Aggregate(list)) = &e.kind else {
            return Some(x);
        };
        if !self.is_open(e.ty) {
            return Some(x);
        }
        // Next to another choice `others` has to be locally static.
        let fault = match list.as_slice() {
            [a] if a.choices == [Choice::Others] => None,
            list if list.iter().all(|a| a.choices.is_empty()) => None,
            list if list.iter().any(|a| a.choices.contains(&Choice::Others)) => {
                Some("the choice others of a slice next to another one")
            }
            _ => Some("an aggregate of this form for a slice"),
        };
        if let Some(what) = fault {
            later(faults, span, what);
            return None;
        }
        let (kind, place) = (e.kind.clone(), e.span);
        Some(self.entry(entries, to, kind, place))
    }
}
