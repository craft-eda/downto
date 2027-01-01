//! The signals whose activity a design observes (WS-2), and the clocks that
//! an item drives (WS-7): both go by the nets of the design.
//!
//! A signal is active in a simulation cycle without an event on it when a
//! driver takes the value that it has (LRM 14.7.3.1). An item does not make
//! its target active in the same cycles as the source, so what drives a
//! signal has no items where the design can turn its activity into a value.
//!
//! What the design does not know is taken to read the activity of all it can
//! name. So is what can stand below a part of the hierarchy that is missing
//! ([`is_incomplete`]).
use super::expr::operands;
use super::external::Externals;
use super::model::{Driven, ItemKind, WordUnit};
use super::sources::Sources;
use crate::base::{FastMap, FastSet};
use crate::design::{
    Attributed, Binding, BlackBoxGenericKind, Body, Call, Callee, Connection, Conversion, Design,
    DesignUnit, ExprId, ExprKind, GenericKind, GlobalId, GlobalOrigin, Init, Known, Mode, ObjectId,
    ObjectKind, Operation, ParameterClass, Port, Reason, RegionKind, Segment, StmtKind,
    SubprogramKind, Unit, UnknownId,
};

/// How the design reads the activity of a signal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reader {
    /// By an attribute of it or of a signal of its net, or by what is
    /// evaluated each time it is active.
    Known,
    /// By an attribute of a signal the design does not know.
    Attribute,
    /// By an architecture with the attribute FOREIGN.
    Foreign,
    /// By a subprogram with that attribute ([`Observed::subprogram`]).
    Subprogram,
    /// By a PSL verification unit, which the design does not have.
    Verification,
    /// By something the design does not know.
    Unknown,
}

/// The observed signals of a design.
#[derive(Default)]
pub(super) struct Observed {
    /// Those that a name observes.
    known: Reached,
    /// Those that something unknown can observe.
    possible: Reached,
    /// How any signal can be observed, if one can.
    any: Option<Reader>,
    /// The name of a subprogram outside VHDL that can observe signals, if a
    /// source has one.
    pub subprogram: Option<String>,
    /// Whether something unknown can name the signals of packages.
    packages: bool,
    /// Whether an external name that the design does not show can be a source
    /// of a signal (LRM 8.7).
    pub external: bool,
    /// Whether a source can have an external name.
    pub named: bool,
}

/// A set of signals.
#[derive(Default)]
struct Reached {
    /// By unit, the objects; empty where there is none in any.
    objects: Vec<FastSet<ObjectId>>,
    /// By unit, the entries of external names, as those of objects.
    externals: Vec<FastSet<GlobalId>>,
    /// The signals of packages, by their expanded names.
    globals: FastSet<String>,
}

impl Reached {
    fn object(&self, unit: usize, o: ObjectId) -> bool {
        self.objects.get(unit).is_some_and(|s| s.contains(&o))
    }

    fn global(&self, number: usize, unit: &Unit, g: GlobalId) -> bool {
        match unit.globals[g.index()].origin {
            GlobalOrigin::Package(d) => {
                !self.globals.is_empty() && self.globals.contains(&unit.expanded_name(d))
            }
            GlobalOrigin::External(_) => {
                (self.externals.get(number)).is_some_and(|s| s.contains(&g))
            }
        }
    }
}

/// Whether the attribute reads the activity of its prefix (LRM 16.2.4).
fn reads_activity(attribute: &str) -> bool {
    matches!(
        attribute,
        "active" | "quiet" | "transaction" | "last_active"
    )
}

/// Whether the operation is an edge function (LRM 5.2.6, 16.7).
pub(super) fn is_edge(unit: &Unit, o: &Operation) -> bool {
    let edge = |n: &str| matches!(n, "rising_edge" | "falling_edge");
    match o {
        Operation::Predefined(n) => edge(n.as_str()),
        Operation::Package { declaration, .. } => {
            match unit.declarations[declaration.index()].path.last() {
                Some(Segment::Name { name, .. }) => edge(name.as_str()),
                _ => false,
            }
        }
        _ => false,
    }
}

