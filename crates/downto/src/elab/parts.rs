//! A formal associated by its parts or through a conversion in its formal
//! part (LRM 6.5.7.1).
//!
//! The associations of one formal are its [`Piece`]s: the element, slice or
//! record element each names, whether its formal part converts it, and its
//! actual. Every scalar subelement of the formal must be associated exactly
//! once, which [`Covering`] checks level by level: the indexes and slices of
//! an array, then the elements of a record, each within its element. On the
//! way it gives the index ranges the formal leaves open: those of an array
//! with several associations or with slices from the index values given, in
//! the direction of the index subtype, and any other from the one actual
//! (5.3.2.2 e 2, e 3). Each index value and slice must lie in its prefix
//! (8.4, 8.5).
//!
//! A slice of a slice, or an element of one, is the same part of the object
//! as the last of them alone, so each piece is placed with one step for each
//! level of the type.
use super::header::{designated, open};
use super::show::Show;
use crate::base::Name;
use crate::eval::subtype::{ArraySub, Pairs, RecordSub};
use crate::eval::value::{ArrayData, ArrayVal, Bounds, Dir};
use crate::eval::{Ev, Stop, Sub, Value, Why, fill};
use crate::hir::{Actual, Assoc, Expr, ExprId};
use crate::infer::Via;
use crate::ir::FastMap;
use crate::resolve::{DeclKey, Res};
use std::collections::BTreeMap;
use std::sync::Arc;

/// How many steps a formal designator can have: more than a type nests.
const STEPS: usize = 256;

/// Why the parts of a formal are not known.
#[derive(Debug, Clone)]
pub(crate) struct Fault {
    /// The formal part or actual that is the reason.
    pub at: ExprId,
    pub stop: Stop,
    /// What to report there; none where another stage or the evaluator
    /// reports it, or where it is no error.
    pub message: Option<String>,
}

type C<T> = Result<T, Fault>;

fn unknown<T>(at: ExprId, stop: Stop) -> C<T> {
    Err(Fault {
        at,
        stop,
        message: None,
    })
}

fn error<T>(at: ExprId, message: String) -> C<T> {
    Err(Fault {
        at,
        stop: Stop::Failed,
        message: Some(message),
    })
}

/// One step of a formal designator as it is written, with the name it ends.
#[derive(Debug, Clone)]
enum Step {
    Field(Name),
    Index(Vec<i64>, ExprId),
    Slice(Bounds, ExprId),
}

/// One association of a formal that is associated by parts or converted.
#[derive(Debug, Clone)]
pub(crate) struct Piece {
    /// The formal part.
    pub at: ExprId,
    /// The formal designator: the formal part without its conversion.
    pub designator: ExprId,
    /// Whether the formal part converts the designator.
    pub converted: bool,
    pub actual: ExprId,
    /// Whether the actual is an expression with `inertial`.
    pub inertial: bool,
    steps: Vec<Step>,
}

/// One step into an object: a record element by position, an index value for
/// each dimension, or a slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum At {
    Field(usize),
    Index(Vec<i64>),
    Slice(Bounds),
}

/// The part of the formal that a piece associates, and its subtype.
#[derive(Debug, Clone)]
pub(crate) struct Placed {
    pub path: Vec<At>,
    pub sub: Sub,
}

/// How the pieces make up an object.
#[derive(Debug)]
pub(crate) enum Cover {
    /// This piece alone.
    Piece(usize),
    Fields(Vec<Cover>),
    /// The elements from left to right: one, or those of a slice.
    Elements(Vec<(bool, Cover)>),
    /// It has no scalar subelement, and no association.
    Empty,
}

/// The positions of the named associations of a map by their formals.
pub(crate) type ByFormal = FastMap<DeclKey, Vec<usize>>;

pub(crate) fn by_formal(exprs: &[Expr], res: &FastMap<ExprId, Res>, map: &[Assoc]) -> ByFormal {
    let mut out = ByFormal::default();
    for (i, a) in map.iter().enumerate() {
        if let Some((_, k)) = a.formal.and_then(|f| designated(exprs, res, f)) {
            out.entry(k).or_default().push(i);
        }
    }
    out
}

