//! Generate statements (LRM 11.8, 14.5.3): each is replaced by the blocks
//! it represents, each elaborated with its own declarations.
//!
//! A for generate statement elaborates its discrete range, then generates
//! one block per value, in the order of the range, whose first declaration
//! is a constant of the parameter's name with that value. An if generate
//! statement evaluates its conditions in order, a final `else` being true,
//! and generates the block of the first that is TRUE, or none. A case
//! generate statement evaluates its expression and generates the block of
//! the alternative one of whose choices gives that value, `others` standing
//! for every value the other alternatives do not give.
//!
//! The choices of a case generate statement must give each value once and
//! only once and no other value (11.8): the values of the subtype of the
//! expression when it is the name of an object, of an element or a slice
//! of one, or of an alias, or a qualified expression or a type conversion,
//! with parentheses or not; else the values of its type.
//! For a one-dimensional array of characters every choice has the length
//! of the others and of the expression, unless the only choice is `others`.
//! The choices of a function call, whose domain is the subtype of its
//! return type mark, are not checked against it; a value of the expression
//! that no choice gives is an error whatever the domain.
use super::block::{ChildKind, Elab, Generated, Item, ItemKind, Region};
use super::typed::Typed;
use super::{ElabIssue, code};
use crate::base::{FastSet, Name};
use crate::eval::subtype::Scalar;
use crate::eval::value::ArrayData;
use crate::eval::{Const, DeclVal, GenChoice, Severity, Stop, Sub, Value, Why};
use crate::hir::{self, Choice, DeclData, DeclId, Expr, ExprId, RegionId, StmtId};
use crate::infer::Via;
use crate::resolve::Arena;

type R<T> = Result<T, Stop>;

/// What a case generate expression must be covered by (LRM 11.8).
enum Domain {
    /// The values of this scalar subtype or type.
    Scalar(Scalar, &'static str),
    /// Arrays of this length, or of any length when None, whose elements
    /// take this many values.
    Array(Option<u128>, u128),
    /// Not known: no check.
    Unknown,
}

/// The elements of a one-dimensional array value, as positions.
fn elements(v: &Value) -> Option<Vec<i64>> {
    let Value::Array(a) = v else {
        return None;
    };
    match &a.data {
        ArrayData::Bytes(b) => Some(b.iter().map(|&i| i64::from(i)).collect()),
        d => d.iter().map(|x| x.int()).collect(),
    }
}

impl Elab<'_> {
    fn limit_issue(&mut self, arena: Arena, at: ExprId, n: u128, issues: &mut Vec<ElabIssue>) {
        issues.push(ElabIssue {
            arena,
            at: crate::eval::Loc::Expr(at),
            code: code::INSTANCES,
            severity: Severity::Error,
            message: format!(
                "this generate statement represents {n} blocks, beyond the limit of {} instances",
                self.limit
            ),
            related: None,
            more: Vec::new(),
        });
    }

    /// How many of `n` more blocks or instances to elaborate: up to one
    /// beyond the limit, which the walk reports; none when those elaborated
    /// already go beyond it, which the walk has reported.
    pub(super) fn budget(&mut self, n: usize) -> Option<usize> {
        let room = (self.limit + 1).saturating_sub(self.generated).min(n);
        if room == 0 && n > 0 {
            return None;
        }
        self.generated += room;
        Some(room)
    }

    /// How a statement whose value is not known or failed is shown.
    fn unknown(s: Stop) -> ChildKind {
        match s {
            Stop::Failed => ChildKind::Failed,
            s => ChildKind::Pending("generate", s),
        }
    }