/// The object that a name denotes, or a part of which, also through an
/// attribute that is a signal and through the conversions of an association
/// (LRM 6.5.7.1).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Root {
    Object(ObjectId),
    Global(GlobalId),
    /// The design does not know it.
    Unknown,
}

/// The object that the name `e` is of; none for an expression that is no
/// name. With `converted`, the operand of a call with one argument counts,
/// as that can be a conversion function.
fn root(unit: &Unit, mut e: ExprId, converted: bool) -> Option<Root> {
    loop {
        e = match &unit.exprs[e.index()].kind {
            ExprKind::Object(o) => return Some(Root::Object(*o)),
            ExprKind::Global(g) => return Some(Root::Global(*g)),
            ExprKind::Unknown(_) => return Some(Root::Unknown),
            ExprKind::Index { prefix, .. }
            | ExprKind::Slice { prefix, .. }
            | ExprKind::Field { prefix, .. }
            | ExprKind::Convert(prefix) => *prefix,
            ExprKind::Attribute { prefix, .. } if !converted => *prefix,
            ExprKind::Call(Call { arguments, .. }) if converted => match arguments.as_slice() {
                [Some(x)] => *x,
                _ => return None,
            },
            _ => return None,
        };
    }
}

/// A set of elements in disjoint classes.
struct Classes(Vec<u32>);

impl Classes {
    fn of(&mut self, mut n: u32) -> u32 {
        while self.0[n as usize] != n {
            let above = self.0[self.0[n as usize] as usize];
            self.0[n as usize] = above;
            n = above;
        }
        n
    }

    fn join(&mut self, a: u32, b: u32) {
        let (a, b) = (self.of(a), self.of(b));
        self.0[a.max(b) as usize] = a.min(b);
    }
}

/// The calls of a unit, in expressions and as statements.
fn calls(unit: &Unit) -> impl Iterator<Item = &Call> {
    let functions = unit.exprs.iter().filter_map(|e| match &e.kind {
        ExprKind::Call(c) => Some(c),
        _ => None,
    });
    let procedures = unit.stmts.iter().filter_map(|s| match &s.kind {
        StmtKind::Call(c) => Some(c),
        _ => None,
    });
    functions.chain(procedures)
}

/// Whether the result of the callee, if that is known, can depend on more than
/// the values of its arguments.
fn is_unsteady(unit: &Unit, callee: &Callee) -> bool {
    match callee {
        Callee::Unknown(_) => false,
        Callee::Operation(o) => {
            is_edge(unit, o) || matches!(o, Operation::Predefined(n) if n.as_str() == "now")
        }
        Callee::Subprogram(s) => {
            let s = &unit.subprograms[s.index()];
            !matches!(s.kind, SubprogramKind::Function { pure: true, .. })
                || (s.parameters.iter()).any(|p| p.class == ParameterClass::Signal)
        }
    }
}

/// Whether the value of a guard condition, or of the actual of a port, can
/// change without an event on a signal in it, so that it matters when it is
/// evaluated (LRM 14.7.3.4, 14.7.4). The signals in it are added to `signals`.
/// What is unknown in it counts as such ([`is_blind`]).
fn depends_on_evaluation(unit: &Unit, condition: ExprId, signals: &mut Vec<Root>) -> bool {
    let mut found = false;
    let mut todo = vec![condition];
    while let Some(e) = todo.pop() {
        let kind = &unit.exprs[e.index()].kind;
        match kind {
            ExprKind::Object(_) | ExprKind::Global(_) => signals.extend(root(unit, e, false)),
            ExprKind::Attribute { attribute, .. } => {
                found |= matches!(
                    attribute.as_str(),
                    "event" | "last_value" | "last_event" | "driving" | "driving_value"
                );
            }
            ExprKind::Call(c) => found |= is_unsteady(unit, &c.callee),
            _ => {}
        }
        operands(kind, &mut todo);
    }
    found
}

