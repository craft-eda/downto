//! The choices of case statements, of the selected assignments equivalent
//! to them and of case generate statements (LRM 10.9, 10.5.4, 10.6.4, 11.6,
//! 11.8): the values the choices must give, and whether they give each of
//! them once and only once and no other.
//!
//! The values are those of the subtype of the expression when it is the
//! name of an object, a qualified expression, a type conversion or a
//! function call, parenthesised or not, and that subtype is static as the
//! statement asks: locally for a case statement, globally for a case
//! generate statement. For any other expression they are the values of its
//! base type, and the choices of a one-dimensional array of characters then
//! have one length, which is that of the expression.
//!
//! A matching case statement over STD_ULOGIC or arrays of it asks something
//! else of its choices: a choice represents the values for which `?=` gives
//! '1', each value without a '-' is represented once and only once, a
//! choice represents some such value, and no two choices match each other.
//!
//! No value of the domain is visited. Discrete choices are intervals,
//! sorted by their low bound. Choices of an array type are hashed, and
//! counted against the number of values of their length. Matching choices
//! are grouped by the positions of their '-' elements: choices within a
//! group, and of two groups by their common other positions, are hashed, so
//! the work grows with the choices times the distinct groups.
use super::direct::Ev;
use super::ops::{self, Fault, Matching};
use super::subtype::{Range, Scalar, Sub};
use super::value::{ArrayData, Value};
use super::{DeclVal, GenChoice, Loc, Severity, Stop};
use crate::base::strict;
use crate::base::{FastMap, FastSet};
use crate::hir::{Choice, DeclData, DeclKind, Expr, ExprId, StmtKind, Values, Waveforms};
use crate::infer::{Classes, StaticClass, Via};
use crate::ty::{self, DeclTy, Overload};

type R<T> = Result<T, Stop>;

/// Diagnostic codes of the coverage of choices.
pub mod code {
    /// A value of the subtype or type of the expression that no choice
    /// gives, or for a case generate statement the value of the expression
    /// when no choice gives it (LRM 10.9, 11.8).
    pub const CHOICE_MISSING: &str = "DT0438";
    /// A value that more than one choice gives (LRM 10.9, 11.8).
    pub const CHOICE_TWICE: &str = "DT0439";
    /// A choice whose value is not of the subtype or type the choices must
    /// cover, or that represents no value of it (LRM 10.9, 11.8).
    pub const CHOICE_OUTSIDE: &str = "DT0440";
    /// Choices over arrays of characters of different lengths, or an
    /// expression of another length (LRM 10.9, 11.8).
    pub const CHOICE_LENGTH: &str = "DT0441";
}

/// The statement that has the choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Form {
    Generate,
    Case,
    /// A signal assignment, sequential or concurrent.
    Signal {
        concurrent: bool,
    },
    Variable,
    Force,
}

impl Form {
    pub(crate) fn noun(self) -> &'static str {
        match self {
            Form::Generate => "case generate statement",
            Form::Case => "case statement",
            Form::Signal { .. } => "selected signal assignment",
            Form::Variable => "selected variable assignment",
            Form::Force => "selected force assignment",
        }
    }

    pub(crate) fn clause(self) -> &'static str {
        match self {
            Form::Generate => "11.8",
            Form::Case => "10.9",
            Form::Signal { concurrent: false } | Form::Force => "10.5.4, 10.9",
            Form::Signal { concurrent: true } => "11.6, 10.9",
            Form::Variable => "10.6.4, 10.9",
        }
    }
}

/// An expression with the choices for its values, in source order.
pub(crate) struct Selection {
    pub form: Form,
    /// With the question mark delimiter.
    pub matching: bool,
    pub selector: ExprId,
    /// Each choice but `others`, with the index of its alternative.
    pub choices: Vec<(usize, ExprId)>,
    /// The alternative of `others`.
    pub others: Option<usize>,
}

impl Selection {
    pub(crate) fn new<'c>(
        form: Form,
        matching: bool,
        selector: ExprId,
        lists: impl Iterator<Item = &'c Vec<Choice>>,
    ) -> Self {
        let mut out = Self {
            form,
            matching,
            selector,
            choices: Vec::new(),
            others: None,
        };
        for (i, list) in lists.enumerate() {
            for c in list {
                match c {
                    Choice::Others => out.others = Some(i),
                    Choice::Expr(x) => out.choices.push((i, *x)),
                }
            }
        }
        out
    }

    /// The selection of a case statement or selected assignment.
    pub(super) fn of(kind: &StmtKind, concurrent: bool) -> Option<Self> {
        Some(match kind {
            StmtKind::Case {
                matching,
                selector,
                alternatives,
            } => Self::new(
                Form::Case,
                *matching,
                *selector,
                alternatives.iter().map(|(c, _)| c),
            ),
            StmtKind::SignalAssign {
                value:
                    Waveforms::Selected {
                        selector,
                        matching,
                        alternatives,
                    },
                ..
            } => Self::new(
                Form::Signal { concurrent },
                *matching,
                *selector,
                alternatives.iter().map(|(_, c)| c),
            ),
            StmtKind::VariableAssign {
                value:
                    Values::Selected {
                        selector,
                        matching,
                        alternatives,
                    },
                ..
            } => Self::new(
                Form::Variable,
                *matching,
                *selector,
                alternatives.iter().map(|(_, c)| c),
            ),
            StmtKind::Force {
                value:
                    Values::Selected {
                        selector,
                        matching,
                        alternatives,
                    },
                ..
            } => Self::new(
                Form::Force,
                *matching,
                *selector,
                alternatives.iter().map(|(_, c)| c),
            ),
            _ => return None,
        })
    }
}

