//! The deviations of expression typing (decision 0033): forms downto
//! accepts although the literal text of IEEE 1076-2008 excludes them. Each
//! is reported with the code of its row of [`crate::base::strict::TABLE`]
//! in every mode; the API gives it its severity in the session's mode.
//!
//! A deviation never changes a fact: it is recorded beside the facts, not
//! as an error of the expression, so the expression is typed, classified
//! and evaluated alike in both modes.
//!
//! The classification of static expressions counts a qualified expression
//! or type conversion whose type mark is not fully constrained as static
//! by its operand (DT0903), and an array or record subtype whose constraint
//! is imposed on a type mark that is already constrained as static by its
//! constraints and its mark (DT0913). Telling where either matters needs
//! the literal classification of the places that require a static
//! expression, which [`strict_static_query`] computes for strict mode
//! alone, so default mode pays nothing for it.
use super::engine::Engine;
use super::model::Issue;
use super::staticness::{Reading, Stat, Static};
use crate::base::strict;
use crate::db::{Db, Project, SourceFile};
use crate::hir::{BodyKey, ExprId};
use crate::index::FileAstId;
use std::sync::Arc;

/// A place that requires a static expression, range or subtype and whose
/// class satisfies it, kept for the literal classification of strict mode.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StaticNeed {
    pub e: ExprId,
    pub want: Static,
    /// A discrete range rather than an expression.
    pub range: bool,
    pub what: &'static str,
    pub clause: &'static str,
}

impl Engine<'_> {
    /// Report a deviation at `e` without changing its fact.
    pub(super) fn deviation(&mut self, code: &'static str, e: ExprId, message: String) {
        debug_assert!(strict::row(code).is_some(), "{code} is not a deviation");
        self.out.issues.push(Issue {
            related: Vec::new(),
            code,
            expr: e,
            message,
        });
    }
}

/// The places of an arena whose static class rests on a qualified
/// expression or type conversion with a type mark that is not fully
/// constrained: read literally, LRM 9.4.2 i, j and 9.4.3 n, o make such
/// an expression not static (DT0903). Of the others, those whose class
/// rests on a subtype whose constraint is imposed on a type mark that is
/// already constrained: read literally, LRM 9.4.2 and 9.4.3 form static
/// array and record subtypes only from unconstrained types (DT0913).
#[salsa::tracked(returns(clone))]
pub fn strict_static_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<[Issue]> {
    db.note_execution("strict_static");
    let arena = super::join(file, unit_ast, key);
    let inferred = super::infer_arena(db, project, arena);
    let mut out = Vec::new();
    if !inferred.static_needs.is_empty() {
        let mut s = Stat::lazy(db, project, arena);
        s.literal = Reading::Marks;
        // The classifier of the second reading is made for the first place
        // that passes the first, if any.
        let mut steps: Option<Stat> = None;
        for n in &inferred.static_needs {
            let got = if n.range { s.range(n.e) } else { s.expr(n.e) };
            if got == Static::Unknown {
                continue;
            }
            if got < n.want {
                let why = s
                    .why(n.e, n.want)
                    .map_or_else(String::new, |w| format!(", as {w}"));
                out.push(Issue {
                    related: Vec::new(),
                    code: strict::OPEN_MARK_STATIC,
                    expr: n.e,
                    message: format!(
                        "{} is {} only because a qualified expression or a conversion with a type mark that is not fully constrained counts as static by its operand{why}; read literally, LRM 9.4.2 i, j and 9.4.3 n, o make it not static (LRM {})",
                        n.what,
                        n.want.required(),
                        n.clause
                    ),
                });
                continue;
            }
            // DT0913: one report per place, and none where DT0903 is
            // reported.
            let t = steps.get_or_insert_with(|| {
                let mut t = Stat::lazy(db, project, arena);
                t.literal = Reading::SecondStep;
                t
            });
            let got = if n.range { t.range(n.e) } else { t.expr(n.e) };
            if got == Static::Unknown || got >= n.want {
                continue;
            }
            let why = t
                .why(n.e, n.want)
                .map_or_else(String::new, |w| format!(", as {w}"));
            out.push(Issue {
                related: Vec::new(),
                code: strict::SECOND_STEP_STATIC,
                expr: n.e,
                message: format!(
                    "{} is {} only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static{why}; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, {})",
                    n.what,
                    n.want.required(),
                    n.clause
                ),
            });
        }
    }
    // A place whose class downto leaves undecided, classified again with
    // external constant names not static: LRM 9.4.3 lists no external name
    // among the globally static primaries, and item f admits an alias only
    // of a name that is one (DT0912).
    if !inferred.static_unknown.is_empty() {
        let mut s = Stat::lazy(db, project, arena);
        s.literal = Reading::External;
        for n in &inferred.static_unknown {
            let got = if n.range { s.range(n.e) } else { s.expr(n.e) };
            if got != Static::None {
                continue;
            }
            let why = s
                .why(n.e, n.want)
                .map_or_else(String::new, |w| format!(", as {w}"));
            out.push(Issue {
                related: Vec::new(),
                code: strict::EXTERNAL_STATIC,
                expr: n.e,
                message: format!(
                    "{} depends on an external constant name, which downto accepts where a {} expression is required{why}; read literally, LRM 9.4.3 makes it not static (LRM {})",
                    n.what,
                    n.want.required(),
                    n.clause
                ),
            });
        }
    }
    out.into()
}