/// Whether the architecture of the unit has the attribute FOREIGN of package
/// STANDARD (LRM 16.3).
pub(super) fn is_foreign(unit: &Unit) -> bool {
    let is = |s: &Segment, n: &str| matches!(s, Segment::Name { name, .. } if name.as_str() == n);
    unit.attributes.iter().any(|a| {
        let d = &unit.declarations[a.declaration.index()];
        matches!(a.of, Attributed::Architecture)
            && d.library.as_str() == "std"
            && matches!(d.path.as_slice(), [p, a] if is(p, "standard") && is(a, "foreign"))
    })
}

/// Whether a part of the hierarchy below the unit is missing: it has an
/// instance, a block or the blocks of a generate statement that elaboration
/// stopped at, for whatever reason. The hierarchy of a design is complete if
/// this holds for none of its units.
///
/// The design has an entry for each such part (DS-12), so this is all there is
/// to ask. A component bound to no design entity is no such part: its
/// elaboration has no effect (LRM 14.5.4).
pub(super) fn is_incomplete(d: &DesignUnit) -> bool {
    let regions = d.unit.regions.iter();
    let instances = d.unit.instances.iter();
    regions
        .map(|r| &r.kind)
        .any(|k| matches!(k, RegionKind::Unknown(_)))
        || instances
            .map(|i| &i.binding)
            .any(|b| matches!(b, Binding::Unknown(_)))
}

/// Whether something in the unit that is not known can read a signal each time
/// it runs. A subtype, value or generic that elaboration gives once is no such
/// thing: no signal is active then (LRM 14.7.3.1).
fn is_blind(d: &DesignUnit) -> bool {
    let unit = &*d.unit;
    if unit.unknowns.is_empty() {
        return false;
    }
    if is_incomplete(d) {
        return true;
    }
    let mut once = vec![false; unit.unknowns.len()];
    for (once, e) in once.iter_mut().zip(&d.explanations) {
        *once = e.reason == Reason::Unconstrained;
    }
    fn mark<T>(once: &mut [bool], k: &Known<T>) {
        if let Known::Unknown(u) = k {
            once[u.index()] = true;
        }
    }
    let of = |g: &GenericKind, once: &mut [bool]| match g {
        GenericKind::Type(k) => mark(once, k),
        GenericKind::Subprogram(k) => mark(once, k),
        GenericKind::Package(k) => mark(once, k),
        GenericKind::Constant(_) => {}
    };
    unit.generics.iter().for_each(|g| of(&g.kind, &mut once));
    for r in &unit.regions {
        if let RegionKind::Block { generics, .. } = &r.kind {
            generics.iter().for_each(|g| of(&g.kind, &mut once));
        }
    }
    for i in &unit.instances {
        if let Binding::BlackBox {
            generics, ports, ..
        } = &i.binding
        {
            for g in generics {
                match &g.kind {
                    BlackBoxGenericKind::Constant { ty, value } => {
                        mark(&mut once, ty);
                        mark(&mut once, value);
                    }
                    BlackBoxGenericKind::Type(k) => mark(&mut once, k),
                    BlackBoxGenericKind::Subprogram(k) => mark(&mut once, k),
                    BlackBoxGenericKind::Package(k) => mark(&mut once, k),
                }
            }
            for p in ports {
                mark(&mut once, &p.ty);
                p.default.iter().for_each(|k| mark(&mut once, k));
            }
        }
    }
    for a in &unit.attributes {
        mark(&mut once, &a.ty);
        mark(&mut once, &a.value);
    }
    // The declarations of a subprogram are elaborated at each call.
    let mut each: FastSet<ObjectId> = FastSet::default();
    for s in &unit.subprograms {
        each.extend(s.parameters.iter().map(|p| p.object));
        each.extend(&s.locals);
    }
    let objects = (0..).map(ObjectId).zip(&unit.objects);
    let objects = objects.filter(|(i, _)| !each.contains(i));
    let objects = objects.map(|(_, o)| (&o.ty, &o.init));
    for (ty, init) in objects.chain(unit.globals.iter().map(|g| (&g.ty, &g.init))) {
        mark(&mut once, ty);
        if let Some(Init::Value(v)) = init {
            mark(&mut once, v);
        }
    }
    // What stands in place of an expression, statement or callee runs, also
    // where it is not known because of one of these.
    let mut runs = |u: &UnknownId| once[u.index()] = false;
    for e in &unit.exprs {
        if let ExprKind::Unknown(u) = &e.kind {
            runs(u);
        }
    }
    for s in &unit.stmts {
        if let StmtKind::Unknown(u) = &s.kind {
            runs(u);
        }
    }
    for c in calls(unit) {
        if let Callee::Unknown(u) = &c.callee {
            runs(u);
        }
    }
    for s in &unit.subprograms {
        if let Body::Unknown(u) = &s.body {
            runs(u);
        }
    }
    for c in unit.instances.iter().flat_map(|i| &i.connections) {
        for c in &c.conversions {
            if let Conversion::Function(Callee::Unknown(u)) = c {
                runs(u);
            }
        }
    }
    once.contains(&false)
}

