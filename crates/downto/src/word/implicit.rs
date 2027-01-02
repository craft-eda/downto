//! The anonymous signals that stand between a port and an expression in its
//! association (LRM 6.5.6.3, 14.3.5), and the associations that have no words
//! (WS-11).
//!
//! Such a signal and its assignment become entries of the unit of the design
//! while the stage runs, so each other part of it sees a signal and a process
//! as those of the source. [`restore`] takes them out again.
use super::expr::operands;
use super::lower::unknown_message;
use super::model::{
    Anonymous, AnonymousId, Assignment, Associated, Driven, Outcome, Reason, Refusal, Refused,
};
use super::names::with_part;
use super::{Without, WordUnit};
use crate::base::{FastMap, Name};
use crate::design::{
    BaseType, Binding, BlackBoxGenericKind, Bounds, Callee, Connection, Conversion, Delay, Design,
    Direction, DynamicRange, Expr, ExprId, ExprKind, Implicit, ImplicitKind, Index, IndexRange,
    Known, Lowered, MapSite, Object, ObjectId, ObjectKind, Process, ProcessOrigin, Range, Real,
    RegionKind, Resolution, Sensitivity, SpanId, Stmt, StmtId, StmtKind, Type, TypeId, TypeKind,
    Unit, UnknownId, WaveformElement,
};
use crate::eval::subtype::{Num, Sub};
use crate::eval::value::Dir;
use std::sync::Arc;

/// What was added to a unit of the design.
pub(super) struct Added {
    original: Arc<Unit>,
    anonymous: Vec<(Associated, Object)>,
    types: Vec<Type>,
}

/// What the expansion of a design leaves to do.
pub(super) struct Expansion {
    /// By unit; none for one that is as it was.
    added: Vec<Option<Added>>,
    /// The refusals of associations, by unit.
    pub refusals: Vec<Vec<Refusal>>,
}

/// How many entries the source gives a unit: those after them are anonymous
/// signals, with their types and assignments.
#[derive(Clone, Copy)]
pub(super) struct Own {
    pub objects: usize,
    pub types: usize,
    pub processes: usize,
}

impl Expansion {
    /// What each unit had before.
    pub fn own(&self, design: &Design) -> Vec<Own> {
        let units = design.units.iter().zip(&self.added);
        let of = units.map(|(d, a)| a.as_ref().map_or(&d.unit, |a| &a.original));
        let own = of.map(|u| Own {
            objects: u.objects.len(),
            types: u.types.len(),
            processes: u.processes.len(),
        });
        own.collect()
    }
}