/// The associations at `list` of the map `map`, which are those with parts or
/// conversions of the formal at `position` of its interface list, in the
/// order of the source, their index values and slices evaluated by `ev`.
pub(crate) fn pieces(
    ev: &mut Ev<'_>,
    exprs: &[Expr],
    res: &FastMap<ExprId, Res>,
    map: &[Assoc],
    (position, list): (usize, &[usize]),
) -> C<Vec<Piece>> {
    // By position and by name, which typing reports.
    if let Some(a) = map.get(position)
        && a.formal.is_none()
        && let Actual::Expr(x) | Actual::Inertial(x) = a.actual
    {
        return unknown(x, Stop::Failed);
    }
    let mut out: Vec<Piece> = Vec::with_capacity(list.len());
    let mut last = None;
    for &i in list {
        let a = &map[i];
        let Some((f, (designator, _))) =
            a.formal.and_then(|f| Some((f, designated(exprs, res, f)?)))
        else {
            continue;
        };
        let (actual, inertial) = match a.actual {
            Actual::Expr(x) => (x, false),
            Actual::Inertial(x) => (x, true),
            // Typing reports `open` for a part or conversion (LRM 6.5.7.1).
            _ => return unknown(f, Stop::Failed),
        };
        // And a sequence that is not contiguous.
        if last.is_some_and(|l| l + 1 != i) {
            return unknown(f, Stop::Failed);
        }
        last = Some(i);
        if !ev.is_typed(f) || !ev.is_typed(designator) {
            return unknown(f, Stop::NotStatic(Why::Typing));
        }
        let steps = match steps(ev, designator) {
            Ok(s) => s,
            Err(stop) => return unknown(f, stop),
        };
        out.push(Piece {
            at: f,
            designator,
            converted: designator != f,
            actual,
            inertial,
            steps,
        });
    }
    Ok(out)
}

/// The expression of the only argument of the slice `x`, or those of the
/// index values of the element `x`, and its prefix.
fn arguments(ev: &Ev<'_>, x: ExprId) -> Option<(ExprId, Vec<ExprId>)> {
    let Expr::Apply { prefix, args } = ev.expr_of(x) else {
        return None;
    };
    let args = args.iter().map(|a| match a.actual {
        Actual::Expr(x) => Some(x),
        _ => None,
    });
    Some((prefix, args.collect::<Option<_>>()?))
}

fn steps(ev: &mut Ev<'_>, designator: ExprId) -> Result<Vec<Step>, Stop> {
    let typing = Stop::NotStatic(Why::Typing);
    let (root, links) = ev.parts(designator);
    if !matches!(ev.expr_of(root), Expr::Name(_)) {
        return Err(typing);
    }
    if links.len() > STEPS {
        return Err(Stop::NotStatic(Why::Unsupported));
    }
    let mut out = Vec::with_capacity(links.len());
    for x in links {
        let step = match ev.fact_via(x) {
            Some(Via::Element(n)) => Step::Field(n),
            Some(Via::Index) => {
                let (_, args) = arguments(ev, x).ok_or(typing)?;
                let values = args
                    .iter()
                    .map(|a| ev.expr_in(*a, None)?.int().ok_or(typing));
                Step::Index(values.collect::<Result<_, _>>()?, x)
            }
            Some(Via::Slice) => {
                let (_, args) = arguments(ev, x).ok_or(typing)?;
                let [r] = args.as_slice() else {
                    return Err(typing);
                };
                let range = ev.discrete_range(*r)?.range;
                Step::Slice(range.bounds().ok_or(typing)?, x)
            }
            _ => return Err(typing),
        };
        out.push(step);
    }
    Ok(out)
}

/// The rest of the steps of a piece, from this one on.
#[derive(Debug, Clone, Copy)]
struct Rest {
    piece: usize,
    from: usize,
}

/// The pieces of one array that are at one index value, or one slice.
struct Entry {
    low: i64,
    high: i64,
    slice: Option<Bounds>,
    items: Vec<Rest>,
}

/// What gives the subtype of a piece whose part of the formal has the given
/// one: that with the index ranges it leaves open taken from the actual.
pub(crate) type Leaf<'l> =
    dyn FnMut(&mut Ev<'_>, usize, &Piece, &Sub, &str) -> Result<Sub, Stop> + 'l;

/// The check that the pieces of a formal give each of its scalar
/// subelements once.
pub(crate) struct Covering<'c> {
    show: &'c Show<'c>,
    /// The formal, such as `port d`.
    what: &'c str,
    pieces: &'c [Piece],
    leaf: &'c mut Leaf<'c>,
    placed: Vec<Option<Placed>>,
    path: Vec<At>,
}

/// The subtype of a formal, how its pieces make it up, and where each of
/// them is.
pub(crate) struct Covered {
    pub sub: Sub,
    pub cover: Cover,
    pub placed: Vec<Placed>,
}