/// The values of the choices of a selection.
pub(crate) struct ChoiceValues {
    pub values: Vec<(usize, ExprId, GenChoice)>,
    /// Why some choice has no value here: a failure before anything else.
    pub stop: Option<Stop>,
}

impl ChoiceValues {
    /// The length of the first choice that is an array.
    fn length(&self) -> Option<usize> {
        self.values.iter().find_map(|(_, _, c)| match c {
            GenChoice::Value(Value::Array(a)) => Some(a.len()),
            _ => None,
        })
    }
}

/// What checking a selection found out.
pub(super) struct Checked {
    pub values: ChoiceValues,
    /// The length of the choices, where the expression must have it and its
    /// length is not known from its subtype.
    pub length: Option<usize>,
}

/// How much of what the choices must give is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trust {
    /// All of it.
    Whole,
    /// The choices must give at least these values.
    Part,
    /// Only the type of the values.
    Type,
}

/// What the choices must give.
pub(crate) enum Domain {
    /// The values of this scalar subtype or type.
    Scalar {
        of: Scalar,
        what: &'static str,
        trust: Trust,
    },
    /// The arrays of this length, or of the length of the choices when
    /// None, with elements of this subtype.
    Array {
        len: Option<u128>,
        element: Scalar,
        what: &'static str,
        /// The length the expression is known to have, where the text asks
        /// the choices for no particular one.
        known: Option<u128>,
    },
    /// Not known: no check.
    Unknown,
}

/// The elements of a one-dimensional array value of enumeration literals,
/// by position, borrowed where they are packed.
#[derive(PartialEq, Eq, Hash)]
enum Key<'v> {
    Bytes(&'v [u8]),
    Ints(Vec<i64>),
}

impl<'v> Key<'v> {
    fn of(v: &'v Value) -> Option<Key<'v>> {
        let Value::Array(a) = v else {
            return None;
        };
        match &a.data {
            ArrayData::Bytes(b) => Some(Key::Bytes(b)),
            d => d
                .iter()
                .map(|x| x.int())
                .collect::<Option<Vec<i64>>>()
                .map(Key::Ints),
        }
    }

    fn len(&self) -> usize {
        match self {
            Key::Bytes(b) => b.len(),
            Key::Ints(v) => v.len(),
        }
    }

    fn all(&self, mut f: impl FnMut(i64) -> bool) -> bool {
        match self {
            Key::Bytes(b) => b.iter().all(|&i| f(i64::from(i))),
            Key::Ints(v) => v.iter().all(|&i| f(i)),
        }
    }
}

/// The bounds of a discrete subtype, None for another scalar one.
fn ends(s: &Range) -> Option<(i64, i64)> {
    Some((s.low().value().int()?, s.high().value().int()?))
}

/// The number of values of a discrete subtype.
fn count(s: &Scalar) -> u128 {
    match ends(&s.range) {
        Some((a, b)) if a <= b => (i128::from(b) - i128::from(a) + 1) as u128,
        _ => 0,
    }
}

impl<'a> Ev<'a> {
    fn choice_issue(&mut self, at: ExprId, code: &'static str, message: String) {
        self.report(
            Some(Loc::Expr(at)),
            Fault::new(code, message),
            Severity::Error,
        );
    }

    /// The values of the choices of `sel`.
    pub(crate) fn choice_values(&mut self, sel: &Selection) -> ChoiceValues {
        let mut out = ChoiceValues {
            values: Vec::with_capacity(sel.choices.len()),
            stop: None,
        };
        for &(i, x) in &sel.choices {
            let v = if self.is_typed(x) {
                self.global = false;
                self.generate_choice(x)
            } else {
                Err(self.untyped(x))
            };
            match v {
                Ok(v) => out.values.push((i, x, v)),
                Err(Stop::Failed) => out.stop = Some(Stop::Failed),
                Err(s) if out.stop.is_none() => out.stop = Some(s),
                Err(_) => {}
            }
        }
        self.db.note_steps("choice value", sel.choices.len());
        out
    }