/// Add the anonymous signals of `design` to its units, but for those `without`
/// items.
pub(super) fn expand(
    design: &mut Design,
    lowered: &[Arc<Lowered>],
    without: &[Without],
) -> Expansion {
    let mut out = Expansion {
        added: Vec::with_capacity(lowered.len()),
        refusals: Vec::with_capacity(lowered.len()),
    };
    for (i, l) in lowered.iter().enumerate() {
        if without[i].is_some() {
            out.added.push(None);
            out.refusals.push(Vec::new());
            continue;
        }
        let mut against: FastMap<Refused, (SpanId, &'static str)> = FastMap::default();
        let added = (!l.implicit.is_empty()).then(|| unit(design, i, &l.implicit, &mut against));
        let (added, expanded) = added.flatten().unzip();
        if let Some(u) = expanded {
            design.units[i].unit = Arc::new(u);
        }
        out.refusals.push(refusals(&design.units[i].unit, &against));
        out.added.push(added);
    }
    out
}

/// Take what [`expand`] added out of `design`, and give it to the words of the
/// units, of whose types the first `types` are those of the source.
pub(super) fn restore(
    design: &mut Design,
    expansion: Expansion,
    units: &mut [WordUnit],
    types: &[usize],
) {
    let all = design.units.iter_mut().zip(units).zip(types);
    for (((d, w), types), added) in all.zip(expansion.added) {
        let Some(mut added) = added else { continue };
        d.unit = added.original;
        let objects = added.anonymous.iter_mut().map(|a| &mut a.1);
        append(d.unit.types.len(), w, *types, added.types, objects);
        let (processes, objects) = (d.unit.processes.len(), d.unit.objects.len());
        // The items of a process stand after those of the ones before it.
        let outcomes = w.processes.split_off(processes);
        let first = outcomes.iter().find_map(|p| match &p.outcome {
            Outcome::Items(list) => list.first(),
            Outcome::Refused(_) => None,
        });
        let first = first.map_or(w.items.len(), |i| i.index());
        let mut items = w.items.split_off(first).into_iter();
        let all = added.anonymous.into_iter().zip(outcomes);
        let all = all.map(|((of, object), p)| Anonymous {
            of,
            object,
            outcome: match p.outcome {
                Outcome::Items(list) => {
                    Assignment::Items(items.by_ref().take(list.len()).collect())
                }
                Outcome::Refused(r) => Assignment::Refused(r),
            },
        });
        w.anonymous = all.collect();
        // Each has the source that its association gives it alone.
        (w.signals).retain(|s| !matches!(s.signal, Driven::Object(o) if o.index() >= objects));
        for r in &mut w.refusals {
            if let Refused::Process(p) = r.of
                && let Some(i) = p.index().checked_sub(processes)
            {
                r.of = Refused::Anonymous(AnonymousId(i as u32));
                r.drivers.clear();
            }
        }
    }
}

/// Put the types `added` of the anonymous signals `objects`, which have the
/// numbers from `own` on, after the first `first` ones of `w`, so that those of
/// the source have the numbers that they have without anonymous signals. A type
/// that the source has too is one entry.
fn append<'a>(
    own: usize,
    w: &mut WordUnit,
    first: usize,
    added: Vec<Type>,
    objects: impl Iterator<Item = &'a mut Object>,
) {
    if added.is_empty() {
        return;
    }
    let id = |i: usize| TypeId((own + i) as u32);
    let mut known: FastMap<Type, TypeId> = FastMap::default();
    known.extend(w.types[..first].iter().cloned().zip((0..).map(id)));
    let rest = w.types.split_off(first);
    // The new number of each, by the one so far.
    let mut place: Vec<TypeId> = vec![id(0); added.len()];
    place.extend((0..first).map(id));
    let to = |place: &[TypeId], t: TypeId| match t.index().checked_sub(own) {
        Some(i) => place[i],
        None => t,
    };
    // Each stands after those it is made of.
    let from = (0..added.len()).chain(place.len()..);
    for (i, mut t) in from.zip(added.into_iter().chain(rest)) {
        match &mut t.kind {
            TypeKind::Array { element, .. } => *element = to(&place, *element),
            TypeKind::Record { fields } => {
                fields.iter_mut().for_each(|f| f.ty = to(&place, f.ty));
            }
            _ => {}
        }
        let next = id(w.types.len());
        let new = *known.entry(t).or_insert_with_key(|t| {
            w.types.push(t.clone());
            next
        });
        match place.get_mut(i) {
            Some(p) => *p = new,
            None => place.push(new),
        }
    }
    w.exprs.iter_mut().for_each(|x| x.ty = to(&place, x.ty));
    w.items.iter_mut().for_each(|x| x.ty = to(&place, x.ty));
    w.states.iter_mut().for_each(|x| x.ty = to(&place, x.ty));
    for o in objects {
        if let Known::Known(t) = &mut o.ty {
            *t = to(&place, *t);
        }
    }
}

const UNCLEAR: &str = "it is not known whether the actual is static or a signal, so not either \
                       whether an anonymous signal has its value (LRM 6.5.6.3)";