/// The signals of each unit that it observes itself.
struct Seeds {
    /// Those that attributes name.
    known: Vec<Vec<Root>>,
    /// Those that something unknown can.
    possible: Vec<Vec<Root>>,
    any: Option<Reader>,
    /// Whether some unit has something unknown.
    blind: bool,
}

fn seeds(design: &Design, sources: &Sources) -> Seeds {
    let mut s = Seeds {
        known: Vec::with_capacity(design.units.len()),
        possible: vec![Vec::new(); design.units.len()],
        any: None,
        blind: false,
    };
    for (i, d) in design.units.iter().enumerate() {
        let unit = &*d.unit;
        let mut found = Vec::new();
        for e in &unit.exprs {
            if let ExprKind::Attribute {
                prefix, attribute, ..
            } = &e.kind
                && reads_activity(attribute.as_str())
            {
                found.push(root(unit, *prefix, false).unwrap_or(Root::Unknown));
            }
        }
        for r in &unit.regions {
            if let RegionKind::Block { guard: Some(g), .. } = &r.kind {
                let mut signals = Vec::new();
                if depends_on_evaluation(unit, g.condition, &mut signals) {
                    found.append(&mut signals);
                }
            }
        }
        converted(design, i, &mut found, &mut s.known);
        parameters(unit, &mut found);
        if found.contains(&Root::Unknown) {
            s.any = Some(Reader::Attribute);
        }
        s.known.push(found);
        if is_blind(d) {
            s.blind = true;
            // A subprogram or package that a generic denotes can be of a design
            // entity around the unit and name the signals there.
            let brings =
                |g: &GenericKind| matches!(g, GenericKind::Subprogram(_) | GenericKind::Package(_));
            if unit.generics.iter().any(|g| brings(&g.kind)) {
                s.any = s.any.or(Some(Reader::Unknown));
            }
            let objects = (0..).map(ObjectId).zip(&unit.objects);
            let signals = objects.filter(|(_, o)| {
                matches!(o.kind, ObjectKind::Port { .. } | ObjectKind::Signal { .. })
            });
            s.possible[i].extend(signals.map(|(o, _)| Root::Object(o)));
            // A port with an actual that is not known is of a net of this
            // unit.
            for x in &unit.instances {
                let Binding::Unit { unit: child, .. } = &x.binding else {
                    continue;
                };
                let below = d.children[child.index()].index();
                let ports = &design.units[below].unit.ports;
                // Whether all associations of a port are known; none has none.
                let mut joined = vec![None; ports.len()];
                for c in &x.connections {
                    let known = match c.actual {
                        Some(e) => root(unit, e, true) != Some(Root::Unknown),
                        None => true,
                    };
                    if let Some(joined) = joined.get_mut(c.port as usize) {
                        *joined = Some(joined.unwrap_or(true) && known);
                    }
                }
                let apart = ports
                    .iter()
                    .zip(joined)
                    .filter(|(_, joined)| *joined != Some(true));
                s.possible[below].extend(apart.map(|(p, _)| Root::Object(p.object)));
            }
        }
    }
    // What runs in place of such an architecture can access all of the design
    // (LRM 20.5). One that is only below another is not elaborated, but then
    // that one is.
    if design.units.iter().any(|d| is_foreign(&d.unit)) {
        s.any = Some(Reader::Foreign);
    }
    // No rule limits a procedure or an impure function outside VHDL to its
    // parameters: it can register a callback for any signal (LRM 4.2.1, 20.4.2,
    // 21.1, 21.3.2.5), as a pure one can for a signal it is given. The design
    // does not show every call that elaboration makes, so one in the sources is
    // enough.
    if sources.subprogram.is_some() {
        s.any = Some(Reader::Subprogram);
    }
    // Something unknown can hold one of these too. An external name reaches
    // every signal as well (LRM 8.7).
    if s.any.is_none() && s.blind && (sources.external || sources.architecture) {
        s.any = Some(Reader::Unknown);
    }
    // A verification unit names the signals of the design entity it is bound to,
    // which can be any (LRM 12.2, 14.2).
    if s.any.is_none() && sources.verification {
        s.any = Some(Reader::Verification);
    }
    s
}