    /// What the choices for the values of `selector` must give (LRM 10.9,
    /// 11.8). `classes` tells how static the subtype of the expression is;
    /// without it, as elaboration asks, a subtype that has a value is
    /// globally static.
    pub(crate) fn choice_domain(
        &mut self,
        selector: ExprId,
        mut classes: Option<&mut Classes<'a>>,
    ) -> R<Domain> {
        // An element or a slice of a value that is no object, as of the
        // result of a function, is another form of expression.
        if !self.may_have_subtype(selector)
            && let Some(ty) = self.type_of(selector)
        {
            return self.type_domain(&ty, Trust::Whole, None);
        }
        let mut e = selector;
        let named = loop {
            let via = self.fact_via(e);
            match (self.expr(e), via) {
                (Expr::Paren(x), _) => e = x,
                // The signal 'DELAYED has the subtype of its prefix (LRM
                // 16.2.4).
                (
                    Expr::Attribute {
                        prefix,
                        designator: Some(d),
                        ..
                    },
                    Some(Via::Attribute(_)),
                ) if d.as_str() == "delayed" => e = prefix,
                (Expr::Apply { prefix, .. }, Some(Via::Attribute(_))) if matches!(self.expr(prefix), Expr::Attribute { designator: Some(d), .. } if d.as_str() == "delayed") =>
                {
                    let Expr::Attribute { prefix, .. } = self.expr(prefix) else {
                        break None;
                    };
                    e = prefix;
                }
                // A name of an object, or of an element or a slice of one,
                // is the name of an object (LRM 6.4.1).
                (Expr::Name(_) | Expr::Selected { .. }, Some(Via::Value))
                    if self.is_iteration_parameter(e) =>
                {
                    // Its type is the base type of its range (LRM 10.10,
                    // 11.8).
                    break None;
                }
                (Expr::Name(_) | Expr::Selected { .. }, Some(Via::Value | Via::Element(_)))
                | (Expr::Apply { .. }, Some(Via::Index | Via::Slice)) => {
                    let class = classes.as_deref_mut().map(|c| c.object(e));
                    break Some((class, self.name_sub(e)));
                }
                (Expr::Selected { .. }, Some(Via::Dereference)) => {
                    let class = classes.as_deref_mut().map(|c| c.object(e));
                    break Some((class, self.name_sub(e)));
                }
                (Expr::External { subtype, .. }, _) if classes.is_some() => {
                    let class = classes.as_deref_mut().map(|c| c.object(e));
                    break Some((class, self.indication(subtype).map(Some)));
                }
                (Expr::Qualified { mark, .. }, _)
                | (Expr::Apply { prefix: mark, .. }, Some(Via::Conversion)) => {
                    let class = classes.as_deref_mut().map(|c| c.mark(mark));
                    break Some((class, self.indication(mark).map(Some)));
                }
                // A function call: the subtype its return type mark
                // denotes. An operator is no function call in form, and the
                // result of a predefined function has its type.
                (
                    Expr::Apply { .. } | Expr::Name(_) | Expr::Selected { .. },
                    Some(Via::Overload(Overload::Decl(k))),
                ) => {
                    let DeclTy::Subprogram(p) = ty::decl_type(self.db, self.project, &k) else {
                        // An enumeration literal is no function call here.
                        break match ty::decl_type(self.db, self.project, &k) {
                            DeclTy::Literal(_) => None,
                            _ => Some((Some(StaticClass::Unknown), Ok(None))),
                        };
                    };
                    let Some(m) = p.result.and_then(|r| r.mark) else {
                        break Some((Some(StaticClass::Unknown), Ok(None)));
                    };
                    let class = classes.as_deref_mut().map(|c| c.declared(&m));
                    let sub = match self.decl_val(&m) {
                        DeclVal::Subtype(s) => s.map(Some),
                        DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
                        _ => Ok(None),
                    };
                    self.early = None;
                    break Some((class, sub));
                }
                _ => break None,
            }
        };
        let Some(ty) = self.type_of(selector) else {
            return Ok(Domain::Unknown);
        };
        let Some((class, sub)) = named else {
            return self.type_domain(&ty, Trust::Whole, None);
        };
        let sub = match sub {
            Ok(s) => s,
            // Elaboration reported why the expression has no value.
            Err(s) if class.is_none() => return Err(s),
            Err(_) => None,
        };
        let known = match &sub {
            Some(Sub::Array(a)) => a.bounds.as_ref().and_then(|b| b.first()).map(|b| b.len()),
            _ => None,
        };
        match (class, sub) {
            (None | Some(StaticClass::Local), Some(Sub::Scalar(s))) => Ok(Domain::Scalar {
                of: (*s).clone(),
                what: "subtype",
                trust: Trust::Whole,
            }),
            (None | Some(StaticClass::Local), Some(Sub::Array(a))) => match &a.element {
                Sub::Scalar(el) => Ok(Domain::Array {
                    len: known,
                    element: (**el).clone(),
                    what: "subtype",
                    known: None,
                }),
                _ => Ok(Domain::Unknown),
            },
            (Some(StaticClass::None | StaticClass::Global), _) => {
                self.type_domain(&ty, Trust::Whole, known)
            }
            (_, Some(Sub::Scalar(s))) => Ok(Domain::Scalar {
                of: (*s).clone(),
                what: "subtype",
                trust: Trust::Part,
            }),
            (None, _) => self.type_domain(&ty, Trust::Whole, None),
            _ => self.type_domain(&ty, Trust::Type, known),
        }
    }

    /// Whether `e` is not an element or a slice of a value that is no
    /// object.
    fn may_have_subtype(&self, mut e: ExprId) -> bool {
        let mut part = false;
        loop {
            e = match (self.expr(e), self.via_ref(e)) {
                (Expr::Paren(x), _) => x,
                (Expr::Selected { prefix, .. }, Some(Via::Element(_)))
                | (Expr::Apply { prefix, .. }, Some(Via::Index | Via::Slice)) => {
                    // What an access value designates is an object (LRM
                    // 5.4.1, 8.1).
                    if self
                        .type_of(prefix)
                        .and_then(|t| ty::type_def(self.db, self.project, &t))
                        .is_some_and(|d| d.class() == ty::Class::Access)
                    {
                        return true;
                    }
                    part = true;
                    prefix
                }
                (_, Some(Via::Overload(_))) => return !part,
                _ => return true,
            };
        }
    }

