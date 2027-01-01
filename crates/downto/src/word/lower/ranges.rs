//! The index ranges of values that their subtypes leave open (WS-9).
//!
//! An unconstrained formal has the index range of its actual (LRM 5.3.2.2),
//! and the actual can be an operation. The standard gives each of these its
//! index range by those of the operands: LRM 9.2 for the operators, 9.3 for the
//! other operations, and the bodies of the IEEE packages for what their
//! functions return.
//!
//! The values that one function can return can have different index ranges.
//! Where they have the same length the result is a choice whose subtype leaves
//! the index range open. An implicit subtype conversion and the operators take
//! its elements by position. What would look at its index range is refused.
use super::{Call, Callee, Entries, Faults, Lower, later};
use crate::base::FastMap;
use crate::design::{
    self, Association, BinaryOp, Bounds, Choice, DeclarationId, Direction, DynamicRange, ExprId,
    IndexRange, Operation, Range, Segment, SpanId, TypeId, TypeKind, UnaryOp, Value,
};
use crate::word::model::ExprKind;
use crate::word::names::{Shape, at, length};

/// What is known of the index range of a value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Extent {
    Range(Range),
    /// That of a value with so many elements. Which one it is depends on a
    /// value.
    Length(i128),
    /// So too, and it depends on which of several values a function returns.
    Varies(i128),
    Unknown,
}

impl Extent {
    pub fn length(self) -> Option<i128> {
        match self {
            Self::Range(r) => Some(length(&r)),
            Self::Length(n) | Self::Varies(n) => Some(n),
            Self::Unknown => None,
        }
    }

    /// That of `n` elements with the index values `n - 1 downto 0`. A function
    /// of a numeric package returns a null array that has another index range.
    fn down(n: i128) -> Self {
        let left = i64::try_from(n - 1);
        match left {
            Ok(left) if n > 0 => Self::Range(Range {
                left,
                direction: Direction::Downto,
                right: 0,
            }),
            _ if n == 0 => Self::Length(0),
            _ => Self::Unknown,
        }
    }

    /// The same with `1 to n`.
    fn up(n: i128) -> Self {
        match i64::try_from(n) {
            Ok(right) if n > 0 => Self::Range(Range {
                left: 1,
                direction: Direction::To,
                right,
            }),
            _ if n == 0 => Self::Length(0),
            _ => Self::Unknown,
        }
    }

    /// That of one of several values, which has to have the same length as the
    /// others. `varies` if a function returns them.
    pub fn any(list: impl IntoIterator<Item = Self>, varies: bool) -> Self {
        let mut out: Option<Self> = None;
        for e in list {
            out = Some(match (out, e) {
                (None, e) => e,
                (Some(a), b) if a == b && matches!(a, Self::Range(_) | Self::Varies(_)) => a,
                (Some(a), b) => match (a.length(), b.length()) {
                    (Some(m), Some(n)) if m == n => {
                        let varies =
                            varies || matches!(a, Self::Varies(_)) || matches!(b, Self::Varies(_));
                        match varies {
                            true => Self::Varies(n),
                            false => Self::Length(n),
                        }
                    }
                    _ => return Self::Unknown,
                },
            });
        }
        out.unwrap_or(Self::Unknown)
    }
}

/// The message for what looks at the index range of a value that has several.
pub(super) const VARIES: &str = "a function that returns values with different index ranges";

/// The attributes that give a bound of an index range or what follows from it
/// (LRM 16.2.3).
pub(super) fn is_measure(attribute: &str) -> bool {
    matches!(
        attribute,
        "left" | "right" | "high" | "low" | "length" | "ascending"
    )
}

/// The range from the right bound to the left one.
fn reversed(r: Range) -> Range {
    Range {
        left: r.right,
        direction: match r.direction {
            Direction::To => Direction::Downto,
            Direction::Downto => Direction::To,
        },
        right: r.left,
    }
}

impl<'a> Lower<'a> {
    /// What is known of the index range of the value `x`. Each expression is
    /// looked at once.
    pub(super) fn extent(&self, entries: &Entries, x: ExprId) -> Extent {
        if let Some(e) = self.extent_of_type(x) {
            return e;
        }
        let mut known = entries.extents.borrow_mut();
        let mut todo = vec![x];
        let mut below = Vec::new();
        while let Some(&x) = todo.last() {
            if known.contains_key(&x) {
                todo.pop();
                continue;
            }
            below.clear();
            self.out.exprs[x.index()].kind.operands(&mut below);
            let count = todo.len();
            let is_left = |b: &ExprId| !known.contains_key(b) && self.extent_of_type(*b).is_none();
            todo.extend(below.drain(..).filter(is_left));
            if todo.len() > count {
                continue;
            }
            let extent = self.measured(x, &known);
            known.insert(x, extent);
            todo.pop();
        }
        known.get(&x).copied().unwrap_or(Extent::Unknown)
    }

