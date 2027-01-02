//! Names of signals and other objects, and the parts of composite objects
//! and values that they denote.
use super::model::Driven;
use crate::base::FastMap;
use crate::design::{
    Bounds, Direction, Expr, ExprId, ExprKind, Index, IndexRange, Known, ObjectId, Range, Selector,
    Type, TypeId, TypeKind, Unit, UnknownId, Value,
};
use std::fmt::Write as _;

/// The number of values in a range.
pub(super) fn length(r: &Range) -> i128 {
    let (left, right) = (i128::from(r.left), i128::from(r.right));
    let steps = match r.direction {
        Direction::To => right - left,
        Direction::Downto => left - right,
    };
    (steps + 1).max(0)
}

/// How far from the left bound of `r` the value `i` is, if it is in it.
pub(super) fn position(r: &Range, i: i64) -> Option<i128> {
    let steps = match r.direction {
        Direction::To => i128::from(i) - i128::from(r.left),
        Direction::Downto => i128::from(r.left) - i128::from(i),
    };
    (0..length(r)).contains(&steps).then_some(steps)
}

/// The value `steps` from the left bound of `r`.
pub(super) fn at(r: &Range, steps: i128) -> Option<i64> {
    let i = match r.direction {
        Direction::To => i128::from(r.left) + steps,
        Direction::Downto => i128::from(r.left) - steps,
    };
    i64::try_from(i).ok()
}

/// A subtype, for an array with the index range of a slice of it.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub ty: TypeId,
    pub range: Option<Range>,
}

impl From<TypeId> for Shape {
    fn from(ty: TypeId) -> Self {
        Self { ty, range: None }
    }
}

/// The subtypes of a unit with those the stage adds.
pub(super) struct Types<'a> {
    design: &'a [Type],
    /// How many of `design` are looked for.
    own: usize,
    pub added: Vec<Type>,
    /// Every entry by its content, once one is looked for.
    known: Option<FastMap<Type, TypeId>>,
}

impl<'a> Types<'a> {
    /// Those of `design`, of which the first `own` are those of the source. The
    /// others are not looked for before [`Types::show`].
    pub fn new(design: &'a [Type], own: usize) -> Self {
        Self {
            design,
            own,
            added: Vec::new(),
            known: None,
        }
    }

    pub fn get(&self, id: TypeId) -> &Type {
        match id.index().checked_sub(self.design.len()) {
            None => &self.design[id.index()],
            Some(i) => &self.added[i],
        }
    }

    fn intern(&mut self, t: Type) -> TypeId {
        let (design, own) = (self.design, self.own);
        let known = self.known.get_or_insert_with(|| {
            let ids = (0..).map(TypeId);
            design[..own].iter().cloned().zip(ids).collect()
        });
        let next = TypeId((design.len() + self.added.len()) as u32);
        *known.entry(t).or_insert_with_key(|t| {
            self.added.push(t.clone());
            next
        })
    }

    /// The subtype of a part of an object or value: a slice has its own index
    /// range in place of that of the array.
    pub fn of(&mut self, s: Shape) -> TypeId {
        let Some(range) = s.range else {
            return s.ty;
        };
        let t = self.get(s.ty);
        let TypeKind::Array { indexes, element } = &t.kind else {
            return s.ty;
        };
        let [index] = indexes.as_slice() else {
            return s.ty;
        };
        if index.range == IndexRange::Static(range) {
            return s.ty;
        }
        let t = Type {
            base: t.base,
            mark: None,
            kind: TypeKind::Array {
                indexes: vec![Index {
                    ty: index.ty,
                    range: IndexRange::Static(range),
                }],
                element: *element,
            },
        };
        self.intern(t)
    }

    /// Look for every subtype of the design from now on.
    pub fn show(&mut self) {
        let from = std::mem::replace(&mut self.own, self.design.len());
        if let Some(known) = &mut self.known {
            let ids = (from as u32..).map(TypeId);
            known.extend(self.design[from..].iter().cloned().zip(ids));
        }
    }

