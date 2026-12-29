//! Whether a signal has the value of one driver alone (WS-6).
//!
//! A part of a signal is a run of its scalar elements, from the left. The ends
//! of a run are the places that lead to them, a number for each step, so that
//! two of them compare as the elements do.
use super::parts::Part;
use super::{Assigns, Lower, Why};
use crate::base::{FastMap, FastSet};
use crate::design::{
    self, Binding, Callee, Connection, ExprId, Mode, ObjectId, ObjectKind, ProcessId,
    ProcessOrigin, RegionKind, Resolution, Segment, Selector, SignalKind, StmtKind,
};
use crate::word::expr::operands;
use crate::word::model::Driven;
use crate::word::names::name;

/// A process, or none for a port that is a source and for a force or release.
type Owner = Option<ProcessId>;

/// A part of a signal that has a source.
struct Entry {
    start: Vec<i128>,
    /// After the last element.
    end: Vec<i128>,
    owner: Owner,
    /// Among this one and those before it, the one that ends last, and the one
    /// of another owner that does.
    last: usize,
    other: Option<usize>,
}

/// The sources of the signals of a unit.
#[derive(Default)]
pub(super) struct Owners {
    /// By signal, in the order in which they start.
    list: FastMap<Driven, Vec<Entry>>,
    /// The first two that can drive a signal without a name here.
    blind: Vec<Owner>,
}

impl Owners {
    fn add(&mut self, of: Driven, part: &Part, owner: Owner) {
        if let Some((start, end)) = part.ends() {
            self.list.entry(of).or_default().push(Entry {
                start,
                end,
                owner,
                last: 0,
                other: None,
            });
        }
    }

    fn add_blind(&mut self, owner: Owner) {
        if self.blind.len() < 2 && !self.blind.contains(&owner) {
            self.blind.push(owner);
        }
    }

    fn sort(&mut self) {
        for list in self.list.values_mut() {
            list.sort_by(|a, b| a.start.cmp(&b.start));
            let (mut last, mut other) = (0, None);
            for i in 0..list.len() {
                let is_after = |a: usize| list[i].end > list[a].end;
                if list[i].owner == list[last].owner {
                    if is_after(last) {
                        last = i;
                    }
                } else if is_after(last) {
                    (last, other) = (i, Some(last));
                } else if other.is_none_or(is_after) {
                    other = Some(i);
                }
                (list[i].last, list[i].other) = (last, other);
            }
        }
    }

    /// Whether the process `id` alone is a source of the part.
    fn is_only(&self, id: ProcessId, of: Driven, part: &Part) -> bool {
        if self.blind.iter().any(|p| *p != Some(id)) {
            return false;
        }
        let (Some(list), Some((start, end))) = (self.list.get(&of), part.ends()) else {
            return true;
        };
        // Those that start before the end of the part.
        let Some(at) = list.partition_point(|e| e.start < end).checked_sub(1) else {
            return true;
        };
        let at = match list[list[at].last].owner == Some(id) {
            true => list[at].other,
            false => Some(list[at].last),
        };
        at.is_none_or(|a| list[a].end <= start)
    }
}

