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
    IndexRange, Operation, Range, Segment, Selector, SpanId, TypeId, TypeKind, UnaryOp, Value,
};
use crate::word::model::{ExprKind, Step};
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

/// One level into a composite value.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Level {
    /// An element of an array: all have the same subtype.
    Element,
    Field(u32),
}

/// The way from a value to an array in it: a list of levels, the outermost
/// first. 0 is the value itself.
type Way = u32;

/// The index ranges that have been looked for.
#[derive(Default)]
pub(super) struct Extents {
    known: FastMap<(ExprId, Way), Extent>,
    /// The first level of each way after 0 and the rest of it.
    ways: Vec<(Level, Way)>,
    numbers: FastMap<(Level, Way), Way>,
}

impl Extents {
    pub fn clear(&mut self) {
        if self.known.capacity() > 256 {
            self.known = FastMap::default();
        }
        self.known.clear();
    }

    /// The way that begins with `level` and goes on as `rest`.
    fn way(&mut self, level: Level, rest: Way) -> Way {
        *self.numbers.entry((level, rest)).or_insert_with(|| {
            self.ways.push((level, rest));
            self.ways.len() as Way
        })
    }

    fn split(&self, way: Way) -> Option<(Level, Way)> {
        (way.checked_sub(1)).map(|i| self.ways[i as usize])
    }
}

/// The most arrays with an open index range that a composite value is looked
/// at for.
const MOST: usize = 256;

/// The message for what looks at the index range of a value that has several.
pub(super) const VARIES: &str = "a function that returns values with different index ranges";

/// The same for a value with one that nothing in the item states.
pub(super) const NOT_KNOWN: &str = "an index into a value with an index range that is not known";

