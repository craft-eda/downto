//! Conversions in the formal part of a subprogram call's associations
//! (LRM 1076-2008 6.5.7.1). A formal part written as a function call or a
//! type conversion of the formal designator converts what flows from the
//! formal back to the actual, so it is allowed only for a formal of mode
//! out, inout, buffer or linkage whose actual is not open.
//!
//! Typing defers a call with such a formal part as a whole (`formal`). The
//! rule is checked after the arena is typed, against every subprogram the
//! call's name may denote: a formal part is reported only when each of
//! them that has a parameter of the designator's name forbids the
//! conversion, so the report holds whichever of them is called. A name
//! that denotes something other than a subprogram declaration, or a
//! designator no candidate declares, is left alone.
use super::code;
use super::engine::Engine;
use super::model::{Deferral, Fact, Issue};
use super::stmt::{self, mode_word};
use crate::base::Name;
use crate::hir::{Actual, Assoc, DeclKind, Expr, ExprId, Mode};
use crate::resolve::{Def, Res};

/// Why a conversion in the formal part is not allowed for one candidate.
enum Verdict {
    /// The candidate has no parameter of the designator's name.
    Absent,
    Allowed,
    Forbidden(String),
}

impl Engine<'_> {
    /// Report the conversions in the formal parts of the calls of this
    /// arena that LRM 6.5.7.1 does not allow. One pass over the arena's
    /// expressions, visiting only calls typing deferred for their formal
    /// parts.
    pub(super) fn formal_conversions(&mut self) {
        for i in 0..self.src.len() {
            if !matches!(
                self.out.facts.get(i),
                Some(Fact::Deferred(Deferral::Formal))
            ) {
                continue;
            }
            let e = ExprId(i as u32);
            let Expr::Apply { prefix, args } = self.src.expr(e).clone() else {
                continue;
            };
            let Some(candidates) = self.formal_candidates(prefix) else {
                continue;
            };
            for a in &args {
                let Some(f) = a.formal else { continue };
                let Some((converter, designator)) = self.conversion_form(f) else {
                    continue;
                };
                if let Some(why) =
                    self.formal_conversion_forbidden(&candidates, a, converter, &designator)
                {
                    self.out.issues.push(Issue {
                        code: code::ACTUAL,
                        expr: f,
                        message: why,
                    });
                }
            }
        }
    }

    /// The subprogram declarations the name of a call may denote; None
    /// when any of them is not known to be one.
    fn formal_candidates(&mut self, prefix: ExprId) -> Option<Vec<crate::resolve::DeclKey>> {
        let defs: Vec<Def> = match self.res.get(&prefix)? {
            Res::Def(d) => vec![d.clone()],
            Res::Overloaded(list) => list.to_vec(),
            _ => return None,
        };
        defs.into_iter()
            .map(|d| match d {
                Def::Decl(k)
                    if matches!(
                        stmt::kind_of(self.db, &k),
                        Some(DeclKind::Subprogram { .. })
                    ) =>
                {
                    Some(k)
                }
                _ => None,
            })
            .collect()
    }

    /// A formal part `f(x)` or `t(x)`: the function name or type mark and
    /// the designator `x`, a simple name.
    fn conversion_form(&self, f: ExprId) -> Option<(ExprId, Name)> {
        let Expr::Apply { prefix, args } = self.src.expr(f) else {
            return None;
        };
        let [
            Assoc {
                formal: None,
                actual: Actual::Expr(x),
            },
        ] = args.as_slice()
        else {
            return None;
        };
        if !matches!(
            self.src.expr(*prefix),
            Expr::Name(_) | Expr::Selected { .. }
        ) {
            return None;
        }
        match self.src.expr(*x) {
            Expr::Name(n) => Some((*prefix, n.clone())),
            _ => None,
        }
    }

    /// Why the conversion of `designator` in the formal part of `a` is
    /// forbidden for every candidate that declares a parameter of that
    /// name, if it is.
    fn formal_conversion_forbidden(
        &mut self,
        candidates: &[crate::resolve::DeclKey],
        a: &Assoc,
        converter: ExprId,
        designator: &Name,
    ) -> Option<String> {
        let converter_name = match self.src.expr(converter) {
            Expr::Name(n)
            | Expr::Selected {
                suffix: Some(n), ..
            } => Some(n.clone()),
            _ => None,
        };
        let mut reason = None;
        for k in candidates {
            let formals = self.formals(k);
            // `x(i) => ...` names an element of an array parameter x, not
            // a conversion.
            if converter_name
                .as_ref()
                .is_some_and(|c| formals.iter().any(|f| f.name.as_ref() == Some(c)))
            {
                return None;
            }
            let verdict = match formals.iter().find(|f| f.name.as_ref() == Some(designator)) {
                None => Verdict::Absent,
                Some(_) if matches!(a.actual, Actual::Open) => Verdict::Forbidden(format!(
                    "a conversion in the formal part of {designator} needs an actual, not open (LRM 6.5.7.1)"
                )),
                Some(f) if f.mode == Mode::In => Verdict::Forbidden(format!(
                    "a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and {designator} is of mode {} (LRM 6.5.7.1)",
                    mode_word(f.mode)
                )),
                Some(_) => Verdict::Allowed,
            };
            match verdict {
                Verdict::Absent => {}
                Verdict::Allowed => return None,
                Verdict::Forbidden(why) => reason = reason.or(Some(why)),
            }
        }
        reason
    }
}
