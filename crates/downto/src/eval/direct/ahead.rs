//! Chains of declarations. An evaluator that evaluates the declarations of
//! its arena when they are read, and not in their order, evaluates one inside
//! the evaluation of the one that names it: a constant that names the one
//! before it, and so on, would take native stack for each. Once evaluations
//! nest [`DEEP`] declarations, what the next one names, directly or by way of
//! others, is evaluated first, the earliest first.
//!
//! A name does not always read the value of what it names: the right operand
//! of a short-circuit operator can be left out (LRM 9.2.2), and the prefix of
//! an attribute can be asked for its subtype alone. So what a declaration
//! reports when it is evaluated ahead is held, and joins the issues at the
//! first read of the declaration, as if it were evaluated there. What nothing
//! reads leaves no trace.
use super::super::order::Data;
use super::*;
use crate::base::{FastMap, FastSet};

/// How many declarations deep the next one is evaluated after those it names.
pub(super) const DEEP: u32 = 8;

#[cfg(test)]
thread_local! {
    /// Evaluate each declaration where it is read, to compare with.
    pub(crate) static AHEAD_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What the declarations evaluated ahead reported and wrote, until a read.
#[derive(Default)]
pub(super) struct Ahead {
    held: FastMap<DeclId, Held>,
    /// While a declaration is evaluated ahead, or for one that is: those with
    /// something held that it read.
    reads: Option<FastSet<DeclId>>,
}

/// What evaluating one declaration left. A read of another one with something
/// held stands among the issues, at its place, as [`read`] writes it.
struct Held {
    issues: Vec<Issue>,
    effects: Vec<(DeclId, Arc<[super::super::Effect]>)>,
    reads: Vec<DeclId>,
}

/// What the evaluation of a declaration set apart is put back with.
pub(super) struct Outer {
    issues: Vec<Issue>,
    effects: Vec<(DeclId, Arc<[super::super::Effect]>)>,
    reads: Option<FastSet<DeclId>>,
}

/// The code of an issue that stands for the read of a declaration.
const READ: &str = "";

fn read(d: DeclId) -> Issue {
    Issue {
        code: READ,
        severity: super::super::Severity::Warning,
        expr: ExprId(d.0),
        message: String::new(),
        related: None,
    }
}

impl Ev<'_> {
    /// Before the declaration `d` of this arena is evaluated.
    pub(super) fn ahead(&mut self, d: DeclId) {
        #[cfg(test)]
        if AHEAD_OFF.get() {
            return;
        }
        // The parts of a library are elaborated in the order of their
        // declarations, and each read that waits for another part counts.
        if self.library.is_some() {
            return;
        }
        let mut found = self.unevaluated(d);
        found.sort_unstable();
        // Each then finds those it names evaluated, and nests no further.
        let declaring = std::mem::replace(&mut self.declaring, 0);
        let reads = self.ahead.reads.replace(FastSet::default());
        let issues = std::mem::take(&mut self.issues);
        for x in found {
            let _ = self.own_decl(x);
        }
        self.issues = issues;
        self.ahead.reads = reads;
        self.declaring = declaring;
    }

    /// Before the declaration `d` is evaluated: when that is ahead, or for one
    /// evaluated ahead, set what others left apart from what it leaves.
    pub(super) fn set_apart(&mut self, d: DeclId) -> Option<Outer> {
        self.ahead.held.remove(&d);
        self.ahead.reads.as_ref()?;
        Some(Outer {
            issues: std::mem::take(&mut self.issues),
            effects: std::mem::take(&mut self.effects),
            reads: self.ahead.reads.replace(FastSet::default()),
        })
    }

    /// Hold what the evaluation of `d` left since [`Self::set_apart`], and
    /// note that the declaration around it read `d`.
    pub(super) fn hold_back(&mut self, d: DeclId, outer: Outer) {
        let issues = std::mem::replace(&mut self.issues, outer.issues);
        let effects = std::mem::replace(&mut self.effects, outer.effects);
        let reads = std::mem::replace(&mut self.ahead.reads, outer.reads);
        let mut reads: Vec<DeclId> = reads.into_iter().flatten().collect();
        reads.sort_unstable();
        if !(issues.is_empty() && effects.is_empty() && reads.is_empty()) {
            let held = Held {
                issues,
                effects,
                reads,
            };
            self.ahead.held.insert(d, held);
            self.read_ahead(d);
        }
    }

    /// The evaluated declaration `d` is read: what is held for it is reported,
    /// or where the reader is itself evaluated ahead, is when that is read.
    pub(super) fn read_ahead(&mut self, d: DeclId) {
        if !self.ahead.held.contains_key(&d) {
            return;
        }
        if let Some(reads) = &mut self.ahead.reads {
            if reads.insert(d) {
                self.issues.push(read(d));
            }
            return;
        }
        // What is left to do, last first. A read whose issues the reader
        // dropped, as of a probe, is one of its `reads` alone, and drops them.
        enum Left {
            Read(DeclId, bool),
            Issue(Issue),
            Effects(Vec<(DeclId, Arc<[super::super::Effect]>)>),
        }
        let mut left = vec![Left::Read(d, true)];
        while let Some(next) = left.pop() {
            match next {
                Left::Read(d, kept) => {
                    let Some(h) = self.ahead.held.remove(&d) else {
                        continue;
                    };
                    left.push(Left::Effects(h.effects));
                    left.extend(h.reads.into_iter().rev().map(|d| Left::Read(d, false)));
                    for i in h.issues.into_iter().rev() {
                        if i.code == READ {
                            left.push(Left::Read(DeclId(i.expr.0), kept));
                        } else if kept {
                            left.push(Left::Issue(i));
                        }
                    }
                }
                Left::Issue(i) => {
                    let same =
                        |o: &Issue| o.code == i.code && o.expr == i.expr && o.message == i.message;
                    if !self.issues.iter().any(same) {
                        self.issues.push(i);
                    }
                }
                Left::Effects(mut e) => self.effects.append(&mut e),
            }
        }
    }

    /// The declarations of this arena not evaluated yet that `d` names, those
    /// they name, and so on. A declaration names those before it only.
    fn unevaluated(&self, d: DeclId) -> Vec<DeclId> {
        let Own::Lazy(slots) = &self.own else {
            return Vec::new();
        };
        let data = Data::of(self.db, self.root);
        let mut seen: FastSet<DeclId> = FastSet::default();
        let mut out = Vec::new();
        let mut todo = vec![d];
        while let Some(at) = todo.pop() {
            self.db.note_steps("declaration evaluated ahead", 1);
            let mut roots = Vec::new();
            data.roots(at, &mut roots);
            for e in hir::expr_trees(|e| data.expr(e), roots) {
                let Some(Res::Def(Def::Decl(k))) = self.root_cx.res_of(e) else {
                    continue;
                };
                if k.arena != self.root || k.instance.is_some() {
                    continue;
                }
                let Some(x) = self.root_cx.table.find(k) else {
                    continue;
                };
                if x < at && matches!(slots.get(x.0 as usize), Some(Slot::Todo)) && seen.insert(x) {
                    out.push(x);
                    todo.push(x);
                }
            }
        }
        out
    }
}