    /// The values that the parameter `e` of a loop takes, where its
    /// discrete range is locally static.
    fn loop_values(&mut self, mut e: ExprId, classes: &mut Classes<'a>) -> Option<Scalar> {
        while let Expr::Paren(x) = self.expr(e) {
            e = x;
        }
        let k = self.name_ref(e)?;
        if ty::decl_kind(self.db, k) != Some(DeclKind::LoopParameter) {
            return None;
        }
        let d = self.root_table_find(k)?;
        let Some(DeclData::Parameter(r)) = self.decl_data(d) else {
            return None;
        };
        if classes.range(r) != StaticClass::Local {
            return None;
        }
        self.discrete_range(r).ok()
    }

    /// [`Self::choice_coverage`] in a statement. The parameter of a loop has
    /// the base type of its range (LRM 10.10), so its choices must give each
    /// value of that (10.9). Choices that give those of a locally static
    /// range and no other are accepted, a deviation that strict mode
    /// reports; where they miss some of the range, those are the values
    /// reported.
    fn statement_coverage(
        &mut self,
        sel: &Selection,
        domain: &Domain,
        values: &ChoiceValues,
        classes: &mut Classes<'a>,
    ) -> R<()> {
        let mark = self.issues.len();
        self.choice_coverage(sel, domain, values)?;
        if !matches!(&self.issues[mark..], [i] if i.code == code::CHOICE_MISSING) {
            return Ok(());
        }
        let Some(of) = self.loop_values(sel.selector, classes) else {
            return Ok(());
        };
        let base = self.issues.split_off(mark);
        let (range, ty) = (of.range.clone(), of.ty.clone());
        let taken = Domain::Scalar {
            of,
            what: "discrete range",
            trust: Trust::Whole,
        };
        self.choice_coverage(sel, &taken, values)?;
        match &self.issues[mark..] {
            [] => {
                let (range, ty) = (self.show_range(&range, &ty)?, self.ty_name(&ty));
                self.choice_issue(
                    sel.selector,
                    strict::LOOP_PARAMETER_CHOICES,
                    format!(
                        "the choices give the values of the discrete range {range} of this loop parameter alone, and its type is {ty} (LRM 10.9, 10.10)"
                    ),
                );
            }
            [i] if i.code == code::CHOICE_MISSING => {}
            // A value outside the range is one of the type.
            _ => {
                self.issues.truncate(mark);
                self.issues.extend(base);
            }
        }
        Ok(())
    }

    /// The values of the base type of `ty`.
    fn type_domain(&mut self, ty: &ty::Ty, trust: Trust, known: Option<u128>) -> R<Domain> {
        Ok(match self.first_subtype(ty)? {
            Sub::Scalar(_) => Domain::Scalar {
                of: self.base_scalar(ty)?,
                what: "type",
                trust,
            },
            Sub::Array(a) => match &a.element {
                Sub::Scalar(el) => Domain::Array {
                    len: None,
                    element: (**el).clone(),
                    what: "type",
                    known,
                },
                _ => Domain::Unknown,
            },
            _ => Domain::Unknown,
        })
    }

    /// Whether name `e` denotes a loop or generate parameter.
    fn is_iteration_parameter(&self, e: ExprId) -> bool {
        self.decl_of(e).is_some_and(|k| {
            matches!(
                ty::decl_kind(self.db, &k),
                Some(DeclKind::LoopParameter | DeclKind::GenerateParameter)
            )
        })
    }

    /// Check the choices of `sel`, whose values are `values`, against
    /// `domain`. Whether a fault was reported.
    pub(crate) fn choice_coverage(
        &mut self,
        sel: &Selection,
        domain: &Domain,
        values: &ChoiceValues,
    ) -> R<bool> {
        if sel.matching
            && let Some(ty) = self.type_of(sel.selector)
            && self.is_ulogic_ty(&ty)
        {
            return self.matching_coverage(sel, domain, values);
        }
        match domain {
            Domain::Scalar { of, what, trust } => {
                self.scalar_coverage(sel, of, what, *trust, values)
            }
            Domain::Array {
                len, element, what, ..
            } => self.array_coverage(sel, *len, element, what, values),
            Domain::Unknown => Ok(false),
        }
    }