/// The same for a composite value with an element that has another index range
/// than the same element of another one.
const OTHERS: &str = "a composite value with elements of different index ranges";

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
    /// What is known of the index range of the value `x`.
    pub(super) fn extent(&self, entries: &Entries, x: ExprId) -> Extent {
        self.extent_in(&mut entries.extents.borrow_mut(), x, 0)
    }

    /// That of the array in the value `x` that `way` leads to. Each expression
    /// is looked at once for each way.
    fn extent_in(&self, found: &mut Extents, x: ExprId, way: Way) -> Extent {
        if let Some(e) = self.extent_of_type(found, x, way) {
            return e;
        }
        let mut todo = vec![(x, way)];
        let mut below = Vec::new();
        while let Some(&(x, way)) = todo.last() {
            if found.known.contains_key(&(x, way)) {
                todo.pop();
                continue;
            }
            below.clear();
            let varies = self.parts_below(found, x, way, &mut below);
            let count = todo.len();
            for (b, w) in &below {
                if !found.known.contains_key(&(*b, *w))
                    && self.extent_of_type(found, *b, *w).is_none()
                {
                    todo.push((*b, *w));
                }
            }
            if todo.len() > count {
                continue;
            }
            let of = |x: ExprId, w: Way| {
                let known = || found.known.get(&(x, w)).copied();
                (self.extent_of_type(found, x, w).or_else(known)).unwrap_or(Extent::Unknown)
            };
            let extent = match varies {
                Some(varies) => Extent::any(below.iter().map(|(b, w)| of(*b, *w)), varies),
                None => self.measured(x, &|x| of(x, 0)),
            };
            found.known.insert((x, way), extent);
            todo.pop();
        }
        found
            .known
            .get(&(x, way))
            .copied()
            .unwrap_or(Extent::Unknown)
    }

    /// The same where it takes no look at an operand.
    fn extent_of_type(&self, found: &Extents, x: ExprId, mut way: Way) -> Option<Extent> {
        let e = &self.out.exprs[x.index()];
        let mut ty = e.ty;
        let mut value = match &e.kind {
            ExprKind::Design(design::ExprKind::Value(v)) => Some(v),
            _ => None,
        };
        while let Some((level, rest)) = found.split(way) {
            let (part, index) = match (level, &self.types.get(ty).kind) {
                (Level::Element, TypeKind::Array { element, .. }) => (*element, 0),
                (Level::Field(f), TypeKind::Record { fields }) => match fields.get(f as usize) {
                    Some(field) => (field.ty, f as usize),
                    None => return Some(Extent::Unknown),
                },
                _ => return Some(Extent::Unknown),
            };
            ty = part;
            if let Some(v) = value {
                value = super::member(v, index);
                if value.is_none() {
                    return Some(self.extent_of_array(ty).unwrap_or(Extent::Unknown));
                }
            }
            way = rest;
        }
        match (self.extent_of_array(ty), value) {
            (None, Some(Value::Array(a))) => {
                Some((a.ranges.first()).map_or(Extent::Unknown, |r| Extent::Range(*r)))
            }
            (e, _) => e,
        }
    }

    /// The same by the subtype alone. None where it leaves the index range open.
    fn extent_of_array(&self, ty: TypeId) -> Option<Extent> {
        let TypeKind::Array { indexes, .. } = &self.types.get(ty).kind else {
            return Some(Extent::Unknown);
        };
        let [index] = indexes.as_slice() else {
            return Some(Extent::Unknown);
        };
        match index.range {
            IndexRange::Static(r) => Some(Extent::Range(r)),
            IndexRange::Open => None,
            IndexRange::Dynamic(_) | IndexRange::Unknown(_) => Some(Extent::Unknown),
        }
    }

    /// Add to `below` the values that the one that `way` leads to in `x` is one
    /// of, and the ways in them. Gives whether a function returns them, and None
    /// where the operation itself gives `x` its index range. Then they are its
    /// operands.
    fn parts_below(
        &self,
        found: &mut Extents,
        x: ExprId,
        way: Way,
        below: &mut Vec<(ExprId, Way)>,
    ) -> Option<bool> {
        let e = &self.out.exprs[x.index()];
        let first = found.split(way);
        match &e.kind {
            ExprKind::Select { arms, otherwise } => {
                let values = arms.iter().map(|a| a.value).chain([*otherwise]);
                below.extend(values.map(|v| (v, way)));
                return Some(true);
            }
            ExprKind::Case { alternatives, .. } => {
                below.extend(alternatives.iter().map(|a| (a.value, way)));
                return Some(true);
            }
            ExprKind::Update { base, .. } => below.push((*base, way)),
            ExprKind::State(_) | ExprKind::Hold => {}
            ExprKind::Design(k) => match (k, first) {
                // The value of the operand, converted to its own subtype (LRM
                // 9.3.5). The elements of a converted array are those of the
                // operand (LRM 9.3.6).
                (design::ExprKind::Qualify(y), _) => below.push((*y, way)),
                (design::ExprKind::Convert(y), Some(_)) => below.push((*y, way)),
                (design::ExprKind::Field { prefix, field }, _) => {
                    below.push((*prefix, found.way(Level::Field(*field), way)));
                }
                (design::ExprKind::Index { prefix, .. }, _) => {
                    below.push((*prefix, found.way(Level::Element, way)));
                }
                (design::ExprKind::Slice { prefix, .. }, Some(_)) => below.push((*prefix, way)),
                (design::ExprKind::Aggregate(list), Some((Level::Field(f), rest))) => {
                    let is_it = |(i, a): (usize, &Association)| match a.choices.as_slice() {
                        [] => i == f as usize,
                        list => list.iter().any(|c| match c {
                            Choice::Field(g) => *g == f,
                            Choice::Others => true,
                            _ => false,
                        }),
                    };
                    let value = list.iter().enumerate().find(|(i, a)| is_it((*i, a)));
                    below.extend(value.map(|(_, a)| (a.value, rest)));
                }
                (design::ExprKind::Aggregate(list), Some((Level::Element, rest))) => {
                    below.extend(list.iter().map(|a| match self.is_part_of(a.value, e.ty) {
                        true => (a.value, way),
                        false => (a.value, rest),
                    }));
                }
                (design::ExprKind::Call(c), Some((Level::Element, rest))) => {
                    let operands = c.arguments.iter().flatten();
                    let is_part = |x: &ExprId| self.is_part_of(*x, e.ty);
                    match &c.callee {
                        Callee::Operation(Operation::Binary(BinaryOp::Concat)) => {
                            below.extend(operands.map(|x| match is_part(x) {
                                true => (*x, way),
                                false => (*x, rest),
                            }));
                        }
                        // Those that give an array of their elements (LRM 9.2.4,
                        // 5.3.2.4).
                        Callee::Operation(Operation::Binary(_) | Operation::Predefined(_)) => {
                            below.extend(operands.filter(|x| is_part(x)).map(|x| (*x, way)));
                        }
                        _ => {}
                    }
                }
                (k, None) => {
                    let mut operands = Vec::new();
                    super::operands(k, &mut operands);
                    below.extend(operands.into_iter().map(|x| (x, 0)));
                    return None;
                }
                _ => {}
            },
        }
        Some(false)
    }

    /// That of a value that an operation gives its index range, where `of` has
    /// those of its operands.
    fn measured(&self, x: ExprId, of: &dyn Fn(ExprId) -> Extent) -> Extent {
        let e = &self.out.exprs[x.index()];
        let ExprKind::Design(k) = &e.kind else {
            return Extent::Unknown;
        };
        match k {
            design::ExprKind::Convert(y) => self.extent_of_conversion(e.ty, *y, of(*y)),
            design::ExprKind::Aggregate(list) => self.extent_of_aggregate(e.ty, list, of),
            design::ExprKind::Call(c) => self.extent_of_call(e.ty, c, of),
            _ => Extent::Unknown,
        }
    }

    /// That of the value `x` with the extent `own` converted to the array type
    /// `to`. Where the types of the indexes are closely related the bounds are
    /// those of the operand, and else they begin at the left bound of the index
    /// subtype of the type (LRM 9.3.6).
    fn extent_of_conversion(&self, to: TypeId, x: ExprId, own: Extent) -> Extent {
        match self.keeps_bounds(to, x) {
            true => own,
            false => (own.length()).map_or(Extent::Unknown, |n| self.counted(to, n)),
        }
    }

    /// Whether the types of the indexes of `to` and of the value `x` are closely
    /// related (LRM 9.3.6).
    fn keeps_bounds(&self, to: TypeId, x: ExprId) -> bool {
        let index = |t: TypeId| match &self.types.get(t).kind {
            TypeKind::Array { indexes, .. } => indexes.first().map(|i| self.types.get(i.ty)),
            _ => None,
        };
        let is_integer = |t: &design::Type| matches!(t.kind, TypeKind::Integer { .. });
        match (index(to), index(self.out.exprs[x.index()].ty)) {
            (Some(a), Some(b)) => a.base == b.base || is_integer(a) && is_integer(b),
            _ => false,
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
    pub(super) fn is_part_of(&self, x: ExprId, ty: TypeId) -> bool {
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
    pub(super) fn packaged(&self, d: DeclarationId) -> Option<(&'a str, &'a str)> {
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

    /// Put its range or value in place of each that is not static in the design, in
    /// a slice or aggregate whose operands have their values. Gives its subtype.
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
                    let fixed = match c {
                        Choice::Dynamic(r) => now(r).map(Choice::Range),
                        Choice::Expr(x) => self.constant(*x).cloned().map(Choice::Value),
                        _ => None,
                    };
                    if let Some(fixed) = fixed {
                        *c = fixed;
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

    /// Look at an expression whose operands have their values for one that
    /// depends on an index range that is not static, and let an index or slice
    /// state the index range of its prefix.
    pub(super) fn with_ranges(
        &mut self,
        entries: &mut Entries,
        ty: TypeId,
        kind: &mut design::ExprKind,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) {
        let mut fault = None;
        match kind {
            design::ExprKind::Index { prefix, .. } | design::ExprKind::Slice { prefix, .. }
                if self.is_open(self.out.exprs[prefix.index()].ty) =>
            {
                match self.stated(entries, *prefix, span) {
                    Ok(x) => *prefix = x,
                    Err(what) => fault = Some(what),
                }
            }
            design::ExprKind::Aggregate(list) => {
                let of = |(i, a): (usize, &Association)| {
                    let dynamic = a.choices.iter().find_map(|c| match c {
                        Choice::Dynamic(r) => self.unresolved(entries, r),
                        _ => None,
                    });
                    let varies = || self.varies(entries, a.value) && self.keeps_range(ty, i, a);
                    dynamic.or_else(|| varies().then_some(VARIES))
                };
                fault = list.iter().enumerate().find_map(of);
            }
            design::ExprKind::Call(Call {
                callee: Callee::Operation(o),
                arguments,
                ..
            }) => {
                let o: &Operation = o;
                let keeps = |x: ExprId| match o {
                    Operation::Binary(BinaryOp::Concat) => !self.is_part_of(x, ty),
                    o => !self.is_by_position(o),
                };
                for x in arguments.iter().flatten() {
                    if self.varies(entries, *x) && keeps(*x) {
                        fault = Some(VARIES);
                    }
                }
            }
            _ => {}
        }
        if let design::ExprKind::Slice {
            prefix,
            range: Bounds::Dynamic(r),
        } = kind
        {
            fault = fault.or_else(|| self.unresolved(entries, r));
            if let (DynamicRange::Bounds { direction, .. }, Some(of)) =
                (r, self.index_range(entries, *prefix, 0))
            {
                super::slices::check_direction(*direction, of.direction, span, faults);
            }
        }
        if let Some(what) = fault {
            later(faults, span, what);
        }
    }

    /// The message for a range that is that of a value and not known.
    fn unresolved(&self, entries: &Entries, r: &DynamicRange) -> Option<&'static str> {
        match r {
            DynamicRange::Attribute { prefix, .. } => match self.varies(entries, *prefix) {
                true => Some(VARIES),
                false => Some(NOT_KNOWN),
            },
            DynamicRange::Bounds { .. } => None,
        }
    }

    /// Whether the subtype of `base` has the index range of each array that an
    /// index or slice of `part` is a place in.
    pub(super) fn states_places(&self, base: ExprId, part: &[Step]) -> bool {
        let mut ty = self.out.exprs[base.index()].ty;
        let mut is_slice = false;
        for s in part {
            if !matches!(s, Step::Field(_)) && !is_slice && self.is_open(ty) {
                return false;
            }
            is_slice = matches!(s, Step::Slice(_));
            ty = match (s, &self.types.get(ty).kind) {
                (Step::Index(_), TypeKind::Array { element, .. }) => *element,
                (Step::Field(f), TypeKind::Record { fields }) => match fields.get(*f as usize) {
                    Some(f) => f.ty,
                    None => return false,
                },
                _ => ty,
            };
        }
        true
    }

    /// The value `x`, whose subtype leaves the index range open, as one that an
    /// index means the same in as in the source: with its index range in its
    /// subtype, or a slice with bounds in the item.
    fn stated(
        &mut self,
        entries: &mut Entries,
        x: ExprId,
        span: SpanId,
    ) -> Result<ExprId, &'static str> {
        match self.extent(entries, x) {
            Extent::Range(_) => return Ok(self.ranged(entries, x, span)),
            Extent::Varies(_) => return Err(VARIES),
            _ => {}
        }
        let mut of = x;
        loop {
            of = match &self.out.exprs[of.index()].kind {
                ExprKind::Design(k) => match k {
                    design::ExprKind::Qualify(y) => *y,
                    design::ExprKind::Convert(y)
                        if self.keeps_bounds(self.out.exprs[of.index()].ty, *y) =>
                    {
                        *y
                    }
                    design::ExprKind::Value(_) => return Ok(x),
                    design::ExprKind::Slice {
                        range: Bounds::Dynamic(DynamicRange::Bounds { .. }),
                        ..
                    } => return Ok(x),
                    _ => return Err(NOT_KNOWN),
                },
                _ => return Err(NOT_KNOWN),
            };
        }
    }

    /// Whether the association `a` gives an element of an aggregate of the type
    /// `ty`, as the one with the number `i`, which has the index range of the
    /// value.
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
                !self.is_part_of(a.value, ty) && self.is_open(*element)
            }
            _ => false,
        }
    }

    /// Whether an array in a value of the type `ty` leaves its index range
    /// open, the value itself aside.
    pub(super) fn is_open_inside(&self, ty: TypeId) -> bool {
        let has = |t: &TypeId| self.open.get(t.index()) != Some(&false);
        match &self.types.get(ty).kind {
            TypeKind::Array { element, .. } => has(element),
            TypeKind::Record { fields } => fields.iter().any(|f| has(&f.ty)),
            _ => false,
        }
    }

    /// The ways to these arrays. None where there are too many.
    fn ways_inside(&self, found: &mut Extents, ty: TypeId) -> Option<Vec<Way>> {
        let mut out = Vec::new();
        let mut levels: Vec<Vec<Level>> = Vec::new();
        let mut todo = vec![(ty, Vec::new())];
        let mut count = 0;
        while let Some((t, to)) = todo.pop() {
            count += 1;
            if count > MOST {
                return None;
            }
            if !to.is_empty() && self.is_open(t) {
                levels.push(to.clone());
            }
            if !self.is_open_inside(t) {
                continue;
            }
            let mut go = |t: TypeId, level: Level| {
                if self.open.get(t.index()) != Some(&false) {
                    todo.push((t, to.iter().copied().chain([level]).collect()));
                }
            };
            match &self.types.get(t).kind {
                TypeKind::Array { element, .. } => go(*element, Level::Element),
                TypeKind::Record { fields } => {
                    for (i, f) in fields.iter().enumerate() {
                        go(f.ty, Level::Field(i as u32));
                    }
                }
                _ => {}
            }
        }
        for l in levels {
            out.push(l.iter().rev().fold(0, |rest, l| found.way(*l, rest)));
        }
        Some(out)
    }

    /// Check that the arrays in the values `list` of the type `ty` have the
    /// same index ranges, the values themselves aside.
    pub(super) fn agree_inside(
        &self,
        entries: &Entries,
        ty: TypeId,
        list: &[ExprId],
    ) -> Result<(), &'static str> {
        if !self.is_open_inside(ty) {
            return Ok(());
        }
        let mut found = entries.extents.borrow_mut();
        let found = &mut *found;
        let Some(ways) = self.ways_inside(found, ty) else {
            return Err("a value with so many elements without a static index range");
        };
        for w in ways {
            let extents: Vec<Extent> = list.iter().map(|x| self.extent_in(found, *x, w)).collect();
            match Extent::any(extents.iter().copied(), true) {
                Extent::Range(_) => {}
                _ if extents.contains(&Extent::Unknown) => {
                    return Err("an element with an index range that is not known");
                }
                _ => return Err(OTHERS),
            }
        }
        Ok(())
    }

    /// The subtype that a target with the subtype `view`, which leaves an index
    /// range open, gives the value `data`. Its index ranges are those of what it
    /// has, the part of `held` that `way` leads to (LRM 5.3.2.2).
    pub(super) fn type_of_target(
        &mut self,
        entries: &Entries,
        view: TypeId,
        (held, way): (ExprId, &[Selector]),
        data: Option<ExprId>,
    ) -> Result<TypeId, &'static str> {
        let own = self.out.exprs[held.index()].ty;
        if way.is_empty() && !self.is_open(own) && !self.is_open_inside(own) {
            return Ok(own);
        }
        let mut found = entries.extents.borrow_mut();
        let found = &mut *found;
        let levels: Vec<Level> = (way.iter())
            .filter_map(|s| match s {
                Selector::Index(_) => Some(Level::Element),
                Selector::Field(f) => Some(Level::Field(*f)),
                Selector::Slice(_) => None,
            })
            .collect();
        let within = |found: &mut Extents, mut w: Way, levels: &[Level]| {
            // The way `levels` and then `w`.
            let mut list = levels.to_vec();
            while let Some((l, rest)) = found.split(w) {
                list.push(l);
                w = rest;
            }
            list.iter().rev().fold(0, |rest, l| found.way(*l, rest))
        };
        let ways = match self.is_open_inside(view) {
            true => (self.ways_inside(found, view))
                .ok_or("a target with so many elements without a static index range")?,
            false => Vec::new(),
        };
        for w in ways {
            let old = within(found, w, &levels);
            let old = self.extent_in(found, held, old);
            let new = data.map(|x| self.extent_in(found, x, w));
            if !matches!(old, Extent::Range(_)) || new.is_some_and(|new| new != old) {
                return Err(OTHERS);
            }
        }
        if !self.is_open(view) {
            return Ok(view);
        }
        let way = within(found, 0, &levels);
        match self.extent_in(found, held, way) {
            Extent::Range(r) => Ok(self.types.of(Shape {
                ty: view,
                range: Some(r),
            })),
            _ => Err("a target without a static index range"),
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

/// Whether each type leaves the index range of an array open, its own or that of
/// one in it.
pub(super) fn open(types: &[design::Type]) -> Vec<bool> {
    let mut out: Vec<bool> = Vec::with_capacity(types.len());
    for t in types {
        let of = |t: TypeId| out.get(t.index()).copied().unwrap_or(true);
        let is_open = match &t.kind {
            TypeKind::Array { indexes, element } => {
                let is_static = |i: &design::Index| matches!(i.range, IndexRange::Static(_));
                !indexes.iter().all(is_static) || of(*element)
            }
            TypeKind::Record { fields } => fields.iter().any(|f| of(f.ty)),
            _ => false,
        };
        out.push(is_open);
    }
    out
}

/// Whether each expression has an attribute of an index range in it, or an index
/// into a value whose subtype leaves the index range open; empty where none has.
pub(super) fn with_measures(unit: &design::Unit) -> Vec<bool> {
    let is_open = |x: &ExprId| {
        let x = &unit.exprs[x.index()];
        // A slice has its bounds with it.
        !matches!(x.kind, design::ExprKind::Slice { .. })
            && matches!(x.ty.known().map(|t| &unit.types[t.index()].kind),
                Some(TypeKind::Array { indexes, .. })
                    if indexes.iter().any(|i| i.range == IndexRange::Open))
    };
    let own = |k: &design::ExprKind| match k {
        design::ExprKind::Attribute { attribute, .. } => is_measure(attribute.as_str()),
        design::ExprKind::Index { prefix, .. } | design::ExprKind::Slice { prefix, .. } => {
            is_open(prefix)
        }
        _ => false,
    };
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
