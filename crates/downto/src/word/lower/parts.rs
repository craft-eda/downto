//! The parts of the objects a process assigns: each is assigned as a whole or
//! not at all, so that it has one value at each point of an execution.
use crate::base::FastMap;
use crate::design::{Range, Selector, SpanId, TypeKind};
use crate::word::model::Driven;
use crate::word::names::{Name, Shape, Types, at, length, position};
use std::cmp::Ordering;

/// A step into a composite object: the places of the elements it leads to,
/// counted from the left.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Level {
    start: i128,
    len: i128,
    /// Whether it leads to an element, and not to a slice with one.
    one: bool,
}

impl Level {
    fn end(self) -> i128 {
        self.start + self.len
    }

    fn is_within(self, other: Self) -> bool {
        let inside = other.start <= self.start && self.end() <= other.end();
        inside && (self.one || !other.one)
    }
}

/// A part of an object, or the whole of it.
#[derive(Clone)]
pub(super) struct Part {
    pub part: Vec<Selector>,
    /// A slice is the last one. An index has one for each dimension.
    levels: Vec<Level>,
}

impl Part {
    /// The static part of the name.
    pub fn of(n: &Name) -> Self {
        let mut order = n.order.iter().copied();
        let mut levels = Vec::with_capacity(n.order.len());
        for s in &n.part {
            let (count, len, one) = match s {
                Selector::Index(list) => (list.len(), 1, true),
                Selector::Field(_) => (1, 1, true),
                Selector::Slice(r) => (1, length(r), false),
            };
            let starts = order.by_ref().take(count);
            levels.extend(starts.map(|start| Level { start, len, one }));
        }
        Self {
            part: n.part.clone(),
            levels,
        }
    }

    pub fn whole() -> Self {
        Self {
            part: Vec::new(),
            levels: Vec::new(),
        }
    }

    pub fn is_whole(&self) -> bool {
        self.levels.is_empty()
    }

    /// The order of two parts of one object from the left; equal where they
    /// have an element in common.
    pub fn order(&self, other: &Self) -> Ordering {
        for (a, b) in self.levels.iter().zip(&other.levels) {
            if a.end() <= b.start {
                return Ordering::Less;
            }
            if b.end() <= a.start {
                return Ordering::Greater;
            }
        }
        Ordering::Equal
    }

    /// Whether `other` has all elements of this part.
    pub fn is_within(&self, other: &Self) -> bool {
        self.levels.len() >= other.levels.len()
            && (self.levels.iter().zip(&other.levels)).all(|(a, b)| a.is_within(*b))
    }

    /// The elements that the part has in common with one that overlaps it.
    pub fn common(&self, other: &Self) -> Self {
        if self.is_within(other) {
            return self.clone();
        }
        if other.is_within(self) {
            return other.clone();
        }
        // Two slices of one array.
        let mut out = self.clone();
        if let (Some(a), Some(b), Some(Selector::Slice(r))) =
            (self.levels.last(), other.levels.last(), self.part.last())
        {
            let start = a.start.max(b.start);
            let len = a.end().min(b.end()) - start;
            let bound = |i: i128| at(r, i - a.start).unwrap_or(r.left);
            out.pop();
            out.levels.push(Level {
                start,
                len,
                one: false,
            });
            out.part.push(Selector::Slice(Range {
                left: bound(start),
                direction: r.direction,
                right: bound(start + len - 1),
            }));
        }
        out
    }

    /// Leave the first `count` steps to an element, with their levels.
    pub fn leave(&mut self, count: usize) {
        let of = |s: &Selector| match s {
            Selector::Index(list) => list.len(),
            _ => 1,
        };
        let levels = self.part.iter().take(count).map(of).sum();
        self.part.truncate(count);
        self.levels.truncate(levels);
    }

    fn pop(&mut self) {
        self.part.pop();
        self.levels.pop();
    }

