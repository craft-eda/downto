//! Chains of declarations. An evaluator that evaluates the declarations of
//! its arena when they are read, and not in their order, evaluates one inside
//! the evaluation of the one that names it: a constant that names the one
//! before it, and so on, would take native stack for each. Once evaluations
//! nest [`DEEP`] declarations, what the next one names, directly or by way of
//! others, is evaluated first, the earliest first.
use super::super::order::Data;
use super::*;
use crate::base::FastSet;

/// How many declarations deep the next one is evaluated after those it names.
pub(super) const DEEP: u32 = 8;

impl Ev<'_> {
    /// Before the declaration `d` of this arena is evaluated.
    pub(super) fn ahead(&mut self, d: DeclId) {
        // The parts of a library are elaborated in the order of their
        // declarations, and each read that waits for another part counts.
        if self.library.is_some() {
            return;
        }
        let mut found = self.unevaluated(d);
        found.sort_unstable();
        // Each then finds those it names evaluated, and nests no further.
        let declaring = std::mem::replace(&mut self.declaring, 0);
        for x in found {
            let _ = self.own_decl(x);
        }
        self.declaring = declaring;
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