/// Check that `pieces` give each scalar subelement of the formal `name` of
/// the subtype `sub` once. `word` is what the formal is: a port or generic.
pub(crate) fn cover(
    ev: &mut Ev<'_>,
    show: &Show<'_>,
    pieces: &[Piece],
    sub: &Sub,
    (word, name): (&str, &Name),
    leaf: &mut Leaf<'_>,
) -> C<Covered> {
    let Some(first) = pieces.first() else {
        return unknown(ExprId(u32::MAX), Stop::NotStatic(Why::Typing));
    };
    let what = format!("{word} {name}");
    let items: Vec<Rest> = (0..pieces.len())
        .map(|piece| Rest { piece, from: 0 })
        .collect();
    let mut c = Covering {
        show,
        what: &what,
        pieces,
        leaf,
        placed: vec![None; pieces.len()],
        path: Vec::new(),
    };
    let (sub, cover) = c.level(ev, items, sub, name.to_string(), true)?;
    let placed: Option<Vec<Placed>> = c.placed.into_iter().collect();
    match placed {
        Some(placed) => Ok(Covered { sub, cover, placed }),
        None => unknown(first.at, Stop::NotStatic(Why::Typing)),
    }
}

impl Covering<'_> {
    /// The object `name` of the subtype `sub`, of which `items` are the
    /// pieces. Typing reports the faults that the names of record elements
    /// alone show, those before any index or slice: `named` tells whether
    /// this is such a place.
    fn level(
        &mut self,
        ev: &mut Ev<'_>,
        items: Vec<Rest>,
        sub: &Sub,
        name: String,
        named: bool,
    ) -> C<(Sub, Cover)> {
        ev.spend(items.len() as u64);
        let ends = |r: &Rest| r.from == self.pieces[r.piece].steps.len();
        if items.iter().any(ends) {
            if let [one] = items.as_slice() {
                let s = self.place(ev, one.piece, sub, &name)?;
                return Ok((s, Cover::Piece(one.piece)));
            }
            return self.twice(&items, &name, named);
        }
        match sub {
            Sub::Record(r) => self.record(ev, items, r, sub, name, named),
            Sub::Array(a) if a.index.len() == 1 => self.array(ev, items, a, sub, name),
            Sub::Array(a) => self.dimensions(ev, items, a, sub, name),
            _ => unknown(self.pieces[items[0].piece].at, Stop::NotStatic(Why::Typing)),
        }
    }

    /// The piece `i` is the whole of the part `name` of the subtype `sub`.
    fn place(&mut self, ev: &mut Ev<'_>, i: usize, sub: &Sub, name: &str) -> C<Sub> {
        let p = &self.pieces[i];
        let sub = match (self.leaf)(ev, i, p, sub, name) {
            Ok(s) => s,
            Err(stop) => return unknown(p.actual, stop),
        };
        self.placed[i] = Some(Placed {
            path: self.path.clone(),
            sub: sub.clone(),
        });
        Ok(sub)
    }

    fn twice<T>(&self, items: &[Rest], name: &str, named: bool) -> C<T> {
        // The later of the first two in the source is reported.
        let mut order: Vec<usize> = items.iter().map(|r| r.piece).collect();
        order.sort_unstable();
        let at = self.pieces[order[1]].at;
        if named {
            return unknown(at, Stop::Failed);
        }
        error(
            at,
            format!(
                "{name} is associated more than once: each element of {} needs exactly one actual (LRM 6.5.7.1)",
                self.what
            ),
        )
    }

    fn missing<T>(&self, items: &[Rest], name: &str, several: bool) -> C<T> {
        error(
            self.pieces[items[0].piece].at,
            format!(
                "{name} {} not associated: each element of {}, which is associated individually, needs an actual (LRM 6.5.7.1)",
                if several { "are" } else { "is" },
                self.what
            ),
        )
    }

    fn record(
        &mut self,
        ev: &mut Ev<'_>,
        items: Vec<Rest>,
        r: &Arc<RecordSub>,
        whole: &Sub,
        name: String,
        named: bool,
    ) -> C<(Sub, Cover)> {
        let first = self.pieces[items[0].piece].at;
        let mut by: Vec<Vec<Rest>> = vec![Vec::new(); r.fields.len()];
        for i in &items {
            let at = match &self.pieces[i.piece].steps[i.from] {
                Step::Field(n) => r.field(n),
                _ => None,
            };
            let Some(at) = at else {
                return unknown(first, Stop::NotStatic(Why::Typing));
            };
            by[at].push(Rest {
                from: i.from + 1,
                ..*i
            });
        }
        let mut fields = Vec::with_capacity(r.fields.len());
        let mut covers = Vec::with_capacity(r.fields.len());
        for (i, (list, (n, s))) in by.into_iter().zip(&r.fields).enumerate() {
            let part = format!("{name}.{n}");
            let (s, c) = if !list.is_empty() {
                self.path.push(At::Field(i));
                let found = self.level(ev, list, s, part, named)?;
                self.path.pop();
                found
            } else if named {
                return unknown(first, Stop::Failed);
            } else if empty(s) {
                (s.clone(), Cover::Empty)
            } else {
                return self.missing(&items, &part, false);
            };
            fields.push((n.clone(), s));
            covers.push(c);
        }
        let sub = match fields == r.fields {
            true => whole.clone(),
            false => Sub::Record(Arc::new(RecordSub {
                name: None,
                ty: r.ty.clone(),
                fields,
                levels: r.levels,
            })),
        };
        Ok((sub, Cover::Fields(covers)))
    }

    fn array(
        &mut self,
        ev: &mut Ev<'_>,
        items: Vec<Rest>,
        a: &Arc<ArraySub>,
        whole: &Sub,
        name: String,
    ) -> C<(Sub, Cover)> {
        let index = &a.index[0];
        // An index range left open is that from the lowest to the highest
        // index value given, in the direction of the index subtype (LRM
        // 5.3.2.2 e 2).
        let range = match a.bounds.as_deref() {
            Some([b]) => *b,
            Some(_) => {
                return unknown(self.pieces[items[0].piece].at, Stop::NotStatic(Why::Typing));
            }
            None => {
                let mut ends: Option<(i64, i64)> = None;
                for i in &items {
                    let (l, h) = match &self.pieces[i.piece].steps[i.from] {
                        Step::Index(v, _) => (v[0], v[0]),
                        // What a null slice gives alone is no index value.
                        Step::Slice(b, _) if b.is_null() => {
                            let at = self.pieces[i.piece].at;
                            return unknown(at, Stop::NotStatic(Why::Unsupported));
                        }
                        Step::Slice(b, _) => (b.low(), b.high()),
                        Step::Field(_) => continue,
                    };
                    ends = Some(ends.map_or((l, h), |(x, y)| (x.min(l), y.max(h))));
                }
                let at = self.pieces[items[0].piece].at;
                let Some((low, high)) = ends else {
                    return unknown(at, Stop::NotStatic(Why::Typing));
                };
                self.in_subtype(at, index, low, high)?;
                spanning(index.range.dir, low, high)
            }
        };
        let mut entries: Vec<Entry> = Vec::with_capacity(items.len());
        let mut at_index: FastMap<i64, usize> = FastMap::default();
        for i in &items {
            let steps = &self.pieces[i.piece].steps;
            let mut within = range;
            let mut from = i.from;
            let mut index = None;
            while index.is_none() && from < steps.len() {
                match &steps[from] {
                    Step::Slice(b, x) => {
                        let (_, args) = arguments(ev, *x).unwrap_or((*x, vec![*x]));
                        if let Err(stop) = ev.slice_in(args[0], within, *b) {
                            return unknown(self.pieces[i.piece].at, stop);
                        }
                        within = *b;
                    }
                    Step::Index(v, x) => {
                        inside(ev, *x, v, &[within])
                            .or_else(|stop| unknown(self.pieces[i.piece].at, stop))?;
                        index = Some(v[0]);
                    }
                    Step::Field(_) => {
                        return unknown(self.pieces[i.piece].at, Stop::NotStatic(Why::Typing));
                    }
                }
                from += 1;
            }
            let rest = Rest { from, ..*i };
            match index {
                Some(v) => {
                    let new = entries.len();
                    let e = *at_index.entry(v).or_insert(new);
                    match entries.get_mut(e) {
                        Some(e) => e.items.push(rest),
                        None => entries.push(Entry {
                            low: v,
                            high: v,
                            slice: None,
                            items: vec![rest],
                        }),
                    }
                }
                None => entries.push(Entry {
                    low: within.low(),
                    high: within.high(),
                    slice: Some(within),
                    items: vec![rest],
                }),
            }
        }
        // From left to right; a null slice associates no element, and what
        // it names can lie outside of the array.
        entries.sort_by_key(|e| (e.low <= e.high, e.low));
        let bound = |i: i64| self.show.bound(i, Some(index));
        let mut next = i128::from(range.low());
        let mut before: Option<&Entry> = None;
        for e in entries.iter().filter(|e| e.low <= e.high) {
            let low = i128::from(e.low);
            if low < next {
                let mut both: Vec<Rest> = before.iter().flat_map(|e| e.items.clone()).collect();
                both.extend(&e.items);
                // Of an element with several pieces the last can be meant.
                both.sort_by_key(|r| r.piece);
                let both = [both[0], both[both.len() - 1]];
                let last = i128::from(e.high).min(next - 1) as i64;
                let part = match e.low == last {
                    true => format!("{name}({})", bound(last)),
                    false => {
                        let b = spanning(range.dir, e.low, last);
                        let (l, r) = (bound(b.left), bound(b.right));
                        format!("{name}({l} {} {r})", b.dir.word())
                    }
                };
                return self.twice(&both, &part, false);
            }
            if low > next && !empty(&a.element) {
                return self.gap(&items, index, range.dir, (next, low - 1), &name);
            }
            next = i128::from(e.high) + 1;
            before = Some(e);
        }
        if next <= i128::from(range.high()) && !empty(&a.element) {
            let to = i128::from(range.high());
            return self.gap(&items, index, range.dir, (next, to), &name);
        }
        if range.dir == Dir::Downto {
            entries.reverse();
        }
        let mut element: Option<(String, Sub)> = None;
        let mut covers = Vec::with_capacity(entries.len());
        for e in entries {
            let first = self.pieces[e.items[0].piece].at;
            let (part, found, c) = match e.slice {
                Some(b) => {
                    let (l, r) = (bound(b.left), bound(b.right));
                    let part = format!("{name}({l} {} {r})", b.dir.word());
                    let s = Sub::constrained(a, vec![b]);
                    let i = e.items[0].piece;
                    self.path.push(At::Slice(b));
                    let s = self.place(ev, i, &s, &part)?;
                    self.path.pop();
                    let Sub::Array(s) = s else {
                        return unknown(first, Stop::NotStatic(Why::Typing));
                    };
                    (part, s.element.clone(), Cover::Piece(i))
                }
                None => {
                    let part = format!("{name}({})", bound(e.low));
                    self.path.push(At::Index(vec![e.low]));
                    let (s, c) = self.level(ev, e.items, &a.element, part.clone(), false)?;
                    self.path.pop();
                    (part, s, c)
                }
            };
            self.alike(first, &mut element, part, found)?;
            covers.push((e.slice.is_some(), c));
        }
        let element = element.map_or_else(|| a.element.clone(), |e| e.1);
        Ok((
            with(a, whole, vec![range], element),
            Cover::Elements(covers),
        ))
    }

    /// The elements of the index values `from` to `to` have no actual.
    fn gap<T>(
        &self,
        items: &[Rest],
        index: &crate::eval::subtype::Scalar,
        dir: Dir,
        (from, to): (i128, i128),
        name: &str,
    ) -> C<T> {
        let b = spanning(dir, from as i64, to as i64);
        let (l, r) = (
            self.show.bound(b.left, Some(index)),
            self.show.bound(b.right, Some(index)),
        );
        match from == to {
            true => self.missing(items, &format!("{name}({l})"), false),
            false => self.missing(items, &format!("{name}({l} {} {r})", dir.word()), true),
        }
    }

    /// An array of several dimensions, which has no slices (LRM 8.5).
    fn dimensions(
        &mut self,
        ev: &mut Ev<'_>,
        items: Vec<Rest>,
        a: &Arc<ArraySub>,
        whole: &Sub,
        name: String,
    ) -> C<(Sub, Cover)> {
        let first = self.pieces[items[0].piece].at;
        let n = a.index.len();
        let mut values: Vec<(Rest, Vec<i64>, ExprId)> = Vec::with_capacity(items.len());
        for i in &items {
            match &self.pieces[i.piece].steps[i.from] {
                Step::Index(v, x) if v.len() == n => {
                    let rest = Rest {
                        from: i.from + 1,
                        ..*i
                    };
                    values.push((rest, v.clone(), *x));
                }
                _ => return unknown(first, Stop::NotStatic(Why::Typing)),
            }
        }
        let dims = match &a.bounds {
            Some(b) => b.clone(),
            None => {
                let mut dims = Vec::with_capacity(n);
                for (d, s) in a.index.iter().enumerate() {
                    let given = || values.iter().map(|(_, v, _)| v[d]);
                    let (low, high) = (given().min().unwrap_or(0), given().max().unwrap_or(0));
                    self.in_subtype(first, s, low, high)?;
                    dims.push(spanning(s.range.dir, low, high));
                }
                dims
            }
        };
        let mut by: BTreeMap<Vec<usize>, (Vec<i64>, Vec<Rest>)> = BTreeMap::new();
        for (rest, v, x) in values {
            let at = self.pieces[rest.piece].at;
            let offsets = inside(ev, x, &v, &dims).or_else(|stop| unknown(at, stop))?;
            by.entry(offsets).or_insert((v, Vec::new())).1.push(rest);
        }
        let shown = |c: &Self, v: &[i64]| {
            let list: Vec<String> = v
                .iter()
                .zip(&a.index)
                .map(|(v, s)| c.show.bound(*v, Some(s)))
                .collect();
            format!("{name}({})", list.join(", "))
        };
        // The offsets of the elements in turn, the last index fastest.
        let mut next = Some(vec![0usize; n]);
        let mut element: Option<(String, Sub)> = None;
        let mut covers = Vec::with_capacity(by.len());
        let step = |v: &mut Vec<usize>| {
            for d in (0..n).rev() {
                v[d] += 1;
                if (v[d] as u128) < dims[d].len() {
                    return true;
                }
                v[d] = 0;
            }
            false
        };
        let gap = |c: &Self, v: &[usize]| {
            let at: Vec<i64> = v
                .iter()
                .zip(&dims)
                .map(|(o, b)| match b.dir {
                    Dir::To => b.left + *o as i64,
                    Dir::Downto => b.left - *o as i64,
                })
                .collect();
            c.missing(&items, &shown(c, &at), false)
        };
        for (offsets, (v, list)) in by {
            if next.as_ref() != Some(&offsets) && !empty(&a.element) {
                return gap(self, next.as_deref().unwrap_or(&offsets));
            }
            next = Some(offsets).and_then(|mut v| step(&mut v).then_some(v));
            let part = shown(self, &v);
            let at = self.pieces[list[0].piece].at;
            self.path.push(At::Index(v));
            let (s, c) = self.level(ev, list, &a.element, part.clone(), false)?;
            self.path.pop();
            self.alike(at, &mut element, part, s)?;
            covers.push((false, c));
        }
        if let Some(v) = next
            && !empty(&a.element)
        {
            return gap(self, &v);
        }
        let element = element.map_or_else(|| a.element.clone(), |e| e.1);
        Ok((with(a, whole, dims, element), Cover::Elements(covers)))
    }

    /// An index range taken from the index values given belongs to the index
    /// subtype (LRM 5.3.2.2, 8.4).
    fn in_subtype(
        &self,
        at: ExprId,
        index: &crate::eval::subtype::Scalar,
        low: i64,
        high: i64,
    ) -> C<()> {
        let has = |v: i64| index.range.contains(&Value::Int(v));
        let out = match (has(low), has(high)) {
            (true, true) => return Ok(()),
            (false, _) => low,
            _ => high,
        };
        error(
            at,
            format!(
                "index {} of {} is outside the index subtype {} (LRM 5.3.2.2, 8.4)",
                self.show.bound(out, Some(index)),
                self.what,
                self.show.sub(&Sub::Scalar(Arc::new(index.clone())))
            ),
        )
    }

    /// The elements of one array have the same index ranges (LRM 5.3.2.2 e).
    /// One that is still open here is of a value without elements, which gives
    /// none, so that of the others stands for it.
    fn alike(
        &self,
        at: ExprId,
        element: &mut Option<(String, Sub)>,
        part: String,
        found: Sub,
    ) -> C<()> {
        match element {
            None => *element = Some((part, found)),
            Some((_, s)) if same_ranges(s, &found) => {}
            Some((first, s)) => {
                if open(s) || open(&found) {
                    let one = fill(self.show.db(), s, &found);
                    if same_ranges(&one, &fill(self.show.db(), &found, s)) {
                        *s = one;
                        return Ok(());
                    }
                }
                return error(
                    at,
                    unlike(self.show, "actuals give", (first, s), (&part, &found)),
                );
            }
        }
        Ok(())
    }
}

