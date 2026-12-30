//! Drivers that are `'Z'` on some paths or in some elements (WS-10).
//!
//! What a run leaves in such a driver is a value that chooses `'Z'` for some
//! elements where a condition says so. The elements are divided where one of the
//! literals in it changes between `'Z'` and another value. In each part that is
//! left a path gives `'Z'` to all elements or to none, so the part is a
//! three-state driver, or an assignment of `'Z'` or of a value without it. For
//! that the value is put together again for the part alone, with its choices
//! outermost.
//!
//! Elements are counted over all scalar elements of a value, from the left.
use super::process::{Made, Run, choice};
use super::register::Kept;
use super::signals::sizes;
use super::{Faults, HIGH_IMPEDANCE, Lower, OFF, is_concat, later, parts};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, ArrayValue, Association, Bounds, Call, Choice, Direction, Elements, ExprId, ObjectKind,
    Range, Resolution, Selector, SpanId, TypeId, TypeKind, UnknownId, Value,
};
use crate::word::model::{Arm, Driven, ExprKind, Item, ItemKind, Off, Step};
use crate::word::names::{Shape, at, length, position};
use std::rc::Rc;

/// What the elements of an expression are those of.
enum Below {
    /// Of one of these.
    Choice(Vec<ExprId>),
    /// Of this one, from this element on.
    Same(ExprId, i128),
    /// Of these from the left.
    Parts(Vec<Piece>),
}

/// Some elements of a value: from this one on, so many, which are those of an
/// expression from its element `first` on.
#[derive(Clone, Copy)]
struct Piece {
    start: i128,
    width: i128,
    of: ExprId,
    first: i128,
}

impl Piece {
    /// All elements of an expression.
    fn all(start: i128, width: i128, of: ExprId) -> Piece {
        Piece {
            start,
            width,
            of,
            first: 0,
        }
    }

    fn end(&self) -> i128 {
        self.start + self.width
    }
}

/// Some elements of an expression, from one to before another, as a value of a
/// subtype.
type Window = (ExprId, i128, i128, TypeId);

enum Task {
    Enter(Window),
    /// The values below have theirs.
    Choose(Window),
    /// It has the value of another one.
    Like(Window, Window),
    /// It consists of these, each with its part.
    Join(Window, Vec<(Vec<Selector>, Window)>),
}

/// The value of a driver that is looked at.
struct Driver<'m> {
    /// What the elements of each expression from `first` on are.
    made: &'m [Made],
    first: usize,
    /// Where the elements of a constant change between `'Z'` and another value,
    /// and whether they are `'Z'` from there on.
    changes: FastMap<ExprId, Vec<(i128, bool)>>,
    /// What the elements of the expressions looked at are those of.
    below: FastMap<ExprId, Option<Rc<Below>>>,
    /// How many elements an expression has whose subtype does not tell.
    widths: FastMap<ExprId, i128>,
}

impl Driver<'_> {
    fn off(&self, x: ExprId) -> super::Off {
        self.made[x.index() - self.first].off
    }

    /// Whether some elements are `'Z'` and others are not, on some path.
    fn is_mixed(&self, x: ExprId) -> bool {
        self.off(x).some && self.off(x).other
    }
}

const FORM: &str = "a driver that is 'Z' in elements that an index which is not static chooses, or \
                    in a value of another such form,";

