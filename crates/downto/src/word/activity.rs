//! The signals whose activity a design observes (WS-2).
//!
//! A signal is active in a simulation cycle without an event on it when a
//! driver takes the value that it has (LRM 14.7.3.1). An item does not make
//! its target active in the same cycles as the source, so what drives a
//! signal has no items where the design can turn its activity into a value.
use super::expr::operands;
use crate::base::{FastMap, FastSet};
use crate::design::{
    Binding, Call, Callee, Connection, Design, ExprId, ExprKind, GlobalId, GlobalOrigin, ObjectId,
    ObjectKind, Operation, ParameterClass, Port, RegionKind, Segment, StmtKind, SubprogramKind,
    Unit,
};

/// The observed signals of a design.
pub(super) struct Observed {
    /// By unit, the objects.
    objects: Vec<FastSet<ObjectId>>,
    /// The signals of packages, by their expanded names.
    globals: FastSet<String>,
    /// Whether the design names the activity of a signal it does not know,
    /// which can be any.
    any: bool,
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
            ExprKind::Global(g) => {
                return Some(match unit.globals[g.index()].origin {
                    GlobalOrigin::Package(_) => Root::Global(*g),
                    GlobalOrigin::External(_) => Root::Unknown,
                });
            }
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

/// Whether the value of a guard condition can change without an event on a
/// signal in it, so that it matters when it is evaluated (LRM 14.7.4).
fn depends_on_evaluation(unit: &Unit, condition: ExprId, signals: &mut Vec<Root>) -> bool {
    let mut found = false;
    let mut todo = vec![condition];
    while let Some(e) = todo.pop() {
        let kind = &unit.exprs[e.index()].kind;
        match kind {
            ExprKind::Object(_) | ExprKind::Global(_) => signals.extend(root(unit, e, false)),
            ExprKind::Unknown(_) => found = true,
            ExprKind::Attribute { attribute, .. } => {
                found |= matches!(
                    attribute.as_str(),
                    "event" | "last_value" | "last_event" | "driving" | "driving_value"
                );
            }
            ExprKind::Call(c) => match &c.callee {
                Callee::Unknown(_) => found = true,
                Callee::Operation(o) => {
                    found |= is_edge(unit, o)
                        || matches!(o, Operation::Predefined(n) if n.as_str() == "now");
                }
                Callee::Subprogram(s) => {
                    let s = &unit.subprograms[s.index()];
                    found |= !matches!(s.kind, SubprogramKind::Function { pure: true, .. })
                        || (s.parameters.iter()).any(|p| p.class == ParameterClass::Signal);
                }
            },
            _ => {}
        }
        operands(kind, &mut todo);
    }
    found
}

/// The signals of each unit that its expressions observe themselves.
struct Seeds {
    units: Vec<Vec<Root>>,
    any: bool,
}

fn seeds(design: &Design) -> Seeds {
    let mut any = false;
    let mut units = Vec::with_capacity(design.units.len());
    for d in &design.units {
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
        parameters(unit, &mut found);
        any |= found.contains(&Root::Unknown);
        units.push(found);
    }
    Seeds { units, any }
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
struct Nets {
    /// The first node of each unit.
    first: Vec<u32>,
    globals: FastMap<String, u32>,
    classes: Classes,
    /// From the ports of an instance to the signals around it, and the other
    /// way.
    outward: Vec<(u32, u32)>,
    inward: Vec<(u32, u32)>,
}

impl Nets {
    fn new(design: &Design) -> Self {
        let mut first = Vec::with_capacity(design.units.len());
        let mut count = 0;
        for d in &design.units {
            first.push(count);
            count += d.unit.objects.len() as u32;
        }
        let mut n = Self {
            first,
            globals: FastMap::default(),
            classes: Classes((0..count).collect()),
            outward: Vec::new(),
            inward: Vec::new(),
        };
        for (i, d) in design.units.iter().enumerate() {
            let unit = &*d.unit;
            for r in &unit.regions {
                if let RegionKind::Block {
                    ports, connections, ..
                } = &r.kind
                {
                    for (port, actual) in connected(unit, ports, connections) {
                        if let Some(actual) = n.node(unit, i, actual) {
                            n.classes.join(n.first[i] + port.0, actual);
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
                    let Some(actual) = n.node(unit, i, actual) else {
                        continue;
                    };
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
        n.outward.sort_unstable();
        n.outward.dedup();
        n.inward.sort_unstable();
        n.inward.dedup();
        n
    }

    /// The node of what the name `r` in the unit `i` denotes.
    fn node(&mut self, unit: &Unit, i: usize, r: Root) -> Option<u32> {
        match r {
            Root::Object(o) => Some(self.first[i] + o.0),
            Root::Global(g) => {
                let GlobalOrigin::Package(d) = unit.globals[g.index()].origin else {
                    return None;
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
    pub fn new(design: &Design) -> Self {
        let seeds = seeds(design);
        let mut observed = Self {
            objects: vec![FastSet::default(); design.units.len()],
            globals: FastSet::default(),
            any: seeds.any,
        };
        if seeds.any || seeds.units.iter().all(Vec::is_empty) {
            return observed;
        }
        let mut nets = Nets::new(design);
        // A class is reached outward if a unit at or below it observes it.
        // From any class that is observed the way goes on inward.
        let mut outward: FastSet<u32> = FastSet::default();
        let mut inward: FastSet<u32> = FastSet::default();
        let mut todo: Vec<(u32, bool)> = Vec::new();
        // The signal GUARD is active with the signals of its condition.
        let mut guards: FastMap<u32, Vec<u32>> = FastMap::default();
        for (i, d) in design.units.iter().enumerate() {
            let unit = &*d.unit;
            for r in &seeds.units[i] {
                if let Some(n) = nets.node(unit, i, *r) {
                    todo.push((nets.classes.of(n), true));
                }
            }
            for r in &unit.regions {
                if let RegionKind::Block { guard: Some(g), .. } = &r.kind {
                    let mut signals = Vec::new();
                    depends_on_evaluation(unit, g.condition, &mut signals);
                    let of = nets.classes.of(nets.first[i] + g.signal.0);
                    for s in signals {
                        if let Some(s) = nets.node(unit, i, s) {
                            let s = nets.classes.of(s);
                            guards.entry(of).or_default().push(s);
                        }
                    }
                }
            }
        }
        while let Some((n, out)) = todo.pop() {
            if out && outward.insert(n) {
                todo.extend(after(&nets.outward, n).map(|n| (n, true)));
            }
            if inward.insert(n) {
                todo.extend(after(&nets.inward, n).map(|n| (n, false)));
                todo.extend(guards.get(&n).into_iter().flatten().map(|n| (*n, true)));
            }
        }
        for (i, d) in design.units.iter().enumerate() {
            for o in 0..d.unit.objects.len() as u32 {
                if inward.contains(&nets.classes.of(nets.first[i] + o)) {
                    observed.objects[i].insert(ObjectId(o));
                }
            }
        }
        for (name, n) in std::mem::take(&mut nets.globals) {
            if inward.contains(&nets.classes.of(n)) {
                observed.globals.insert(name);
            }
        }
        observed
    }

    /// Whether the design can observe the activity of any signal.
    pub fn is_any(&self) -> bool {
        self.any
    }

    pub fn object(&self, unit: usize, o: ObjectId) -> bool {
        self.any || self.objects[unit].contains(&o)
    }

    pub fn global(&self, unit: &Unit, g: GlobalId) -> bool {
        self.any
            || match unit.globals[g.index()].origin {
                GlobalOrigin::Package(d) => {
                    !self.globals.is_empty() && self.globals.contains(&unit.expanded_name(d))
                }
                GlobalOrigin::External(_) => true,
            }
    }
}
