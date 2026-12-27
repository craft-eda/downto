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
//! The choices of a case generate statement are checked as those of a case
//! statement are ([`crate::eval::choices`]); a value of the expression that
//! no choice gives is an error whatever the domain.
use super::block::{ChildKind, Elab, Generated, Item, ItemKind, Region};
use super::typed::Typed;
use super::{ElabIssue, code};
use crate::base::{FastSet, Name};
use crate::eval::choices::{Domain, Form, Selection};
use crate::eval::{Const, DeclVal, GenChoice, Severity, Stop, Sub, Value, Why};
use crate::hir::{self, Choice, DeclData, DeclId, ExprId, RegionId, StmtId};
use crate::resolve::Arena;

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
            // What is elaborated is given up once the limit on work is passed.
            self.meter.spend(1);
            if self.meter.over() {
                break;
            }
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
        self.meter.spend(1);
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
        let sel = Selection::new(
            Form::Generate,
            false,
            selector,
            alternatives.iter().map(|(c, _, _)| c),
        );
        let choices = self.cev.choice_values(&sel);
        let domain = self.cev.choice_domain(selector, None);
        self.take_issues(issues);
        let value = match (value, choices.stop) {
            (Err(Stop::Failed), _) | (_, Some(Stop::Failed)) => return ChildKind::Failed,
            (Err(s), _) | (_, Some(s)) => return Self::unknown(s),
            (Ok(v), None) => v,
        };
        let domain = match domain {
            Ok(d) => d,
            Err(Stop::Failed) => return ChildKind::Failed,
            Err(_) => Domain::Unknown,
        };
        let faults = self.cev.choice_coverage(&sel, &domain, &choices);
        let faults = self
            .cev
            .choice_value_length(&sel, &domain, &choices, &value)
            || faults != Ok(false);
        self.take_issues(issues);
        if faults {
            return ChildKind::Failed;
        }
        let chosen = choices
            .values
            .iter()
            .find(|(_, _, c)| match c {
                GenChoice::Value(w) => crate::eval::ops::equal(&value, w),
                GenChoice::Range(r) => r.contains(&value),
            })
            .map(|(i, _, _)| *i)
            .or(sel.others);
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
}