    /// The same where it takes no look at an operand.
    fn extent_of_type(&self, x: ExprId) -> Option<Extent> {
        let e = &self.out.exprs[x.index()];
        let TypeKind::Array { indexes, .. } = &self.types.get(e.ty).kind else {
            return Some(Extent::Unknown);
        };
        let [index] = indexes.as_slice() else {
            return Some(Extent::Unknown);
        };
        match (index.range, &e.kind) {
            (IndexRange::Static(r), _) => Some(Extent::Range(r)),
            (IndexRange::Open, ExprKind::Design(design::ExprKind::Value(Value::Array(a)))) => Some(
                a.ranges
                    .first()
                    .map_or(Extent::Unknown, |r| Extent::Range(*r)),
            ),
            (IndexRange::Open, _) => None,
            (IndexRange::Dynamic(_) | IndexRange::Unknown(_), _) => Some(Extent::Unknown),
        }
    }

    /// The same for one whose operands are `known`.
    fn measured(&self, x: ExprId, known: &FastMap<ExprId, Extent>) -> Extent {
        let of = |x: ExprId| {
            let known = || known.get(&x).copied();
            (self.extent_of_type(x).or_else(known)).unwrap_or(Extent::Unknown)
        };
        let e = &self.out.exprs[x.index()];
        match &e.kind {
            ExprKind::Select { arms, otherwise } => {
                let values = arms.iter().map(|a| a.value).chain([*otherwise]);
                Extent::any(values.map(of), true)
            }
            ExprKind::Case { alternatives, .. } => {
                Extent::any(alternatives.iter().map(|a| of(a.value)), true)
            }
            ExprKind::Update { base, .. } => of(*base),
            ExprKind::State(_) | ExprKind::Hold => Extent::Unknown,
            ExprKind::Design(k) => match k {
                // The value of the operand, converted to its own subtype (LRM
                // 9.3.5).
                design::ExprKind::Qualify(y) => of(*y),
                design::ExprKind::Convert(y) => self.extent_of_conversion(e.ty, *y, of(*y)),
                design::ExprKind::Aggregate(list) => self.extent_of_aggregate(e.ty, list, &of),
                design::ExprKind::Call(c) => self.extent_of_call(e.ty, c, &of),
                _ => Extent::Unknown,
            },
        }
    }

    /// That of the value `x` with the extent `own` converted to the array type
    /// `to`. Where the types of the indexes are closely related the bounds are
    /// those of the operand, and else they begin at the left bound of the index
    /// subtype of the type (LRM 9.3.6).
    fn extent_of_conversion(&self, to: TypeId, x: ExprId, own: Extent) -> Extent {
        let index = |t: TypeId| match &self.types.get(t).kind {
            TypeKind::Array { indexes, .. } => indexes.first().map(|i| self.types.get(i.ty)),
            _ => None,
        };
        let (Some(a), Some(b)) = (index(to), index(self.out.exprs[x.index()].ty)) else {
            return Extent::Unknown;
        };
        let is_integer = |t: &design::Type| matches!(t.kind, TypeKind::Integer { .. });
        match a.base == b.base || is_integer(a) && is_integer(b) {
            true => own,
            false => (own.length()).map_or(Extent::Unknown, |n| self.counted(to, n)),
        }
    }

    /// That of `n` elements from the left bound of the index subtype of the
    /// array type `ty` on, in its direction.
    fn counted(&self, ty: TypeId, n: i128) -> Extent {
        let TypeKind::Array { indexes, .. } = &self.types.get(ty).kind else {
            return Extent::Unknown;
        };
        let [index] = indexes.as_slice() else {
            return Extent::Unknown;
        };
        let (TypeKind::Integer { range } | TypeKind::Enumeration { range, .. }) =
            &self.types.get(index.ty).kind
        else {
            return Extent::Unknown;
        };
        match range {
            _ if n == 0 => Extent::Length(0),
            Bounds::Static(s) if n <= length(s) => match at(s, n - 1) {
                Some(right) => Extent::Range(Range { right, ..*s }),
                None => Extent::Unknown,
            },
            _ => Extent::Unknown,
        }
    }

