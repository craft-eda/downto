//! The index ranges that aggregates have from their context (WS-9).
//!
//! An aggregate that is assigned to a slice has the index range of the slice if
//! it has the choice `others`, and the direction of the slice if not. By position
//! it also begins at the left bound of the slice (LRM 9.3.3.3 e). The design gives
//! it that where the bounds are static there. Those that depend on the parameter of
//! a loop or of a subprogram have a value for each execution of the assignment.
use super::process::Run;
use super::slices::{other_count, other_part};
use super::{Entries, Faults, Lower};
use crate::design::{self, Association, Bounds, Choice, ExprId, Range, SpanId, TypeId, Value};
use crate::word::expr::range_operands;
use crate::word::model::Reason;
use crate::word::names::{Shape, at, length, position};

/// The aggregate that an assignment gives to a slice, and the slice.
pub(super) struct Context {
    /// An expression of the design.
    pub of: ExprId,
    range: Range,
    span: SpanId,
}

const OUTSIDE: &str = "an aggregate has an element outside the index range of the slice it is \
                       assigned to, which is an error (LRM 9.3.3.3)";

impl<'a> Lower<'a> {
    /// Evaluate the bounds of the slice `target`, if the `value` assigned to it
    /// is an aggregate, which needs them first.
    pub(super) fn expect_of_target(
        &mut self,
        run: &mut Run<'a>,
        target: ExprId,
        value: Option<ExprId>,
        faults: &mut Faults<'_>,
    ) {
        run.context = None;
        let unit = self.unit;
        let kind = |e: ExprId| &unit.exprs[e.index()].kind;
        let (true, Some(of)) = (run.has_loop, value) else {
            return;
        };
        let (
            design::ExprKind::Aggregate(_),
            design::ExprKind::Slice {
                range: Bounds::Dynamic(r),
                ..
            },
        ) = (kind(of), kind(target))
        else {
            return;
        };
        let mut bounds = Vec::new();
        range_operands(r, &mut bounds);
        for x in bounds {
            self.evaluate(run, x, faults);
        }
        let integer = |x: ExprId| self.integer(run.value(x)?);
        let range = self.range_now(&run.entries, r, integer, |x| run.value(x));
        run.context = range.map(|range| Context {
            of,
            range,
            span: unit.exprs[of.index()].span,
        });
    }

    /// The subtype of the aggregate `kind` in its context `c`, where its operands
    /// have their values. It is `ty`, as without the context, where a choice or the
    /// length of a part is not static.
    pub(super) fn in_context(
        &mut self,
        entries: &Entries,
        c: &Context,
        kind: &design::ExprKind,
        ty: TypeId,
        faults: &mut Faults<'_>,
    ) -> TypeId {
        let design::ExprKind::Aggregate(list) = kind else {
            return ty;
        };
        match self.range_in(entries, list, ty, &c.range) {
            Ok(Some(range)) => {
                let range = Some(range);
                return self.types.of(Shape { ty, range });
            }
            Ok(None) => {}
            Err(message) => faults.add(Reason::Unknown, c.span, message),
        }
        ty
    }

    /// The index range of the aggregate `list` of the type `ty` for a slice with
    /// the range `slice`. None where it is not known, and an error where the
    /// assignment is one.
    fn range_in(
        &self,
        entries: &Entries,
        list: &[Association],
        ty: TypeId,
        slice: &Range,
    ) -> Result<Option<Range>, String> {
        // The elements by position, and the least and the greatest choice.
        let mut count = Some(0i128);
        let (mut low, mut high) = (i64::MAX, i64::MIN);
        let (mut others, mut null) = (false, None);
        for a in list {
            let is_part = self.is_part_of(a.value, ty);
            if a.choices.is_empty() {
                let own = match is_part {
                    true => self.extent(entries, a.value).length(),
                    false => Some(1),
                };
                count = count.zip(own).map(|(a, b)| a + b);
            }
            for c in &a.choices {
                let (left, right) = match c {
                    Choice::Others => {
                        others = true;
                        continue;
                    }
                    Choice::Value(Value::Integer(i)) => (*i, *i),
                    Choice::Range(r) if is_part && r.direction != slice.direction => {
                        return Err(other_part(slice.direction));
                    }
                    Choice::Range(r) if length(r) == 0 => {
                        null = Some(*r);
                        continue;
                    }
                    Choice::Range(r) => (r.left, r.right),
                    _ => return Ok(None),
                };
                low = low.min(left).min(right);
                high = high.max(left).max(right);
            }
        }
        let named = low <= high;
        let size = length(slice);
        if others {
            // The choices of a null array are not checked (LRM 9.3.3.3).
            if size == 0 {
                return Ok(Some(*slice));
            }
            let is_in = |i: i64| position(slice, i).is_some();
            let is_over = count.is_some_and(|n| n > size);
            return match is_over || named && !(is_in(low) && is_in(high)) {
                true => Err(OUTSIDE.to_owned()),
                false => Ok(Some(*slice)),
            };
        }
        let range = match (named, null) {
            (true, _) => {
                let (left, right) = match slice.direction {
                    design::Direction::To => (low, high),
                    design::Direction::Downto => (high, low),
                };
                Range {
                    left,
                    right,
                    ..*slice
                }
            }
            (false, Some(r)) => r,
            (false, None) => match count.and_then(|n| at(slice, n - 1)) {
                Some(right) => Range { right, ..*slice },
                None => return Ok(None),
            },
        };
        match length(&range) {
            n if n == size => Ok(Some(range)),
            n => Err(other_count(n, size)),
        }
    }
}