    /// How many subtypes the design has.
    pub fn design_len(&self) -> usize {
        self.design.len()
    }

    /// Of the subtypes added from the one with the number `from` on, leave
    /// those that are `used`. Gives the new place of each.
    pub fn keep(&mut self, from: usize, used: &[bool]) -> Vec<TypeId> {
        if self.added.len() == from {
            return Vec::new();
        }
        let mut place = Vec::with_capacity(used.len());
        let mut used = used.iter();
        for t in self.added.split_off(from) {
            let id = TypeId((self.design.len() + self.added.len()) as u32);
            place.push(id);
            let known = self.known.get_or_insert_with(FastMap::default);
            if used.next() == Some(&true) {
                known.insert(t.clone(), id);
                self.added.push(t);
            } else {
                known.remove(&t);
            }
        }
        place
    }

    /// The static index range of an array with one dimension.
    pub fn range(&self, s: Shape) -> Option<Range> {
        match &self.get(s.ty).kind {
            TypeKind::Array { indexes, .. } => match indexes.as_slice() {
                [i] => s.range.or(fixed(i)),
                _ => None,
            },
            _ => None,
        }
    }

    /// The part of an array or record that the selector `by` leads to.
    pub fn part(&self, s: Shape, by: &Selector) -> Option<Shape> {
        match (by, &self.get(s.ty).kind) {
            (Selector::Index(_), TypeKind::Array { element, .. }) => Some((*element).into()),
            (Selector::Slice(r), TypeKind::Array { .. }) => Some(Shape {
                ty: s.ty,
                range: Some(*r),
            }),
            (Selector::Field(f), TypeKind::Record { fields }) => {
                fields.get(*f as usize).map(|f| f.ty.into())
            }
            _ => None,
        }
    }

    /// The place of the index values `list`, one for each dimension, of an
    /// array seen as `view` in the array itself, `own`: its index values
    /// there and its steps from the left.
    fn element(&self, own: Shape, view: Shape, list: &[i64]) -> Result<(Vec<i64>, Vec<i128>), End> {
        let (TypeKind::Array { indexes: a, .. }, TypeKind::Array { indexes: b, .. }) =
            (&self.get(own.ty).kind, &self.get(view.ty).kind)
        else {
            return Err(End::Unclear);
        };
        let (mut values, mut order) = (Vec::new(), Vec::new());
        for ((i, a), b) in list.iter().zip(a).zip(b) {
            let (Some(a), Some(b)) = (own.range.or(fixed(a)), view.range.or(fixed(b))) else {
                return Err(End::Unclear);
            };
            let steps = position(&b, *i).ok_or(End::Outside)?;
            values.push(at(&a, steps).ok_or(End::Outside)?);
            order.push(steps);
        }
        Ok((values, order))
    }

    /// Where the subtype `b` of a value has another index range than the
    /// subtype `a` of the same type, which has a static one there.
    pub fn difference(&self, a: TypeId, b: TypeId) -> Difference {
        let mut found = Difference::None;
        let mut next = Some((a, b, true));
        let mut todo = Vec::new();
        let mut seen = crate::base::FastSet::default();
        while let Some((a, b, outer)) = next.take().or_else(|| todo.pop()) {
            if a == b {
                continue;
            }
            match (&self.get(a).kind, &self.get(b).kind) {
                (
                    TypeKind::Array {
                        indexes: i,
                        element: x,
                    },
                    TypeKind::Array {
                        indexes: j,
                        element: y,
                    },
                ) => {
                    let other = |(i, j): (&Index, &Index)| {
                        matches!(i.range, IndexRange::Static(_)) && i.range != j.range
                    };
                    if i.iter().zip(j).any(other) {
                        if !outer {
                            return Difference::Inner;
                        }
                        found = Difference::Outer;
                    }
                    next = Some((*x, *y, false));
                }
                (TypeKind::Record { fields: x }, TypeKind::Record { fields: y })
                    if seen.insert((a, b)) =>
                {
                    todo.extend(x.iter().zip(y).map(|(x, y)| (x.ty, y.ty, false)));
                }
                _ => {}
            }
        }
        found
    }
}