    /// The choices for an expression of a discrete type: each value of `s`
    /// once and only once, and no other.
    fn scalar_coverage(
        &mut self,
        sel: &Selection,
        s: &Scalar,
        what: &str,
        trust: Trust,
        values: &ChoiceValues,
    ) -> R<bool> {
        let Some((lo, hi)) = ends(&s.range) else {
            return Ok(false);
        };
        let (noun, clause) = (sel.form.noun(), sel.form.clause());
        let mut faults = false;
        // Each choice as the interval of values it gives, with its order in
        // the source.
        let mut spans: Vec<(i64, i64, usize, ExprId)> = Vec::with_capacity(values.values.len());
        for (order, (_, x, c)) in values.values.iter().enumerate() {
            let (a, b) = match c {
                GenChoice::Value(v) => match v.int() {
                    Some(v) => (v, v),
                    None => continue,
                },
                GenChoice::Range(r) => match ends(r) {
                    Some((a, b)) if a <= b => (a, b),
                    _ => continue,
                },
            };
            if trust == Trust::Whole && (a < lo || b > hi) {
                let v = self.show_pos(if a < lo { a } else { b }, Some(&s.ty))?;
                let name = self.domain_name(s, what);
                self.choice_issue(
                    *x,
                    code::CHOICE_OUTSIDE,
                    format!(
                        "choice value {v} is not a value of the {what} {name} of the expression of this {noun} (LRM {clause})"
                    ),
                );
                faults = true;
            }
            spans.push((a, b, order, *x));
        }
        spans.sort_unstable_by_key(|&(a, b, order, _)| (a, b, order));
        // The span reaching furthest so far.
        let mut reach: Option<(i64, usize, ExprId)> = None;
        let mut twice: FastSet<usize> = FastSet::default();
        for &(a, b, order, x) in &spans {
            if let Some((end, first, y)) = reach
                && a <= end
            {
                // Report at whichever of the two comes later in the source.
                let (later, at) = if order > first {
                    (order, x)
                } else {
                    (first, y)
                };
                if twice.insert(later) {
                    let v = if trust == Trust::Whole {
                        a.max(lo).min(end)
                    } else {
                        a
                    };
                    let v = self.show_pos(v, Some(&s.ty))?;
                    self.choice_issue(
                        at,
                        code::CHOICE_TWICE,
                        format!(
                            "value {v} is given by more than one choice of this {noun} (LRM {clause})"
                        ),
                    );
                    faults = true;
                }
            }
            reach = match reach {
                Some((end, first, y)) if end >= b => Some((end, first, y)),
                _ => Some((b, order, x)),
            };
        }
        if sel.others.is_some() || values.stop.is_some() || trust == Trust::Type || lo > hi {
            return Ok(faults);
        }
        // The first values of the domain no choice gives.
        let (lo, hi) = (i128::from(lo), i128::from(hi));
        let mut next = lo;
        let mut gap = None;
        for &(a, b, _, _) in &spans {
            let (a, b) = (i128::from(a), i128::from(b));
            if a > next {
                gap = Some((next, (a - 1).min(hi)));
                break;
            }
            next = next.max(b + 1);
            if next > hi {
                break;
            }
        }
        if gap.is_none() && next <= hi {
            gap = Some((next, hi));
        }
        if let Some((a, b)) = gap {
            let first = self.show_pos(a as i64, Some(&s.ty))?;
            let (values, verb) = if a == b {
                (format!("value {first}"), "is")
            } else {
                let last = self.show_pos(b as i64, Some(&s.ty))?;
                (format!("values {first} to {last}"), "are")
            };
            let name = self.domain_name(s, what);
            self.choice_issue(
                sel.selector,
                code::CHOICE_MISSING,
                format!(
                    "{values} of the {what} {name} of this expression {verb} given by no choice (LRM {clause})"
                ),
            );
            faults = true;
        }
        Ok(faults)
    }

    fn domain_name(&mut self, s: &Scalar, what: &str) -> String {
        if what == "type" {
            self.ty_name(&s.ty)
        } else if what == "discrete range"
            && let Ok(range) = self.show_range(&s.range, &s.ty)
        {
            range
        } else {
            self.subtype_text(s)
        }
    }

    /// Whether choice `x` of `n` elements has the length `len` of the
    /// expression, or the length of the first choice, which it sets.
    fn choice_length(
        &mut self,
        sel: &Selection,
        x: ExprId,
        n: usize,
        len: Option<u128>,
        first: &mut Option<usize>,
    ) -> bool {
        let (noun, clause) = (sel.form.noun(), sel.form.clause());
        match (len, *first) {
            (Some(l), _) if n as u128 != l => {
                self.choice_issue(
                    x,
                    code::CHOICE_OUTSIDE,
                    format!(
                        "this choice has {n} elements, so it is no value of the subtype of the expression, which has {l} (LRM {clause})"
                    ),
                );
                false
            }
            (None, Some(l)) if n != l => {
                self.choice_issue(
                    x,
                    code::CHOICE_LENGTH,
                    format!(
                        "this choice has {n} elements and the first choice {l}; the choices of a {noun} have one length (LRM {clause})"
                    ),
                );
                false
            }
            (_, None) => {
                *first = Some(n);
                true
            }
            _ => true,
        }
    }

