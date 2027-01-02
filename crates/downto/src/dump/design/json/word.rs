//! The JSON form of the words of a design, by the same rule from the types
//! of [`crate::word`].
use super::{Json, Put};
use crate::design::{self, Design, DesignUnit};
use crate::word::*;

/// Print the words of `report` as one line of JSON in the canonical form of
/// the format. It has the types of [`crate::word`] by the rule of
/// [`design_json`](super::design_json). A unit has the unit of the design,
/// whole, as its member `design`, and its other members refer to that. The
/// table `signals` is `null` where `pending` lists it, and a unit without
/// anonymous signals has no member `anonymous`.
pub fn word_json(report: &WordReport) -> String {
    let WordReport {
        design,
        units,
        diagnostics: _,
    } = report;
    let Design {
        files,
        configuration,
        units: of,
        top,
    } = design;
    let mut j = Json {
        out: String::new(),
        spans: &[],
    };
    let version = Version;
    let units: Vec<Pair<'_>> = of.iter().zip(units).map(|(d, w)| Pair(d, w)).collect();
    j.out.push('{');
    j.member("format", FORMAT);
    j.member("version", &VERSION);
    j.member("design", &version);
    j.member("files", files);
    j.member("configuration", configuration);
    j.member("top", top);
    j.member("units", &units);
    j.out.push_str("}\n");
    j.out
}

/// The format and version that the parts of the design have.
struct Version;

impl Put for Version {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        j.out.push('{');
        j.member("format", design::FORMAT);
        j.member("version", &design::VERSION);
        j.out.push('}');
    }
}

/// A unit of the design with its words.
struct Pair<'d>(&'d DesignUnit, &'d WordUnit);

impl Put for Pair<'_> {
    fn put<'a>(&'a self, j: &mut Json<'a>) {
        let WordUnit {
            types,
            states,
            exprs,
            items,
            signals,
            processes,
            anonymous,
            refusals,
            pending,
        } = self.1;
        j.out.push('{');
        // This sets the places, which the words share.
        j.member("design", self.0);
        j.member("types", types);
        j.member("states", states);
        j.member("exprs", exprs);
        j.member("items", items);
        if signals.is_empty() && pending.contains(&Part::Signals) {
            j.member("signals", &None::<bool>);
        } else {
            j.member("signals", signals);
        }
        j.member("processes", processes);
        if !anonymous.is_empty() {
            j.member("anonymous", anonymous);
        }
        j.member("refusals", refusals);
        j.member("pending", pending);
        j.out.push('}');
    }
}

ids!(StateId, ItemId, RefusalId, AnonymousId);

structs! {
    Anonymous { of, object, outcome }
    State { variable, part, ty, process, span }
    Expr { ty, kind, span, call }
    Arm { condition, value }
    Alternative { choices, value }
    Target { of, part }
    Item { process, target, ty, kind, start, delay, settled, spans }
    Clock { edge, data, driven, span }
    Edge { clock, direction, from, to }
    Initial { value, given }
    Delay { after, mechanism }
    Signal { signal, sources, forced, resolution }
    Forced { driving, effective }
    Merge { value, next }
    Process { outcome, assertions, early }
    EarlyRead { variable, read, assigned }
    Refusal { of, reason, span, message, unknown, drivers }
}

enums! {
    Part { Signals;; }
    ExprKind {
        Hold;
        Design, State;
        Select { arms, otherwise }, Case { matching, selector, alternatives },
        Update { base, part, value }
    }
    Step {; Index, Slice, Field; }
    Driven {; Object, Global, State; }
    ItemKind {
        ;;
        Assign { data }, Register { asynchronous, clocks, initial },
        Latch { enable, data, initial }, Tristate { enable, data, off }
    }
    EdgeDirection { Rising, Falling;; }
    Off { HighImpedance, Null;; }
    Start { Run; Wait; }
    Mechanism { Transport;; Inertial { reject } }
    Source {
        Unknown;
        Item, Process;
        Block { region, connection }, Instance { instance, connection }, External { instance, by }
    }
    Rule {
        Unresolved, Resolved;
        Elements, Fields, Refused;
        Function { function, values, merges }
    }
    Outcome {; Items, Refused; }
    Associated {;; Block { region, connection }, Instance { instance, connection } }
    Assignment {; Items, Refused; }
    Refused {; Process, Signal, Instance, Block, Anonymous; }
    Reason {
        Unknown, Postponed, Foreign, SideEffect, Force, Attribute, Type, Wait, Loop, Limit, Delay,
        Disconnection, Clock, Sensitivity, Unsettled, StateMix, StoredOff, Activity, Resolution;;
    }
}
