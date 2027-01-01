//! The signals that external names denote (LRM 8.7): each is an object of a
//! unit, in the instance of that unit at a path from the root.
use super::activity::is_foreign;
use crate::base::{FastMap, Name};
use crate::design::Lowered;
use crate::design::{
    Binding, Design, GlobalId, GlobalOrigin, Known, Mode, ObjectId, ObjectKind, RegionId,
    RegionKind,
};
use std::sync::Arc;

/// A signal that an external name denotes.
#[derive(Clone)]
pub(super) struct At {
    /// The number of its unit, and the object there.
    pub unit: usize,
    pub object: ObjectId,
    /// The path of the instance of the unit.
    pub instance: Arc<str>,
    pub mode: Option<Mode>,
}

/// The blocks, instances and signals of a unit by name.
struct Names<'a> {
    /// By the path from the unit.
    regions: FastMap<String, RegionId>,
    instances: FastMap<String, usize>,
    signals: FastMap<(RegionId, &'a str), ObjectId>,
    modes: FastMap<ObjectId, Mode>,
}

/// What the external names of a design denote.
#[derive(Default)]
pub(super) struct Externals {
    /// By unit, for each entry of a signal.
    known: Vec<FastMap<GlobalId, At>>,
    /// By unit, the path of each block from the unit.
    paths: Vec<Vec<String>>,
    /// Whether the object of a name was not found.
    pub lost: bool,
}

impl Externals {
    /// Look for the signals that the units of `design` name, which `lowered`
    /// has with the ways into their blocks.
    pub fn new(design: &Design, lowered: &[Arc<Lowered>]) -> Self {
        let mut out = Self::default();
        let is = |g: &crate::design::Global| matches!(g.origin, GlobalOrigin::External(_));
        let any = design.units.iter().any(|d| d.unit.globals.iter().any(is));
        let Some(top) = design.top.filter(|_| any) else {
            return out;
        };
        for (d, l) in design.units.iter().zip(lowered) {
            let mut paths: Vec<String> = Vec::with_capacity(l.steps.len());
            // A block stands after the one around it.
            for (r, s) in d.unit.regions.iter().zip(&l.steps) {
                let around = r.parent.map_or("", |p| paths[p.index()].as_str());
                paths.push(format!("{around}{}", s.path));
            }
            out.paths.push(paths);
        }
        let mut names: Vec<Option<Names<'_>>> = design.units.iter().map(|_| None).collect();
        let root = crate::elab::root_path(&design.units[top.index()].unit.entity);
        for d in &design.units {
            let mut known = FastMap::default();
            for (g, x) in (0..).map(GlobalId).zip(&d.unit.globals) {
                let is_signal =
                    matches!(x.kind, ObjectKind::Port { .. } | ObjectKind::Signal { .. });
                if !is_signal || !is(x) {
                    continue;
                }
                let at = match &x.origin {
                    GlobalOrigin::External(Known::Known(path)) => {
                        find(design, &out.paths, &mut names, (top.index(), &root), path)
                    }
                    _ => None,
                };
                match at {
                    Some(at) => _ = known.insert(g, at),
                    None => out.lost = true,
                }
            }
            out.known.push(known);
        }
        out
    }

    /// The signal of the entry `g` of the unit `unit`, if it is one of an
    /// external name.
    pub fn get(&self, unit: usize, g: GlobalId) -> Option<&At> {
        self.known.get(unit)?.get(&g)
    }

    pub fn of_unit(&self, unit: usize) -> impl Iterator<Item = (GlobalId, &At)> {
        let list = self.known.get(unit).into_iter().flatten();
        list.map(|(g, at)| (*g, at))
    }

    /// The paths of the instances of the units that are `wanted`, by unit.
    pub fn instances(&self, design: &Design, wanted: &[bool]) -> FastMap<usize, Vec<Arc<str>>> {
        let mut out: FastMap<usize, Vec<Arc<str>>> = FastMap::default();
        // A unit stands after those it instantiates.
        let mut leads = wanted.to_vec();
        for (i, d) in design.units.iter().enumerate() {
            leads[i] |= d.children.iter().any(|c| leads[c.index()]);
        }
        let Some(top) = design.top.filter(|t| leads[t.index()]) else {
            return out;
        };
        let root = crate::elab::root_path(&design.units[top.index()].unit.entity);
        let mut todo = vec![(top.index(), root)];
        while let Some((i, path)) = todo.pop() {
            let d = &design.units[i];
            // What stands in place of the statements is not known.
            if !is_foreign(&d.unit) {
                for x in &d.unit.instances {
                    if let Binding::Unit { unit: child, .. } = &x.binding
                        && let child = d.children[child.index()].index()
                        && leads[child]
                    {
                        let region = &self.paths[i][x.region.index()];
                        todo.push((child, format!("{path}{region}:{}", x.label)));
                    }
                }
            }
            if wanted[i] {
                out.entry(i).or_default().push(path.into());
            }
        }
        out
    }
}

/// The signal at `path`. The text between two colons need not be a whole
/// label: an extended identifier and a character literal can have one.
fn find<'a>(
    design: &'a Design,
    paths: &[Vec<String>],
    names: &mut [Option<Names<'a>>],
    (mut unit, root): (usize, &str),
    path: &str,
) -> Option<At> {
    let mut rest = path.strip_prefix(root)?;
    loop {
        let d = &design.units[unit];
        let of = names[unit].get_or_insert_with(|| Names::new(design, unit, &paths[unit]));
        let colons = rest.match_indices(':').map(|(i, _)| i);
        let below = (colons.clone().skip(1))
            .find_map(|i| of.instances.get(&rest[..i]).map(|child| (i, *child)));
        if let Some((i, child)) = below {
            (unit, rest) = (child, &rest[i..]);
            continue;
        }
        let object = colons.into_iter().find_map(|i| {
            let region = *of.regions.get(&rest[..i])?;
            of.signals.get(&(region, &rest[i + 1..])).copied()
        })?;
        debug_assert!(object.index() < d.unit.objects.len());
        return Some(At {
            unit,
            object,
            instance: path[..path.len() - rest.len()].into(),
            mode: of.modes.get(&object).copied(),
        });
    }
}

impl<'a> Names<'a> {
    fn new(design: &'a Design, i: usize, paths: &[String]) -> Self {
        let d = &design.units[i];
        let unit = &*d.unit;
        let mut modes = FastMap::default();
        modes.extend(unit.ports.iter().map(|p| (p.object, p.mode)));
        for r in &unit.regions {
            if let RegionKind::Block { ports, .. } = &r.kind {
                modes.extend(ports.iter().map(|p| (p.object, p.mode)));
            }
        }
        let name = |n: &'a Name| n.as_str();
        let signals = (0..).map(ObjectId).zip(&unit.objects).filter(|(_, o)| {
            o.package.is_none()
                && matches!(o.kind, ObjectKind::Port { .. } | ObjectKind::Signal { .. })
        });
        let signals = signals
            .map(|(i, o)| ((o.region, name(&o.name)), i))
            .collect();
        let instances = unit.instances.iter().filter_map(|x| match &x.binding {
            Binding::Unit { unit: child, .. } => Some((
                format!("{}:{}", paths[x.region.index()], x.label),
                d.children[child.index()].index(),
            )),
            _ => None,
        });
        Self {
            regions: paths.iter().cloned().zip((0..).map(RegionId)).collect(),
            instances: instances.collect(),
            signals,
            modes,
        }
    }
}