    /// The choices for an expression of a one-dimensional array of
    /// characters: each array of the length once and only once, and no
    /// other.
    fn array_coverage(
        &mut self,
        sel: &Selection,
        len: Option<u128>,
        element: &Scalar,
        what: &str,
        values: &ChoiceValues,
    ) -> R<bool> {
        let Some((lo, hi)) = ends(&element.range) else {
            return Ok(false);
        };
        let (noun, clause) = (sel.form.noun(), sel.form.clause());
        let mut faults = false;
        let mut seen: FastSet<Key> = FastSet::default();
        let mut first = None;
        for (_, x, c) in &values.values {
            let GenChoice::Value(v) = c else {
                continue;
            };
            let Some(key) = Key::of(v) else {
                continue;
            };
            self.db.note_steps("choice element", key.len());
            if !self.choice_length(sel, *x, key.len(), len, &mut first) {
                faults = true;
                continue;
            }
            if !key.all(|i| (lo..=hi).contains(&i)) {
                let name = self.subtype_text(element);
                self.choice_issue(
                    *x,
                    code::CHOICE_OUTSIDE,
                    format!(
                        "this choice has an element outside the element subtype {name}, so it is no value of the {what} of the expression of this {noun} (LRM {clause})"
                    ),
                );
                faults = true;
                continue;
            }
            if !seen.insert(key) {
                self.choice_issue(
                    *x,
                    code::CHOICE_TWICE,
                    format!(
                        "this value is given by more than one choice of this {noun} (LRM {clause})"
                    ),
                );
                faults = true;
            }
        }
        if sel.others.is_some() || values.stop.is_some() || faults {
            return Ok(faults);
        }
        let l = len.unwrap_or(first.unwrap_or(0) as u128);
        let each = count(element);
        let all = u32::try_from(l).ok().and_then(|l| each.checked_pow(l));
        if all.is_none_or(|n| (seen.len() as u128) < n) {
            let all = all.map_or_else(|| format!("{each}**{l}"), |n| n.to_string());
            self.choice_issue(
                sel.selector,
                code::CHOICE_MISSING,
                format!(
                    "the choices give {} of the {all} values of length {l} of this expression, without others (LRM {clause})",
                    seen.len()
                ),
            );
            faults = true;
        }
        Ok(faults)
    }

    /// The choices of a matching selection over STD_ULOGIC, or over arrays
    /// of it, which a scalar is taken as one element of (LRM 10.9).
    fn matching_coverage(
        &mut self,
        sel: &Selection,
        domain: &Domain,
        values: &ChoiceValues,
    ) -> R<bool> {
        let (len, element, whole) = match domain {
            Domain::Scalar { of, trust, .. } => (Some(1), of, *trust == Trust::Whole),
            Domain::Array { len, element, .. } => (*len, element, true),
            Domain::Unknown => return Ok(false),
        };
        let Some((lo, hi)) = ends(&element.range) else {
            return Ok(false);
        };
        let (noun, clause) = (sel.form.noun(), sel.form.clause());
        // How many values without '-' of the element subtype match '0' and
        // '1', and how many match only '-'.
        let (mut zeros, mut ones, mut meta) = (0u32, 0u32, 0u32);
        for i in lo.max(0)..=hi.min(ops::DONT_CARE - 1) {
            match symbol(i) {
                Symbol::Zero => zeros += 1,
                Symbol::One => ones += 1,
                _ => meta += 1,
            }
        }
        let empty = (zeros == 0 && ones == 0 && meta == 0) && whole;
        let mut faults = false;
        let mut first = None;
        let mut patterns: Vec<Pattern> = Vec::new();
        for (order, (_, x, c)) in values.values.iter().enumerate() {
            let before = patterns.len();
            match c {
                GenChoice::Value(Value::Int(i)) => {
                    patterns.extend(Pattern::of(std::iter::once(*i), 1, order, *x));
                }
                GenChoice::Value(v) => {
                    let Some(key) = Key::of(v) else {
                        continue;
                    };
                    self.db.note_steps("choice element", key.len());
                    if !self.choice_length(sel, *x, key.len(), len, &mut first) {
                        faults = true;
                        continue;
                    }
                    let n = key.len();
                    patterns.extend(match key {
                        Key::Bytes(b) => Pattern::of(b.iter().map(|&i| i64::from(i)), n, order, *x),
                        Key::Ints(v) => Pattern::of(v.into_iter(), n, order, *x),
                    });
                }
                GenChoice::Range(r) => {
                    if let Some((a, b)) = ends(r) {
                        for i in a.max(0)..=b.min(ops::DONT_CARE) {
                            // Values that match the same ones, as '0' and
                            // 'L', are one pattern of the choice.
                            if let Some(p) = Pattern::of(std::iter::once(i), 1, order, *x)
                                && !patterns[before..]
                                    .iter()
                                    .any(|q| q.care == p.care && q.value == p.value)
                            {
                                patterns.push(p);
                            }
                        }
                    }
                }
            }
            // What matches no value of the element subtype.
            if whole {
                let mut at = before;
                while at < patterns.len() {
                    let p = &patterns[at];
                    if empty || p.has_zero && zeros == 0 || p.has_one && ones == 0 {
                        patterns.remove(at);
                    } else {
                        at += 1;
                    }
                }
            }
            // Nor does a null range represent one.
            if patterns.len() == before {
                self.choice_issue(
                    *x,
                    code::CHOICE_OUTSIDE,
                    format!(
                        "this choice matches no value of the expression of this matching {noun} without '-' (LRM {clause})"
                    ),
                );
                faults = true;
            }
        }
        let mut twice: Vec<(usize, ExprId)> = Vec::new();
        self.overlaps(&patterns, &mut twice);
        for (_, x) in twice {
            self.choice_issue(
                x,
                code::CHOICE_TWICE,
                format!(
                    "this choice matches an earlier choice of this matching {noun} (LRM {clause})"
                ),
            );
            faults = true;
        }
        if sel.others.is_some() || values.stop.is_some() || faults || !whole || empty {
            return Ok(faults);
        }
        let complete = if patterns.iter().any(|p| p.cares == 0) {
            true
        } else if meta > 0 {
            // A value whose elements match only '-' is given by a choice
            // of '-' elements alone.
            false
        } else if zeros == 0 || ones == 0 {
            !patterns.is_empty()
        } else {
            covers(&patterns)
        };
        if !complete {
            let what = match domain {
                _ if meta == 0 => "some values",
                Domain::Scalar { .. } => "the values other than '0', '1', 'L' and 'H'",
                _ => "values with elements other than '0', '1', 'L' and 'H'",
            };
            self.choice_issue(
                sel.selector,
                code::CHOICE_MISSING,
                format!(
                    "{what} of this expression are given by no choice of this matching {noun}, without others (LRM {clause})"
                ),
            );
            faults = true;
        }
        Ok(faults)
    }