/// Add the signals that go through a conversion function of a port map in the
/// unit `i` whose value depends on more than its argument: the function is
/// evaluated again whenever something in the net is active (LRM 14.7.3.3,
/// 14.7.3.4). Those of the unit go to `found`, the ports of the units below to
/// `known`.
fn converted(design: &Design, i: usize, found: &mut Vec<Root>, known: &mut [Vec<Root>]) {
    let d = &design.units[i];
    let unit = &*d.unit;
    let mut add = |c: &Connection, port: Option<(usize, ObjectId)>| {
        let Some(actual) = c.actual else { return };
        let kind = &unit.exprs[actual.index()].kind;
        if c.conversions.is_empty() && matches!(kind, ExprKind::Object(_) | ExprKind::Global(_)) {
            return;
        }
        let mut signals = Vec::new();
        let mut depends = depends_on_evaluation(unit, actual, &mut signals);
        for c in &c.conversions {
            if let Conversion::Function(callee) = c {
                depends |= is_unsteady(unit, callee);
            }
        }
        if depends {
            found.append(&mut signals);
            if let Some((below, port)) = port {
                known[below].push(Root::Object(port));
            }
        }
    };
    for r in &unit.regions {
        // The formal is in the net of the actual, which is of this unit too.
        if let RegionKind::Block { connections, .. } = &r.kind {
            connections.iter().for_each(|c| add(c, None));
        }
    }
    for x in &unit.instances {
        let below = match &x.binding {
            Binding::Unit { unit: child, .. } => Some(d.children[child.index()].index()),
            _ => None,
        };
        for c in &x.connections {
            let port = below.and_then(|b| {
                let port = design.units[b].unit.ports.get(c.port as usize)?;
                // One of mode `in` has no driver below.
                (port.mode != Mode::In).then_some((b, port.object))
            });
            add(c, port);
        }
    }
}

/// Add the actuals of the signal parameters in `found`, as a name of such a
/// parameter is one of its actual (LRM 4.2.2.3).
fn parameters(unit: &Unit, found: &mut Vec<Root>) {
    let is_parameter = |r: &Root| match r {
        Root::Object(o) => matches!(unit.objects[o.index()].kind, ObjectKind::Parameter),
        _ => false,
    };
    if !found.iter().any(is_parameter) {
        return;
    }
    let mut actuals: FastMap<ObjectId, Vec<Root>> = FastMap::default();
    for c in calls(unit) {
        let Callee::Subprogram(s) = &c.callee else {
            continue;
        };
        let parameters = &unit.subprograms[s.index()].parameters;
        for (p, x) in parameters.iter().zip(&c.arguments) {
            if let (ParameterClass::Signal, Some(x)) = (p.class, x) {
                let of = root(unit, *x, false).unwrap_or(Root::Unknown);
                actuals.entry(p.object).or_default().push(of);
            }
        }
    }
    let mut seen: FastSet<Root> = found.iter().copied().collect();
    let mut next = 0;
    while let Some(&r) = found.get(next) {
        next += 1;
        if let Root::Object(o) = r {
            for &a in actuals.get(&o).into_iter().flatten() {
                if seen.insert(a) {
                    found.push(a);
                }
            }
        }
    }
}