impl<'a> Lower<'a> {
    /// Put three-state drivers in place of the `items` that assign `'Z'` on some
    /// paths or in some elements alone. `of` has the atom of each item, and
    /// `made` what each expression from `first` on is made of.
    pub(super) fn with_high_impedance(
        &mut self,
        run: &mut Run<'a>,
        items: Vec<Item>,
        of: Vec<usize>,
        made: &[Made],
        first: usize,
        faults: &mut Faults<'_>,
    ) -> (Vec<Item>, Vec<usize>) {
        let mut driver = Driver {
            made,
            first,
            changes: FastMap::default(),
            below: FastMap::default(),
            widths: FastMap::default(),
        };
        let data = |driver: &Driver<'_>, i: &Item| match i.kind {
            ItemKind::Assign { data } if driver.is_mixed(data) => Some(data),
            _ => None,
        };
        if !items.iter().any(|i| data(&driver, i).is_some()) {
            return (items, of);
        }
        let mut out = (Vec::new(), Vec::new());
        for (item, atom) in items.into_iter().zip(of) {
            let mut list = None;
            if let Some(x) = data(&driver, &item) {
                let a = &run.atoms.list[atom];
                let (span, shape) = (a.span, a.shape);
                match self.is_neutral(a.of, &a.part.part) {
                    Ok(true) => list = self.divided(run, &mut driver, x, shape, faults),
                    // It is a value like any other for the function.
                    Ok(false) => {}
                    Err(u) => faults.unknown(u, span),
                }
            }
            let Some(list) = list else {
                out.0.push(item);
                out.1.push(atom);
                continue;
            };
            for (way, ty, kind) in list {
                let mut target = item.target.clone();
                // The index values of a slice are those of the array.
                if let (Some(Selector::Slice(_)), false) = (target.part.last(), way.is_empty()) {
                    target.part.pop();
                }
                target.part.extend(way);
                out.0.push(Item {
                    target,
                    ty,
                    kind,
                    ..item.clone()
                });
                out.1.push(atom);
            }
        }
        out
    }

    /// Whether `'Z'` stands for a driver that is off in the part of the signal:
    /// no other function than that of the logic package resolves it, or all of
    /// it that the part has.
    fn is_neutral(&self, of: Driven, part: &[Selector]) -> Result<bool, UnknownId> {
        let kind = match of {
            Driven::Object(o) => &self.unit.objects[o.index()].kind,
            Driven::Global(g) => &self.unit.globals[g.index()].kind,
            Driven::State(_) => return Ok(false),
        };
        let (ObjectKind::Port { resolution } | ObjectKind::Signal { resolution, .. }) = kind else {
            return Ok(false);
        };
        let mut r = resolution;
        for s in part {
            r = match (r, s) {
                (Resolution::Elements(r), Selector::Index(_)) => r,
                (Resolution::Fields(list), Selector::Field(f)) => match list.get(*f as usize) {
                    Some(r) => r,
                    None => return Ok(false),
                },
                // The elements of a slice are resolved apart, and a function for
                // the whole decides about each element.
                _ => break,
            };
        }
        let mut todo = vec![r];
        while let Some(r) = todo.pop() {
            match r {
                Resolution::Unresolved => {}
                Resolution::Elements(r) => todo.push(r),
                Resolution::Fields(list) => todo.extend(list),
                Resolution::Unknown(u) => return Err(*u),
                Resolution::Function(d) if self.is_resolved(*d) => {}
                Resolution::Function(_) => return Ok(false),
            }
        }
        Ok(true)
    }

    /// The parts of a driver of the shape `shape` with the value `x`, each with
    /// its subtype and what drives it. None with a fault.
    fn divided(
        &mut self,
        run: &mut Run<'a>,
        driver: &mut Driver<'_>,
        x: ExprId,
        shape: Shape,
        faults: &mut Faults<'_>,
    ) -> Option<Vec<(Vec<Selector>, TypeId, ItemKind)>> {
        let span = self.out.exprs[x.index()].span;
        let mut form = |found: Option<_>| {
            if found.is_none() {
                later(faults, span, FORM);
            }
            found
        };
        let width = form(self.width(shape).filter(|w| *w > 0))?;
        if self.width_of(x).is_none() {
            driver.widths.insert(x, width);
        }
        let cuts = self.cuts(run, driver, x, width, faults)?;
        let mut out = Vec::new();
        for c in cuts.windows(2) {
            let Some(list) = self.ways(shape, c[0], c[1]) else {
                later(faults, span, FORM);
                return None;
            };
            for (way, start, end) in list {
                let part = way.iter().try_fold(shape, |s, by| self.types.part(s, by))?;
                let ty = self.types.of(part);
                let y = self.narrowed(run, driver, (x, start, end, ty), faults)?;
                let kind = self.kind_of_part(run, y, ty, end - start, faults)?;
                out.push((way, ty, kind));
            }
        }
        Some(out)
    }

    /// What drives a part of `width` elements that gets the value `y`, in which
    /// an entry stands for `'Z'` in all of them.
    fn kind_of_part(
        &mut self,
        run: &mut Run<'a>,
        y: ExprId,
        ty: TypeId,
        width: i128,
        faults: &mut Faults<'_>,
    ) -> Option<ItemKind> {
        let span = self.out.exprs[y.index()].span;
        let off = self.entry(&mut run.entries, ty, ExprKind::Design(OFF), span);
        let tree = self.tree(run, y, faults)?;
        let kept = self.keeping(&tree, off);
        Some(match kept[&y] {
            Kept::Nothing => ItemKind::Assign { data: y },
            Kept::Paths => {
                let arm = self.tail(run, &tree, &kept, y, (y, 0), off)?;
                ItemKind::Tristate {
                    enable: arm.condition,
                    data: arm.value,
                    off: Off::HighImpedance,
                }
            }
            Kept::All => {
                let steps = usize::try_from(width / 64).unwrap_or(usize::MAX);
                if !self.step(run, steps, span, faults) {
                    return None;
                }
                let Some(v) = self.high(ty.into()) else {
                    later(faults, span, FORM);
                    return None;
                };
                let kind = ExprKind::Design(design::ExprKind::Value(v));
                ItemKind::Assign {
                    data: self.entry(&mut run.entries, ty, kind, span),
                }
            }
            Kept::Elements => {
                later(faults, span, FORM);
                return None;
            }
        })
    }

    /// The value with `'Z'` in each element.
    fn high(&self, of: Shape) -> Option<Value> {
        Some(match &self.types.get(of.ty).kind {
            TypeKind::Record { fields } => {
                let list = fields.iter().map(|f| self.high(f.ty.into()));
                Value::Record(list.collect::<Option<_>>()?)
            }
            TypeKind::Array { element, .. } => {
                let range = self.types.range(of)?;
                let count = usize::try_from(length(&range)).ok()?;
                let elements = match self.high((*element).into())? {
                    Value::Integer(i) => Elements::Positions(vec![u8::try_from(i).ok()?; count]),
                    v => Elements::Values(vec![v; count]),
                };
                Value::Array(ArrayValue {
                    ranges: vec![range],
                    elements,
                })
            }
            _ => Value::Integer(HIGH_IMPEDANCE),
        })
    }

    /// How many scalar elements a value of the shape has.
    fn width(&self, s: Shape) -> Option<i128> {
        let own = |t: TypeId| {
            let sizes = self.sizes.get_or_init(|| sizes(&self.unit.types));
            sizes.get(t.index()).copied().flatten()
        };
        match &self.types.get(s.ty).kind {
            // One the stage adds is an array of a type of the design.
            TypeKind::Array { indexes, element } if indexes.len() == 1 => {
                length(&self.types.range(s)?).checked_mul(own(*element)?)
            }
            TypeKind::Array { .. } | TypeKind::Record { .. } => own(s.ty),
            _ => Some(1),
        }
    }

    fn width_of(&self, x: ExprId) -> Option<i128> {
        self.width(self.out.exprs[x.index()].ty.into())
    }

    /// The parts of a value of the shape `whole` that have its elements from
    /// `from` to before `to`, as few as there can be, each with its first element
    /// and the one after its last. One element of an array is that element and
    /// not an array, also where the array has no other: what gives the value need
    /// not have the array around it.
    fn ways(&self, whole: Shape, from: i128, to: i128) -> Option<Vec<(Vec<Selector>, i128, i128)>> {
        let mut out = Vec::new();
        let mut todo = vec![(whole, 0, Vec::new())];
        while let Some((shape, start, way)) = todo.pop() {
            let end = start + self.width(shape)?;
            if end <= from || to <= start || start == end {
                continue;
            }
            let below = |s: Selector| [way.as_slice(), &[s]].concat();
            if from <= start && end <= to {
                match self.only(shape) {
                    Some(s) => todo.push((self.types.part(shape, &s)?, start, below(s))),
                    None => out.push((way, start, end)),
                }
                continue;
            }
            let TypeKind::Array { element, .. } = &self.types.get(shape.ty).kind else {
                let TypeKind::Record { fields } = &self.types.get(shape.ty).kind else {
                    return None;
                };
                let mut start = start;
                let mut list = Vec::with_capacity(fields.len());
                for (i, f) in fields.iter().enumerate() {
                    let ty = Shape::from(f.ty);
                    list.push((ty, start, below(Selector::Field(i as u32))));
                    start += self.width(ty)?;
                }
                todo.extend(list.into_iter().rev());
                continue;
            };
            let range = self.types.range(shape)?;
            let one = Shape::from(*element);
            let width = self.width(one)?;
            let index = |i: i128| Some(Selector::Index(vec![at(&range, i)?]));
            // The elements that have some of them, and those that are whole.
            let first = (from.max(start) - start) / width;
            let last = (to.min(end) - start + width - 1) / width;
            let whole_from = (from.max(start) - start + width - 1) / width;
            let whole_to = (to.min(end) - start) / width;
            let mut list = Vec::new();
            if first < whole_from {
                list.push((one, start + first * width, below(index(first)?)));
            }
            match whole_to - whole_from {
                ..=0 => {}
                1 => list.push((one, start + whole_from * width, below(index(whole_from)?))),
                _ => {
                    let r = Range {
                        left: at(&range, whole_from)?,
                        direction: range.direction,
                        right: at(&range, whole_to - 1)?,
                    };
                    let slice = Shape {
                        ty: shape.ty,
                        range: Some(r),
                    };
                    let way = below(Selector::Slice(r));
                    list.push((slice, start + whole_from * width, way));
                }
            }
            if whole_to < last && whole_to >= whole_from {
                list.push((one, start + whole_to * width, below(index(whole_to)?)));
            }
            todo.extend(list.into_iter().rev());
        }
        Some(out)
    }

    /// The only part that has these elements, with its shape.
    fn way(&self, whole: Shape, from: i128, to: i128) -> Option<(Vec<Selector>, Shape)> {
        let mut list = self.ways(whole, from, to)?;
        let (Some((way, ..)), true) = (list.pop(), list.is_empty()) else {
            return None;
        };
        let part = way.iter().try_fold(whole, |s, by| self.types.part(s, by))?;
        Some((way, part))
    }

    /// The part that has all elements of a value of the shape, where that is one
    /// of its elements or fields.
    fn only(&self, s: Shape) -> Option<Selector> {
        match &self.types.get(s.ty).kind {
            TypeKind::Array { .. } => {
                let range = self.types.range(s)?;
                (length(&range) == 1).then(|| Selector::Index(vec![range.left]))
            }
            TypeKind::Record { fields } => {
                let has_some = |t: TypeId| self.width(t.into()) != Some(0);
                let mut list = (0u32..).zip(fields).filter(|(_, f)| has_some(f.ty));
                match (list.next(), list.next()) {
                    (Some((i, _)), None) => Some(Selector::Field(i)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The value that `x` is a static part of, and its first element in it.
    fn place(&self, x: ExprId) -> Option<(ExprId, i128)> {
        let ExprKind::Design(kind) = &self.out.exprs[x.index()].kind else {
            return None;
        };
        let element = |of: ExprId| match &self.types.get(self.out.exprs[of.index()].ty).kind {
            TypeKind::Array { element, .. } => self.width((*element).into()),
            _ => None,
        };
        Some(match kind {
            design::ExprKind::Index { prefix, indexes } => {
                let [i] = indexes.as_slice() else { return None };
                let Value::Integer(i) = self.constant(*i)? else {
                    return None;
                };
                let range = self.types.range(self.out.exprs[prefix.index()].ty.into())?;
                (*prefix, position(&range, *i)? * element(*prefix)?)
            }
            design::ExprKind::Slice {
                prefix,
                range: Bounds::Static(r),
            } => {
                let range = self.types.range(self.out.exprs[prefix.index()].ty.into())?;
                (*prefix, position(&range, r.left)? * element(*prefix)?)
            }
            design::ExprKind::Field { prefix, field } => {
                let ty = self.out.exprs[prefix.index()].ty;
                let TypeKind::Record { fields } = &self.types.get(ty).kind else {
                    return None;
                };
                let before = fields.get(..*field as usize)?.iter();
                let start = before
                    .map(|f| self.width(f.ty.into()))
                    .sum::<Option<i128>>()?;
                (*prefix, start)
            }
            _ => return None,
        })
    }

    /// The elements of a value of the subtype `ty` that a static `part` has: the
    /// first and how many.
    fn replaced(&self, ty: TypeId, part: &[Step]) -> Option<(i128, i128)> {
        let mut shape = Shape::from(ty);
        let mut start = 0;
        for s in part {
            let by = match s {
                Step::Index(list) => {
                    let at = list.iter().map(|i| match self.constant(*i)? {
                        Value::Integer(i) => Some(*i),
                        _ => None,
                    });
                    Selector::Index(at.collect::<Option<_>>()?)
                }
                Step::Slice(Bounds::Static(r)) => Selector::Slice(*r),
                Step::Slice(_) => return None,
                Step::Field(f) => Selector::Field(*f),
            };
            let next = self.types.part(shape, &by)?;
            start += match (&by, &self.types.get(shape.ty).kind) {
                (Selector::Field(f), TypeKind::Record { fields }) => {
                    let before = fields.get(..*f as usize)?.iter();
                    before
                        .map(|f| self.width(f.ty.into()))
                        .sum::<Option<i128>>()?
                }
                (Selector::Index(i), TypeKind::Array { element, .. }) => {
                    let [i] = i.as_slice() else { return None };
                    let range = self.types.range(shape)?;
                    position(&range, *i)? * self.width((*element).into())?
                }
                (Selector::Slice(r), TypeKind::Array { element, .. }) if length(r) > 0 => {
                    let range = self.types.range(shape)?;
                    position(&range, r.left)? * self.width((*element).into())?
                }
                _ => return None,
            };
            shape = next;
        }
        Some((start, self.width(shape)?))
    }

    /// How many elements the value of `x` has. A concatenation and a qualified
    /// expression have those of what is in them, also where the subtype does not
    /// tell; the result of a function has a number that only its value shows.
    fn width_in(&self, driver: &Driver<'_>, x: ExprId) -> Option<i128> {
        let mut todo = vec![x];
        let mut sum = 0;
        while let Some(x) = todo.pop() {
            let known = self.width_of(x).or(driver.widths.get(&x).copied());
            match (known, &self.out.exprs[x.index()].kind) {
                (Some(w), _) => sum += w,
                (None, ExprKind::Select { otherwise, .. }) => todo.push(*otherwise),
                (None, ExprKind::Design(kind)) => match kind {
                    design::ExprKind::Convert(y) | design::ExprKind::Qualify(y) => todo.push(*y),
                    design::ExprKind::Call(c) if is_concat(c) => {
                        todo.extend(c.arguments.iter().flatten());
                    }
                    _ => return None,
                },
                (None, _) => return None,
            }
        }
        Some(sum)
    }

    /// The operands of a concatenation of `width` elements (LRM 9.2.5), those of
    /// one in it that is mixed in place of it. The result of a function need not
    /// tell how many elements it has: one such operand has those that are left.
    fn operands(&self, driver: &Driver<'_>, c: &Call, width: Option<i128>) -> Option<Vec<Piece>> {
        let mut of: Vec<ExprId> = Vec::new();
        let mut todo: Vec<ExprId> = c.arguments.iter().rev().flatten().copied().collect();
        while let Some(y) = todo.pop() {
            match &self.out.exprs[y.index()].kind {
                ExprKind::Design(design::ExprKind::Call(c))
                    if is_concat(c) && driver.is_mixed(y) =>
                {
                    todo.extend(c.arguments.iter().rev().flatten());
                }
                _ => of.push(y),
            }
        }
        let widths: Vec<Option<i128>> = of.iter().map(|y| self.width_in(driver, *y)).collect();
        let known: i128 = widths.iter().flatten().sum();
        let is_one = widths.iter().filter(|w| w.is_none()).count() == 1;
        let left = width.filter(|_| is_one).map(|w| w - known);
        let mut start = 0;
        let mut list = Vec::with_capacity(of.len());
        for (y, own) in of.into_iter().zip(widths) {
            let own = own.or(left).filter(|w| *w >= 0)?;
            list.push(Piece::all(start, own, y));
            start += own;
        }
        list.retain(|p| p.width > 0);
        Some(list)
    }

    /// What the elements of `x` are those of; none if that is not known before
    /// the design runs.
    fn below(&self, driver: &Driver<'_>, x: ExprId) -> Option<Below> {
        let e = &self.out.exprs[x.index()];
        let kind = match &e.kind {
            ExprKind::Select { arms, otherwise } => {
                let list = arms.iter().map(|a| a.value).chain([*otherwise]);
                return Some(Below::Choice(list.collect()));
            }
            ExprKind::Update { base, part, value } => {
                let whole = self.width_in(driver, x)?;
                let (start, width) = self.replaced(e.ty, part)?;
                let rest = |from: i128, to: i128| Piece {
                    start: from,
                    width: to - from,
                    of: *base,
                    first: from,
                };
                let end = start + width;
                let new = Piece::all(start, width, *value);
                let mut list = vec![rest(0, start), new, rest(end, whole)];
                list.retain(|p| p.width > 0);
                return Some(Below::Parts(list));
            }
            ExprKind::Design(kind) => kind,
            _ => return None,
        };
        Some(match kind {
            design::ExprKind::Convert(y) | design::ExprKind::Qualify(y) => Below::Same(*y, 0),
            design::ExprKind::Call(c) if is_concat(c) => {
                Below::Parts(self.operands(driver, c, self.width_in(driver, x))?)
            }
            design::ExprKind::Aggregate(list) => Below::Parts(self.parts_of(e.ty, list)?),
            _ => {
                let (y, start) = self.place(x)?;
                Below::Same(y, start)
            }
        })
    }

    /// The same, looked at once.
    fn known_below(&self, driver: &mut Driver<'_>, x: ExprId) -> Option<Rc<Below>> {
        if let Some(known) = driver.below.get(&x) {
            return known.clone();
        }
        let below = self.below(driver, x);
        // The same number of elements in every choice and in what is converted.
        let width = self.width_in(driver, x);
        let mut tell = |y: ExprId, width: Option<i128>| {
            if let (Some(w), None) = (width, self.width_of(y)) {
                driver.widths.insert(y, w);
            }
        };
        match &below {
            Some(Below::Choice(list)) => list.iter().for_each(|y| tell(*y, width)),
            Some(Below::Same(y, 0)) => tell(*y, width),
            Some(Below::Parts(list)) => {
                let all = list.iter().filter(|p| p.first == 0);
                all.for_each(|p| tell(p.of, Some(p.width)));
            }
            Some(Below::Same(..)) | None => {}
        }
        let below = below.map(Rc::new);
        driver.below.insert(x, below.clone());
        below
    }

    /// The elements of an aggregate of the subtype `ty` from the left (LRM
    /// 9.3.3).
    fn parts_of(&self, ty: TypeId, list: &[Association]) -> Option<Vec<Piece>> {
        // The places of the elements one level below, and how many of them each
        // value has.
        let (starts, range, width) = match &self.types.get(ty).kind {
            TypeKind::Record { fields } => {
                let mut starts = vec![0];
                for f in fields {
                    starts.push(starts[starts.len() - 1] + self.width(f.ty.into())?);
                }
                (starts, None, 0)
            }
            TypeKind::Array { element, .. } => {
                let width = self.width((*element).into())?;
                (Vec::new(), Some(self.types.range(ty.into())?), width)
            }
            _ => return None,
        };
        let count = match &range {
            Some(r) => usize::try_from(length(r)).ok()?,
            None => starts.len() - 1,
        };
        if count as u64 > self.max_steps {
            return None;
        }
        let mut of: Vec<Option<ExprId>> = vec![None; count];
        let mut out = Vec::new();
        let mut next = 0i128;
        for a in list {
            // An association with an array of the type of the aggregate stands
            // for a slice.
            let own = self.out.exprs[a.value.index()].ty;
            let is_slice = range.is_some() && self.types.get(own).base == self.types.get(ty).base;
            let len = match is_slice {
                true => length(&self.types.range(own.into())?),
                false => 1,
            };
            let mut spans: Vec<(i128, i128)> = Vec::new();
            if a.choices.is_empty() {
                spans.push((next, len));
                next += len;
            }
            for c in &a.choices {
                match (c, &range) {
                    (Choice::Field(f), None) => spans.push((i128::from(*f), 1)),
                    (Choice::Value(Value::Integer(i)), Some(r)) if !is_slice => {
                        spans.push((position(r, *i)?, 1));
                    }
                    (Choice::Range(c), Some(_)) if length(c) == 0 => {}
                    (Choice::Range(c), Some(r)) => {
                        let ends = [position(r, c.left)?, position(r, c.right)?];
                        spans.push((ends[0].min(ends[1]), length(c)));
                    }
                    (Choice::Others, _) if !is_slice => {
                        let free = (0..count).filter(|i| of[*i].is_none());
                        spans.extend(free.map(|i| (i as i128, 1)));
                    }
                    _ => return None,
                }
            }
            for (start, n) in spans {
                if is_slice && n != len {
                    return None;
                }
                let place = usize::try_from(start).ok()?;
                for o in of.get_mut(place..place + usize::try_from(n).ok()?)? {
                    if o.replace(a.value).is_some() {
                        return None;
                    }
                }
                if is_slice {
                    out.push(Piece::all(start * width, n * width, a.value));
                    continue;
                }
                for i in place..place + n as usize {
                    let (start, end) = match &range {
                        Some(_) => (i as i128 * width, (i as i128 + 1) * width),
                        None => (starts[i], starts[i + 1]),
                    };
                    out.push(Piece::all(start, end - start, a.value));
                }
            }
        }
        if of.iter().any(Option::is_none) {
            return None;
        }
        out.retain(|p: &Piece| p.width > 0);
        out.sort_by_key(|p| p.start);
        Some(out)
    }

    /// Where the driver with the value `x`, which has `width` elements, is
    /// divided: at the first element of each part and after the last one.
    fn cuts(
        &self,
        run: &mut Run<'a>,
        driver: &mut Driver<'_>,
        x: ExprId,
        width: i128,
        faults: &mut Faults<'_>,
    ) -> Option<Vec<i128>> {
        let mut cuts = vec![0, width];
        let mut seen = FastSet::default();
        // Each with where its first element is and which elements are looked at.
        let mut todo = vec![(x, 0, 0, width)];
        while let Some(next) = todo.pop() {
            let (x, start, low, high) = next;
            if !driver.is_mixed(x) || !seen.insert(next) {
                continue;
            }
            let span = self.out.exprs[x.index()].span;
            if let Some(v) = self.constant(x) {
                let ty = self.out.exprs[x.index()].ty;
                let size = self.width(ty.into()).unwrap_or(0) / 64;
                if !self.step(run, 1 + size as usize, span, faults) {
                    return None;
                }
                let changes = driver.changes.entry(x);
                let changes = changes.or_insert_with(|| self.changes(v, ty));
                let own = changes.iter().map(|c| start + c.0);
                cuts.extend(own.filter(|c| low < *c && *c < high));
                continue;
            }
            let Some(below) = self.known_below(driver, x) else {
                later(faults, span, FORM);
                return None;
            };
            let count = match &*below {
                Below::Choice(list) => list.len(),
                Below::Same(..) => 1,
                Below::Parts(list) => list.len(),
            };
            if !self.step(run, count, span, faults) {
                return None;
            }
            match &*below {
                Below::Choice(list) => {
                    todo.extend(list.iter().map(|y| (*y, start, low, high)));
                }
                Below::Same(y, by) => todo.push((*y, start - by, low, high)),
                Below::Parts(list) => {
                    let is_seen = |p: &&Piece| start + p.start < high && start + p.end() > low;
                    let mut before: Option<ExprId> = None;
                    for p in list.iter().filter(is_seen) {
                        let at = start + p.start;
                        if let Some(b) = before {
                            let is_same = !driver.is_mixed(b)
                                && !driver.is_mixed(p.of)
                                && driver.off(b).some == driver.off(p.of).some;
                            if !is_same {
                                cuts.push(at);
                            }
                        }
                        before = Some(p.of);
                        let (low, high) = (low.max(at), high.min(start + p.end()));
                        todo.push((p.of, at - p.first, low, high));
                    }
                }
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        Some(cuts)
    }

    /// Whether the elements of a part of a constant are `'Z'`. None for an index
    /// that is not static, whose value is computed. `known` has the constants
    /// looked at.
    pub(super) fn off_in_part_of(
        &self,
        x: ExprId,
        known: &mut FastMap<ExprId, Vec<(i128, bool)>>,
    ) -> Option<super::Off> {
        let width = self.width_of(x).filter(|w| *w > 0)?;
        let (mut of, mut from) = (x, 0);
        let v = loop {
            if let Some(v) = self.constant(of) {
                break v;
            }
            let (next, by) = self.place(of)?;
            (of, from) = (next, from + by);
        };
        let ty = self.out.exprs[of.index()].ty;
        let changes = known.entry(of).or_insert_with(|| self.changes(v, ty));
        let first = changes.partition_point(|c| c.0 <= from).checked_sub(1)?;
        let is_mixed = changes.get(first + 1).is_some_and(|c| c.0 < from + width);
        Some(super::Off {
            some: is_mixed || changes[first].1,
            other: is_mixed || !changes[first].1,
        })
    }

    /// Where the elements of a constant change between `'Z'` and another value.
    fn changes(&self, v: &Value, ty: TypeId) -> Vec<(i128, bool)> {
        let mut out: Vec<(i128, bool)> = Vec::new();
        let mut at = 0;
        let mut add = |is_high: bool, count: i128| {
            if count > 0 && out.last().is_none_or(|l| l.1 != is_high) {
                out.push((at, is_high));
            }
            at += count;
        };
        let mut todo = vec![(v, ty)];
        while let Some((v, t)) = todo.pop() {
            match (v, &self.types.get(t).kind) {
                (Value::Integer(i), _) => add(self.is_logic_type(t) && *i == HIGH_IMPEDANCE, 1),
                (Value::Array(a), TypeKind::Array { element, .. }) => match &a.elements {
                    Elements::Values(list) => {
                        todo.extend(list.iter().rev().map(|v| (v, *element)));
                    }
                    Elements::Positions(list) if self.is_logic_type(*element) => {
                        (list.iter()).for_each(|i| add(i64::from(*i) == HIGH_IMPEDANCE, 1));
                    }
                    Elements::Positions(list) => add(false, list.len() as i128),
                    Elements::Integers(list) => add(false, list.len() as i128),
                    Elements::Reals(list) => add(false, list.len() as i128),
                },
                (Value::Record(list), TypeKind::Record { fields }) => {
                    todo.extend(list.iter().zip(fields).map(|(v, f)| (v, f.ty)).rev());
                }
                _ => add(false, 1),
            }
        }
        out
    }

    /// The value that some elements of an expression have, for a part in which
    /// they are `'Z'` together or not at all. An entry that stands for a driver
    /// that is off is there in place of `'Z'`.
    fn narrowed(
        &mut self,
        run: &mut Run<'a>,
        driver: &mut Driver<'_>,
        whole: Window,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let mut known: FastMap<Window, ExprId> = FastMap::default();
        let mut todo = vec![Task::Enter(whole)];
        while let Some(task) = todo.pop() {
            let window = match task {
                Task::Enter(w) => w,
                Task::Like(w, other) => {
                    let value = known[&other];
                    known.insert(w, value);
                    continue;
                }
                Task::Choose(w) => {
                    let value = self.choice_of(run, w, &known);
                    known.insert(w, value);
                    continue;
                }
                Task::Join(w, list) => {
                    let span = self.out.exprs[w.0.index()].span;
                    let list = list.into_iter().map(|(way, w)| (way, known[&w]));
                    let Some(value) = self.gather(run, w.3, list.collect(), span) else {
                        later(faults, span, FORM);
                        return None;
                    };
                    known.insert(w, value);
                    continue;
                }
            };
            if known.contains_key(&window) {
                continue;
            }
            let (x, from, to, ty) = window;
            let span = self.out.exprs[x.index()].span;
            if !self.step(run, 1, span, faults) {
                return None;
            }
            let off = driver.off(x);
            // Whether all these elements are 'Z', where that is known.
            let is_high = match driver.changes.get(&x) {
                _ if !(off.some && off.other) => Some(off.some),
                Some(changes) => {
                    let next = changes.partition_point(|c| c.0 <= from);
                    let is_one = changes.get(next).is_none_or(|c| to <= c.0);
                    next.checked_sub(1).filter(|_| is_one).map(|i| changes[i].1)
                }
                None => None,
            };
            match is_high {
                Some(true) => {
                    let value = self.entry(&mut run.entries, ty, ExprKind::Design(OFF), span);
                    known.insert(window, value);
                    continue;
                }
                Some(false) => {
                    let width = driver.widths.get(&x).copied();
                    let Some(value) = self.part_as(run, window, width, span, faults) else {
                        later(faults, span, FORM);
                        return None;
                    };
                    known.insert(window, value);
                    continue;
                }
                None => {}
            }
            let below = self.known_below(driver, x);
            let below = match below.as_deref() {
                Some(Below::Choice(list)) => {
                    todo.push(Task::Choose(window));
                    todo.extend(list.iter().map(|y| Task::Enter((*y, from, to, ty))));
                    continue;
                }
                Some(Below::Same(y, by)) => {
                    let other = (*y, from + by, to + by, ty);
                    todo.extend([Task::Like(window, other), Task::Enter(other)]);
                    continue;
                }
                Some(Below::Parts(list)) => {
                    let first = list.partition_point(|p| p.end() <= from);
                    &list[first..list.partition_point(|p| p.start < to)]
                }
                None => {
                    later(faults, span, FORM);
                    return None;
                }
            };
            if let [p] = below {
                let by = p.first - p.start;
                let other = (p.of, from + by, to + by, ty);
                todo.extend([Task::Like(window, other), Task::Enter(other)]);
                continue;
            }
            if !self.step(run, below.len(), span, faults) {
                return None;
            }
            // More than one part is 'Z' in none or in all.
            let is_high = below.iter().all(|p| driver.off(p.of).some);
            let is_mixed = |x: ExprId| driver.is_mixed(x) || driver.off(x).some != is_high;
            if below.is_empty() || below.iter().any(|p| is_mixed(p.of)) {
                later(faults, span, FORM);
                return None;
            }
            if is_high {
                let value = self.entry(&mut run.entries, ty, ExprKind::Design(OFF), span);
                known.insert(window, value);
                continue;
            }
            let mut list = Vec::with_capacity(below.len());
            for p in below {
                let (low, high) = (from.max(p.start), to.min(p.end()));
                let by = p.first - p.start;
                let Some((way, shape)) = self.way(ty.into(), low - from, high - from) else {
                    later(faults, span, FORM);
                    return None;
                };
                list.push((way, (p.of, low + by, high + by, self.types.of(shape))));
            }
            let enter: Vec<Task> = list.iter().map(|(_, w)| Task::Enter(*w)).collect();
            todo.push(Task::Join(window, list));
            todo.extend(enter);
        }
        known.get(&whole).copied()
    }

    /// The choice that an expression is, for some of its elements.
    fn choice_of(
        &mut self,
        run: &mut Run<'a>,
        (x, from, to, ty): Window,
        known: &FastMap<Window, ExprId>,
    ) -> ExprId {
        let e = &self.out.exprs[x.index()];
        let span = e.span;
        let ExprKind::Select { arms, otherwise } = &e.kind else {
            unreachable!("a choice");
        };
        let of = |y: ExprId| known[&(y, from, to, ty)];
        let arms = arms.iter().map(|a| Arm {
            condition: a.condition,
            value: of(a.value),
        });
        let (arms, last) = (arms.collect(), of(*otherwise));
        self.chosen(run, ty, arms, last, span)
    }

    /// Some elements of an expression that has no `'Z'` in them, and `width`
    /// elements if its subtype does not tell.
    fn part_as(
        &mut self,
        run: &mut Run<'a>,
        (mut x, from, to, ty): Window,
        width: Option<i128>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<ExprId> {
        let mut whole = Shape::from(self.out.exprs[x.index()].ty);
        if let (Some(w), None, TypeKind::Array { indexes, element }) =
            (width, self.width(whole), &self.types.get(whole.ty).kind)
            && indexes.len() == 1
        {
            if (from, to) == (0, w) && self.types.get(ty).base == self.types.get(whole.ty).base {
                return Some(self.fitted(&mut run.entries, x, ty, span));
            }
            // Its subtype does not tell how many elements it has.
            let count =
                i64::try_from(w / self.width((*element).into()).filter(|w| *w > 0)?).ok()?;
            whole.range = Some(Range {
                left: 1,
                direction: Direction::To,
                right: count,
            });
            let own = self.types.of(whole);
            x = self.fitted(&mut run.entries, x, own, span);
        }
        let (way, part) = self.way(whole, from, to)?;
        let own = self.types.of(part);
        let value = self.taken(&mut run.entries, x, &way, own, span);
        let value = self.or_fault(value, faults)?;
        // The conversion around a value of another type has been left out.
        Some(match self.types.get(own).base == self.types.get(ty).base {
            true => self.fitted(&mut run.entries, value, ty, span),
            false => {
                let kind = ExprKind::Design(design::ExprKind::Convert(value));
                self.entry(&mut run.entries, ty, kind, span)
            }
        })
    }

    /// The composite value of the subtype `ty` with these parts.
    fn gather(
        &mut self,
        run: &mut Run<'a>,
        ty: TypeId,
        pieces: Vec<(Vec<Selector>, ExprId)>,
        span: SpanId,
    ) -> Option<ExprId> {
        let exprs = &mut self.out.exprs;
        let entries = &mut run.entries;
        let value = parts::joined(&mut self.types, ty.into(), pieces, |types, of, parts| {
            let mut list: Vec<Association> = Vec::with_capacity(parts.len());
            for (s, value) in parts {
                // One value for several elements in a row stands once.
                if let (Selector::Index(i), Some(l)) = (&s, list.last_mut())
                    && l.value == value
                    && let ([i], [c], Some(whole)) =
                        (i.as_slice(), l.choices.as_mut_slice(), types.range(of))
                {
                    let left = match c {
                        Choice::Value(Value::Integer(i)) => *i,
                        Choice::Range(r) => r.left,
                        _ => *i,
                    };
                    *c = Choice::Range(Range {
                        left,
                        direction: whole.direction,
                        right: *i,
                    });
                    continue;
                }
                list.push(Association {
                    choices: vec![choice(&s)],
                    value,
                });
            }
            let kind = ExprKind::Design(design::ExprKind::Aggregate(list));
            super::insert(exprs, entries, types.of(of), kind, span)
        });
        value.ok()
    }
}