/// The offset of the element `x` with the index values `v` in an array of the
/// index ranges `dims`, in each dimension; reported where it is outside (LRM
/// 8.4).
fn inside(ev: &mut Ev<'_>, x: ExprId, v: &[i64], dims: &[Bounds]) -> Result<Vec<usize>, Stop> {
    let mut out = Vec::with_capacity(v.len());
    for (d, (v, b)) in v.iter().zip(dims).enumerate() {
        match b.offset(*v) {
            Some(o) => out.push(o),
            None => {
                let Some((prefix, args)) = arguments(ev, x) else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                return ev.index_fault(prefix, args[d], d, *v, *b);
            }
        }
    }
    Ok(out)
}

fn spanning(dir: Dir, low: i64, high: i64) -> Bounds {
    match dir {
        Dir::To => Bounds::new(low, dir, high),
        Dir::Downto => Bounds::new(high, dir, low),
    }
}

/// The array subtype `a`, which `whole` is, with these index ranges and this
/// element subtype.
fn with(a: &ArraySub, whole: &Sub, dims: Vec<Bounds>, element: Sub) -> Sub {
    if a.bounds.as_ref() == Some(&dims) && same_ranges(&a.element, &element) {
        return whole.clone();
    }
    Sub::Array(Arc::new(ArraySub {
        name: None,
        ty: a.ty.clone(),
        index: a.index.clone(),
        bounds: Some(dims),
        element,
        levels: a.levels,
    }))
}

