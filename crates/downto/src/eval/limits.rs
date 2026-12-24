//! The expressions that typing left at one of its limits (DT0418): an
//! expression nested more deeply than typing follows, a chain of more
//! attributes of prefixes than it follows, or one of an arena whose
//! candidate checks exceeded their budget. Typing defers such an
//! expression without a diagnostic, and evaluation, which needs its
//! typing, cannot give its value: each is reported once, as a warning at
//! the outermost expression deferred.

use super::ops::code;
use super::{Issue, Severity};
use crate::base::FastSet;
use crate::db::{Db, Project};
use crate::hir::{self, ExprId};
use crate::infer::{Deferral, Fact, infer_arena};
use crate::resolve::Arena;

/// The warnings for the expressions of `arena` that typing deferred at a
/// limit, outermost first in expression order.
pub(super) fn typing_limits(db: &dyn Db, project: Project, arena: Arena) -> Vec<Issue> {
    let infer = infer_arena(db, project, arena);
    let at_limit = |f: &Fact| matches!(f, Fact::Deferred(Deferral::Depth | Deferral::Budget));
    if !infer.facts.iter().any(at_limit) {
        return Vec::new();
    }
    let (decls, body);
    let exprs: &[hir::Expr] = match arena {
        Arena::Unit(u) => {
            decls = hir::decl_exprs(db, u);
            &decls.exprs
        }
        Arena::Body(b) => {
            body = hir::body(db, b);
            &body.exprs
        }
    };
    let deferred = |e: ExprId| infer.facts.get(e.0 as usize).is_some_and(at_limit);
    // The expressions inside another: those with a parent.
    let mut kids = Vec::new();
    let mut inner: FastSet<ExprId> = FastSet::default();
    for x in exprs {
        kids.clear();
        crate::infer::expr_children(x, &mut kids);
        inner.extend(kids.iter().copied());
    }
    // From each outermost expression down, with whether an enclosing
    // expression is deferred at a limit already: a deferred expression
    // that none encloses is reported, and nothing inside it, its ranges
    // and their bounds included.
    let mut outermost = Vec::new();
    let mut stack: Vec<(ExprId, bool)> = (0..exprs.len() as u32)
        .map(ExprId)
        .filter(|e| !inner.contains(e))
        .map(|e| (e, false))
        .collect();
    let mut seen: FastSet<ExprId> = FastSet::default();
    while let Some((e, covered)) = stack.pop() {
        if !seen.insert(e) {
            continue;
        }
        let here = deferred(e);
        if here && !covered {
            outermost.push(e);
        }
        kids.clear();
        if let Some(x) = exprs.get(e.0 as usize) {
            crate::infer::expr_children(x, &mut kids);
        }
        stack.extend(kids.iter().map(|&k| (k, covered || here)));
    }
    outermost.sort_unstable();
    outermost
        .into_iter()
        .map(|e| {
            let budget = matches!(
                infer.facts.get(e.0 as usize),
                Some(Fact::Deferred(Deferral::Budget))
            );
            Issue {
                code: code::TYPING_LIMIT,
                severity: Severity::Warning,
                expr: e,
                message: if budget {
                    "not evaluated: typing of this expression exceeded the budget of candidate checks of its design unit or body"
                        .to_owned()
                } else {
                    format!(
                        "not evaluated: this expression nests too deeply for typing to follow, more than {} levels, in a chain of more than {} indexed names, slices, calls or selected names, or in a chain of more than {} 'BASE, 'SUBTYPE or 'ELEMENT attributes",
                        crate::infer::MAX_DEPTH,
                        crate::infer::MAX_POSTFIX,
                        crate::infer::MAX_PREFIX_DEPTH + 1
                    )
                },
                related: None,
            }
        })
        .collect()
}