const NO_SUBTYPE: &str = "the subtype of the anonymous signal that has the value of the actual is not known (LRM 6.5.6.3)";
const RESOLVED: &str = "a function of the source resolves the anonymous signal that has the value \
                        of the actual, which this version of the stage does not lower (LRM 6.5.6.3)";
const LOCAL: &str = "a function of the source resolves the port of the component between the port \
                     and its actual, which the design does not show (LRM 11.7.2, 14.7.3.2)";

/// The unit `i` with an anonymous signal for each association of `implicit`
/// that has one. Associations with a reason against that go to `against`.
fn unit(
    design: &Design,
    i: usize,
    implicit: &[Implicit],
    against: &mut FastMap<Refused, (SpanId, &'static str)>,
) -> Option<(Added, Unit)> {
    let original = &design.units[i].unit;
    let mut unit: Option<Unit> = None;
    let mut anonymous = Vec::new();
    let mut known: FastMap<Type, TypeId> = FastMap::default();
    for x in implicit {
        let (list, region, holder) = match x.site {
            MapSite::Block(r) => {
                let region = &original.regions[r.index()];
                let RegionKind::Block { connections, .. } = &region.kind else {
                    continue;
                };
                (
                    connections,
                    region.parent.unwrap_or(r),
                    region.label.as_ref(),
                )
            }
            MapSite::Instance(s) => {
                let s = &original.instances[s.index()];
                (&s.connections, s.region, Some(&s.label))
            }
        };
        let Some(c) = list.get(x.connection as usize) else {
            continue;
        };
        let Some(actual) = c.actual else { continue };
        let value = &original.exprs[actual.index()];
        let mut refuse = |why| {
            let of = match x.site {
                MapSite::Block(r) => Refused::Block(r),
                MapSite::Instance(s) => Refused::Instance(s),
            };
            against.entry(of).or_insert((value.span, why));
        };
        let sub = match &x.kind {
            ImplicitKind::Anonymous { sub, resolved } => match resolved {
                true => {
                    refuse(RESOLVED);
                    continue;
                }
                false => sub,
            },
            ImplicitKind::NoSubtype => {
                refuse(NO_SUBTYPE);
                continue;
            }
            ImplicitKind::Unclear => {
                refuse(UNCLEAR);
                continue;
            }
            ImplicitKind::Local => {
                refuse(LOCAL);
                continue;
            }
        };
        let types = unit.as_ref().map_or(&original.types, |u| &u.types);
        if known.is_empty() {
            let of = original.types.iter().cloned();
            of.zip((0..).map(TypeId))
                .for_each(|(t, id)| _ = known.entry(t).or_insert(id));
        }
        let mut fit = Fit {
            types,
            added: Vec::new(),
            known: &mut known,
        };
        let ty = value.ty.known().and_then(|t| fit.ty(*t, sub));
        let types = fit.added;
        let Some(ty) = ty else {
            // What was made of it has no user.
            for t in &types {
                known.remove(t);
            }
            refuse(NO_SUBTYPE);
            continue;
        };
        let unit = unit.get_or_insert_with(|| (**original).clone());
        unit.types.extend(types);
        let holder = holder.map_or_else(|| "block".to_owned(), Name::to_string);
        let object = Object {
            name: Name::new(&format!("<{holder}.{}>", port(design, i, x.site, c))),
            kind: ObjectKind::Signal {
                resolution: Resolution::Unresolved,
                guarded: None,
            },
            ty: Known::Known(ty),
            init: None,
            region,
            package: None,
            span: value.span,
        };
        let of = match x.site {
            MapSite::Block(region) => Associated::Block {
                region,
                connection: x.connection,
            },
            MapSite::Instance(instance) => Associated::Instance {
                instance,
                connection: x.connection,
            },
        };
        anonymous.push((of, object.clone()));
        let name = assign(unit, object, actual);
        let list = match x.site {
            MapSite::Block(r) => match &mut unit.regions[r.index()].kind {
                RegionKind::Block { connections, .. } => connections,
                _ => continue,
            },
            MapSite::Instance(s) => &mut unit.instances[s.index()].connections,
        };
        list[x.connection as usize].actual = Some(name);
    }
    let unit = unit?;
    let added = Added {
        original: original.clone(),
        anonymous,
        types: unit.types[original.types.len()..].to_vec(),
    };
    Some((added, unit))
}

/// Add the signal `object` with the assignment of the expression `value` to
/// it. Gives its name.
fn assign(unit: &mut Unit, object: Object, value: ExprId) -> ExprId {
    let span = object.span;
    let region = object.region;
    let name = ExprId(unit.exprs.len() as u32);
    unit.exprs.push(Expr {
        ty: object.ty,
        kind: ExprKind::Object(ObjectId(unit.objects.len() as u32)),
        span,
    });
    unit.objects.push(object);
    let stmt = StmtId(unit.stmts.len() as u32);
    unit.stmts.push(Stmt {
        label: None,
        kind: StmtKind::SignalAssign {
            target: name,
            delay: Delay::Inertial { reject: None },
            waveform: vec![WaveformElement {
                value: Some(value),
                after: None,
            }],
        },
        span,
    });
    let process = Process {
        label: None,
        region,
        origin: ProcessOrigin::Assignment,
        postponed: false,
        // The index expressions that the text leaves out are in it too, as this
        // process is in no design that is given to others.
        sensitivity: Sensitivity::Inferred(signals(unit, value)),
        also: Vec::new(),
        locals: Vec::new(),
        body: vec![stmt],
        span,
    };
    unit.processes.push(process);
    name
}

/// The port, or the part of it, of the connection `c`, in the words of the
/// source.
fn port(design: &Design, i: usize, site: MapSite, c: &Connection) -> String {
    let d = &design.units[i];
    let unit = &*d.unit;
    let object = |of: &Unit, o: ObjectId| {
        let o = &of.objects[o.index()];
        with_part(of, o.name.to_string(), o.ty.known().copied(), &c.part)
    };
    let at = c.port as usize;
    let found = match site {
        MapSite::Block(r) => match &unit.regions[r.index()].kind {
            RegionKind::Block { ports, .. } => ports.get(at).map(|p| object(unit, p.object)),
            _ => None,
        },
        MapSite::Instance(s) => match &unit.instances[s.index()].binding {
            Binding::Unit { unit: child, .. } => {
                let below = &design.units[d.children[child.index()].index()].unit;
                below.ports.get(at).map(|p| object(below, p.object))
            }
            Binding::BlackBox { ports, .. } => ports
                .get(at)
                .map(|p| with_part(unit, p.name.to_string(), p.ty.known().copied(), &c.part)),
            Binding::Unknown(_) => None,
        },
    };
    found.unwrap_or_else(|| at.to_string())
}

/// The names of the signals that the process of an assignment of `value` is
/// sensitive to: the longest static prefix of each name of a signal in it (LRM
/// 10.2, 11.6).
fn signals(unit: &Unit, value: ExprId) -> Vec<ExprId> {
    let kind = |e: ExprId| &unit.exprs[e.index()].kind;
    let is_static = |e: &ExprId| matches!(kind(*e), ExprKind::Value(_));
    let mut out = Vec::new();
    let mut todo = vec![value];
    while let Some(e) = todo.pop() {
        if let ExprKind::Attribute { attribute, .. } = kind(e)
            && matches!(
                attribute.as_str(),
                "delayed" | "stable" | "quiet" | "transaction"
            )
        {
            out.push(e);
            continue;
        }
        // From the name down to its root.
        let mut chain = vec![e];
        let root = loop {
            let x = chain[chain.len() - 1];
            match kind(x) {
                ExprKind::Index { prefix, .. }
                | ExprKind::Slice { prefix, .. }
                | ExprKind::Field { prefix, .. } => chain.push(*prefix),
                // An alias can see its object by another subtype.
                ExprKind::Convert(prefix) if chain.len() > 1 => chain.push(*prefix),
                ExprKind::Object(o) => break Some(&unit.objects[o.index()].kind),
                ExprKind::Global(g) => break Some(&unit.globals[g.index()].kind),
                _ => break None,
            }
        };
        let is_signal = matches!(
            root,
            Some(ObjectKind::Port { .. } | ObjectKind::Signal { .. })
        );
        if !is_signal {
            operands(kind(e), &mut todo);
            continue;
        }
        let mut prefix = chain[chain.len() - 1];
        let mut is_prefix = true;
        for x in chain.into_iter().rev() {
            match kind(x) {
                ExprKind::Index { indexes, .. } => {
                    is_prefix &= indexes.iter().all(is_static);
                    todo.extend(indexes);
                }
                ExprKind::Slice {
                    range: Bounds::Dynamic(r),
                    ..
                } => {
                    is_prefix = false;
                    if let DynamicRange::Bounds { left, right, .. } = r {
                        todo.extend([*left, *right]);
                    }
                }
                ExprKind::Convert(_) => continue,
                _ => {}
            }
            if is_prefix {
                prefix = x;
            }
        }
        out.push(prefix);
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Makes the subtype of a signal from that of a value of its type.
struct Fit<'a> {
    types: &'a [Type],
    added: Vec<Type>,
    known: &'a mut FastMap<Type, TypeId>,
}

impl Fit<'_> {
    /// The subtype `sub` of the type of `ty`. None where a range of it is not
    /// known. A subtype nests as deep as its declaration.
    fn ty(&mut self, ty: TypeId, sub: &Sub) -> Option<TypeId> {
        // A type of the unit stands among these.
        let old = &self.types[ty.index()];
        let kind = match (&old.kind, sub) {
            (TypeKind::Enumeration { literals, .. }, Sub::Scalar(s)) => TypeKind::Enumeration {
                literals: literals.clone(),
                range: discrete(&s.range)?,
            },
            (TypeKind::Integer { .. }, Sub::Scalar(s)) => TypeKind::Integer {
                range: discrete(&s.range)?,
            },
            (TypeKind::Physical { units, .. }, Sub::Scalar(s)) => TypeKind::Physical {
                units: units.clone(),
                range: discrete(&s.range)?,
            },
            (TypeKind::Floating { .. }, Sub::Scalar(s)) => match (s.range.left, s.range.right) {
                (Num::R(l), Num::R(r)) => TypeKind::Floating {
                    range: Bounds::Static(Range {
                        left: Real::new(l.get()),
                        direction: direction(s.range.dir),
                        right: Real::new(r.get()),
                    }),
                },
                _ => return None,
            },
            (TypeKind::Array { indexes, element }, Sub::Array(a)) => {
                let bounds = a.bounds.as_ref()?;
                if bounds.len() != indexes.len() {
                    return None;
                }
                let element = self.ty(*element, &a.element)?;
                let of = indexes.iter().zip(bounds);
                let indexes = of.map(|(i, b)| Index {
                    ty: i.ty,
                    range: IndexRange::Static(Range {
                        left: b.left,
                        direction: direction(b.dir),
                        right: b.right,
                    }),
                });
                TypeKind::Array {
                    indexes: indexes.collect(),
                    element,
                }
            }
            (TypeKind::Record { fields }, Sub::Record(r)) if fields.len() == r.fields.len() => {
                let mut fields = fields.clone();
                for (f, (_, s)) in fields.iter_mut().zip(&r.fields) {
                    f.ty = self.ty(f.ty, s)?;
                }
                TypeKind::Record { fields }
            }
            _ => return None,
        };
        if old.kind == kind {
            return Some(ty);
        }
        // A universal type has no signals.
        let BaseType::Declared(_) = old.base else {
            return None;
        };
        let t = Type {
            base: old.base,
            mark: None,
            kind,
        };
        let next = TypeId((self.types.len() + self.added.len()) as u32);
        Some(*self.known.entry(t).or_insert_with_key(|t| {
            self.added.push(t.clone());
            next
        }))
    }
}

fn direction(d: Dir) -> Direction {
    match d {
        Dir::To => Direction::To,
        Dir::Downto => Direction::Downto,
    }
}

fn discrete(r: &crate::eval::subtype::Range) -> Option<Bounds> {
    match (r.left, r.right) {
        (Num::I(left), Num::I(right)) => Some(Bounds::Static(Range {
            left,
            direction: direction(r.dir),
            right,
        })),
        _ => None,
    }
}

/// The instances and blocks of the unit with an association that is not known,
/// or that `against` has a reason for: the blocks first, each once.
fn refusals(unit: &Unit, against: &FastMap<Refused, (SpanId, &'static str)>) -> Vec<Refusal> {
    let mut out = Vec::new();
    if unit.unknowns.is_empty() && against.is_empty() {
        return out;
    }
    let mut add = |of: Refused, unknown: Option<(UnknownId, SpanId)>| {
        let (span, message, unknown) = match (unknown, against.get(&of)) {
            (Some((u, at)), _) => (at, unknown_message(unit, u), Some(u)),
            (None, Some((at, why))) => (*at, (*why).to_owned(), None),
            (None, None) => return,
        };
        out.push(Refusal {
            of,
            reason: Reason::Unknown,
            span,
            message,
            unknown,
            drivers: Vec::new(),
        });
    };
    for (r, region) in (0..).map(crate::design::RegionId).zip(&unit.regions) {
        if let RegionKind::Block { connections, .. } = &region.kind {
            let found = connections
                .iter()
                .find_map(|c| not_known(unit, c, region.span));
            add(Refused::Block(r), found);
        }
    }
    for (i, x) in (0..).map(crate::design::InstanceId).zip(&unit.instances) {
        let own = match &x.binding {
            Binding::Unknown(u) => Some(*u),
            Binding::Unit { .. } => None,
            Binding::BlackBox {
                generics, ports, ..
            } => {
                let of = generics.iter().find_map(|g| match &g.kind {
                    BlackBoxGenericKind::Constant { ty, value } => gap(ty).or(gap(value)),
                    BlackBoxGenericKind::Type(k) => gap(k),
                    BlackBoxGenericKind::Subprogram(k) => gap(k),
                    BlackBoxGenericKind::Package(k) => gap(k),
                });
                let of_port = |p: &crate::design::BlackBoxPort| {
                    gap(&p.ty).or(p.default.as_ref().and_then(gap))
                };
                of.or_else(|| ports.iter().find_map(of_port))
            }
        };
        let found = own.map(|u| (u, x.span)).or_else(|| {
            let mut all = x.connections.iter();
            all.find_map(|c| not_known(unit, c, x.span))
        });
        add(Refused::Instance(i), found);
    }
    out
}

fn gap<T>(k: &Known<T>) -> Option<UnknownId> {
    match k {
        Known::Known(_) => None,
        Known::Unknown(u) => Some(*u),
    }
}

/// What is not known of the connection `c` of a statement at `span`.
fn not_known(unit: &Unit, c: &Connection, span: SpanId) -> Option<(UnknownId, SpanId)> {
    for c in &c.conversions {
        if let Conversion::Function(Callee::Unknown(u)) = c {
            return Some((*u, span));
        }
    }
    let mut todo: Vec<ExprId> = c.actual.into_iter().collect();
    while let Some(e) = todo.pop() {
        let x = &unit.exprs[e.index()];
        match &x.kind {
            ExprKind::Unknown(u) => return Some((*u, x.span)),
            ExprKind::Call(c) => {
                if let Callee::Unknown(u) = &c.callee {
                    return Some((*u, x.span));
                }
            }
            _ => {}
        }
        operands(&x.kind, &mut todo);
    }
    None
}