/// Whether two subtypes of one type have the same index ranges at every level,
/// whatever their names.
pub(super) fn same_ranges(a: &Sub, b: &Sub) -> bool {
    fn same(a: &Sub, b: &Sub, met: &mut Pairs) -> bool {
        if a.address() == b.address() || !met.first(a, b) {
            return true;
        }
        match (a, b) {
            (Sub::Array(a), Sub::Array(b)) => {
                a.bounds == b.bounds && same(&a.element, &b.element, met)
            }
            (Sub::Record(a), Sub::Record(b)) => {
                let mut fields = a.fields.iter().zip(&b.fields);
                fields.all(|((_, a), (_, b))| same(a, b, met))
            }
            _ => true,
        }
    }
    same(a, b, &mut Pairs::default())
}

/// What to say of two elements of an array with different index ranges, each
/// with its name and subtype, that `who` gives: of record elements, the first
/// that differs.
fn unlike(show: &Show<'_>, who: &str, first: (&str, &Sub), second: (&str, &Sub)) -> String {
    let (mut one, mut two, mut at) = (first.1, second.1, String::new());
    while let (Sub::Record(a), Sub::Record(b)) = (one, two)
        && let Some(((n, a), (_, b))) =
            (a.fields.iter().zip(&b.fields)).find(|((_, a), (_, b))| !same_ranges(a, b))
    {
        at = format!("{at}.{n}");
        (one, two) = (a, b);
    }
    format!(
        "the {who} {}{at} the subtype {} and {}{at} the subtype {}, but the elements of an array have the same index ranges (LRM 5.3.2.2)",
        first.0,
        show.sub(one),
        second.0,
        show.sub(two)
    )
}