    /// Whether the value `x` is an array of the type of `ty`, and no element of
    /// one.
    fn is_part_of(&self, x: ExprId, ty: TypeId) -> bool {
        self.types.get(self.out.exprs[x.index()].ty).base == self.types.get(ty).base
    }

    /// That of an aggregate of the type `ty` without the choice `others` (LRM
    /// 9.3.3.3).
    fn extent_of_aggregate(
        &self,
        ty: TypeId,
        list: &[Association],
        of: &dyn Fn(ExprId) -> Extent,
    ) -> Extent {
        if list.iter().all(|a| a.choices.is_empty()) {
            let count = |a: &Association| match self.is_part_of(a.value, ty) {
                true => of(a.value).length(),
                false => Some(1),
            };
            let all: Option<i128> = list.iter().map(count).sum();
            return all.map_or(Extent::Unknown, |n| self.counted(ty, n));
        }
        let (mut low, mut high) = (i64::MAX, i64::MIN);
        let mut direction = None;
        for a in list {
            for c in &a.choices {
                let r = match c {
                    Choice::Value(Value::Integer(i)) => (*i, *i),
                    Choice::Expr(x) => match self.constant(*x) {
                        Some(Value::Integer(i)) => (*i, *i),
                        _ => return Extent::Unknown,
                    },
                    // A null range stands alone.
                    Choice::Range(r) if length(r) == 0 => return Extent::Range(*r),
                    Choice::Range(r) => {
                        if self.is_part_of(a.value, ty) {
                            direction = Some(r.direction);
                        }
                        (r.left.min(r.right), r.left.max(r.right))
                    }
                    _ => return Extent::Unknown,
                };
                (low, high) = (low.min(r.0), high.max(r.1));
            }
        }
        let own = match self.counted(ty, 1) {
            Extent::Range(r) => Some(r.direction),
            _ => None,
        };
        let Some(direction) = direction.or(own) else {
            return Extent::Unknown;
        };
        let (left, right) = match direction {
            Direction::To => (low, high),
            Direction::Downto => (high, low),
        };
        Extent::Range(Range {
            left,
            direction,
            right,
        })
    }

    /// That of the result of an operation that has the type `ty`.
    fn extent_of_call(&self, ty: TypeId, c: &Call, of: &dyn Fn(ExprId) -> Extent) -> Extent {
        let list: Vec<ExprId> = c.arguments.iter().flatten().copied().collect();
        let Callee::Operation(o) = &c.callee else {
            return Extent::Unknown;
        };
        let is_array = |x: &&ExprId| self.is_part_of(**x, ty);
        match o {
            Operation::Unary(UnaryOp::Not) => list.first().map_or(Extent::Unknown, |x| of(*x)),
            Operation::Binary(op) => match op {
                // The left operand, or the only one that is an array (LRM
                // 9.2.2). A shift has the range of its left one (LRM 9.2.4).
                BinaryOp::And
                | BinaryOp::Or
                | BinaryOp::Nand
                | BinaryOp::Nor
                | BinaryOp::Xor
                | BinaryOp::Xnor
                | BinaryOp::Sll
                | BinaryOp::Srl
                | BinaryOp::Sla
                | BinaryOp::Sra
                | BinaryOp::Rol
                | BinaryOp::Ror => (list.iter().find(is_array)).map_or(Extent::Unknown, |x| of(*x)),
                BinaryOp::Concat => {
                    let count = |x: &ExprId| match self.is_part_of(*x, ty) {
                        true => of(*x).length(),
                        false => Some(1),
                    };
                    match list.iter().map(count).sum::<Option<i128>>() {
                        // Two null arrays give the right one (LRM 9.2.5).
                        Some(0) => list.last().map_or(Extent::Unknown, |x| of(*x)),
                        Some(n) => self.counted(ty, n),
                        None => Extent::Unknown,
                    }
                }
                _ => Extent::Unknown,
            },
            // One of the operands (LRM 5.3.2.4).
            Operation::Predefined(n) if matches!(n.as_str(), "minimum" | "maximum") => {
                match list.iter().all(|x| is_array(&x)) {
                    true => Extent::any(list.iter().map(|x| of(*x)), false),
                    false => Extent::Unknown,
                }
            }
            Operation::Package {
                declaration,
                parameters,
                ..
            } => self.extent_of_function(*declaration, parameters, &list, of),
            _ => Extent::Unknown,
        }
    }

