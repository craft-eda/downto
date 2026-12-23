//! Conversions in the formal part of a subprogram call's associations
//! (LRM 1076-2008 6.5.7.1). A formal part written as a function call or a
//! type conversion of the formal designator converts what flows from the
//! formal back to the actual, so it is allowed only for a formal of mode
//! out, inout, buffer or linkage whose actual is not open, and never for a
//! signal or file parameter (LRM 4.2.2.3, 4.2.2.4). The conversion leads
//! from the formal's type to the actual's; for a formal of mode inout the
//! actual, after any conversion in the actual part, is also of the formal's
//! type, since data flows both ways.
//!
//! Typing defers a call with such a formal part as a whole (`formal`). The
//! rule is checked after the arena is typed, against every subprogram the
//! call's name may denote, through aliases and instances: a formal part is
//! reported only when each of them that has a parameter of the
//! designator's name forbids the conversion, so the report holds whichever
//! of them is called. A name that denotes anything else, a candidate typing
//! could not type, or a designator no candidate declares, is left alone, and
//! a type that typing cannot tell is never compared.
use super::code;
use super::engine::{Callee, Engine, Meaning};
use super::model::{Deferral, Fact, Issue};
use super::stmt::mode_word;
use crate::base::Name;
use crate::hir::{Actual, Assoc, Expr, ExprId, Mode, ObjectClass};
use crate::ty::{self, DeclTy, Overload, Profile, Ty};
use std::rc::Rc;

/// Why a conversion in the formal part is not allowed for one candidate.
enum Verdict {
    /// The candidate has no parameter of the designator's name.
    Absent,
    Allowed,
    Forbidden(String),
}