    /// A for generate statement (LRM 11.8, 14.5.3 a to c).
    pub(super) fn for_generate(
        &mut self,
        label: &Name,
        region: RegionId,
        parameter: Option<DeclId>,
        stmts: &[StmtId],
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let Some(d) = parameter else {
            return ChildKind::Failed;
        };
        let Some(DeclData::Parameter(range)) = self.data.decls.get(d.0 as usize).cloned() else {
            return ChildKind::Failed;
        };
        let Some(key) = self.table.key(d).cloned() else {
            return ChildKind::Failed;
        };
        self.uev.global = false;
        let scalar = self.uev.discrete_range(range);
        self.take_issues(issues);
        let scalar = match scalar {
            Ok(s) => s,
            Err(s) => return Self::unknown(s),
        };
        let Some(b) = scalar.range.bounds() else {
            return Self::unknown(Stop::NotStatic(Why::Typing));
        };
        let n = b.len();
        // A range that alone has more values than the limit allows is
        // reported here, at the range.
        if n > self.limit as u128 {
            self.limit_issue(Arena::Unit(self.arch), range, n, issues);
            return ChildKind::Failed;
        }
        // The parameter is of the base type of the discrete range (11.8,
        // 14.5.3 b).
        let base = match self.uev.base_scalar(&scalar.ty) {
            Ok(s) => s,
            Err(s) => return Self::unknown(s),
        };
        // The block configurations of the statement and the values each
        // applies to (LRM 3.4.2).
        let Some(confs) = self.for_specs(label, &scalar, issues) else {
            return ChildKind::Pending("configuration", Stop::NotStatic(Why::Unsupported));
        };
        let mut reported = FastSet::default();
        let mark = super::show::Show::ty_name(&scalar.ty);
        let sub = Sub::of_scalar(base);
        let mut blocks = Vec::new();
        let step: i64 = match b.dir {
            crate::eval::value::Dir::To => 1,
            crate::eval::value::Dir::Downto => -1,
        };
        let mut v = b.left;
        for i in 0..n {
            // Otherwise the walk counts every block against the limit with
            // the instances around it and reports the first one beyond it,
            // at its statement; one block beyond the limit is enough.
            if self.budget(1).is_none() {
                if i == 0 {
                    return ChildKind::Failed;
                }
                break;
            }
            if i > 0 {
                v += step;
            }
            let value = Value::Int(v);
            let mut env = self.copy_env();
            let constant = DeclVal::Constant(Ok(Const {
                value: value.clone(),
                sub: sub.clone(),
                global: true,
            }));
            env.decls.insert(key.clone(), constant.clone());
            // The constant that holds the parameter's value is the first
            // declaration of the block (14.5.3 b).
            let index = self.show.bound(v, Some(&scalar));
            let out = Region {
                items: vec![Item {
                    kind: ItemKind::Constant,
                    name: key.name.clone(),
                    text: format!(": {mark} = {index}"),
                    fact: None,
                    bounds: None,
                }],
                typed: vec![Typed {
                    decls: vec![(key.clone(), constant)],
                    ..Typed::new(self.arch, region)
                }],
                ..Region::default()
            };
            let conf = if confs.is_empty() {
                None
            } else {
                self.for_block_conf(label, &confs, v, &index, &mut reported, issues)
            };
            let rel = format!("{}:{}({index})", self.rel, super::walk::segment(label));
            if self.ext.on {
                self.ext.object(super::external::Obj {
                    rel: std::sync::Arc::from(rel.as_str()),
                    name: key.name.clone(),
                    class: super::external::Class::Constant,
                    key: key.clone(),
                    sub: None,
                    value: Some(Ok(Const {
                        value: Value::Int(v),
                        sub: sub.clone(),
                        global: true,
                    })),
                    tick: self.ext.tick,
                    place: 0,
                });
            }
            self.ext.tick += 1;
            let region = self.generated_block(region, stmts, env, conf, rel, out);
            blocks.push(Generated {
                index: Some(index),
                alternative: None,
                value: Some(v),
                region,
            });
        }
        ChildKind::Generate {
            what: "for",
            blocks,
            param: Some(super::external::Param {
                ty: sub.ty().clone(),
                left: b.left,
                right: b.right,
                ascending: matches!(b.dir, crate::eval::value::Dir::To),
                mark: mark.to_string(),
                integer: matches!(scalar.kind, crate::eval::Kind::Int),
                range: format!(
                    "{} {} {}",
                    self.show.bound(b.left, Some(&scalar)),
                    if matches!(b.dir, crate::eval::value::Dir::To) {
                        "to"
                    } else {
                        "downto"
                    },
                    self.show.bound(b.right, Some(&scalar))
                ),
            }),
        }
    }