/// The index range of a dimension, where it is static.
fn fixed(i: &Index) -> Option<Range> {
    match i.range {
        IndexRange::Static(r) => Some(r),
        _ => None,
    }
}

/// How two subtypes of one array or record type differ in their index ranges.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Difference {
    None,
    /// In those of the array itself alone.
    Outer,
    /// In those of its elements.
    Inner,
}

/// Why the static part of a name ends before the name does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    /// At an index or range that has a value only when the design runs.
    Dynamic,
    /// At an index that is outside the index range.
    Outside,
    /// At a null slice of an alias with index values of its own, or at an
    /// index range that is not static.
    Unclear,
    Unknown(UnknownId),
}

/// The name of an object or of a part of it.
#[derive(Clone)]
pub(super) struct Name {
    pub of: Driven,
    /// The longest static prefix (LRM 8.1) as a part of the object, one
    /// selector for each level of it.
    pub part: Vec<Selector>,
    /// The position of the part among those of the object, from the left.
    pub order: Vec<i128>,
    /// None where the static part is the whole name.
    pub end: Option<End>,
    /// The index and range expressions that are not static.
    pub dynamic: Vec<ExprId>,
    /// The static part.
    pub shape: Option<Shape>,
    /// The shape in which the name sees that part: another one than its own
    /// behind an alias with index values of its own.
    pub view: Shape,
    /// The names from the one at which the static part ends to the whole one.
    pub rest: Vec<ExprId>,
}

impl Name {
    /// Whether the static part is a slice without elements.
    pub fn is_null(&self) -> bool {
        matches!(self.part.last(), Some(Selector::Slice(r)) if length(r) == 0)
    }
}

/// Expressions in which names are looked at.
pub(super) trait Exprs {
    /// The form of an expression; none for one that the design has not.
    fn kind(&self, e: ExprId) -> Option<&ExprKind>;

    fn ty(&self, e: ExprId) -> Known<TypeId>;

    /// The value of a static index.
    fn index(&self, e: ExprId) -> Option<i64> {
        match self.kind(e) {
            Some(ExprKind::Value(Value::Integer(i))) => Some(*i),
            _ => None,
        }
    }

    /// The range that a dynamic one has where its bounds are known.
    fn range(&self, _: &crate::design::DynamicRange) -> Option<Range> {
        None
    }

    /// The signal that a parameter of a call is associated with, seen as the
    /// parameter.
    fn actual(&self, _: ObjectId) -> Option<&Name> {
        None
    }
}

impl Exprs for [Expr] {
    fn kind(&self, e: ExprId) -> Option<&ExprKind> {
        Some(&self[e.index()].kind)
    }

    fn ty(&self, e: ExprId) -> Known<TypeId> {
        self[e.index()].ty
    }
}

impl Exprs for [super::Expr] {
    fn kind(&self, e: ExprId) -> Option<&ExprKind> {
        match &self[e.index()].kind {
            super::ExprKind::Design(k) => Some(k),
            _ => None,
        }
    }

    fn ty(&self, e: ExprId) -> Known<TypeId> {
        Known::Known(self[e.index()].ty)
    }
}

/// The object that the name `e` of the design is of, and the part of it. None
/// for an expression that is no name of an object, or a conversion of one.
///
/// A conversion within or around a name is the view an alias gives (LRM
/// 6.6.2). Its elements are those of the object from left to right.
pub(super) fn name(unit: &Unit, types: &Types<'_>, e: ExprId) -> Option<Name> {
    name_in(unit, types, &*unit.exprs, e)
}