    /// The places that lead to the first element, and to the one after the
    /// last; none for a part without elements. They compare as the elements of
    /// one object do.
    pub fn ends(&self) -> Option<(Vec<i128>, Vec<i128>)> {
        let start: Vec<i128> = self.levels.iter().map(|l| l.start).collect();
        let mut end = start.clone();
        match (end.last_mut(), self.levels.last()) {
            (Some(e), Some(l)) => *e = l.end(),
            _ => end.push(i128::MAX),
        }
        (start < end).then_some((start, end))
    }

    /// How far from the left the elements begin that the last step leads to.
    pub fn start(&self) -> i128 {
        self.levels.last().map_or(0, |l| l.start)
    }

    /// The way from this part to one within it.
    pub fn way(&self, to: &Self) -> Vec<Selector> {
        let same = self.part.iter().zip(&to.part);
        let same = same.take_while(|(a, b)| a == b).count();
        to.part[same..].to_vec()
    }
}

/// A name that the statements of a process assign to.
#[derive(Clone)]
pub(super) struct Assigned {
    pub part: Part,
    /// Whether an index that is not static selects an element of the part.
    pub dynamic: bool,
    pub span: SpanId,
}

/// A part that is assigned as a whole.
pub(super) struct Atom {
    pub of: Driven,
    pub part: Part,
    pub shape: Shape,
    /// A name that assigns to it.
    pub span: SpanId,
    /// Whether a statement assigns to it or to a part of it.
    pub is_assigned: bool,
}

/// The atoms of a process, by object and from the left.
#[derive(Default)]
pub(super) struct Atoms {
    pub list: Vec<Atom>,
    objects: FastMap<Driven, (usize, usize)>,
}

impl Atoms {
    /// The atoms of the objects in `names`, whose subtypes are `of`, in order.
    pub fn new(types: &Types<'_>, names: Vec<(Driven, Shape, Vec<Assigned>)>) -> Self {
        let mut out = Self::default();
        for (of, shape, names) in names {
            let first = out.list.len();
            match names.first() {
                Some(n) if names.iter().all(|n| n.part.levels.is_empty()) => {
                    out.list.push(Atom {
                        of,
                        part: n.part.clone(),
                        shape,
                        span: n.span,
                        is_assigned: true,
                    });
                }
                _ => split(types, of, shape, &names, &mut out.list),
            }
            out.objects.insert(of, (first, out.list.len()));
        }
        out
    }

    /// The atoms that have an element of the part `p` of `of`, by position.
    pub fn over(&self, of: Driven, p: &Part) -> std::ops::Range<usize> {
        let Some(&(first, end)) = self.objects.get(&of) else {
            return 0..0;
        };
        let list = &self.list[first..end];
        let from = list.partition_point(|a| a.part.order(p) == Ordering::Less);
        let to = list.partition_point(|a| a.part.order(p) != Ordering::Greater);
        first + from..first + to
    }

    /// Take the parts of the objects in `real` that none of its names goes into
    /// as not assigned.
    pub fn leave(&mut self, real: &[(Driven, Part)]) {
        for (of, _) in real {
            let (first, end) = self.objects[of];
            self.list[first..end]
                .iter_mut()
                .for_each(|a| a.is_assigned = false);
        }
        for (of, part) in real {
            let over = self.over(*of, part);
            self.list[over]
                .iter_mut()
                .for_each(|a| a.is_assigned = true);
        }
    }

    pub fn has(&self, of: Driven) -> bool {
        self.objects.contains_key(&of)
    }
}

/// A part of an object that names assign to.
struct Node {
    part: Part,
    shape: Shape,
    /// The names that go into the part.
    names: Vec<usize>,
    /// Whether a name above it assigns to all of it, and the first one.
    whole: Option<SpanId>,
}

