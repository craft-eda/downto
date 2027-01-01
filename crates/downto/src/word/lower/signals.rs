//! The signals of a unit with their sources and resolution (WS-10).
//!
//! The sources are those by which the lowering decides whether a signal has
//! one alone ([`Owners`](super::owners::Owners)), with the items of each process that has some.
use super::owners::{Entry, Owner};
use super::{Lower, unknown_message};
use crate::design::{
    ArrayValue, Bounds, DeclarationId, Direction, Elements, IndexRange, Known, ObjectId,
    ObjectKind, ProcessId, Range, Resolution, SignalKind, TypeId, TypeKind, UnknownId, Value,
};
use crate::word::model::{
    Driven, Forced, ItemId, ItemKind, Off, Outcome, Reason, Refusal, RefusalId, Refused, Rule,
    Signal, Source,
};
use crate::word::names::length;
use crate::word::resolution::{CALL, Functions, Why};
use std::collections::BTreeSet;

/// Why the stage does not say how a signal is resolved.
struct Against {
    reason: Reason,
    message: String,
    unknown: Option<UnknownId>,
}

impl Against {
    fn new(message: impl Into<String>) -> Self {
        Self {
            reason: Reason::Resolution,
            message: message.into(),
            unknown: None,
        }
    }
}

/// The scalar elements of a signal that one source has, by their places from
/// the left, as runs in order.
struct Reach {
    owner: Owner,
    /// Whether it can take no part: its driver can be off, or is not sure to
    /// be one.
    can_be_off: bool,
    runs: Vec<(i128, i128)>,
}

/// A signal whose rule is looked for.
struct Of<'r, 'f> {
    functions: &'r Functions<'f>,
    reaches: &'r [Reach],
    is_register: bool,
    is_global: bool,
    /// Whether something unknown can be a source.
    is_open: bool,
    steps: u64,
}