/// The types an actual part gives, where typing can tell them: the actual
/// designator's, and the value's that flows to the formal after any
/// conversion in the actual part.
#[derive(Default)]
struct ActualTypes {
    designator: Option<Ty>,
    inward: Option<Ty>,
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
                        related: Vec::new(),
                        code: code::ACTUAL,
                        expr: f,
                        message: why,
                    });
                }
            }
        }
    }

    /// The subprograms the name of a call may denote, an alias standing
    /// for the subprogram it denotes, and instances included; None when
    /// the name denotes anything else or a candidate could not be typed.
    fn formal_candidates(&mut self, prefix: ExprId) -> Option<Vec<Profile>> {
        let list: Vec<Rc<Callee>> = match &*self.meaning(prefix) {
            Meaning::Callees {
                list,
                partial: false,
            } if !list.is_empty() => list.clone(),
            _ => return None,
        };
        list.iter()
            .map(|c| match &c.ov {
                Overload::Decl(k) => match ty::decl_type(self.db, self.project, k) {
                    DeclTy::Subprogram(p) => Some(p),
                    _ => None,
                },
                Overload::Implicit(..) => None,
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
        candidates: &[Profile],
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
        for c in candidates {
            // `x(i) => ...` names an element of an array parameter x, not
            // a conversion.
            if converter_name
                .as_ref()
                .is_some_and(|n| c.params.iter().any(|p| p.name.as_ref() == Some(n)))
            {
                return None;
            }
            let verdict = match c
                .params
                .iter()
                .find(|p| p.name.as_ref() == Some(designator))
            {
                None => Verdict::Absent,
                Some(_) if matches!(a.actual, Actual::Open) => Verdict::Forbidden(format!(
                    "a conversion in the formal part of {designator} needs an actual, not open (LRM 6.5.7.1)"
                )),
                Some(p) if p.class == ObjectClass::Signal => Verdict::Forbidden(format!(
                    "signal parameter {designator} takes no conversion in its formal part (LRM 4.2.2.3)"
                )),
                Some(p) if p.class == ObjectClass::File => Verdict::Forbidden(format!(
                    "file parameter {designator} takes no conversion in its formal part (LRM 4.2.2.4)"
                )),
                Some(p) if p.mode == Mode::In => Verdict::Forbidden(format!(
                    "a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and {designator} is of mode {} (LRM 6.5.7.1)",
                    mode_word(p.mode)
                )),
                Some(p) => {
                    let formal = p.subtype.base.clone();
                    let mode = p.mode;
                    match self.conversion_types(converter, &formal, a, mode, designator) {
                        Some(why) => Verdict::Forbidden(why),
                        None => Verdict::Allowed,
                    }
                }
            };
            match verdict {
                Verdict::Absent => {}
                Verdict::Allowed => return None,
                Verdict::Forbidden(why) => reason = reason.or(Some(why)),
            }
        }
        reason
    }

    /// Why the types of an association with a conversion in its formal
    /// part do not fit (LRM 6.5.7.1), where typing can tell: the
    /// conversion leads from the formal's type to the actual designator's,
    /// and for a formal of mode inout or linkage the actual, after any
    /// conversion in the actual part, is of the formal's type.
    fn conversion_types(
        &mut self,
        converter: ExprId,
        formal: &Ty,
        a: &Assoc,
        mode: Mode,
        designator: &Name,
    ) -> Option<String> {
        if self.unknown(formal) {
            return None;
        }
        let Actual::Expr(x) = a.actual else {
            return None;
        };
        let both_ways = matches!(mode, Mode::Inout | Mode::Linkage);
        let actual = self.actual_types(x, both_ways);
        if let Some(t) = &actual.designator {
            let meaning = self.meaning(converter);
            let gives = |r: &Ty| -> String {
                format!(
                    "the conversion in the formal part of {designator} gives type {}, not the actual's type {} (LRM 6.5.7.1)",
                    self.ty_name(r),
                    self.ty_name(t)
                )
            };
            match &*meaning {
                Meaning::Type(m) if m != t => return Some(gives(m)),
                Meaning::Callees {
                    list,
                    partial: false,
                } => {
                    let functions: Vec<_> = list
                        .iter()
                        .filter(|f| f.params.len() == 1 && f.result.is_some())
                        .collect();
                    let taking: Vec<_> = functions
                        .iter()
                        .filter(|f| f.params[0].ty == *formal)
                        .collect();
                    if !functions.is_empty() && taking.is_empty() {
                        return Some(format!(
                            "the conversion in the formal part of {designator} does not take its type {} (LRM 6.5.7.1)",
                            self.ty_name(formal)
                        ));
                    } else if !taking.is_empty()
                        && !taking.iter().any(|f| f.result.as_ref() == Some(t))
                    {
                        let results: Vec<&Ty> =
                            taking.iter().filter_map(|f| f.result.as_ref()).collect();
                        return Some(match results.as_slice() {
                            [one, rest @ ..] if rest.iter().all(|r| r == one) => gives(one),
                            _ => format!(
                                "the conversion in the formal part of {designator} does not convert its type {} to the actual's type {} (LRM 6.5.7.1)",
                                self.ty_name(formal),
                                self.ty_name(t)
                            ),
                        });
                    }
                }
                _ => {}
            }
        }
        if both_ways
            && let Some(t) = &actual.inward
            && t != formal
        {
            return Some(format!(
                "{designator} is of mode {}, so its actual must be of its type {} after any conversion in the actual part, not of type {} (LRM 6.5.7.1)",
                mode_word(mode),
                self.ty_name(formal),
                self.ty_name(t)
            ));
        }
        None
    }

    /// The types of an actual part, where typing can tell them. A type
    /// conversion or a one-parameter function call of a signal or variable
    /// name is a conversion in the actual part when data flows inward; any
    /// other actual is the actual designator itself.
    fn actual_types(&mut self, x: ExprId, inward: bool) -> ActualTypes {
        let mut out = ActualTypes::default();
        if inward
            && let Expr::Apply { prefix, args } = self.src.expr(x).clone()
            && let [
                Assoc {
                    formal: None,
                    actual: Actual::Expr(operand),
                },
            ] = args.as_slice()
            && let Some(operand_ty) = self.object_type(*operand)
        {
            let result = match &*self.meaning(prefix) {
                Meaning::Type(m) => Some(m.clone()),
                Meaning::Callees {
                    list,
                    partial: false,
                } => {
                    let results: Vec<_> = list
                        .iter()
                        .filter(|f| f.params.len() == 1)
                        .filter_map(|f| f.result.clone())
                        .collect();
                    match results.as_slice() {
                        [one, rest @ ..] if rest.iter().all(|r| r == one) => Some(one.clone()),
                        _ => None,
                    }
                }
                _ => return out,
            };
            out.designator = Some(operand_ty);
            out.inward = result;
            return out;
        }
        out.designator = self.object_type(x);
        out.inward = out.designator.clone();
        out
    }

    /// The type of a simple or selected name of an object, if typing knows
    /// it.
    fn object_type(&mut self, x: ExprId) -> Option<Ty> {
        if !matches!(self.src.expr(x), Expr::Name(_) | Expr::Selected { .. }) {
            return None;
        }
        match &*self.meaning(x) {
            Meaning::Object(t) if !self.unknown(t) => Some(t.clone()),
            _ => None,
        }
    }
}