    /// The name of a declaration and of the IEEE package it is in.
    fn packaged(&self, d: DeclarationId) -> Option<(&'a str, &'a str)> {
        let d = &self.unit.declarations[d.index()];
        match d.path.as_slice() {
            [
                Segment::Name { name: package, .. },
                Segment::Name { name, .. },
            ] if d.library.as_str() == "ieee" => Some((package.as_str(), name.as_str())),
            _ => None,
        }
    }

    /// That of the result of a function of an IEEE package, as its body has it.
    /// That of a fixed-point or floating-point package is not known.
    fn extent_of_function(
        &self,
        function: DeclarationId,
        parameters: &[DeclarationId],
        list: &[ExprId],
        of: &dyn Fn(ExprId) -> Extent,
    ) -> Extent {
        let Some((package, name)) = self.packaged(function) else {
            return Extent::Unknown;
        };
        let name = name.trim_matches('"');
        let is_array = |x: ExprId| {
            let ty = self.out.exprs[x.index()].ty;
            matches!(self.types.get(ty).kind, TypeKind::Array { .. })
        };
        let integer = |x: ExprId| match self.constant(x) {
            Some(Value::Integer(i)) => Some(*i),
            _ => None,
        };
        // The lengths of its operands, none for one that is no array.
        let mut lengths = [None; 2];
        for (x, n) in list.iter().zip(&mut lengths) {
            if is_array(*x) {
                let Some(length) = of(*x).length() else {
                    return Extent::Unknown;
                };
                *n = Some(length);
            }
        }
        let [l, r] = lengths;
        let Some(any) = l.or(r) else {
            // `to_unsigned (arg, size)` and others.
            return match list {
                [_, size] if is_sized(name) => {
                    integer(*size).map_or(Extent::Unknown, |n| Extent::down(n.into()))
                }
                _ => Extent::Unknown,
            };
        };
        let is_numeric = match package {
            "std_logic_1164" => false,
            "numeric_std" | "numeric_bit" | "numeric_std_unsigned" | "numeric_bit_unsigned" => true,
            _ => return Extent::Unknown,
        };
        let is_sized = is_numeric && (is_sized(name) || name == "resize");
        if is_sized && list.len() == 2 {
            return match r {
                Some(n) => Extent::down(n),
                None => integer(list[1]).map_or(Extent::Unknown, |n| Extent::down(n.into())),
            };
        }
        // The functions of the numeric packages return a null array for one.
        if l == Some(0) || r == Some(0) {
            return Extent::Length(0);
        }
        match name {
            "and" | "or" | "nand" | "nor" | "xor" | "xnor" => match (package, l, r) {
                ("std_logic_1164", ..) | ("numeric_std", None, _) | ("numeric_std", _, None) => {
                    Extent::up(any)
                }
                (_, Some(n), Some(_)) => Extent::down(n),
                // By the predefined operator of BIT_VECTOR.
                _ => (list.iter().find(|x| is_array(**x))).map_or(Extent::Unknown, |x| of(*x)),
            },
            "not" if !is_numeric => Extent::up(any),
            "sll" | "srl" | "rol" | "ror" | "to_x01" | "to_x01z" | "to_ux01" if !is_numeric => {
                Extent::up(any)
            }
            "to_bitvector" | "to_stdlogicvector" | "to_stdulogicvector" | "to_01"
                if !is_numeric =>
            {
                Extent::down(any)
            }
            _ if !is_numeric => Extent::Unknown,
            "to_x01" | "to_x01z" | "to_ux01" => Extent::up(any),
            "not" | "to_01" | "abs" | "sll" | "srl" | "rol" | "ror" | "shift_left"
            | "rotate_left" | "rotate_right" => Extent::down(any),
            "+" | "-" | "minimum" | "maximum" => Extent::down(l.max(r).unwrap_or(any)),
            "*" => Extent::down(l.unwrap_or(any) + r.unwrap_or(any)),
            "/" => Extent::down(any),
            "rem" | "mod" => Extent::down(r.unwrap_or(any)),
            "shift_right" | "sla" | "sra" => {
                let is_signed = parameters.first().is_some_and(|p| {
                    let name = self.packaged(*p).map(|p| p.1);
                    matches!(name, Some("signed" | "unresolved_signed"))
                });
                let [x, count] = list else {
                    return Extent::Unknown;
                };
                let (own, down) = (of(*x), Extent::down(any));
                if !is_signed {
                    return down;
                }
                // An arithmetic shift to the right returns its argument where
                // that has one element or the distance is 0.
                let right = |is_zero: bool| match is_zero || any == 1 {
                    true => own,
                    false => down,
                };
                match (name, integer(*count)) {
                    ("sla", Some(0..)) => down,
                    ("sla", Some(_)) => right(false),
                    ("sra", Some(..0)) => down,
                    (_, Some(n)) => right(n == 0),
                    (_, None) => Extent::any([own, down], false),
                }
            }
            _ => Extent::Unknown,
        }
    }