impl Lower<'_> {
    /// Whether the driver of the process `id` is the only source of the part,
    /// and decides alone about its value.
    pub(super) fn is_only_source(&self, id: ProcessId, of: Driven, part: &Part) -> bool {
        let unit = self.unit;
        // One of a package can have a driver in any unit.
        let Driven::Object(o) = of else { return false };
        let resolution = match (&unit.objects[o.index()].kind, self.modes.get(&o)) {
            (ObjectKind::Port { resolution }, Some(Mode::Out | Mode::Buffer)) => resolution,
            (
                ObjectKind::Signal {
                    resolution,
                    guarded: None,
                },
                _,
            ) => resolution,
            _ => return false,
        };
        // What is unknown can have a source, and an external name can be one.
        self.returns_one(resolution)
            && !self.external
            && unit.unknowns.is_empty()
            && (self.owners.get_or_init(|| self.find_owners())).is_only(id, of, part)
    }

    /// Whether the signal keeps its value while the driver of the process `id`
    /// for the part is off: it is of kind `register` and has no other source
    /// (LRM 14.7.3.2).
    pub(super) fn keeps_when_off(&self, id: ProcessId, of: Driven, part: &Part) -> bool {
        let unit = self.unit;
        let Driven::Object(o) = of else { return false };
        let ObjectKind::Signal {
            resolution,
            guarded: Some(SignalKind::Register),
        } = &unit.objects[o.index()].kind
        else {
            return false;
        };
        // A composite that is resolved as a whole has the sources of all its
        // elements.
        let mut way = part.clone();
        let (mut r, mut depth) = (resolution, 0);
        while let Some(s) = part.part.get(depth) {
            r = match (r, s) {
                (Resolution::Elements(r), Selector::Index(_)) => r,
                (Resolution::Fields(list), Selector::Field(f)) => match list.get(*f as usize) {
                    Some(r) => r,
                    None => return false,
                },
                (Resolution::Function(_), _) => {
                    way.leave(depth);
                    break;
                }
                // The elements of a slice are resolved apart.
                (Resolution::Elements(_), Selector::Slice(_)) => break,
                _ => return false,
            };
            depth += 1;
        }
        !self.external
            && unit.unknowns.is_empty()
            && (self.owners.get_or_init(|| self.find_owners())).is_only(id, of, &way)
    }

    fn find_owners(&self) -> Owners {
        let unit = self.unit;
        let mut out = Owners::default();
        for (i, process) in unit.processes.iter().enumerate() {
            let id = ProcessId(i as u32);
            let mut lost = Vec::new();
            for (target, assigns) in self.targets(id, &[], &mut lost) {
                let mut todo = vec![target];
                while let Some(e) = todo.pop() {
                    if let design::ExprKind::Aggregate(list) = &unit.exprs[e.index()].kind {
                        todo.extend(list.iter().map(|a| a.value));
                    } else if let Some(n) = name(unit, &self.types, e) {
                        out.add(n.of, &Part::of(&n), Some(id));
                    } else if assigns != Assigns::Variable {
                        out.add_blind(Some(id));
                    }
                }
            }
            // The target of a force has a name, which `forced` looks at.
            let is_lost = lost.iter().any(|l| match l.1 {
                Why::Force => false,
                Why::Unknown(_) | Why::Form(_) => true,
            });
            let hides = || process.origin == ProcessOrigin::Process && self.is_hidden(id);
            if out.blind.len() < 2 && (is_lost || hides()) {
                out.add_blind(Some(id));
            }
        }
        self.forced(&mut out);
        for r in &unit.regions {
            if let RegionKind::Block {
                ports, connections, ..
            } = &r.kind
            {
                for c in connections {
                    let mode = ports.get(c.port as usize).map(|p| p.mode);
                    self.connect(c, mode, &mut out);
                }
            }
        }
        for x in &unit.instances {
            let mode = |c: &Connection| match &x.binding {
                Binding::Unit { unit: child, .. } => {
                    let below = self.of.children.get(child.index())?;
                    let ports = &self.design.units[below.index()].unit.ports;
                    ports.get(c.port as usize).map(|p| p.mode)
                }
                Binding::BlackBox { ports, .. } => ports.get(c.port as usize).map(|p| p.mode),
                _ => None,
            };
            for c in &x.connections {
                self.connect(c, mode(c), &mut out);
            }
        }
        out.sort();
        out
    }

    /// Add the signals that a statement of the unit forces or releases. That can
    /// be in a subprogram outside of the processes too, which no signal has to be
    /// a parameter of, and on a parameter of mode `in` (LRM 10.5.2.1, 10.5.2.2).
    fn forced(&self, out: &mut Owners) {
        let unit = self.unit;
        let mut todo = Vec::new();
        for s in &unit.stmts {
            if let StmtKind::Force { target, .. } | StmtKind::Release { target, .. } = &s.kind {
                todo.push(*target);
            }
        }
        if todo.is_empty() {
            return;
        }
        let of_stmts = unit.stmts.iter().filter_map(|s| match &s.kind {
            StmtKind::Call(c) => Some(c),
            _ => None,
        });
        let of_exprs = unit.exprs.iter().filter_map(|e| match &e.kind {
            design::ExprKind::Call(c) => Some(c),
            _ => None,
        });
        // What the calls give to each parameter.
        let mut given: FastMap<ObjectId, Vec<ExprId>> = FastMap::default();
        for c in of_stmts.chain(of_exprs) {
            if let Callee::Subprogram(s) = c.callee {
                let parameters = &unit.subprograms[s.index()].parameters;
                for (p, x) in parameters.iter().zip(&c.arguments) {
                    given.entry(p.object).or_default().extend(*x);
                }
            }
        }
        let mut seen: FastSet<ObjectId> = FastSet::default();
        while let Some(e) = todo.pop() {
            let kind = &unit.exprs[e.index()].kind;
            if let design::ExprKind::Aggregate(list) = kind {
                todo.extend(list.iter().map(|a| a.value));
                continue;
            }
            let Some(n) = name(unit, &self.types, e) else {
                out.add_blind(None);
                continue;
            };
            match n.of {
                Driven::Object(o) if self.is_signal_parameter(o) => {
                    if seen.insert(o) {
                        todo.extend(given.get(&o).into_iter().flatten());
                    }
                }
                of => out.add(of, &Part::of(&n), None),
            }
        }
    }

    /// Add the signals that the port of a connection can be a source of.
    fn connect(&self, c: &Connection, mode: Option<Mode>, out: &mut Owners) {
        // The conversions of the actual part stand around the name.
        let actual = c.actual.filter(|_| mode != Some(Mode::In));
        let mut todo: Vec<ExprId> = actual.into_iter().collect();
        while let Some(e) = todo.pop() {
            match name(self.unit, &self.types, e) {
                Some(n) => out.add(n.of, &Part::of(&n), None),
                None => operands(&self.unit.exprs[e.index()].kind, &mut todo),
            }
        }
    }

    /// Whether the resolution gives the value of a single source unchanged,
    /// as that of the logic package does (LRM 16.7).
    fn returns_one(&self, r: &Resolution) -> bool {
        let is =
            |s: &Segment, n: &str| matches!(s, Segment::Name { name, .. } if name.as_str() == n);
        let mut todo = vec![r];
        while let Some(r) = todo.pop() {
            match r {
                Resolution::Unresolved => {}
                Resolution::Elements(r) => todo.push(r),
                Resolution::Fields(list) => todo.extend(list),
                Resolution::Unknown(_) => return false,
                Resolution::Function(d) => {
                    let d = &self.unit.declarations[d.index()];
                    let path = d.path.as_slice();
                    let is_it = matches!(path, [p, f, ..]
                        if is(p, "std_logic_1164") && is(f, "resolved"));
                    if d.library.as_str() != "ieee" || !is_it {
                        return false;
                    }
                }
            }
        }
        true
    }
}