    /// The choices of `patterns` that match an earlier choice, in source
    /// order.
    fn overlaps(&self, patterns: &[Pattern], out: &mut Vec<(usize, ExprId)>) {
        let mut groups: FastMap<&[u64], usize> = FastMap::default();
        let mut members: Vec<Vec<usize>> = Vec::new();
        for (i, p) in patterns.iter().enumerate() {
            let g = *groups.entry(&p.care).or_insert_with(|| {
                members.push(Vec::new());
                members.len() - 1
            });
            members[g].push(i);
        }
        let mut later: FastSet<usize> = FastSet::default();
        let mut mark = |a: usize, b: usize| {
            let (p, q) = (&patterns[a], &patterns[b]);
            if p.order != q.order {
                later.insert(if p.order > q.order { a } else { b });
            }
        };
        let mut steps = 0;
        for (g, a) in members.iter().enumerate() {
            let mut seen: FastMap<&[u64], usize> = FastMap::default();
            steps += a.len();
            for &i in a {
                match seen.entry(&patterns[i].value) {
                    std::collections::hash_map::Entry::Occupied(e) => mark(*e.get(), i),
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert(i);
                    }
                }
            }
            for b in &members[g + 1..] {
                steps += a.len() + b.len();
                if a.len() * b.len() <= 2 * (a.len() + b.len()) {
                    for &i in a {
                        for &j in b {
                            if patterns[i].meets(&patterns[j]) {
                                mark(i, j);
                            }
                        }
                    }
                    continue;
                }
                let care: Vec<u64> = patterns[a[0]]
                    .care
                    .iter()
                    .zip(&patterns[b[0]].care)
                    .map(|(x, y)| x & y)
                    .collect();
                let key = |i: usize| -> Vec<u64> {
                    patterns[i]
                        .value
                        .iter()
                        .zip(&care)
                        .map(|(v, c)| v & c)
                        .collect()
                };
                // The earliest choice of each side by the common elements.
                let mut sides: FastMap<Vec<u64>, [Option<usize>; 2]> = FastMap::default();
                for (side, list) in [a, b].into_iter().enumerate() {
                    for &i in list {
                        sides.entry(key(i)).or_default()[side].get_or_insert(i);
                    }
                }
                for (side, list) in [a, b].into_iter().enumerate() {
                    for &i in list {
                        if let Some(j) = sides.get(&key(i)).and_then(|s| s[1 - side])
                            && patterns[j].order < patterns[i].order
                        {
                            mark(j, i);
                        }
                    }
                }
            }
        }
        self.db.note_steps("choice pattern", steps);
        let mut found: FastMap<usize, ExprId> = FastMap::default();
        for i in later {
            found.insert(patterns[i].order, patterns[i].at);
        }
        out.extend(found);
        out.sort_unstable_by_key(|(o, _)| *o);
    }

    /// Whether the value `v` of the expression of `sel` has another length
    /// than the choices, where the text asks the choices for no particular
    /// one, which is reported (LRM 11.8).
    pub(crate) fn choice_value_length(
        &mut self,
        sel: &Selection,
        domain: &Domain,
        values: &ChoiceValues,
        v: &Value,
    ) -> bool {
        let (Domain::Array { len: None, .. }, Value::Array(a)) = (domain, v) else {
            return false;
        };
        let Some(l) = values.length().filter(|&l| l != a.len()) else {
            return false;
        };
        self.choice_issue(
            sel.selector,
            code::CHOICE_LENGTH,
            format!(
                "the value of this expression has {} elements and the choices {l} (LRM {})",
                a.len(),
                sel.form.clause()
            ),
        );
        true
    }

    /// The type of the expression and choices of `sel` is one the rules
    /// apply to; typing reported any other.
    fn selectable(&mut self, sel: &Selection) -> bool {
        let Some(ty) = self.type_of(sel.selector) else {
            return false;
        };
        match self.first_subtype(&ty) {
            Ok(Sub::Scalar(s)) => ends(&s.range).is_some(),
            Ok(Sub::Array(a)) => a.index.len() == 1 && matches!(a.element, Sub::Scalar(_)),
            _ => false,
        }
    }

