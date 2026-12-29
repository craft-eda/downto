//! Drivers that a process turns off (WS-10): by an assignment of `null`, which
//! a guarded assignment makes while its guard is FALSE (LRM 10.5.2.2, 11.6).
//!
//! A run leaves such a driver with an entry that stands for its being off, on
//! some of the paths of its value. A signal of kind `register` with this driver
//! alone keeps its value then, so there the entry is a hold, and the item a latch
//! or register. In any other case the driver takes no part in the resolution
//! (LRM 14.7.3.2), and the item is a three-state driver.
use super::process::{Held, Outcome, Run};
use super::register::Kept;
use super::stored::HOLD;
use super::{Faults, Lower, OFF, later};
use crate::design::{self, ExprId, ProcessId, Value};
use crate::word::model::{Arm, ExprKind, ItemKind, Off, Reason};

impl<'a> Lower<'a> {
    /// Look at each signal whose driver one of the runs `all` leaves off. Where it
    /// keeps its value, that is what it had before the run.
    pub(super) fn kept_when_off(
        &mut self,
        run: &mut Run<'a>,
        id: ProcessId,
        mut all: Vec<&mut Outcome>,
        faults: &mut Faults<'_>,
    ) {
        for i in 0..run.signals.len() {
            if !run.signals[i] {
                continue;
            }
            let mut is_off = false;
            for o in &all {
                if let Held::Value(x) = o.slots[i].held {
                    let Some(tree) = self.tree(run, x, faults) else {
                        return;
                    };
                    is_off |= tree.iter().any(|x| self.is_off(*x));
                }
            }
            if !is_off {
                continue;
            }
            let atom = &run.atoms.list[i];
            if !self.keeps_when_off(id, atom.of, &atom.part) {
                run.off.insert(i);
                continue;
            }
            if all.iter().any(|o| o.slots[i].delay.flatten().is_some()) {
                let message = format!(
                    "{} keeps its value while its driver is off, which can remove a value that \
                     is still to come after a delay (LRM 10.5.2.2, 14.7.3.2)",
                    self.name_of(run, i)
                );
                faults.add(Reason::Delay, atom.span, message);
            }
            let hold = self.hold(run, i);
            for o in &mut all {
                if let Held::Value(x) = o.slots[i].held {
                    let is = |lower: &Self, x: ExprId| lower.is_off(x);
                    let Some(x) = self.holding(run, x, hold, &is, faults) else {
                        return;
                    };
                    o.slots[i].held = match x == hold {
                        true => Held::Before,
                        false => Held::Value(x),
                    };
                }
            }
        }
    }

    /// The three-state driver that the atom `i` is, which the runs `outcomes`
    /// leave with `values`. None with a fault.
    pub(super) fn tristate(
        &mut self,
        run: &mut Run<'a>,
        i: usize,
        outcomes: &[Outcome],
        values: &[ExprId],
        faults: &mut Faults<'_>,
    ) -> Option<ItemKind> {
        let x = values[0];
        let span = run.atoms.list[i].span;
        let name = self.name_of(run, i);
        if values.iter().any(|v| *v != x) {
            if run.edges.list.iter().any(|e| e.guard.is_some()) {
                let message = format!(
                    "the guard has an edge, so that the driver of {name} is on for one cycle \
                     alone, and the signal does not keep its value by itself"
                );
                faults.add(Reason::Clock, span, message);
            } else if self.mixes(run, x, outcomes, true, faults)? {
                self.mixed(run, i, x, faults);
            } else {
                let message = format!("an edge decides whether the driver of {name} is off");
                faults.add(Reason::StoredOff, span, message);
            }
            return None;
        }
        if self.reads_of(run, x) & HOLD != 0 {
            let message = format!(
                "the driver of {name} is off on one path of the process and keeps what it has on \
                 another one"
            );
            faults.add(Reason::StoredOff, span, message);
            return None;
        }
        let ty = self.types.of(run.atoms.list[i].shape);
        let off = self.entry(&mut run.entries, ty, ExprKind::Design(OFF), span);
        let tree = self.tree(run, x, faults)?;
        let kept = self.keeping(&tree, off);
        let in_part = |x: &ExprId| {
            matches!(&self.out.exprs[x.index()].kind,
                ExprKind::Update { base, .. } if kept[base] != Kept::Nothing)
        };
        if tree.iter().any(in_part) {
            later(faults, span, "a driver that is off in some elements");
            return None;
        }
        let arm = match kept[&x] {
            Kept::Paths => self.tail(run, &tree, &kept, x, (x, 0), off)?,
            // It is off on every path. The data is never assigned.
            _ => {
                let Some(boolean) = self.boolean() else {
                    let what = "a driver that is always off in a design unit without the type \
                                BOOLEAN";
                    later(faults, span, what);
                    return None;
                };
                let mut value = |lower: &mut Self, ty, v| {
                    let kind = ExprKind::Design(design::ExprKind::Value(v));
                    lower.entry(&mut run.entries, ty, kind, span)
                };
                let condition = value(self, boolean, Value::Integer(0));
                let initial = self.initial(run, i, faults)?.value;
                let kind = ExprKind::Design(design::ExprKind::Value(initial));
                Arm {
                    condition,
                    value: self.entry(&mut run.entries, ty, kind, span),
                }
            }
        };
        Some(ItemKind::Tristate {
            enable: arm.condition,
            data: arm.value,
            off: Off::Null,
        })
    }
}