/// The same for an expression of `exprs`.
pub(super) fn name_in(
    unit: &Unit,
    types: &Types<'_>,
    exprs: &(impl Exprs + ?Sized),
    e: ExprId,
) -> Option<Name> {
    let mut chain = Vec::new();
    let mut at_ = e;
    let of = loop {
        let prefix = match exprs.kind(at_)? {
            ExprKind::Object(o) => break Driven::Object(*o),
            ExprKind::Global(g) => break Driven::Global(*g),
            ExprKind::Index { prefix, .. }
            | ExprKind::Slice { prefix, .. }
            | ExprKind::Field { prefix, .. }
            | ExprKind::Convert(prefix) => *prefix,
            _ => return None,
        };
        chain.push(at_);
        at_ = prefix;
    };
    let mut n = Name {
        of,
        part: Vec::new(),
        order: Vec::new(),
        end: None,
        dynamic: Vec::new(),
        shape: None,
        view: TypeId(0).into(),
        rest: Vec::new(),
    };
    let own = match of {
        Driven::Object(o) => unit.objects[o.index()].ty,
        Driven::Global(g) => unit.globals[g.index()].ty,
        Driven::State(_) => return None,
    };
    // The subtype of the part, and that which the name gives it.
    let mut own = match own {
        Known::Known(t) => t.into(),
        Known::Unknown(u) => {
            n.end = Some(End::Unknown(u));
            TypeId(0).into()
        }
    };
    let mut view = own;
    if let Driven::Object(o) = of
        && let Some(a) = exprs.actual(o)
        && let Some(shape) = a.shape
    {
        n = a.clone();
        (own, view) = (shape, a.view);
    }
    for &link in chain.iter().rev() {
        let ended = n.end.is_some();
        if ended {
            n.rest.push(link);
        }
        let step = match exprs.kind(link)? {
            ExprKind::Convert(_) => {
                match exprs.ty(link) {
                    _ if ended => {}
                    Known::Known(t) => view = t.into(),
                    Known::Unknown(u) => {
                        n.end = Some(End::Unknown(u));
                        n.rest.push(link);
                    }
                }
                continue;
            }
            ExprKind::Index { indexes, .. } => {
                let list: Option<Vec<i64>> = indexes.iter().map(|i| exprs.index(*i)).collect();
                if list.is_none() {
                    n.dynamic.extend(indexes);
                }
                list.map(Selector::Index)
            }
            ExprKind::Slice { range, .. } => match range {
                Bounds::Static(r) => Some(Selector::Slice(*r)),
                Bounds::Dynamic(r) => match exprs.range(r) {
                    Some(r) => Some(Selector::Slice(r)),
                    None => {
                        super::expr::range_operands(r, &mut n.dynamic);
                        None
                    }
                },
            },
            ExprKind::Field { field, .. } => Some(Selector::Field(*field)),
            _ => return None,
        };
        if ended {
            continue;
        }
        let entered = step.ok_or(End::Dynamic);
        match entered.and_then(|s| enter(types, &mut n, own, view, s)) {
            Ok((o, v)) => (own, view) = (o, v),
            Err(end) => {
                n.end = Some(end);
                n.rest.push(link);
            }
        }
    }
    n.view = view;
    n.shape = (!matches!(n.end, Some(End::Unknown(_)))).then_some(own);
    Some(n)
}

/// Go on with `n` to the part `step` of what it denotes, which has the
/// shape `own` and is seen with the shape `view`. Gives the two shapes of the
/// part.
fn enter(
    types: &Types<'_>,
    n: &mut Name,
    own: Shape,
    view: Shape,
    step: Selector,
) -> Result<(Shape, Shape), End> {
    // A slice keeps the index values of the view there.
    let view_of = types.part(view, &step);
    let (step, order) = match step {
        Selector::Field(f) => (Selector::Field(f), vec![i128::from(f)]),
        Selector::Index(list) => {
            let (values, order) = types.element(own, view, &list)?;
            (Selector::Index(values), order)
        }
        Selector::Slice(r) => {
            let (Some(o), Some(v)) = (types.range(own), types.range(view)) else {
                return Err(End::Unclear);
            };
            if length(&r) == 0 {
                // A null slice needs the direction of its prefix too (LRM 8.5).
                if o != v || r.direction != v.direction {
                    return Err(End::Unclear);
                }
                (Selector::Slice(r), vec![0])
            } else {
                let (Some(left), Some(right)) = (position(&v, r.left), position(&v, r.right))
                else {
                    return Err(End::Outside);
                };
                if left > right {
                    return Err(End::Unclear);
                }
                let bound = |steps| at(&o, steps).ok_or(End::Outside);
                let range = Range {
                    left: bound(left)?,
                    direction: o.direction,
                    right: bound(right)?,
                };
                (Selector::Slice(range), vec![left])
            }
        }
    };
    let view = view_of.ok_or(End::Unclear)?;
    let own = types.part(own, &step).ok_or(End::Unclear)?;
    // A part of a slice is a part of the array.
    if let (Selector::Index(_) | Selector::Slice(_), Some(Selector::Slice(_))) =
        (&step, n.part.last())
    {
        n.part.pop();
        let before = n.order.pop().unwrap_or(0);
        n.order.extend(order.iter().map(|o| before + o));
    } else {
        n.order.extend(order);
    }
    n.part.push(step);
    Ok((own, view))
}