    /// The label of the alternative whose region is `r`, if it has one.
    fn alternative_label(&self, r: RegionId) -> Option<Name> {
        match &self.tree.region(r).owner {
            hir::Owner::Alternative { label, .. } => label.clone(),
            _ => None,
        }
    }

    /// The one block of an alternative of an if or case generate statement
    /// (14.5.3).
    fn alternative(
        &mut self,
        statement: &Name,
        what: &'static str,
        position: usize,
        region: RegionId,
        stmts: &[StmtId],
        conf: Option<super::config::Conf>,
    ) -> ChildKind {
        if self.budget(1).is_none() {
            return ChildKind::Failed;
        }
        let env = self.copy_env();
        let label = self.alternative_label(region);
        let rel = format!("{}:{}", self.rel, super::walk::segment(statement));
        let region = self.generated_block(region, stmts, env, conf, rel, Region::default());
        ChildKind::Generate {
            what,
            param: None,
            blocks: vec![Generated {
                index: None,
                alternative: Some((label, position)),
                value: None,
                region,
            }],
        }
    }

    /// The block configuration of the block of alternative `chosen` of an
    /// if generate statement labelled `label` (LRM 3.4.2).
    fn if_conf(
        &mut self,
        label: &Name,
        alternatives: &[(Option<ExprId>, RegionId, Vec<StmtId>)],
        chosen: Option<usize>,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<super::config::Conf> {
        self.conf?;
        let labels: Vec<Option<Name>> = alternatives
            .iter()
            .map(|(_, r, _)| self.alternative_label(*r))
            .collect();
        self.alternative_conf(label, false, &labels, chosen, issues)
    }

    /// An if generate statement: the block of the first condition that is
    /// TRUE, a final `else` counting as TRUE, or none (14.5.3).
    pub(super) fn if_generate(
        &mut self,
        label: &Name,
        alternatives: &[(Option<ExprId>, RegionId, Vec<StmtId>)],
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        for (i, (cond, region, stmts)) in alternatives.iter().enumerate() {
            let holds = match cond {
                None => Ok(true),
                Some(c) => {
                    if !self.cev.is_typed(*c) {
                        return Self::unknown(Stop::NotStatic(Why::Typing));
                    }
                    self.cev.global = false;
                    // BOOLEAN is (FALSE, TRUE): TRUE is position 1.
                    let v = self.cev.expr_in(*c, None).map(|v| v.int() == Some(1));
                    self.take_issues(issues);
                    v
                }
            };
            match holds {
                Ok(true) => {
                    let conf = self.if_conf(label, alternatives, Some(i), issues);
                    return self.alternative(label, "if", i + 1, *region, stmts, conf);
                }
                Ok(false) => {}
                Err(s) => return Self::unknown(s),
            }
        }
        self.if_conf(label, alternatives, None, issues);
        ChildKind::Generate {
            what: "if",
            blocks: Vec::new(),
            param: None,
        }
    }

    /// The subtype whose values the choices of a case generate statement
    /// with expression `e` must give (LRM 11.8): that of an object it
    /// names, or of the type mark of a qualified expression or type
    /// conversion; or, for any other form, the values of its type.
    fn domain(&mut self, e: ExprId, top: ExprId) -> R<Domain> {
        let expr = self.cev.expr_of(e);
        let via = self.cev.fact_via(e);
        let named: Option<Sub> = match (&expr, via) {
            (Expr::Paren(x), _) => return self.domain(*x, top),
            // A name of an object, or of an element or a slice of one, is
            // the name of an object (LRM 6.4.1).
            (Expr::Name(_) | Expr::Selected { .. }, Some(Via::Value | Via::Element(_)))
            | (Expr::Apply { .. }, Some(Via::Index | Via::Slice)) => self.cev.name_sub(e)?,
            (Expr::Qualified { mark, .. }, _) => Some(self.cev.indication(*mark)?),
            (Expr::Apply { prefix, .. }, Some(Via::Conversion)) => {
                Some(self.cev.indication(*prefix)?)
            }
            // A function call: the subtype its return type mark denotes,
            // which is not evaluated here (see the module documentation).
            // An operator is no function call in form, so its domain is
            // the type.
            (
                Expr::Apply { .. } | Expr::Name(_) | Expr::Selected { .. },
                Some(Via::Overload(_)),
            ) => {
                return Ok(Domain::Unknown);
            }
            _ => None,
        };
        let ty = self.cev.type_of(top);
        match named {
            Some(Sub::Scalar(s)) => Ok(Domain::Scalar((*s).clone(), "subtype")),
            Some(Sub::Array(a)) => {
                let len = a.bounds.as_ref().and_then(|b| b.first()).map(|b| b.len());
                let Sub::Scalar(el) = &a.element else {
                    return Ok(Domain::Unknown);
                };
                Ok(Domain::Array(len, scalar_len(el)))
            }
            Some(_) => Ok(Domain::Unknown),
            None => {
                let Some(ty) = ty else {
                    return Ok(Domain::Unknown);
                };
                match self.cev.first_subtype(&ty)? {
                    Sub::Scalar(_) => Ok(Domain::Scalar(self.cev.base_scalar(&ty)?, "type")),
                    Sub::Array(a) => {
                        let Sub::Scalar(el) = &a.element else {
                            return Ok(Domain::Unknown);
                        };
                        let base = self.cev.base_scalar(&el.ty)?;
                        Ok(Domain::Array(None, scalar_len(&base)))
                    }
                    _ => Ok(Domain::Unknown),
                }
            }
        }
    }

    /// A case generate statement: the block of the alternative whose
    /// choices give the value of its expression (14.5.3), after the checks
    /// of its choices (11.8).
    pub(super) fn case_generate(
        &mut self,
        label: &Name,
        selector: ExprId,
        alternatives: &[(Vec<Choice>, RegionId, Vec<StmtId>)],
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        if !self.cev.is_typed(selector) {
            return Self::unknown(Stop::NotStatic(Why::Typing));
        }
        self.cev.global = false;
        let value = self.cev.expr_in(selector, None);
        let mut choices: Vec<(usize, ExprId, GenChoice)> = Vec::new();
        let mut others = None;
        let mut stop = None;
        for (i, (list, _, _)) in alternatives.iter().enumerate() {
            for c in list {
                match c {
                    Choice::Others => others = Some(i),
                    Choice::Expr(x) => {
                        if !self.cev.is_typed(*x) {
                            stop = Some(Stop::NotStatic(crate::eval::Why::Typing));
                            continue;
                        }
                        self.cev.global = false;
                        match self.cev.generate_choice(*x) {
                            Ok(v) => choices.push((i, *x, v)),
                            Err(s) => {
                                stop = Some(match (stop, s) {
                                    (Some(Stop::Failed), _) | (_, Stop::Failed) => Stop::Failed,
                                    (_, s) => s,
                                })
                            }
                        }
                    }
                }
            }
        }
        let domain = self.domain(selector, selector);
        self.take_issues(issues);
        let value = match (value, stop) {
            (Err(Stop::Failed), _) | (_, Some(Stop::Failed)) => return ChildKind::Failed,
            (Err(s), _) | (_, Some(s)) => return Self::unknown(s),
            (Ok(v), None) => v,
        };
        let domain = match domain {
            Ok(d) => d,
            Err(Stop::Failed) => return ChildKind::Failed,
            Err(_) => Domain::Unknown,
        };
        let faults = match &domain {
            Domain::Scalar(s, what) => {
                self.scalar_coverage(selector, s, what, &choices, others.is_some(), issues)
            }
            Domain::Array(len, values) => self.array_coverage(
                selector,
                &value,
                *len,
                *values,
                &choices,
                others.is_some(),
                issues,
            ),
            Domain::Unknown => false,
        };
        if faults {
            return ChildKind::Failed;
        }
        let chosen = choices
            .iter()
            .find(|(_, _, c)| match c {
                GenChoice::Value(w) => crate::eval::ops::equal(&value, w),
                GenChoice::Range(r) => r.contains(&value),
            })
            .map(|(i, _, _)| *i)
            .or(others);
        match chosen {
            Some(i) => {
                let labels: Vec<Option<Name>> = alternatives
                    .iter()
                    .map(|(_, r, _)| self.alternative_label(*r))
                    .collect();
                let conf = self.alternative_conf(label, true, &labels, Some(i), issues);
                let (_, region, stmts) = &alternatives[i];
                self.alternative(label, "case", i + 1, *region, stmts, conf)
            }
            // Every value the expression can have is given by a choice
            // (11.8), so a value that none gives is an error whether or not
            // the checks above apply to the domain.
            None => {
                let shown = self
                    .cev
                    .type_of(selector)
                    .and_then(|ty| self.cev.first_subtype(&ty).ok())
                    .map_or_else(String::new, |s| format!(" {}", self.show.value(&value, &s)));
                self.take_issues(issues);
                self.report(
                    issues,
                    selector,
                    code::CHOICE_MISSING,
                    format!(
                        "the value{shown} of this expression is given by no choice of this case generate statement (LRM 11.8)"
                    ),
                );
                ChildKind::Failed
            }
        }
    }

    fn report(&self, issues: &mut Vec<ElabIssue>, at: ExprId, code: &'static str, message: String) {
        issues.push(ElabIssue {
            arena: self.carena,
            at: crate::eval::Loc::Expr(at),
            code,
            severity: Severity::Error,
            message,
            related: None,
            more: Vec::new(),
        });
    }

    /// The choices of a case generate statement whose expression is of a
    /// discrete type: each value of `s` once and only once, and no other
    /// (11.8). Whether a fault was reported.
    fn scalar_coverage(
        &self,
        selector: ExprId,
        s: &Scalar,
        what: &str,
        choices: &[(usize, ExprId, GenChoice)],
        others: bool,
        issues: &mut Vec<ElabIssue>,
    ) -> bool {
        let (Some(lo), Some(hi)) = (s.range.low().value().int(), s.range.high().value().int())
        else {
            return false;
        };
        let name = if what == "type" {
            super::show::Show::ty_name(&s.ty)
        } else {
            self.show.sub(&Sub::of_scalar(s.clone()))
        };
        let shown = |v: i64| self.show.bound(v, Some(s));
        let mut faults = false;
        // Each choice as the interval of values it gives, with its order in
        // the source.
        let mut spans: Vec<(i64, i64, usize, ExprId)> = Vec::new();
        for (order, (_, x, c)) in choices.iter().enumerate() {
            let (a, b) = match c {
                GenChoice::Value(v) => match v.int() {
                    Some(v) => (v, v),
                    None => continue,
                },
                GenChoice::Range(r) => {
                    if r.is_null() {
                        continue;
                    }
                    match (r.low().value().int(), r.high().value().int()) {
                        (Some(a), Some(b)) => (a, b),
                        _ => continue,
                    }
                }
            };
            if a < lo || b > hi {
                let v = if a < lo { a } else { b };
                self.report(
                    issues,
                    *x,
                    code::CHOICE_OUTSIDE,
                    format!(
                        "choice value {} is not a value of the {what} {name} of the expression of this case generate statement (LRM 11.8)",
                        shown(v)
                    ),
                );
                faults = true;
            }
            spans.push((a, b, order, *x));
        }
        spans.sort_by_key(|&(a, b, order, _)| (a, b, order));
        // The span reaching furthest so far.
        let mut reach: Option<(i64, usize)> = None;
        let mut twice: FastSet<usize> = FastSet::default();
        for &(a, b, order, x) in &spans {
            if let Some((end, first)) = reach
                && a <= end
            {
                // Report at whichever of the two comes later in the source.
                let (later, at) = if order > first {
                    (order, x)
                } else {
                    (
                        first,
                        spans.iter().find(|s| s.2 == first).map_or(x, |s| s.3),
                    )
                };
                if twice.insert(later) {
                    self.report(
                        issues,
                        at,
                        code::CHOICE_TWICE,
                        format!(
                            "value {} is given by more than one choice of this case generate statement (LRM 11.8)",
                            shown(a.max(lo).min(end))
                        ),
                    );
                    faults = true;
                }
            }
            reach = match reach {
                Some((end, first)) if end >= b => Some((end, first)),
                _ => Some((b, order)),
            };
        }
        if !others && lo <= hi {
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
                let (a, b) = (a as i64, b as i64);
                let values = if a == b {
                    format!("value {}", shown(a))
                } else {
                    format!("values {} to {}", shown(a), shown(b))
                };
                self.report(
                    issues,
                    selector,
                    code::CHOICE_MISSING,
                    format!(
                        "{values} of the {what} {name} of this expression {} given by no choice (LRM 11.8)",
                        if a == b { "is" } else { "are" }
                    ),
                );
                faults = true;
            }
        }
        faults
    }