/// The nets of a design. A node is an object of a unit or a signal of a
/// package. The objects of a unit that are one net in it, also by way of the
/// units below, are one class.
struct Nets<'a> {
    externals: &'a Externals,
    /// The first node of each unit.
    first: Vec<u32>,
    globals: FastMap<String, u32>,
    classes: Classes,
    /// From the ports of an instance to the signals around it, and the other
    /// way.
    outward: Vec<(u32, u32)>,
    inward: Vec<(u32, u32)>,
    /// Both ways between a port and the object of the external name that is its
    /// actual, which can be anywhere in the design.
    across: Vec<(u32, u32)>,
}

impl<'a> Nets<'a> {
    fn new(design: &Design, externals: &'a Externals) -> Self {
        let mut first = Vec::with_capacity(design.units.len());
        let mut count = 0;
        for d in &design.units {
            first.push(count);
            count += d.unit.objects.len() as u32;
        }
        let mut n = Self {
            externals,
            first,
            globals: FastMap::default(),
            classes: Classes((0..count).collect()),
            outward: Vec::new(),
            inward: Vec::new(),
            across: Vec::new(),
        };
        for (i, d) in design.units.iter().enumerate() {
            let unit = &*d.unit;
            for r in &unit.regions {
                if let RegionKind::Block {
                    ports, connections, ..
                } = &r.kind
                {
                    for (port, actual) in connected(unit, ports, connections) {
                        let is_across = n.is_across(i, actual);
                        if let Some(actual) = n.node(unit, i, actual) {
                            let port = n.first[i] + port.0;
                            match is_across {
                                true => n.across.push((port, actual)),
                                false => n.classes.join(port, actual),
                            }
                        }
                    }
                }
            }
            for x in &unit.instances {
                let Binding::Unit { unit: child, .. } = &x.binding else {
                    continue;
                };
                let below = d.children[child.index()].index();
                let ports = &design.units[below].unit.ports;
                // The signal around each class of ports of the unit below:
                // two of one class are one net here too.
                let mut around: FastMap<u32, u32> = FastMap::default();
                for (port, actual) in connected(unit, ports, &x.connections) {
                    let is_across = n.is_across(i, actual);
                    let Some(actual) = n.node(unit, i, actual) else {
                        continue;
                    };
                    if is_across {
                        n.across.push((n.first[below] + port.0, actual));
                        continue;
                    }
                    let port = n.classes.of(n.first[below] + port.0);
                    let other = *around.entry(port).or_insert(actual);
                    n.classes.join(other, actual);
                    n.outward.push((port, actual));
                }
            }
        }
        // The classes are final now.
        for i in 0..n.outward.len() {
            let (port, actual) = n.outward[i];
            let pair = (n.classes.of(port), n.classes.of(actual));
            n.outward[i] = pair;
            n.inward.push((pair.1, pair.0));
        }
        for i in 0..n.across.len() {
            let (port, actual) = n.across[i];
            let pair = (n.classes.of(port), n.classes.of(actual));
            n.across[i] = pair;
            n.across.push((pair.1, pair.0));
        }
        n.across.sort_unstable();
        n.across.dedup();
        n.outward.sort_unstable();
        n.outward.dedup();
        n.inward.sort_unstable();
        n.inward.dedup();
        n
    }

    /// Whether the name `r` in the unit `i` is an external one.
    fn is_across(&self, i: usize, r: Root) -> bool {
        matches!(r, Root::Global(g) if self.externals.get(i, g).is_some())
    }