    /// The index range of the dimension `d` of the value `x`.
    pub(super) fn index_range(&self, entries: &Entries, x: ExprId, d: u32) -> Option<Range> {
        let ty = self.out.exprs[x.index()].ty;
        let TypeKind::Array { indexes, .. } = &self.types.get(ty).kind else {
            return None;
        };
        match (indexes.get(d as usize)?.range, self.extent(entries, x)) {
            (IndexRange::Static(r), _) => Some(r),
            (_, Extent::Range(r)) if d == 0 => Some(r),
            _ => None,
        }
    }

    /// The range that `r` has now, where `index` gives the values of its bounds
    /// and `value` that of the array whose index range it is.
    pub(super) fn range_now(
        &self,
        entries: &Entries,
        r: &DynamicRange,
        index: impl Fn(ExprId) -> Option<i64>,
        value: impl Fn(ExprId) -> Option<ExprId>,
    ) -> Option<Range> {
        match *r {
            DynamicRange::Bounds {
                left,
                direction,
                right,
            } => Some(Range {
                left: index(left)?,
                direction,
                right: index(right)?,
            }),
            DynamicRange::Attribute {
                prefix,
                dimension,
                reverse,
            } => {
                let r = self.index_range(entries, value(prefix)?, dimension)?;
                Some(if reverse { reversed(r) } else { r })
            }
        }
    }

    /// The value `x` with the index range that it has in its subtype.
    pub(super) fn ranged(&mut self, entries: &mut Entries, x: ExprId, span: SpanId) -> ExprId {
        let ty = self.out.exprs[x.index()].ty;
        if !self.is_open(ty) {
            return x;
        }
        let Extent::Range(r) = self.extent(entries, x) else {
            return x;
        };
        let to = self.types.of(Shape { ty, range: Some(r) });
        self.fitted(entries, x, to, span)
    }

    /// Put its range in place of each that is not static in the design, in a
    /// slice or aggregate whose operands have their values. Gives its subtype.
    pub(super) fn fixed_ranges(
        &mut self,
        entries: &Entries,
        kind: &mut design::ExprKind,
        ty: TypeId,
    ) -> TypeId {
        let now = |r: &DynamicRange| {
            let index = |x: ExprId| match self.constant(x) {
                Some(Value::Integer(i)) => Some(*i),
                _ => None,
            };
            self.range_now(entries, r, index, Some)
        };
        let range = match kind {
            design::ExprKind::Slice { range, .. } => {
                let Bounds::Dynamic(r) = range else { return ty };
                let Some(r) = now(r) else { return ty };
                *range = Bounds::Static(r);
                r
            }
            design::ExprKind::Aggregate(list) => {
                let mut is_new = false;
                for c in list.iter_mut().flat_map(|a| &mut a.choices) {
                    if let Choice::Dynamic(r) = c
                        && let Some(r) = now(r)
                    {
                        *c = Choice::Range(r);
                        is_new = true;
                    }
                }
                if !is_new || !self.is_open(ty) {
                    return ty;
                }
                let of = |x| self.extent(entries, x);
                let Extent::Range(r) = self.extent_of_aggregate(ty, list, &of) else {
                    return ty;
                };
                r
            }
            _ => return ty,
        };
        self.types.of(Shape {
            ty,
            range: Some(range),
        })
    }

    /// The value of the attribute `name` of the value `x` (LRM 16.2.3). None
    /// where it is not known.
    pub(super) fn measure(
        &self,
        entries: &Entries,
        name: &str,
        x: ExprId,
        dimension: u32,
    ) -> Option<i64> {
        if name == "length"
            && dimension == 0
            && let Some(n) = self.extent(entries, x).length()
        {
            return i64::try_from(n).ok();
        }
        let r = self.index_range(entries, x, dimension)?;
        let is_up = r.direction == Direction::To;
        Some(match name {
            "left" => r.left,
            "right" => r.right,
            "low" if is_up => r.left,
            "low" => r.right,
            "high" if is_up => r.right,
            "high" => r.left,
            "ascending" => i64::from(is_up),
            _ => i64::try_from(length(&r)).ok()?,
        })
    }