impl Lower<'_> {
    /// List the signals that have a source, once the processes are lowered.
    pub(super) fn signals(&mut self, functions: &Functions<'_>) {
        let owners = self.owners.take().unwrap_or_else(|| self.find_owners());
        let unit = self.unit;
        let is_open = !unit.unknowns.is_empty()
            || self.external
            || self.without.is_some()
            || !owners.blind.is_empty();
        let mut order: Vec<Driven> = owners.list.keys().copied().collect();
        if is_open {
            let all = (0..unit.objects.len() as u32).map(|o| Driven::Object(ObjectId(o)));
            order.extend(all);
        }
        order.retain(|s| self.is_signal(*s) && !self.is_guard(*s));
        order.sort_unstable();
        order.dedup();
        let mut list: Vec<Owner> = Vec::new();
        for of in order {
            let remote = match of {
                Driven::Object(o) => self.incoming.and_then(|i| i.get(&o)),
                _ => None,
            };
            let is_open = is_open && !self.is_anonymous(of) || remote.is_some_and(|r| r.is_open);
            let entries = owners.list.get(&of).map_or(&[][..], Vec::as_slice);
            list.clear();
            list.extend(entries.iter().map(|e| e.owner));
            list.sort_unstable();
            list.dedup();
            let mut sources = Vec::with_capacity(list.len());
            let mut forced = Forced::default();
            for o in &list {
                match *o {
                    Owner::Process(p) => match self.items_of(p, of) {
                        [] => sources.push(Source::Process(p)),
                        list => sources.extend(list.iter().map(|i| Source::Item(*i))),
                    },
                    Owner::Block(region, connection) => {
                        sources.push(Source::Block { region, connection });
                    }
                    Owner::Instance(instance, connection) => sources.push(Source::Instance {
                        instance,
                        connection,
                    }),
                    Owner::Force { effective: true } => forced.effective = true,
                    Owner::Force { effective: false } => forced.driving = true,
                    Owner::External => {
                        sources.extend(remote.into_iter().flat_map(|r| r.sources.iter().cloned()));
                    }
                }
            }
            if is_open {
                sources.push(Source::Unknown);
            }
            if sources.is_empty() && forced == Forced::default() {
                continue;
            }
            sources.sort_unstable();
            let resolution = match self.rule(functions, of, entries, is_open) {
                Ok(r) => r,
                Err(why) => Rule::Refused(self.against(of, why)),
            };
            self.out.signals.push(Signal {
                signal: of,
                sources,
                forced,
                resolution,
            });
        }
    }

    /// The items of the process `id` for the signal. They stand together, as the
    /// items of a process are in the order of their targets.
    fn items_of(&self, id: ProcessId, of: Driven) -> &[ItemId] {
        let Outcome::Items(list) = &self.out.processes[id.index()].outcome else {
            return &[];
        };
        let key = |i: &ItemId| {
            let of = self.out.items[i.index()].target.of;
            (!matches!(of, Driven::State(_)), of)
        };
        let start = list.partition_point(|i| key(i) < (true, of));
        let end = list.partition_point(|i| key(i) <= (true, of));
        &list[start..end]
    }

    /// Whether it is an anonymous signal, which has the source that its
    /// association gives it alone.
    fn is_anonymous(&self, of: Driven) -> bool {
        matches!(of, Driven::Object(o) if o.0 >= self.named)
    }

    /// Whether it is an implicit signal GUARD, which has no source.
    fn is_guard(&self, of: Driven) -> bool {
        matches!(of, Driven::Object(o) if self.guards.contains_key(&o))
    }

    fn against(&mut self, of: Driven, why: Against) -> RefusalId {
        let span = match of {
            Driven::Object(o) => self.unit.objects[o.index()].span,
            Driven::Global(g) => self.unit.globals[g.index()].span,
            Driven::State(s) => self.out.states[s.index()].span,
        };
        let id = RefusalId(self.out.refusals.len() as u32);
        self.out.refusals.push(Refusal {
            of: Refused::Signal(of),
            reason: why.reason,
            span,
            message: why.message,
            unknown: why.unknown,
            drivers: Vec::new(),
        });
        id
    }

    /// How the signal gets its value from the sources that have the parts
    /// `entries`. With `is_open` there can be others.
    fn rule(
        &self,
        functions: &Functions<'_>,
        of: Driven,
        entries: &[Entry],
        is_open: bool,
    ) -> Result<Rule, Against> {
        let (kind, ty, is_global) = match of {
            Driven::Object(o) => {
                let o = &self.unit.objects[o.index()];
                (&o.kind, &o.ty, false)
            }
            Driven::Global(g) => {
                let g = &self.unit.globals[g.index()];
                (&g.kind, &g.ty, true)
            }
            Driven::State(_) => return Ok(Rule::Unresolved),
        };
        let (resolution, guarded, is_port) = match kind {
            ObjectKind::Port { resolution } => (resolution, None, true),
            ObjectKind::Signal {
                resolution,
                guarded,
            } => (resolution, *guarded, false),
            _ => return Ok(Rule::Unresolved),
        };
        // Most signals need no look at their elements.
        let rule = self.without_look(resolution);
        if let Some(rule) = &rule
            && (!has_unresolved(rule) || !is_shared(entries))
        {
            return Ok(rule.clone());
        }
        let ty = match ty {
            Known::Known(ty) => *ty,
            Known::Unknown(u) => return Err(self.not_known(*u)),
        };
        let sizes = self.sizes.get_or_init(|| sizes(&self.unit.types));
        // Those that have a driver that is off at times. The design does not
        // say whether a port is guarded.
        let is_guarded = guarded.is_some() || is_port;
        let is_off = |i: &ItemId| {
            let kind = &self.out.items[i.index()].kind;
            matches!(kind, ItemKind::Tristate { off: Off::Null, .. })
        };
        let can_be_off = |p: ProcessId| {
            let refused = matches!(self.out.processes[p.index()].outcome, Outcome::Refused(_));
            self.items_of(p, of).iter().any(is_off) || refused && is_guarded
        };
        let mut reaches: Vec<Reach> = Vec::new();
        let mut order: Vec<&Entry> = entries.iter().collect();
        order.retain(|e| !matches!(e.owner, Owner::Force { .. }));
        order.sort_by_key(|e| e.owner);
        for e in order {
            let run = self.run_of(e, ty, sizes);
            let run = run.ok_or_else(|| Against::new("it has a subtype that is not static"))?;
            match reaches.last_mut() {
                Some(r) if r.owner == e.owner => {
                    r.can_be_off |= e.forces;
                    r.runs.push(run);
                }
                _ => reaches.push(Reach {
                    owner: e.owner,
                    can_be_off: e.forces || matches!(e.owner, Owner::Process(p) if can_be_off(p)),
                    runs: vec![run],
                }),
            }
        }
        reaches.iter_mut().for_each(|r| r.runs.sort_unstable());
        if (shared(&reaches).iter()).any(|run| self.is_unresolved(resolution, ty, sizes, *run)) {
            return Err(several());
        }
        if let Some(rule) = rule {
            return Ok(rule);
        }
        let mut of = Of {
            functions,
            reaches: &reaches,
            is_register: guarded == Some(SignalKind::Register),
            is_global,
            is_open,
            steps: 0,
        };
        self.rule_of(&mut of, resolution, ty, vec![0])
    }

    /// The rule of a resolution that names no function of the user.
    fn without_look(&self, r: &Resolution) -> Option<Rule> {
        Some(match r {
            Resolution::Unresolved => Rule::Unresolved,
            Resolution::Function(d) if self.is_resolved(*d) => Rule::Resolved,
            Resolution::Elements(r) => Rule::Elements(Box::new(self.without_look(r)?)),
            Resolution::Fields(list) => {
                let list = list.iter().map(|r| self.without_look(r));
                Rule::Fields(list.collect::<Option<_>>()?)
            }
            Resolution::Function(_) | Resolution::Unknown(_) => return None,
        })
    }

    /// Whether one of the elements `run` of an object of the subtype `ty` has no
    /// resolution.
    fn is_unresolved(
        &self,
        r: &Resolution,
        ty: TypeId,
        sizes: &[Option<i128>],
        run: (i128, i128),
    ) -> bool {
        let mut todo = vec![(r, ty, run)];
        while let Some((r, ty, (start, end))) = todo.pop() {
            let size = |ty: TypeId| sizes[ty.index()].unwrap_or(0);
            match (r, &self.unit.types[ty.index()].kind) {
                _ if start >= end => {}
                (Resolution::Unresolved, _) => return true,
                (Resolution::Elements(r), TypeKind::Array { element, .. }) => {
                    let step = size(*element).max(1);
                    let (first, last) = (start.div_euclid(step), (end - 1).div_euclid(step));
                    let (a, b) = (start - first * step, end - last * step);
                    // One element, a whole one, or the end of one and the start
                    // of the next.
                    match last - first {
                        0 => todo.push((r, *element, (a, b))),
                        1 if a > 0 && b < step => {
                            todo.extend([(&**r, *element, (a, step)), (&**r, *element, (0, b))]);
                        }
                        _ => todo.push((r, *element, (0, step))),
                    }
                }
                (Resolution::Fields(list), TypeKind::Record { fields }) => {
                    let mut at = 0;
                    for (r, f) in list.iter().zip(fields) {
                        let size = size(f.ty);
                        todo.push((r, f.ty, ((start - at).max(0), (end - at).min(size))));
                        at += size;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn not_known(&self, u: UnknownId) -> Against {
        Against {
            reason: Reason::Unknown,
            message: unknown_message(self.unit, u),
            unknown: Some(u),
        }
    }

    /// The rule of the parts of the subtype `ty` that begin at `starts`.
    fn rule_of(
        &self,
        of: &mut Of<'_, '_>,
        r: &Resolution,
        ty: TypeId,
        starts: Vec<i128>,
    ) -> Result<Rule, Against> {
        // Only a function of the user needs the places of the elements.
        if let Some(rule) = self.without_look(r) {
            return Ok(rule);
        }
        let sizes = self.sizes.get_or_init(|| sizes(&self.unit.types));
        let not_static = || Against::new("it has a subtype that is not static");
        let size = |ty: TypeId| sizes[ty.index()].ok_or_else(not_static);
        let kind = &self.unit.types[ty.index()].kind;
        Ok(match (r, kind) {
            (Resolution::Elements(r), TypeKind::Array { element, .. }) => {
                let step = size(*element)?;
                let count = if step == 0 { 0 } else { size(ty)? / step };
                let total = count.saturating_mul(starts.len() as i128);
                of.count(total, self.max_steps)?;
                let places = |s: &i128| {
                    let s = *s;
                    (0..count).map(move |i| s + i * step)
                };
                let starts = starts.iter().flat_map(places).collect();
                Rule::Elements(Box::new(self.rule_of(of, r, *element, starts)?))
            }
            (Resolution::Fields(list), TypeKind::Record { fields }) => {
                let mut rules = Vec::with_capacity(list.len());
                let mut at = 0;
                for (r, f) in list.iter().zip(fields) {
                    of.count(starts.len() as i128, self.max_steps)?;
                    let starts = starts.iter().map(|s| s + at).collect();
                    rules.push(self.rule_of(of, r, f.ty, starts)?);
                    at += size(f.ty)?;
                }
                Rule::Fields(rules)
            }
            (Resolution::Unknown(u), _) => return Err(self.not_known(*u)),
            (Resolution::Function(d), _) => {
                let counts = self.counts(of, ty, size(ty)?, &starts)?;
                self.by_function(of, *d, ty, &counts)?
            }
            _ => return Err(not_static()),
        })
    }

    /// How many sources that are not off a part of `size` elements at one of
    /// `starts` can have.
    fn counts(
        &self,
        of: &mut Of<'_, '_>,
        ty: TypeId,
        size: i128,
        starts: &[i128],
    ) -> Result<BTreeSet<u32>, Against> {
        let is_whole = matches!(
            self.unit.types[ty.index()].kind,
            TypeKind::Array { .. } | TypeKind::Record { .. }
        );
        let mut out = BTreeSet::new();
        for s in starts {
            let end = s + size;
            of.count(of.reaches.len() as i128, self.max_steps)?;
            let mut found: Vec<(Owner, bool, i128)> = Vec::new();
            for r in of.reaches {
                let runs = r.within(*s, end);
                let covered = union(runs);
                if covered == 0 {
                    continue;
                }
                // The ports of one instance are together one source of a
                // composite that is resolved as a whole (LRM 6.4.2.3).
                match found.last_mut() {
                    Some(l) if is_whole && is_same(l.0, r.owner) => l.2 += covered,
                    _ => found.push((r.owner, r.can_be_off, covered)),
                }
            }
            if found.iter().any(|f| f.2 != size) {
                return Err(Against::new(
                    "it is resolved as a whole, and a source does not have each element of it once \
                     (LRM 6.4.2.3)",
                ));
            }
            let most = found.len() as u32;
            let off = found.iter().filter(|f| f.1).count() as u32;
            // An element without a source has its default value.
            if most > 0 {
                out.extend(most - off..=most);
            }
        }
        // A signal of kind `register` keeps its value then (LRM 14.7.3.2).
        if of.is_register {
            out.remove(&0);
        }
        Ok(out)
    }

    /// The rule of a function of the user.
    fn by_function(
        &self,
        of: &mut Of<'_, '_>,
        d: DeclarationId,
        ty: TypeId,
        counts: &BTreeSet<u32>,
    ) -> Result<Rule, Against> {
        let name = self.unit.expanded_name(d);
        if of.is_open {
            let unknown = (!self.unit.unknowns.is_empty()).then_some(UnknownId(0));
            return Err(Against {
                reason: Reason::Unknown,
                message: format!(
                    "it is resolved by {name}, and something the design does not know can be a source"
                ),
                unknown,
            });
        }
        if of.reaches.iter().any(|r| r.owner == Owner::External) {
            return Err(Against::new(format!(
                "it is resolved by {name}, and an external name of another instance is a source \
                 of it"
            )));
        }
        if of.is_global {
            return Err(Against::new(format!(
                "it is resolved by {name}, and other units can have sources of it"
            )));
        }
        let declaration = &self.unit.declarations[d.index()];
        if declaration.uninstantiated.is_some() {
            return Err(Against::new(format!(
                "it is resolved by {name}, a function of a package instance"
            )));
        }
        let at = self.of.span(declaration.span);
        // What a driver has belongs to the subtype of the signal, and what a port
        // has to that of the port.
        let is_port = |r: &Reach| !matches!(r.owner, Owner::Process(_));
        let has_port = of.reaches.iter().any(is_port);
        if has_port && of.functions.is_open(at) {
            return Err(Against::new(format!(
                "it is resolved by {name}, whose inputs have the index ranges of the ports that are \
                 sources"
            )));
        }
        let too_many = |what: &str| Against {
            reason: Reason::Limit,
            message: format!(
                "it is resolved by {name}, and to try it for every {what} takes more than \
                 {} steps",
                self.max_steps
            ),
            unknown: None,
        };
        let choices = self.choices(ty, has_port).ok_or_else(|| {
            Against::new(format!(
                "it is resolved by {name}, and the values that a source can have are not a static \
                 set of discrete ones"
            ))
        })?;
        // Each takes a call at least.
        let steps = choices.saturating_mul(u128::from(CALL));
        if steps > u128::from(self.max_steps) {
            return Err(too_many("choice of values"));
        }
        let values = self
            .every(ty, has_port)
            .ok_or_else(|| too_many("choice of values"))?;
        let counts = counts.iter().copied().collect();
        let table = of.functions.table(at, &values, counts);
        let table = match &*table {
            Ok(t) => t,
            Err(Why::Limit) => return Err(too_many("choice of values")),
            Err(Why::Ranges) => {
                let what = "index range of a single source, which the text leaves open (LRM \
                            14.7.3.2),";
                return Err(too_many(what));
            }
            Err(Why::Form(why)) => {
                return Err(Against::new(format!(
                    "it is resolved by {name}, which {why}"
                )));
            }
        };
        of.steps = of.steps.saturating_add(table.steps);
        if of.steps > self.max_steps {
            return Err(too_many("choice of values"));
        }
        let mut merges = table.merges.clone();
        for v in merges.iter_mut().filter_map(|m| m.value.as_mut()) {
            *v = self.fit(v, ty).ok_or_else(|| {
                Against::new(format!(
                    "it is resolved by {name}, which gives a value outside the subtype of the \
                     signal"
                ))
            })?;
        }
        Ok(Rule::Function {
            function: d,
            values,
            merges,
        })
    }

    /// The scalar elements that a source has, counted from the left.
    fn run_of(&self, e: &Entry, mut ty: TypeId, sizes: &[Option<i128>]) -> Option<(i128, i128)> {
        let mut at = 0;
        let mut depth = 0;
        while let Some(first) = e.start.get(depth) {
            match &self.unit.types[ty.index()].kind {
                TypeKind::Record { fields } => {
                    let place = usize::try_from(*first).ok()?;
                    for f in fields.get(..place)? {
                        at += sizes[f.ty.index()]?;
                    }
                    ty = fields.get(place)?.ty;
                    depth += 1;
                }
                TypeKind::Array { indexes, element } => {
                    let mut place = 0;
                    for (i, index) in indexes.iter().enumerate() {
                        let IndexRange::Static(r) = &index.range else {
                            return None;
                        };
                        place = place * length(r) + e.start.get(depth + i)?;
                    }
                    let step = sizes[element.index()]?;
                    at += place * step;
                    ty = *element;
                    depth += indexes.len();
                    if depth == e.start.len() {
                        let count = e.end[depth - 1] - e.start[depth - 1];
                        return Some((at, at + count * step));
                    }
                }
                _ => return None,
            }
        }
        Some((at, at + sizes[ty.index()]?))
    }

    /// How many values of the subtype a source can have, for a scalar of the
    /// type with `all`. None if one is no discrete value, or the subtype not
    /// static.
    fn choices(&self, ty: TypeId, all: bool) -> Option<u128> {
        let count = |r: &Range| length(r) as u128;
        match &self.unit.types[ty.index()].kind {
            TypeKind::Enumeration { literals, .. } if all => Some(literals.len() as u128),
            TypeKind::Integer { .. } if all => None,
            TypeKind::Enumeration {
                range: Bounds::Static(r),
                ..
            }
            | TypeKind::Integer {
                range: Bounds::Static(r),
            } => Some(count(r)),
            TypeKind::Array { indexes, element } => {
                let one = self.choices(*element, all)?;
                let mut n = 1u128;
                for i in indexes {
                    let IndexRange::Static(r) = &i.range else {
                        return None;
                    };
                    n = n.saturating_mul(count(r));
                }
                let n = u32::try_from(n).unwrap_or(u32::MAX);
                Some(one.saturating_pow(n))
            }
            TypeKind::Record { fields } => fields.iter().try_fold(1u128, |n, f| {
                Some(n.saturating_mul(self.choices(f.ty, all)?))
            }),
            _ => None,
        }
    }

    /// The values that [`Lower::choices`] counts, in the order of the type.
    fn every(&self, ty: TypeId, all: bool) -> Option<Vec<Value>> {
        let of_range = |r: &Range| {
            let (low, high) = match r.direction {
                Direction::To => (r.left, r.right),
                Direction::Downto => (r.right, r.left),
            };
            (low..=high).map(Value::Integer).collect()
        };
        Some(match &self.unit.types[ty.index()].kind {
            TypeKind::Enumeration { literals, .. } if all => {
                (0..literals.len() as i64).map(Value::Integer).collect()
            }
            TypeKind::Enumeration {
                range: Bounds::Static(r),
                ..
            }
            | TypeKind::Integer {
                range: Bounds::Static(r),
            } => of_range(r),
            TypeKind::Array { indexes, element } => {
                let one = self.every(*element, all)?;
                let mut ranges = Vec::new();
                for i in indexes {
                    let IndexRange::Static(r) = &i.range else {
                        return None;
                    };
                    ranges.push(*r);
                }
                let n: i128 = ranges.iter().map(length).product();
                let lists = product(&vec![&one[..]; usize::try_from(n).ok()?]);
                let is_byte = matches!(&self.unit.types[element.index()].kind,
                    TypeKind::Enumeration { literals, .. } if literals.len() <= 256);
                let is_scalar = one.iter().all(|v| matches!(v, Value::Integer(_)))
                    && !matches!(
                        self.unit.types[element.index()].kind,
                        TypeKind::Array { .. } | TypeKind::Record { .. }
                    );
                let number = |v: &Value| match v {
                    Value::Integer(i) => *i,
                    _ => 0,
                };
                let packed = lists.into_iter().map(|list| {
                    let elements = match (is_byte, is_scalar) {
                        (true, _) => {
                            Elements::Positions(list.iter().map(|v| number(v) as u8).collect())
                        }
                        (_, true) => Elements::Integers(list.iter().map(number).collect()),
                        _ => Elements::Values(list),
                    };
                    Value::Array(ArrayValue {
                        ranges: ranges.clone(),
                        elements,
                    })
                });
                packed.collect()
            }
            TypeKind::Record { fields } => {
                let lists: Option<Vec<Vec<Value>>> =
                    fields.iter().map(|f| self.every(f.ty, all)).collect();
                let lists = lists?;
                let lists: Vec<&[Value]> = lists.iter().map(Vec::as_slice).collect();
                product(&lists).into_iter().map(Value::Record).collect()
            }
            _ => return None,
        })
    }

    /// The result `v` as the signal has it, with the index ranges of its
    /// subtype. None if it does not belong to that.
    fn fit(&self, v: &Value, ty: TypeId) -> Option<Value> {
        let is_in = |i: i64, ty: TypeId| match &self.unit.types[ty.index()].kind {
            TypeKind::Enumeration {
                range: Bounds::Static(r),
                ..
            }
            | TypeKind::Integer {
                range: Bounds::Static(r),
            } => match r.direction {
                Direction::To => (r.left..=r.right).contains(&i),
                Direction::Downto => (r.right..=r.left).contains(&i),
            },
            _ => false,
        };
        Some(match (v, &self.unit.types[ty.index()].kind) {
            (Value::Integer(i), _) if is_in(*i, ty) => v.clone(),
            (Value::Array(a), TypeKind::Array { indexes, element }) => {
                let mut ranges = Vec::new();
                for i in indexes {
                    let IndexRange::Static(r) = &i.range else {
                        return None;
                    };
                    ranges.push(*r);
                }
                if !(ranges.iter().map(length)).eq(a.ranges.iter().map(length)) {
                    return None;
                }
                let elements = match &a.elements {
                    Elements::Positions(l) if l.iter().all(|i| is_in(i64::from(*i), *element)) => {
                        a.elements.clone()
                    }
                    Elements::Integers(l) if l.iter().all(|i| is_in(*i, *element)) => {
                        a.elements.clone()
                    }
                    Elements::Values(l) => {
                        let l = l.iter().map(|v| self.fit(v, *element));
                        Elements::Values(l.collect::<Option<_>>()?)
                    }
                    _ => return None,
                };
                Value::Array(ArrayValue { ranges, elements })
            }
            (Value::Record(l), TypeKind::Record { fields }) => {
                let l = l.iter().zip(fields).map(|(v, f)| self.fit(v, f.ty));
                Value::Record(l.collect::<Option<_>>()?)
            }
            _ => return None,
        })
    }
}

impl Of<'_, '_> {
    /// Count the steps of a look at `n` places.
    fn count(&mut self, n: i128, most: u64) -> Result<(), Against> {
        let n = u64::try_from(n).unwrap_or(u64::MAX);
        self.steps = self.steps.saturating_add(n);
        if self.steps <= most {
            return Ok(());
        }
        Err(Against {
            reason: Reason::Limit,
            message: format!("to look at the sources of each element takes more than {most} steps"),
            unknown: None,
        })
    }
}

impl Reach {
    /// The parts of its runs from the element `start` to before `end`.
    fn within(&self, start: i128, end: i128) -> Vec<(i128, i128)> {
        let runs = self.runs.iter().take_while(|r| r.0 < end);
        let runs = runs.map(|r| (r.0.max(start), r.1.min(end)));
        runs.filter(|r| r.0 < r.1).collect()
    }
}

fn several() -> Against {
    Against::new(
        "it has several sources and no resolution function, which is an error (LRM 6.4.2.3)",
    )
}

/// Whether an element of a rule has no resolution.
fn has_unresolved(rule: &Rule) -> bool {
    match rule {
        Rule::Unresolved => true,
        Rule::Elements(r) => has_unresolved(r),
        Rule::Fields(list) => list.iter().any(has_unresolved),
        _ => false,
    }
}

/// The elements that more than one source has, of those that are never off.
fn shared(reaches: &[Reach]) -> Vec<(i128, i128)> {
    let mut runs: Vec<(i128, i128)> = Vec::new();
    for r in reaches.iter().filter(|r| !r.can_be_off) {
        let at = runs.len();
        for (a, b) in &r.runs {
            // A process has one driver for an element.
            match runs.get_mut(at..).and_then(|l| l.last_mut()) {
                Some(l) if *a <= l.1 => l.1 = l.1.max(*b),
                _ => runs.push((*a, *b)),
            }
        }
    }
    runs.sort_unstable();
    let mut end = 0;
    let twice = runs.into_iter().filter_map(|(a, b)| {
        let run = (a, b.min(end));
        end = end.max(b);
        (run.0 < run.1).then_some(run)
    });
    twice.collect()
}

/// Whether an element has two sources, as a signal without a resolution
/// cannot. A process that only forces the signal is not sure to be one.
fn is_shared(entries: &[Entry]) -> bool {
    // The part that ends last, and that of another source that does.
    let mut last: Option<&Entry> = None;
    let mut other: Option<&Entry> = None;
    for e in entries {
        if e.forces {
            continue;
        }
        let before = match last {
            Some(l) if l.owner == e.owner => other,
            l => l,
        };
        if before.is_some_and(|b| b.end > e.start) {
            return true;
        }
        // Nothing before it ends after its start but one of the same source.
        if last.is_none_or(|l| e.end > l.end) {
            other = last.filter(|l| l.owner != e.owner).or(other);
            last = Some(e);
        } else if last.is_some_and(|l| l.owner != e.owner) {
            other = Some(e);
        }
    }
    false
}

/// How many elements the runs, in order, have together.
fn union(runs: Vec<(i128, i128)>) -> i128 {
    let (mut count, mut end) = (0, i128::MIN);
    for (a, b) in runs {
        count += (b - a.max(end)).max(0);
        end = end.max(b);
    }
    count
}

/// Whether two are ports of one instance or block.
fn is_same(a: Owner, b: Owner) -> bool {
    match (a, b) {
        (Owner::Block(a, _), Owner::Block(b, _)) => a == b,
        (Owner::Instance(a, _), Owner::Instance(b, _)) => a == b,
        _ => false,
    }
}

/// The number of scalar elements of each subtype, if it is static.
pub(super) fn sizes(types: &[crate::design::Type]) -> Vec<Option<i128>> {
    let mut out: Vec<Option<i128>> = Vec::with_capacity(types.len());
    for t in types {
        let of = |t: TypeId| out.get(t.index()).copied().flatten();
        let size = match &t.kind {
            TypeKind::Array { indexes, element } => {
                indexes
                    .iter()
                    .try_fold(of(*element), |n, i| match &i.range {
                        IndexRange::Static(r) => Some(n.and_then(|n| n.checked_mul(length(r)))),
                        _ => None,
                    })
            }
            .flatten(),
            TypeKind::Record { fields } => fields
                .iter()
                .try_fold(0i128, |n, f| n.checked_add(of(f.ty)?)),
            _ => Some(1),
        };
        out.push(size);
    }
    out
}

/// Every choice of one value of each list, the last one fastest.
fn product(lists: &[&[Value]]) -> Vec<Vec<Value>> {
    let mut out = vec![Vec::new()];
    for list in lists {
        let more = |v: &Vec<Value>| {
            let v = v.clone();
            list.iter()
                .map(move |x| [&v[..], std::slice::from_ref(x)].concat())
        };
        out = out.iter().flat_map(more).collect();
    }
    out
}