    /// The node of what the name `r` in the unit `i` denotes.
    fn node(&mut self, unit: &Unit, i: usize, r: Root) -> Option<u32> {
        match r {
            Root::Object(o) => Some(self.first[i] + o.0),
            Root::Global(g) => {
                let GlobalOrigin::Package(d) = unit.globals[g.index()].origin else {
                    let at = self.externals.get(i, g)?;
                    return Some(self.first[at.unit] + at.object.0);
                };
                let next = self.classes.0.len() as u32;
                let node = *(self.globals).entry(unit.expanded_name(d)).or_insert(next);
                if node == next {
                    self.classes.0.push(next);
                }
                Some(node)
            }
            Root::Unknown => None,
        }
    }
}

/// The ports of `ports` with the signals `connections` associates them with.
fn connected<'a>(
    unit: &'a Unit,
    ports: &'a [Port],
    connections: &'a [Connection],
) -> impl Iterator<Item = (ObjectId, Root)> + 'a {
    connections.iter().filter_map(|c| {
        let port = ports.get(c.port as usize)?;
        Some((port.object, root(unit, c.actual?, true)?))
    })
}

/// Those of the pairs `list`, which are in order, that begin with `n`.
fn after(list: &[(u32, u32)], n: u32) -> impl Iterator<Item = u32> + '_ {
    let start = list.partition_point(|p| p.0 < n);
    list[start..]
        .iter()
        .take_while(move |p| p.0 == n)
        .map(|p| p.1)
}

impl Observed {
    /// Find the observed signals of `design`. A signal is observed with every
    /// signal of its net, and in a unit if it is in one instance of it.
    pub fn new(design: &Design, sources: Sources, externals: &Externals) -> Self {
        let mut seeds = seeds(design, &sources);
        // A name can read the activity of a signal that was not found.
        if externals.lost {
            seeds.any = seeds.any.or(Some(Reader::Unknown));
        }
        let mut observed = Self {
            known: Reached::default(),
            possible: Reached::default(),
            any: seeds.any,
            subprogram: sources.subprogram,
            packages: seeds.blind,
            external: sources.external || externals.lost,
            named: sources.named,
        };
        let some = |list: &[Vec<Root>]| list.iter().any(|l| !l.is_empty());
        if seeds.any.is_some() || !(some(&seeds.known) || seeds.blind) {
            return observed;
        }
        let mut nets = Nets::new(design, externals);
        observed.known = nets.reached(design, &seeds.known, false);
        observed.possible = nets.reached(design, &seeds.possible, seeds.blind);
        observed
    }

    fn reader(&self, of: impl Fn(&Reached) -> bool, possible: bool) -> Option<Reader> {
        let by = [
            (of(&self.known), Reader::Known),
            (possible || of(&self.possible), Reader::Unknown),
        ];
        let found = || by.into_iter().find(|b| b.0).map(|b| b.1);
        self.any.or_else(found)
    }

    /// How the activity of an object of the unit with this number is read.
    pub fn object(&self, unit: usize, o: ObjectId) -> Option<Reader> {
        self.reader(|r| r.object(unit, o), false)
    }

    /// The same for the entry `g` of the unit, which is the one with this
    /// number.
    pub fn global(&self, number: usize, unit: &Unit, g: GlobalId) -> Option<Reader> {
        let of_package = matches!(unit.globals[g.index()].origin, GlobalOrigin::Package(_));
        self.reader(|r| r.global(number, unit, g), self.packages && of_package)
    }
}