    /// Look at an expression whose operands have the values `of` for one that
    /// looks at the index range of a value that has several.
    pub(super) fn check_observed(
        &self,
        entries: &Entries,
        (ty, kind): (TypeId, &design::ExprKind),
        of: impl Fn(ExprId) -> Option<ExprId>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) {
        let varies = |x: ExprId| of(x).is_some_and(|x| self.varies(entries, x));
        let in_range = |r: &DynamicRange| match r {
            DynamicRange::Attribute { prefix, .. } => varies(*prefix),
            DynamicRange::Bounds { .. } => false,
        };
        let is_observed = match kind {
            design::ExprKind::Index { prefix, .. } => varies(*prefix),
            design::ExprKind::Slice { prefix, range } => {
                varies(*prefix) || matches!(range, Bounds::Dynamic(r) if in_range(r))
            }
            design::ExprKind::Aggregate(list) => list.iter().enumerate().any(|(i, a)| {
                let is_choice = |c: &Choice| matches!(c, Choice::Dynamic(r) if in_range(r));
                a.choices.iter().any(is_choice) || varies(a.value) && self.keeps_range(ty, i, a)
            }),
            design::ExprKind::Call(Call {
                callee: Callee::Operation(o),
                arguments,
                ..
            }) => !self.is_by_position(o) && arguments.iter().flatten().any(|x| varies(*x)),
            _ => false,
        };
        if is_observed {
            later(faults, span, VARIES);
        }
    }

    /// Whether the element that the association `a` gives an aggregate of the
    /// type `ty`, as the one with the number `i`, has the index range of the value.
    fn keeps_range(&self, ty: TypeId, i: usize, a: &Association) -> bool {
        match &self.types.get(ty).kind {
            TypeKind::Record { fields } => {
                let i = match a.choices.first() {
                    Some(Choice::Field(f)) => *f as usize,
                    _ => i,
                };
                fields.get(i).is_none_or(|f| self.is_open(f.ty))
            }
            // A value of the type itself gives several elements.
            TypeKind::Array { element, .. } => {
                let own = self.unit.exprs[a.value.index()].ty;
                let base = own.known().map(|t| self.types.get(*t).base);
                base != Some(self.types.get(ty).base) && self.is_open(*element)
            }
            _ => false,
        }
    }

    /// Whether an operation takes the elements of its operands by position, or
    /// gives its result the index range of one. Of a function of a package that
    /// is not looked at here this is not known.
    fn is_by_position(&self, o: &Operation) -> bool {
        let Operation::Package { declaration, .. } = o else {
            return true;
        };
        let Some((package, name)) = self.packaged(*declaration) else {
            return false;
        };
        // These give an index value of their argument.
        !matches!(name, "find_leftmost" | "find_rightmost")
            && matches!(
                package,
                "std_logic_1164"
                    | "numeric_std"
                    | "numeric_bit"
                    | "numeric_std_unsigned"
                    | "numeric_bit_unsigned"
            )
    }

    /// Whether the value `x` has one of several index ranges.
    pub(super) fn varies(&self, entries: &Entries, x: ExprId) -> bool {
        self.is_open(self.out.exprs[x.index()].ty)
            && matches!(self.extent(entries, x), Extent::Varies(_))
    }
}

/// Whether each expression has an attribute of an index range in it; empty where
/// none has.
pub(super) fn with_measures(unit: &design::Unit) -> Vec<bool> {
    let own = |k: &design::ExprKind| matches!(k, design::ExprKind::Attribute { attribute, .. } if is_measure(attribute.as_str()));
    let mut out: Vec<bool> = unit.exprs.iter().map(|e| own(&e.kind)).collect();
    if !out.contains(&true) {
        return Vec::new();
    }
    // Each stands after its operands.
    let mut below = Vec::new();
    for (i, e) in unit.exprs.iter().enumerate() {
        below.clear();
        super::operands(&e.kind, &mut below);
        out[i] = out[i] || below.iter().any(|b| out[b.index()]);
    }
    out
}

/// Whether it makes a vector of a number: its second parameter is the size.
fn is_sized(name: &str) -> bool {
    matches!(
        name,
        "to_unsigned" | "to_signed" | "to_bitvector" | "to_stdlogicvector" | "to_stdulogicvector"
    )
}