/// The subtype `sub` of the value `v`, which is for the formal or part of one
/// `name`, with the index ranges it leaves open at any level: those of the
/// value (LRM 5.3.2.2 e 3). Every element of an array has them, so two that
/// differ are an error, and what to say of it is returned. An array without
/// elements leaves open those of its elements.
pub(super) fn with_ranges_of(
    show: &Show<'_>,
    sub: Sub,
    v: &Value,
    name: &str,
) -> Result<Sub, String> {
    if !open(&sub) {
        return Ok(sub);
    }
    let mut known = FastMap::default();
    let out = valued(show, &sub, v, &mut known);
    show.db().note_steps("ranges of a value", 1 + known.len());
    out.map_err(|d| {
        let [first, second] = d.at.map(|at| format!("{name}{at}"));
        let [one, two] = &d.subs;
        unlike(show, "actual gives", (&first, one), (&second, two))
    })
}

/// Two elements of an array value with different index ranges: where each is
/// in the value, and its subtype.
struct Differ {
    at: [String; 2],
    subs: [Sub; 2],
}

impl Differ {
    /// The same in a value of which this one is the part `of`.
    fn within(self, of: &str) -> Box<Self> {
        Box::new(Self {
            at: self.at.map(|at| format!("{of}{at}")),
            ..self
        })
    }
}