/// Divide the object `of` into the parts that `names` tell apart.
fn split(types: &Types<'_>, of: Driven, shape: Shape, names: &[Assigned], out: &mut Vec<Atom>) {
    let mut todo = vec![Node {
        part: Part {
            part: Vec::new(),
            levels: Vec::new(),
        },
        shape,
        names: (0..names.len()).collect(),
        whole: None,
    }];
    while let Some(mut node) = todo.pop() {
        let depth = node.part.levels.len();
        let mut dynamic = false;
        node.names.retain(|n| {
            let n = &names[*n];
            let ends = n.part.levels.len() == depth;
            if ends {
                dynamic |= n.dynamic;
                node.whole = node.whole.or(Some(n.span));
            }
            !ends
        });
        let below = match dynamic || node.names.is_empty() {
            true => None,
            false => children(types, &node, names),
        };
        match below {
            Some(list) => todo.extend(list.into_iter().rev()),
            None => {
                let first = node.names.first().map(|n| names[*n].span);
                if let Some(span) = node.whole.or(first) {
                    out.push(Atom {
                        of,
                        part: node.part,
                        shape: node.shape,
                        span,
                        is_assigned: true,
                    });
                }
            }
        }
    }
}

/// The parts of the part `node` that its names tell apart, from the left. None
/// where it stays whole.
fn children(types: &Types<'_>, node: &Node, names: &[Assigned]) -> Option<Vec<Node>> {
    let depth = node.part.levels.len();
    let level = |n: usize| names[n].part.levels[depth];
    let child = |s: Selector, levels: &[Level], of: Vec<usize>, whole: Option<SpanId>| {
        let shape = types.part(node.shape, &s)?;
        let mut part = node.part.clone();
        part.part.push(s);
        part.levels.extend_from_slice(levels);
        Some(Node {
            part,
            shape,
            names: of,
            whole,
        })
    };
    let one = |start: i128| Level {
        start,
        len: 1,
        one: true,
    };
    let mut order = node.names.clone();
    let indexes = match &types.get(node.shape.ty).kind {
        TypeKind::Record { fields } => {
            order.sort_by_key(|n| level(*n).start);
            let mut order = order.into_iter().peekable();
            let mut out = Vec::new();
            for f in 0..fields.len() as u32 {
                let place = one(i128::from(f));
                let mut of = Vec::new();
                while let Some(n) = order.next_if(|n| level(*n) == place) {
                    of.push(n);
                }
                if node.whole.is_some() || !of.is_empty() {
                    out.push(child(Selector::Field(f), &[place], of, node.whole)?);
                }
            }
            return Some(out);
        }
        TypeKind::Array { indexes, .. } => indexes.len(),
        _ => return None,
    };
    if indexes != 1 {
        // The elements around some of them have no name of their own.
        if node.whole.is_some() {
            return None;
        }
        let place = |n: usize| &names[n].part.levels[depth..depth + indexes];
        let starts = |n: usize| place(n).iter().map(|l| l.start);
        order.sort_by(|a, b| starts(*a).cmp(starts(*b)));
        let mut out: Vec<Node> = Vec::new();
        for n in order {
            match out.last_mut() {
                Some(last) if last.part.levels[depth..] == *place(n) => last.names.push(n),
                _ => {
                    let s = names[n].part.part[node.part.part.len()].clone();
                    out.push(child(s, place(n), vec![n], None)?);
                }
            }
        }
        return Some(out);
    }
    let range = types.range(node.shape)?;
    let all = length(&range);
    order.sort_by_key(|n| level(*n).start);
    // Slices in which an index that is not static selects stay whole.
    let mut joined: Vec<(i128, i128)> = Vec::new();
    let mut cuts = Vec::new();
    if node.whole.is_some() {
        cuts.extend([0, all]);
    }
    for &n in &order {
        let l = level(n);
        cuts.extend([l.start, l.end()]);
        if names[n].dynamic && !l.one {
            match joined.last_mut() {
                Some(j) if l.start < j.1 => j.1 = j.1.max(l.end()),
                _ => joined.push((l.start, l.end())),
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut j = 0;
    cuts.retain(|c| {
        while joined.get(j).is_some_and(|j| j.1 <= *c) {
            j += 1;
        }
        joined.get(j).is_none_or(|j| *c <= j.0)
    });
    let mut out = Vec::with_capacity(cuts.len());
    let mut next = 0;
    let mut j = 0;
    // The slice that reaches furthest of those that begin before the interval.
    let mut slice: Option<(i128, SpanId)> = None;
    for w in cuts.windows(2) {
        let (start, end) = (w[0], w[1]);
        let mut of = Vec::new();
        while let Some(&n) = order.get(next).filter(|n| level(**n).start < end) {
            next += 1;
            let l = level(n);
            if l.one {
                of.push(n);
            } else if slice.is_none_or(|s| s.0 < l.end()) {
                slice = Some((l.end(), names[n].span));
            }
        }
        while joined.get(j).is_some_and(|j| j.1 <= start) {
            j += 1;
        }
        let is_joined = joined.get(j).is_some_and(|j| j.0 <= start);
        let by_slice = slice.filter(|s| s.0 > start).map(|s| s.1);
        let whole = node.whole.or(by_slice);
        let level = Level {
            start,
            len: end - start,
            one: false,
        };
        let slice = || {
            Some(Selector::Slice(Range {
                left: at(&range, start)?,
                direction: range.direction,
                right: at(&range, end - 1)?,
            }))
        };
        if !is_joined && !of.is_empty() {
            let s = Selector::Index(vec![at(&range, start)?]);
            out.push(child(s, &[one(start)], of, whole)?);
        } else if whole.is_some() {
            if node.whole.is_some() && level.len == all {
                return None;
            }
            out.push(child(slice()?, &[level], Vec::new(), whole)?);
        }
    }
    Some(out)
}

/// Why a value cannot be put together from parts of it.
pub(super) enum Missing {
    /// An element of the value is in none.
    Element,
    /// An array of several dimensions is in parts.
    Dimensions,
}

/// Put a value of the shape `whole` together from `pieces`, parts of it from
/// the left without a common element. `join` makes a composite from its
/// elements and slices.
pub(super) fn joined<T>(
    types: &mut Types<'_>,
    whole: Shape,
    mut pieces: Vec<(Vec<Selector>, T)>,
    mut join: impl FnMut(&mut Types<'_>, Shape, Vec<(Selector, T)>) -> T,
) -> Result<T, Missing> {
    // The innermost composites first.
    let depth = pieces.iter().map(|p| p.0.len()).max().unwrap_or(0);
    for depth in (1..=depth).rev() {
        let mut out: Vec<(Vec<Selector>, T)> = Vec::with_capacity(pieces.len());
        let mut list = pieces.into_iter().peekable();
        while let Some((mut part, x)) = list.next() {
            if part.len() < depth {
                out.push((part, x));
                continue;
            }
            let mut parts = Vec::new();
            parts.extend(part.pop().map(|s| (s, x)));
            while let Some((mut other, x)) =
                list.next_if(|p| p.0.len() == depth && p.0[..depth - 1] == part[..])
            {
                parts.extend(other.pop().map(|s| (s, x)));
            }
            let shape = part.iter().try_fold(whole, |s, by| types.part(s, by));
            let shape = shape.ok_or(Missing::Element)?;
            are_all(types, shape, &parts)?;
            let x = join(types, shape, parts);
            out.push((part, x));
        }
        pieces = out;
    }
    match pieces.pop() {
        Some((_, x)) if pieces.is_empty() => Ok(x),
        _ => Err(Missing::Element),
    }
}

/// Whether `parts`, from the left, are all elements of a composite.
fn are_all<T>(types: &Types<'_>, of: Shape, parts: &[(Selector, T)]) -> Result<(), Missing> {
    let count = match &types.get(of.ty).kind {
        TypeKind::Record { fields } => fields.len() as i128,
        _ => length(&types.range(of).ok_or(Missing::Dimensions)?),
    };
    let range = types.range(of);
    let mut next = 0;
    for (s, _) in parts {
        let (start, len) = match (s, &range) {
            (Selector::Field(f), None) => (Some(i128::from(*f)), 1),
            (Selector::Index(i), Some(r)) => (i.first().and_then(|i| position(r, *i)), 1),
            (Selector::Slice(s), Some(r)) => (position(r, s.left), length(s)),
            _ => (None, 0),
        };
        if start != Some(next) {
            return Err(Missing::Element);
        }
        next += len;
    }
    match next == count {
        true => Ok(()),
        false => Err(Missing::Element),
    }
}
