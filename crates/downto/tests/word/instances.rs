//! The anonymous signals of actuals, and the instances and blocks that are
//! refused (WS-11).
use super::*;
use downto::design::{ObjectId, ProcessId};
use downto::word::{AnonymousId, Assignment, Associated, Start};

/// The anonymous signals of `report` with items and those refused by reason,
/// and the instances and blocks refused by reason.
pub fn counted(report: &WordReport) -> [Counts<'static>; 2] {
    let mut counts = [Counts::new(), Counts::new()];
    for w in &report.units {
        let with = |a: &&downto::word::Anonymous| matches!(a.outcome, Assignment::Items(_));
        let n = w.anonymous.iter().filter(with).count();
        if n > 0 {
            *counts[0].entry("items").or_default() += n;
        }
        for r in &w.refusals {
            let of = match r.of {
                Refused::Anonymous(_) => 0,
                Refused::Instance(_) | Refused::Block(_) => 1,
                Refused::Process(_) | Refused::Signal(_) => continue,
            };
            *counts[of].entry(r.reason.word()).or_default() += 1;
        }
    }
    counts
}

/// Check the anonymous signals of a unit, and give the number of those that
/// are refused, which stand after `refused` others.
pub fn check(
    d: &DesignUnit,
    w: &WordUnit,
    refused: usize,
    warnings: &HashSet<(usize, usize, &str)>,
    used: &mut [bool],
) -> usize {
    let u = &d.unit;
    let mut next = refused;
    let mut seen = HashSet::new();
    let has_warning = |r: &downto::word::Refusal| {
        let at = d.span(r.span);
        let key = (at.start, at.end, r.reason.code());
        assert!(warnings.contains(&key), "no warning: {}", r.message);
        assert!(!r.message.is_empty() && r.drivers.is_empty());
    };
    for (i, a) in w.anonymous.iter().enumerate() {
        assert!(seen.insert(a.of), "two signals for {:?}", a.of);
        let (list, region, at) = match a.of {
            Associated::Block { region, connection } => {
                let r = &u.regions[region.index()];
                let design::RegionKind::Block { connections, .. } = &r.kind else {
                    panic!("{a:?}");
                };
                (connections, r.parent.unwrap(), connection)
            }
            Associated::Instance { instance, connection } => {
                let x = &u.instances[instance.index()];
                (&x.connections, x.region, connection)
            }
        };
        let c = &list[at as usize];
        assert!(c.actual.is_some() && c.conversions.is_empty());
        assert_eq!(a.object.region, region);
        assert!(matches!(a.object.kind, ObjectKind::Signal { guarded: None, .. }));
        let ty = *a.object.ty.known().unwrap();
        assert!(ty.index() < u.types.len() + w.types.len());
        match &a.outcome {
            Assignment::Items(list) => {
                for item in list {
                    assert_eq!(item.process, ProcessId((u.processes.len() + i) as u32));
                    let o = ObjectId((u.objects.len() + i) as u32);
                    assert_eq!(item.target.of, Driven::Object(o));
                    assert_eq!((&item.start, item.delay), (&Start::Run, None));
                    assert!(matches!(
                        item.kind,
                        ItemKind::Assign { .. } | ItemKind::Tristate { .. }
                    ));
                    assert!(item.ty == ty || !item.target.part.is_empty());
                    let mut below = Vec::new();
                    item.operands(&mut below);
                    below.iter().for_each(|x| used[x.index()] = true);
                }
            }
            Assignment::Refused(r) => {
                assert_eq!(r.index(), next);
                next += 1;
                let r = &w.refusals[r.index()];
                assert_eq!(r.of, Refused::Anonymous(AnonymousId(i as u32)));
                has_warning(r);
            }
        }
    }
    let others = w.refusals.iter();
    let others = others.filter(|r| matches!(r.of, Refused::Instance(_) | Refused::Block(_)));
    let mut of = HashSet::new();
    others.for_each(|r| {
        assert!(of.insert(r.of), "{:?} is refused twice", r.of);
        has_warning(r);
    });
    next - refused
}

/// How many instances and blocks are refused.
pub fn refused(w: &WordUnit) -> usize {
    let is = |r: &&downto::word::Refusal| matches!(r.of, Refused::Instance(_) | Refused::Block(_));
    w.refusals.iter().filter(is).count()
}