/// [`with_ranges_of`] for a subtype that leaves some open, with the result of
/// each value met: elements can share one.
fn valued(
    show: &Show<'_>,
    sub: &Sub,
    v: &Value,
    known: &mut FastMap<(usize, usize), Sub>,
) -> Result<Sub, Box<Differ>> {
    let address = match v {
        Value::Array(x) => Arc::as_ptr(x) as usize,
        Value::Record(x) => Arc::as_ptr(x) as usize,
        _ => return Ok(sub.clone()),
    };
    let key = (sub.address(), address);
    if let Some(s) = known.get(&key) {
        return Ok(s.clone());
    }
    let out = match (sub, v) {
        (Sub::Array(a), Value::Array(x)) => {
            let dims = a.bounds.as_ref().unwrap_or(&x.dims);
            let mut element: Option<Sub> = None;
            if open(&a.element) {
                for i in 0..x.data.len() {
                    let found = valued(show, &a.element, &x.data.get(i), known)
                        .map_err(|d| d.within(&at_offset(show, a, dims, i)))?;
                    match &element {
                        None => element = Some(found),
                        Some(first) if same_ranges(first, &found) => {}
                        Some(first) => {
                            return Err(Box::new(Differ {
                                at: [0, i].map(|i| at_offset(show, a, dims, i)),
                                subs: [first.clone(), found],
                            }));
                        }
                    }
                }
            }
            Sub::Array(Arc::new(ArraySub {
                name: None,
                ty: a.ty.clone(),
                index: a.index.clone(),
                bounds: Some(dims.clone()),
                element: element.unwrap_or_else(|| a.element.clone()),
                levels: a.levels,
            }))
        }
        (Sub::Record(r), Value::Record(x)) => {
            let mut fields = Vec::with_capacity(r.fields.len());
            for ((n, s), v) in r.fields.iter().zip(x.iter()) {
                let s = match open(s) {
                    true => valued(show, s, v, known).map_err(|d| d.within(&format!(".{n}")))?,
                    false => s.clone(),
                };
                fields.push((n.clone(), s));
            }
            Sub::Record(Arc::new(RecordSub {
                name: None,
                ty: r.ty.clone(),
                fields,
                levels: r.levels,
            }))
        }
        _ => sub.clone(),
    };
    known.insert(key, out.clone());
    Ok(out)
}