    /// The choices of a case generate statement whose expression is a
    /// one-dimensional array of characters (11.8). Whether a fault was
    /// reported.
    #[allow(clippy::too_many_arguments)]
    fn array_coverage(
        &self,
        selector: ExprId,
        value: &Value,
        len: Option<u128>,
        element_values: u128,
        choices: &[(usize, ExprId, GenChoice)],
        others: bool,
        issues: &mut Vec<ElabIssue>,
    ) -> bool {
        let mut faults = false;
        let mut seen: FastSet<Vec<i64>> = FastSet::default();
        let mut length: Option<usize> = len.map(|l| l as usize);
        for (_, x, c) in choices {
            let GenChoice::Value(v) = c else {
                continue;
            };
            let Some(e) = elements(v) else {
                continue;
            };
            match (len, length) {
                (Some(l), _) if e.len() as u128 != l => {
                    self.report(
                        issues,
                        *x,
                        code::CHOICE_OUTSIDE,
                        format!(
                            "this choice has {} elements, so it is no value of the subtype of the expression, which has {l} (LRM 11.8)",
                            e.len()
                        ),
                    );
                    faults = true;
                    continue;
                }
                (None, Some(l)) if e.len() != l => {
                    self.report(
                        issues,
                        *x,
                        code::CHOICE_LENGTH,
                        format!(
                            "this choice has {} elements and the first choice {l}; the choices of a case generate statement have one length (LRM 11.8)",
                            e.len()
                        ),
                    );
                    faults = true;
                    continue;
                }
                (None, None) => length = Some(e.len()),
                _ => {}
            }
            if !seen.insert(e) {
                self.report(
                    issues,
                    *x,
                    code::CHOICE_TWICE,
                    "this value is given by more than one choice of this case generate statement (LRM 11.8)".to_owned(),
                );
                faults = true;
            }
        }
        if let (Some(e), Some(l)) = (elements(value), length)
            && len.is_none()
            && e.len() != l
            && !choices.is_empty()
        {
            self.report(
                issues,
                selector,
                code::CHOICE_LENGTH,
                format!(
                    "the value of this expression has {} elements and the choices {l} (LRM 11.8)",
                    e.len()
                ),
            );
            faults = true;
        }
        if !others && !faults {
            let l = length.unwrap_or(0) as u32;
            let all = element_values.checked_pow(l);
            if all.is_none_or(|n| (seen.len() as u128) < n) {
                let all = all.map_or_else(|| format!("{element_values}**{l}"), |n| n.to_string());
                self.report(
                    issues,
                    selector,
                    code::CHOICE_MISSING,
                    format!(
                        "the choices give {} of the {all} values of length {l} of this expression, without others (LRM 11.8)",
                        seen.len()
                    ),
                );
                faults = true;
            }
        }
        faults
    }
}

/// The number of values of a scalar subtype.
fn scalar_len(s: &Scalar) -> u128 {
    match (s.range.low().value().int(), s.range.high().value().int()) {
        (Some(a), Some(b)) if a <= b => (i128::from(b) - i128::from(a) + 1) as u128,
        _ => 0,
    }
}