/// Whether two parts of one object have an element in common.
pub(super) fn overlap(a: &[Selector], b: &[Selector]) -> bool {
    a.iter().zip(b).all(|(a, b)| match (a, b) {
        (Selector::Field(a), Selector::Field(b)) => a == b,
        (Selector::Index(a), Selector::Index(b)) => a == b,
        (Selector::Index(i), Selector::Slice(r)) | (Selector::Slice(r), Selector::Index(i)) => {
            matches!(i.as_slice(), [i] if position(r, *i).is_some())
        }
        (Selector::Slice(a), Selector::Slice(b)) => {
            length(a) > 0
                && length(b) > 0
                && (position(a, b.left).is_some() || position(b, a.left).is_some())
        }
        _ => true,
    })
}

/// A name in the words of the source.
pub(crate) fn shown(unit: &Unit, of: Driven, part: &[Selector]) -> String {
    let text = match of {
        Driven::Object(o) => unit.objects[o.index()].name.to_string(),
        Driven::Global(g) => match &unit.globals[g.index()].origin {
            crate::design::GlobalOrigin::Package(d) => unit.expanded_name(*d),
            crate::design::GlobalOrigin::External(Known::Known(p)) => p.to_string(),
            crate::design::GlobalOrigin::External(Known::Unknown(_)) => "an external name".into(),
        },
        Driven::State(s) => format!("state {}", s.0),
    };
    let ty = match of {
        Driven::Object(o) => unit.objects[o.index()].ty.known().copied(),
        Driven::Global(g) => unit.globals[g.index()].ty.known().copied(),
        Driven::State(_) => None,
    };
    with_part(unit, text, ty, part)
}

/// The name `text` of an object of the subtype `ty`, with the part `part` of
/// it.
pub(super) fn with_part(
    unit: &Unit,
    mut text: String,
    mut ty: Option<TypeId>,
    part: &[Selector],
) -> String {
    for s in part {
        let kind = ty.map(|t| &unit.types[t.index()].kind);
        ty = match (s, kind) {
            (Selector::Index(_), Some(TypeKind::Array { element, .. })) => Some(*element),
            (Selector::Field(f), Some(TypeKind::Record { fields })) => {
                fields.get(*f as usize).map(|f| f.ty)
            }
            // A slice stands last, or before nothing that needs its subtype.
            _ => None,
        };
        let _ = match s {
            Selector::Index(list) => {
                let list: Vec<String> = list.iter().map(i64::to_string).collect();
                write!(text, "({})", list.join(", "))
            }
            Selector::Slice(r) => {
                let word = match r.direction {
                    Direction::To => "to",
                    Direction::Downto => "downto",
                };
                write!(text, "({} {word} {})", r.left, r.right)
            }
            Selector::Field(f) => match kind {
                Some(TypeKind::Record { fields }) if fields.len() > *f as usize => {
                    write!(text, ".{}", fields[*f as usize].name)
                }
                _ => write!(text, ".{f}"),
            },
        };
    }
    text
}