impl Nets<'_> {
    /// The signals of the nets of `seeds`, by unit, and with `packages` of
    /// those of every signal of a package.
    fn reached(&mut self, design: &Design, seeds: &[Vec<Root>], packages: bool) -> Reached {
        let mut out = Reached::default();
        if !packages && seeds.iter().all(Vec::is_empty) {
            return out;
        }
        // A class is reached outward if a unit at or below it observes it.
        // From any class that is observed the way goes on inward.
        let mut outward: FastSet<u32> = FastSet::default();
        let mut inward: FastSet<u32> = FastSet::default();
        let mut todo: Vec<(u32, bool)> = Vec::new();
        // The signal GUARD is active with the signals of its condition.
        let mut guards: FastMap<u32, Vec<u32>> = FastMap::default();
        for (i, d) in design.units.iter().enumerate() {
            let unit = &*d.unit;
            for r in &seeds[i] {
                if let Some(n) = self.node(unit, i, *r) {
                    todo.push((self.classes.of(n), true));
                }
            }
            for r in &unit.regions {
                if let RegionKind::Block { guard: Some(g), .. } = &r.kind {
                    let mut signals = Vec::new();
                    depends_on_evaluation(unit, g.condition, &mut signals);
                    let of = self.classes.of(self.first[i] + g.signal.0);
                    for s in signals {
                        if let Some(s) = self.node(unit, i, s) {
                            let s = self.classes.of(s);
                            guards.entry(of).or_default().push(s);
                        }
                    }
                }
            }
        }
        if packages {
            let nodes: Vec<u32> = self.globals.values().copied().collect();
            todo.extend(nodes.into_iter().map(|n| (self.classes.of(n), true)));
        }
        while let Some((n, out)) = todo.pop() {
            if out && outward.insert(n) {
                todo.extend(after(&self.outward, n).map(|n| (n, true)));
            }
            if inward.insert(n) {
                todo.extend(after(&self.inward, n).map(|n| (n, false)));
                todo.extend(after(&self.across, n).map(|n| (n, true)));
                todo.extend(guards.get(&n).into_iter().flatten().map(|n| (*n, true)));
            }
        }
        for (i, d) in design.units.iter().enumerate() {
            let objects = (0..d.unit.objects.len() as u32).map(ObjectId);
            let first = self.first[i];
            let of = objects.filter(|o| inward.contains(&self.classes.of(first + o.0)));
            out.objects.push(of.collect());
            let mut externals = FastSet::default();
            for (g, at) in self.externals.of_unit(i) {
                if inward.contains(&self.classes.of(self.first[at.unit] + at.object.0)) {
                    externals.insert(g);
                }
            }
            out.externals.push(externals);
        }
        for (name, n) in &self.globals {
            if inward.contains(&self.classes.of(*n)) {
                out.globals.insert(name.clone());
            }
        }
        out
    }
}

/// Mark each clock of a register that an item of `units`, the words of
/// `design`, drives: one that is of a net with the target of an item. A part of
/// a signal counts as the whole of it.
pub(super) fn mark_driven(design: &Design, externals: &Externals, units: &mut [WordUnit]) {
    let is_register =
        |w: &WordUnit| (w.items.iter()).any(|i| matches!(i.kind, ItemKind::Register { .. }));
    if !units.iter().any(is_register) {
        return;
    }
    let root = |of: Driven| match of {
        Driven::Object(o) => Some(Root::Object(o)),
        Driven::Global(g) => Some(Root::Global(g)),
        Driven::State(_) => None,
    };
    let seeds = units.iter().map(|w| {
        let mut list: Vec<Root> = w.items.iter().filter_map(|i| root(i.target.of)).collect();
        // The items of the parts of a signal follow each other.
        list.dedup();
        list
    });
    let seeds: Vec<Vec<Root>> = seeds.collect();
    let driven = Nets::new(design, externals).reached(design, &seeds, false);
    for (i, (d, w)) in design.units.iter().zip(units).enumerate() {
        let WordUnit { items, exprs, .. } = w;
        for item in items {
            let ItemKind::Register { clocks, .. } = &mut item.kind else {
                continue;
            };
            for c in clocks {
                // The name has static indexes alone.
                let mut at = c.edge.clock;
                c.driven = loop {
                    let super::ExprKind::Design(k) = &exprs[at.index()].kind else {
                        break false;
                    };
                    at = match k {
                        ExprKind::Object(o) => break driven.object(i, *o),
                        ExprKind::Global(g) => break driven.global(i, &d.unit, *g),
                        ExprKind::Index { prefix, .. }
                        | ExprKind::Slice { prefix, .. }
                        | ExprKind::Field { prefix, .. }
                        | ExprKind::Convert(prefix) => *prefix,
                        _ => break false,
                    };
                };
            }
        }
    }
}