/// The index of the element at the offset `i` of an array value with the
/// index ranges `dims`, as a name has it.
fn at_offset(show: &Show<'_>, a: &ArraySub, dims: &[Bounds], i: usize) -> String {
    let mut rest = i as u128;
    let mut list: Vec<String> = Vec::with_capacity(dims.len());
    for (b, index) in dims.iter().zip(&a.index).rev() {
        let n = b.len().max(1);
        let o = (rest % n) as i64;
        rest /= n;
        let v = match b.dir {
            Dir::To => b.left + o,
            Dir::Downto => b.left - o,
        };
        list.push(show.bound(v, Some(index)));
    }
    list.reverse();
    format!("({})", list.join(", "))
}

/// Whether an object of the subtype `s` has no scalar subelement.
fn empty(s: &Sub) -> bool {
    match s {
        Sub::Array(a) => {
            let null = a.bounds.iter().flatten().any(Bounds::is_null);
            null || empty(&a.element)
        }
        Sub::Record(r) => r.fields.iter().all(|(_, s)| empty(s)),
        _ => false,
    }
}

/// The value of the subtype `sub` that `cover` makes of the values of its
/// pieces; none where a part has no association.
pub(crate) fn assemble(cover: Cover, sub: &Sub, values: &mut [Option<Value>]) -> Option<Value> {
    match (cover, sub) {
        (Cover::Piece(i), _) => values.get_mut(i)?.take(),
        (Cover::Fields(list), Sub::Record(r)) => {
            let fields = list
                .into_iter()
                .zip(&r.fields)
                .map(|(c, (_, s))| assemble(c, s, values));
            Some(Value::Record(Arc::new(fields.collect::<Option<_>>()?)))
        }
        (Cover::Elements(list), Sub::Array(a)) => {
            let dims = a.bounds.clone()?;
            let mut items = Vec::new();
            for (slice, c) in list {
                match (slice, assemble(c, &a.element, values)?) {
                    (true, Value::Array(v)) => items.extend(v.data.iter()),
                    (true, _) => return None,
                    (false, v) => items.push(v),
                }
            }
            let n: u128 = dims.iter().map(Bounds::len).product();
            if items.len() as u128 != n {
                return None;
            }
            let data = ArrayData::pack(a.element.packing(), items);
            Some(crate::eval::ops::array(ArrayVal { dims, data }))
        }
        _ => None,
    }
}