    /// Check the choices of a case statement or a selected assignment.
    pub(super) fn check_selection(
        &mut self,
        sel: &Selection,
        classes: &mut Classes<'a>,
    ) -> Option<Checked> {
        if !self.selectable(sel) {
            return None;
        }
        let values = self.choice_values(sel);
        let mark = self.issues.len();
        let domain = self.choice_domain(sel.selector, Some(classes));
        // A fault in the name of the expression is one of its evaluation,
        // not of the choices.
        self.issues.truncate(mark);
        let mut length = None;
        if let Ok(domain) = domain {
            let _ = self.statement_coverage(sel, &domain, &values, classes);
            if let Domain::Array {
                len: None, known, ..
            } = domain
                && let Some(l) = values.length()
            {
                match known {
                    Some(have) if have != l as u128 => self.wrong_length(sel, have, l),
                    Some(_) => {}
                    None => length = Some(l),
                }
            }
        }
        Some(Checked { values, length })
    }

    /// Report that the value of the expression of `sel`, of `have`
    /// elements, never has the length `l` of the choices.
    pub(super) fn wrong_length(&mut self, sel: &Selection, have: u128, l: usize) {
        let (noun, clause) = (sel.form.noun(), sel.form.clause());
        self.report(
            Some(Loc::Expr(sel.selector)),
            Fault::new(
                code::CHOICE_LENGTH,
                format!(
                    "the value of this expression has {have} elements and the choices {l}: executing this {noun} is an error (LRM {clause})"
                ),
            ),
            Severity::Warning,
        );
    }
}

/// What an element of a choice matches by `?=` among the values of
/// STD_ULOGIC (LRM 9.2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Symbol {
    /// '0' and 'L'.
    Zero,
    /// '1' and 'H'.
    One,
    /// Every value.
    Any,
    /// Only '-'.
    Never,
}

fn symbol(i: i64) -> Symbol {
    // Position 3 of STD_ULOGIC is '1', 2 is '0'.
    let is = |v: i64| ops::match_ulogic(Matching::Eq, i, v) == 3;
    if i == ops::DONT_CARE {
        Symbol::Any
    } else if is(2) {
        Symbol::Zero
    } else if is(3) {
        Symbol::One
    } else {
        Symbol::Never
    }
}

/// Whether `?=` gives '1' for two values of STD_ULOGIC or of arrays of it
/// (LRM 9.2.3).
pub(super) fn matches(v: &Value, w: &Value) -> bool {
    let one = |a: i64, b: i64| ops::match_ulogic(Matching::Eq, a, b) == 3;
    match (v, w) {
        (Value::Int(a), Value::Int(b)) => one(*a, *b),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len()
                && a.data
                    .iter()
                    .zip(b.data.iter())
                    .all(|(x, y)| matches!((x.int(), y.int()), (Some(x), Some(y)) if one(x, y)))
        }
        _ => false,
    }
}

/// [`matches`] for some value of the discrete range `r`.
pub(super) fn matches_in(v: &Value, r: &Range) -> bool {
    ends(r).is_some_and(|(a, b)| {
        (a.max(0)..=b.min(ops::DONT_CARE)).any(|i| matches(v, &Value::Int(i)))
    })
}

/// A choice of a matching selection: the elements it cares for, and which
/// of those are '1' or 'H', in bits.
struct Pattern {
    care: Vec<u64>,
    value: Vec<u64>,
    /// The number of elements it cares for.
    cares: usize,
    has_zero: bool,
    has_one: bool,
    order: usize,
    at: ExprId,
}

impl Pattern {
    /// The pattern of the elements of a choice; None when an element
    /// matches only '-', so that the choice matches no value without one.
    fn of(items: impl Iterator<Item = i64>, n: usize, order: usize, at: ExprId) -> Option<Self> {
        let words = n.div_ceil(64);
        let mut p = Self {
            care: vec![0; words],
            value: vec![0; words],
            cares: 0,
            has_zero: false,
            has_one: false,
            order,
            at,
        };
        for (i, x) in items.enumerate() {
            let bit = 1u64 << (i % 64);
            match symbol(x) {
                Symbol::Any => continue,
                Symbol::Never => return None,
                Symbol::Zero => p.has_zero = true,
                Symbol::One => {
                    p.has_one = true;
                    p.value[i / 64] |= bit;
                }
            }
            p.care[i / 64] |= bit;
            p.cares += 1;
        }
        Some(p)
    }

    /// Whether some value matches both.
    fn meets(&self, other: &Self) -> bool {
        self.value
            .iter()
            .zip(&other.value)
            .zip(self.care.iter().zip(&other.care))
            .all(|((v, w), (c, d))| (v ^ w) & c & d == 0)
    }
}

/// Whether patterns, no two of which match each other, give every array of
/// '0' and '1' elements. A pattern that cares for `c` elements gives one
/// part in `2**c` of them; the parts are added from the smallest, two of a
/// size making one of the next.
fn covers(patterns: &[Pattern]) -> bool {
    // Fewer than `2**m` patterns that each care for more than `m` elements
    // cannot give them all, so no more digits than this matter.
    let mut by_cares: Vec<usize> = patterns.iter().map(|p| p.cares).collect();
    by_cares.sort_unstable_by(|a, b| b.cmp(a));
    let mut carry = 0usize;
    let mut at = by_cares.first().copied().unwrap_or(0);
    let mut i = 0;
    loop {
        while i < by_cares.len() && by_cares[i] == at {
            carry += 1;
            i += 1;
        }
        if at == 0 {
            return carry >= 1;
        }
        if carry % 2 == 1 {
            return false;
        }
        carry /= 2;
        at -= 1;
    }
}
