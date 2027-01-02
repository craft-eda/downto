//! Sequential statements (LRM 10). A stack of its own holds the statements
//! around the one being lowered, so the native stack does not grow with the
//! nesting.
use super::actual::Named;
use super::process::Assigned;
use super::subprogram::Returns;
use super::*;
use crate::elab::process::Rule;
use crate::hir::{Expr as HirExpr, ExprId as Hir, StmtId as HirStmt, StmtKind as Source};
use crate::hir::{Values, Waveform, Waveforms};
use crate::infer::{Denotes, ObjClass, Origin as From, Via, decl_denotes};

/// How the target of an assignment gets its value.
#[derive(Clone, Copy)]
pub(super) enum How {
    Signal(Delay),
    Variable,
    Force { effective: bool },
}

/// What one alternative of an assignment assigns.
#[derive(Clone, Copy)]
pub(super) enum Side<'s> {
    Waveform(&'s Waveform),
    Value(Hir),
}

/// The right-hand side of an assignment by form.
pub(super) enum Form<'s> {
    Simple(Side<'s>),
    Conditional(Vec<(Side<'s>, Option<Hir>)>),
    Selected {
        selector: Hir,
        matching: bool,
        alternatives: Vec<(Side<'s>, &'s [hir::Choice])>,
    },
}

impl<'s> Form<'s> {
    pub(super) fn of_waveforms(w: &'s Waveforms) -> Self {
        match w {
            Waveforms::Simple(w) => Self::Simple(Side::Waveform(w)),
            Waveforms::Conditional(list) => {
                let one = |(w, c): &'s (Waveform, Option<Hir>)| (Side::Waveform(w), *c);
                Self::Conditional(list.iter().map(one).collect())
            }
            Waveforms::Selected {
                selector,
                matching,
                alternatives,
            } => Self::Selected {
                selector: *selector,
                matching: *matching,
                alternatives: (alternatives.iter())
                    .map(|(w, c)| (Side::Waveform(w), c.as_slice()))
                    .collect(),
            },
        }
    }

    fn of_values(v: &'s Values) -> Self {
        match v {
            Values::Simple(x) => Self::Simple(Side::Value(*x)),
            Values::Conditional(list) => {
                Self::Conditional(list.iter().map(|(x, c)| (Side::Value(*x), *c)).collect())
            }
            Values::Selected {
                selector,
                matching,
                alternatives,
            } => Self::Selected {
                selector: *selector,
                matching: *matching,
                alternatives: (alternatives.iter())
                    .map(|(x, c)| (Side::Value(*x), c.as_slice()))
                    .collect(),
            },
        }
    }

    /// The expressions in it that have a type where it has no error. A
    /// choice is looked at where it is evaluated.
    fn exprs(&self, out: &mut Vec<Hir>) {
        let side = |s: &Side<'_>, out: &mut Vec<Hir>| match s {
            Side::Waveform(Waveform::Elements(list)) => out.extend(list.iter().map(|e| e.0)),
            Side::Waveform(Waveform::Unaffected) => {}
            Side::Value(x) => out.push(*x),
        };
        match self {
            Self::Simple(s) => side(s, out),
            Self::Conditional(list) => {
                for (s, c) in list {
                    side(s, out);
                    out.extend(c);
                }
            }
            Self::Selected {
                selector,
                alternatives,
                ..
            } => {
                out.push(*selector);
                alternatives.iter().for_each(|(s, _)| side(s, out));
            }
        }
    }
}

/// The statements of a body while they are lowered.
struct Run<'b> {
    body: &'b hir::Body,
    levels: Vec<Level<'b>>,
    /// The number of loops around the statement being lowered, and the place
    /// of each label among them: none for that of a loop which has ended.
    depth: u32,
    labels: FastMap<&'b Name, Option<u32>>,
}

/// A list of statements being lowered.
struct Level<'b> {
    list: &'b [HirStmt],
    next: usize,
    out: Vec<StmtId>,
    /// Whether the list is never executed, and whether what is left of it is
    /// not, after a statement that always returns. Each counts in
    /// `Build::dead`.
    dead: bool,
    gone: bool,
    /// The statement that holds the list; none for the list of the body.
    of: Option<Compound<'b>>,
}

/// A statement that holds others, with what is lowered of it.
struct Compound<'b> {
    stmt: HirStmt,
    span: SpanId,
    nest: Nest<'b>,
    /// Whether every list so far that can be executed returns.
    returns: bool,
}

enum Nest<'b> {
    If {
        branches: &'b [(Option<Hir>, Vec<HirStmt>)],
        next: usize,
        /// The condition of the branch being lowered; none for `else`.
        condition: Option<ExprId>,
        done: Vec<Branch>,
        otherwise: Vec<StmtId>,
        /// Whether a condition before is always true.
        taken: bool,
    },
    Case {
        matching: bool,
        selector: ExprId,
        alternatives: &'b [(Vec<hir::Choice>, Vec<HirStmt>)],
        /// Those of the alternatives left, the next one last.
        choices: Vec<Vec<Choice>>,
        /// The one alternative that a selector with a value chooses.
        chosen: Option<usize>,
        done: Vec<Alternative>,
    },
    Loop {
        scheme: Scheme,
        label: Option<&'b Name>,
    },
}

/// The range of a loop.
pub(super) enum Repeated {
    Static(Range, Ty),
    Bounds(Hir, Direction, Hir),
    Attribute {
        prefix: Hir,
        dimension: u32,
        reverse: bool,
    },
}

const STATEMENT: &str = "what the statement does";

impl<'a> Build<'a> {
    /// The statements `list` of the body being lowered.
    pub(super) fn sequence(&mut self, body: &hir::Body, list: &[HirStmt]) -> R<Vec<StmtId>> {
        let first = Level {
            list,
            next: 0,
            out: Vec::with_capacity(list.len()),
            dead: false,
            gone: false,
            of: None,
        };
        let mut run = Run {
            body,
            levels: vec![first],
            depth: 0,
            labels: FastMap::default(),
        };
        let mut rule = None;
        loop {
            let Some(level) = run.levels.last_mut() else {
                return broken("the statements of a body are in no list");
            };
            if let Some(&s) = level.list.get(level.next) {
                level.next += 1;
                self.sequential(&mut run, s, &mut rule)?;
                continue;
            }
            let Some(level) = run.levels.pop() else {
                continue;
            };
            self.dead -= u32::from(level.dead) + u32::from(level.gone);
            match level.of {
                None => return Ok(level.out),
                Some(mut c) => {
                    c.returns &= level.dead || level.gone;
                    self.ended(&mut run, c, level.out)?;
                }
            }
        }
    }

    /// Lower the statement `s`, or begin with one that holds others.
    fn sequential<'b>(
        &mut self,
        run: &mut Run<'b>,
        s: HirStmt,
        rule: &mut Option<Rule<'a>>,
    ) -> R<()> {
        let st = run.body.stmt(s);
        let arena = self.statement_arena();
        let span = self.at(match st.label {
            Some(_) => Place::Label(arena, s),
            None => Place::Stmt(arena, s),
        });
        self.label = span;
        let within = |after, before| Some(Around::Within(arena, s, after, before));
        let nest = match &st.kind {
            Source::If { branches } => Nest::If {
                branches,
                next: 0,
                condition: None,
                done: Vec::with_capacity(branches.len()),
                otherwise: Vec::new(),
                taken: false,
            },
            Source::Case {
                matching,
                selector,
                alternatives,
            } => {
                let before = alternatives.iter().find_map(|a| a.1.first().copied());
                self.around = within(None, before);
                let lists = alternatives.iter().map(|a| a.0.as_slice());
                let what = "what a choice of the case statement stands for";
                let choices = self.choices(*selector, lists, what, span)?;
                let lowered = match choices {
                    Ok(mut choices) => {
                        choices.reverse();
                        let what = "the selector of the case statement";
                        let selector = self.actual(*selector, None, None, what)?;
                        Ok((choices, selector))
                    }
                    Err(u) => Err(u),
                };
                self.around = None;
                match lowered {
                    Ok((choices, selector)) => Nest::Case {
                        matching: *matching,
                        selector,
                        alternatives,
                        chosen: self.chosen(selector, &choices),
                        choices,
                        done: Vec::with_capacity(alternatives.len()),
                    },
                    Err(u) => {
                        let id = self.stmt(StmtKind::Unknown(u), span);
                        return self.finished(run, s, id);
                    }
                }
            }
            Source::Loop { scheme, body } => {
                self.around = within(None, body.first().copied());
                let scheme = self.scheme(scheme, span)?;
                self.around = None;
                match scheme {
                    Ok(scheme) => Nest::Loop {
                        scheme,
                        label: st.label.as_ref(),
                    },
                    Err(gap) => {
                        let what = "how often the loop runs";
                        let id = self.unknown_statement(gap, what, span);
                        return self.finished(run, s, id);
                    }
                }
            }
            kind => {
                let id = self.simple(run, s, kind, rule, span)?;
                if let Source::Return(_) = kind {
                    self.returned(run);
                }
                return self.finished(run, s, id);
            }
        };
        let of = Compound {
            stmt: s,
            span,
            nest,
            returns: true,
        };
        self.go_on(run, of)
    }

    /// What is left of the list being lowered is never executed.
    fn returned(&mut self, run: &mut Run<'_>) {
        if let Some(l) = run.levels.last_mut()
            && !std::mem::replace(&mut l.gone, true)
        {
            self.dead += 1;
        }
    }

    /// The alternative that the value of `selector` chooses, if it has one:
    /// `choices` are those of the alternatives, the last one first.
    fn chosen(&self, selector: ExprId, choices: &[Vec<Choice>]) -> Option<usize> {
        let ExprKind::Value(v) = &self.exprs[selector.index()].kind else {
            return None;
        };
        let is = |c: &Choice| match (c, v) {
            (Choice::Others, _) => true,
            (Choice::Value(c), v) => c == v,
            (Choice::Range(r), Value::Integer(i)) => {
                let (low, high) = match r.direction {
                    Direction::To => (r.left, r.right),
                    Direction::Downto => (r.right, r.left),
                };
                (low..=high).contains(i)
            }
            _ => false,
        };
        choices.iter().rev().position(|list| list.iter().any(is))
    }

    /// The value of a condition, if it has one.
    fn truth(&self, x: ExprId) -> Option<bool> {
        match &self.exprs[x.index()].kind {
            ExprKind::Value(Value::Integer(i)) => Some(*i != 0),
            _ => None,
        }
    }

    /// Add the statement `id`, which `s` is lowered to, to the list being
    /// lowered.
    fn finished(&mut self, run: &mut Run<'_>, s: HirStmt, id: StmtId) -> R<()> {
        let label = &run.body.stmt(s).label;
        self.labels(label.as_ref(), Attributed::Statement(id));
        self.stmts[id.index()].label = label.clone();
        match run.levels.last_mut() {
            Some(l) => l.out.push(id),
            None => return broken("a statement is in no list"),
        }
        Ok(())
    }

    /// The list of statements that the statement `c` holds is lowered to
    /// `list`.
    fn ended<'b>(&mut self, run: &mut Run<'b>, mut c: Compound<'b>, list: Vec<StmtId>) -> R<()> {
        match &mut c.nest {
            Nest::If {
                condition,
                done,
                otherwise,
                ..
            } => match condition.take() {
                Some(condition) => done.push(Branch {
                    condition,
                    body: list,
                }),
                None => otherwise.extend(list),
            },
            Nest::Case { choices, done, .. } => done.push(Alternative {
                choices: choices.pop().unwrap_or_default(),
                body: list,
            }),
            Nest::Loop { scheme, label } => {
                run.depth -= 1;
                if let Some(l) = label {
                    run.labels.insert(l, None);
                }
                let kind = StmtKind::Loop {
                    scheme: scheme.clone(),
                    body: list,
                };
                let id = self.stmt(kind, c.span);
                return self.finished(run, c.stmt, id);
            }
        }
        self.go_on(run, c)
    }

    /// Begin with the next list of statements that `c` holds, or end `c`.
    fn go_on<'b>(&mut self, run: &mut Run<'b>, mut c: Compound<'b>) -> R<()> {
        let mut dead = false;
        let list = match &mut c.nest {
            Nest::If {
                branches,
                next,
                condition,
                taken,
                ..
            } => match branches.get(*next) {
                Some((x, list)) => {
                    if let Some(x) = x {
                        let before = &branches[..*next];
                        let after = before.iter().rev().find_map(|b| b.1.last().copied());
                        let arena = self.statement_arena();
                        let first = list.first().copied();
                        self.label = c.span;
                        self.around = Some(Around::Within(arena, c.stmt, after, first));
                        let is = self.condition(*x, "a condition of the if statement")?;
                        *condition = Some(is);
                        self.around = None;
                        let truth = self.truth(is);
                        dead = *taken || truth == Some(false);
                        *taken |= truth == Some(true);
                    } else {
                        dead = std::mem::replace(taken, true);
                    }
                    *next += 1;
                    Some(list)
                }
                None => {
                    c.returns &= *taken;
                    None
                }
            },
            Nest::Case {
                alternatives,
                done,
                chosen,
                ..
            } => {
                dead = chosen.is_some_and(|c| c != done.len());
                alternatives.get(done.len()).map(|a| &a.1)
            }
            Nest::Loop { label, scheme } => {
                dead = match scheme {
                    Scheme::For {
                        range: Bounds::Static(r),
                        ..
                    } => match r.direction {
                        Direction::To => r.left > r.right,
                        Direction::Downto => r.left < r.right,
                    },
                    Scheme::While(x) => self.truth(*x) == Some(false),
                    _ => false,
                };
                run.depth += 1;
                if let Some(l) = label {
                    run.labels.insert(l, Some(run.depth));
                }
                match &run.body.stmt(c.stmt).kind {
                    Source::Loop { body, .. } => Some(body),
                    _ => return broken("a loop has no statements"),
                }
            }
        };
        if let Some(list) = list {
            self.dead += u32::from(dead);
            run.levels.push(Level {
                list,
                next: 0,
                out: Vec::with_capacity(list.len()),
                dead,
                gone: false,
                of: Some(c),
            });
            return Ok(());
        }
        // A case statement always has an alternative (LRM 10.9).
        if c.returns {
            self.returned(run);
        }
        let kind = match c.nest {
            Nest::If {
                done, otherwise, ..
            } => StmtKind::If {
                branches: done,
                otherwise,
            },
            Nest::Case {
                matching,
                selector,
                done,
                ..
            } => StmtKind::Case {
                matching,
                selector,
                alternatives: done,
            },
            Nest::Loop { .. } => return broken("a loop has more than one list of statements"),
        };
        let id = self.stmt(kind, c.span);
        self.finished(run, c.stmt, id)
    }

    /// A statement that is not known for the reason `gap`.
    pub(super) fn unknown_statement(&mut self, gap: Gap, what: &str, span: SpanId) -> StmtId {
        let u = self.unknown(gap, what.to_owned(), span);
        self.stmt(StmtKind::Unknown(u), span)
    }

    /// The gap of a statement with an error.
    pub(super) fn wrong(&self, s: HirStmt, stop: Stop) -> Gap {
        Gap::Read {
            at: vec![(self.statement_arena(), Loc::Stmt(s))],
            around: None,
            stop,
            limit: None,
        }
    }

    /// The gap of the statement `s`, whose expression `x` has no type.
    pub(super) fn wrong_part(&self, s: HirStmt, x: Hir) -> Gap {
        let arena = self.statement_arena();
        Gap::Read {
            at: vec![(arena, Loc::Expr(x)), (arena, Loc::Stmt(s))],
            around: None,
            stop: Stop::NotStatic(Why::Typing),
            limit: None,
        }
    }

    /// An expression of the statement `kind` without a type, if there is one:
    /// an error in it can leave the others without.
    pub(super) fn untyped_part(&mut self, kind: &Source) -> R<Option<Hir>> {
        let mut list = Vec::new();
        match kind {
            Source::SignalAssign {
                target,
                delay,
                value,
                ..
            } => {
                list.push(*target);
                if let Some(hir::Delay::Inertial { reject }) = delay {
                    list.extend(reject);
                }
                Form::of_waveforms(value).exprs(&mut list);
            }
            Source::VariableAssign { target, value } | Source::Force { target, value, .. } => {
                list.push(*target);
                Form::of_values(value).exprs(&mut list);
            }
            Source::Release { target, .. } => list.push(*target),
            Source::Wait { on, until, timeout } => {
                list.extend(on.iter().chain(until).chain(timeout));
            }
            Source::Assert {
                condition,
                report,
                severity,
            } => list.extend([condition].into_iter().chain(report).chain(severity)),
            Source::Report { message, severity } => {
                list.extend([message].into_iter().chain(severity));
            }
            Source::Call(x) | Source::InstanceOrCall(x) => list.push(*x),
            Source::Next { condition, .. } | Source::Exit { condition, .. } => {
                list.extend(condition);
            }
            Source::Return(x) => list.extend(x),
            _ => {}
        }
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        // `null` in a waveform is no value.
        let null = |x| matches!(ev.expr_of(x), HirExpr::Literal(hir::Literal::Null));
        let waveform = matches!(kind, Source::SignalAssign { .. });
        Ok(list
            .into_iter()
            .find(|x| !ev.is_typed(*x) && !(waveform && null(*x))))
    }

    /// A statement `s` that holds no other.
    fn simple(
        &mut self,
        run: &Run<'_>,
        s: HirStmt,
        kind: &Source,
        rule: &mut Option<Rule<'a>>,
        span: SpanId,
    ) -> R<StmtId> {
        if let Some(x) = self.untyped_part(kind)? {
            let gap = self.wrong_part(s, x);
            return Ok(self.unknown_statement(gap, STATEMENT, span));
        }
        let failed = |b: &mut Self| {
            let gap = b.wrong(s, Stop::Failed);
            Ok(b.unknown_statement(gap, STATEMENT, span))
        };
        let kind = match kind {
            Source::Null => StmtKind::Null,
            Source::Wait { on, until, timeout } => {
                let what = "a name of the sensitivity clause";
                let names = match self.signals(on, what)? {
                    Ok(names) => names,
                    Err(x) => {
                        let gap = self.wrong_part(s, x);
                        return Ok(self.unknown_statement(gap, STATEMENT, span));
                    }
                };
                // Without a sensitivity clause the names are those of the
                // condition (LRM 10.2).
                let (on, also) = match until {
                    Some(x) if on.is_empty() => {
                        let (db, project) = (self.db, self.project);
                        let arena = self.statement_arena();
                        let site = self.instance_of(arena).cloned();
                        let rule = rule.get_or_insert_with(|| Rule::new(db, project, arena, site));
                        let (names, open, also) = rule.condition(*x);
                        let (mut names, also) = self.sensitive(&names, None, &also, span)?;
                        let why = "has an index that may not be static";
                        names.extend(self.more(open.as_ref(), why, span));
                        (names, also)
                    }
                    _ => (names, Vec::new()),
                };
                StmtKind::Wait {
                    on,
                    also,
                    until: match until {
                        Some(x) => Some(self.condition(*x, "the condition of the wait statement")?),
                        None => None,
                    },
                    timeout: self.optional(*timeout, "the timeout of the wait statement")?,
                }
            }
            Source::Assert { .. } => self.assertion(kind)?,
            Source::Report { message, severity } => StmtKind::Report {
                message: self.actual(*message, None, None, "the message of the report")?,
                severity: self.optional(*severity, "the severity of the report")?,
            },
            Source::SignalAssign { guarded: true, .. } => return failed(self),
            Source::SignalAssign { .. } => return self.assignment(kind, s, None, span),
            Source::VariableAssign { target, value } => {
                if !self.is_assignable(*target, ObjClass::Variable)? {
                    return failed(self);
                }
                return self.assign(*target, How::Variable, &Form::of_values(value), span);
            }
            Source::Force {
                target,
                mode,
                value,
            } => {
                if !self.is_assignable(*target, ObjClass::Signal)? {
                    return failed(self);
                }
                let effective = match self.is_effective(*target, *mode)? {
                    Ok(e) => e,
                    Err(gap) => return Ok(self.unknown_statement(gap, STATEMENT, span)),
                };
                let how = How::Force { effective };
                return self.assign(*target, how, &Form::of_values(value), span);
            }
            Source::Release { target, mode } => {
                if !self.is_assignable(*target, ObjClass::Signal)? {
                    return failed(self);
                }
                let effective = match self.is_effective(*target, *mode)? {
                    Ok(e) => e,
                    Err(gap) => return Ok(self.unknown_statement(gap, STATEMENT, span)),
                };
                StmtKind::Release {
                    target: self.target(*target, span)?,
                    effective,
                }
            }
            Source::Call(x) => return self.procedure(*x, span),
            Source::Next { label, condition } | Source::Exit { label, condition } => {
                let outward = match label {
                    None => run.depth.checked_sub(1).map(|_| 0),
                    Some(l) => {
                        let at = run.labels.get(l).copied().flatten();
                        at.map(|at| run.depth - at)
                    }
                };
                // Of no loop around it: an error (LRM 10.11, 10.12).
                let Some(outward) = outward else {
                    return failed(self);
                };
                let next = matches!(kind, Source::Next { .. });
                let what = match next {
                    true => "the condition of the next statement",
                    false => "the condition of the exit statement",
                };
                let condition = match condition {
                    Some(x) => Some(self.condition(*x, what)?),
                    None => None,
                };
                match next {
                    true => StmtKind::Next { outward, condition },
                    false => StmtKind::Exit { outward, condition },
                }
            }
            Source::Return(x) => {
                let kind = match (&self.subprograms.returns, x) {
                    (Returns::Nothing, None) => StmtKind::Return { value: None },
                    (Returns::Value(ty, sub), Some(x)) => {
                        let (ty, sub) = (*ty, sub.clone());
                        let what = "the value returned";
                        let arena = self.statement_arena();
                        let of = self.replay()?.ev(arena).expr_of(*x);
                        let value = match (ty, of) {
                            // The result gives an aggregate its type.
                            (Known::Unknown(u), HirExpr::Aggregate(_)) => {
                                self.expr(ty, ExprKind::Unknown(u), span)
                            }
                            _ => self.converted_to(ty, sub.as_ref(), *x, what, span)?,
                        };
                        StmtKind::Return { value: Some(value) }
                    }
                    // Outside of a subprogram, or without the value of a
                    // function or with one of a procedure (LRM 10.13).
                    _ => return failed(self),
                };
                return Ok(self.stmt(kind, span));
            }
            // What is no sequential statement stands here in error.
            _ => return failed(self),
        };
        Ok(self.stmt(kind, span))
    }

    /// The assertion statement `kind` (LRM 10.3).
    fn assertion(&mut self, kind: &Source) -> R<StmtKind> {
        let Source::Assert {
            condition,
            report,
            severity,
        } = kind
        else {
            return broken("an assertion has no condition");
        };
        Ok(StmtKind::Assert {
            condition: self.condition(*condition, "the condition of the assertion")?,
            report: self.optional(*report, "the message of the assertion")?,
            severity: self.optional(*severity, "the severity of the assertion")?,
        })
    }

    fn optional(&mut self, x: Option<Hir>, what: &str) -> R<Option<ExprId>> {
        x.map(|x| self.actual(x, None, None, what)).transpose()
    }

    /// The statement of the equivalent process of a concurrent procedure
    /// call or assertion statement (LRM 11.4, 11.5).
    pub(super) fn concurrent(&mut self, kind: &Source, span: SpanId) -> R<StmtId> {
        match kind {
            Source::Call(x) | Source::InstanceOrCall(x) => self.procedure(*x, span),
            kind => {
                let kind = self.assertion(kind)?;
                Ok(self.stmt(kind, span))
            }
        }
    }

    /// The call `x` of a procedure (LRM 10.7).
    fn procedure(&mut self, x: Hir, span: SpanId) -> R<StmtId> {
        let arena = self.statement_arena();
        let kind = match self.procedure_call(arena, x, "what the call does", span)? {
            Ok(call) => StmtKind::Call(call),
            Err(u) => StmtKind::Unknown(u),
        };
        Ok(self.stmt(kind, span))
    }

    /// The names `list` of a sensitivity list or clause as written, or the
    /// one that is that of no signal, which is an error (LRM 10.2, 11.3).
    pub(super) fn signals(&mut self, list: &[Hir], what: &str) -> R<Result<Vec<ExprId>, Hir>> {
        let (db, project) = (self.db, self.project);
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        for x in list {
            if !ev.is_typed(*x) {
                continue;
            }
            // Down to the object: also through the attributes that are
            // signals (LRM 16.2.4).
            let (whole, mut x) = (*x, *x);
            let signal = loop {
                let (root, _) = ev.parts(x);
                if ev.seen_via(root) == Some(Via::Value) {
                    let k = ev.seen_decl(root);
                    break k.is_none_or(|k| match decl_denotes(db, project, &k) {
                        Denotes::Object(o) => o.class == ObjClass::Signal,
                        Denotes::Unknown => true,
                        _ => false,
                    });
                }
                x = match ev.expr_of(root) {
                    HirExpr::Attribute { prefix, .. } => prefix,
                    HirExpr::Apply { prefix, .. }
                        if matches!(ev.expr_of(prefix), HirExpr::Attribute { .. }) =>
                    {
                        prefix
                    }
                    HirExpr::External { .. } => break true,
                    _ => break false,
                };
            };
            if !signal {
                return Ok(Err(whole));
            }
        }
        let names = list.iter().map(|x| self.actual(*x, None, None, what));
        names.collect::<R<_>>().map(Ok)
    }

    /// The declarations of the objects that the target `x` is made of: more
    /// than one for an aggregate.
    fn targets(&mut self, x: Hir) -> R<Vec<Denotes>> {
        let (db, project) = (self.db, self.project);
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        let mut out = Vec::new();
        let mut todo = vec![x];
        while let Some(x) = todo.pop() {
            match ev.expr_of(x) {
                HirExpr::Paren(x) => todo.push(x),
                HirExpr::Aggregate(list) => todo.extend(list.iter().rev().map(|a| a.value)),
                _ => {
                    let (root, _) = ev.parts(x);
                    let k = ev.seen_decl(root);
                    out.push(k.map_or(Denotes::Unknown, |k| decl_denotes(db, project, &k)));
                }
            }
        }
        Ok(out)
    }

    /// Whether the target `x` is made of objects of the class `class`, as
    /// far as is known.
    pub(super) fn is_assignable(&mut self, x: Hir, class: ObjClass) -> R<bool> {
        Ok(self.targets(x)?.iter().all(|d| match d {
            Denotes::Object(o) => o.class == class,
            Denotes::Unknown => true,
            _ => false,
        }))
    }

    /// Whether a force or release of the target `x` is one of its effective
    /// value and not of its driving value (LRM 10.5.2.1).
    fn is_effective(&mut self, x: Hir, mode: Option<hir::ForceMode>) -> R<Result<bool, Gap>> {
        match mode {
            Some(hir::ForceMode::In) => return Ok(Ok(true)),
            Some(hir::ForceMode::Out) => return Ok(Ok(false)),
            None => {}
        }
        // The object of an external name can be a port too, also where an alias
        // names it (LRM 6.6.2, 8.7).
        let arena = self.statement_arena();
        if let Some(k) = self.external_key(arena, x)? {
            return Ok(Ok(match ty::decl_kind(self.db, &k) {
                Some(DeclKind::InterfaceObject { mode, .. }) => mode == hir::Mode::In,
                _ => true,
            }));
        }
        // An aggregate is no such target.
        Ok(match self.targets(x)?.pop() {
            Some(Denotes::Object(o)) if matches!(o.origin, From::Port | From::Parameter) => {
                Ok(o.mode == Some(hir::Mode::In))
            }
            Some(Denotes::Object(o)) if o.key.is_some() => Ok(true),
            _ => Err(Gap::Unsupported(
                "is not lowered where the target has no declaration that gives the force mode",
            )),
        })
    }

    pub(super) fn target(&mut self, x: Hir, span: SpanId) -> R<ExprId> {
        let arena = self.statement_arena();
        let at = self.at_expr(arena, x, span);
        self.tree(arena, x, None, "the target", at)
    }

    /// The choices of the alternatives of the assignment `form`, or why one
    /// is not known.
    pub(super) fn form_choices(
        &mut self,
        form: &Form<'_>,
        span: SpanId,
    ) -> R<Result<Vec<Vec<Choice>>, UnknownId>> {
        let Form::Selected {
            selector,
            alternatives,
            ..
        } = form
        else {
            return Ok(Ok(Vec::new()));
        };
        let lists = alternatives.iter().map(|a| a.1);
        self.choices(
            *selector,
            lists,
            "what a choice of the assignment stands for",
            span,
        )
    }

    /// The assignment of `form` to the target `x`, which gets it as `how`
    /// says.
    fn assign(&mut self, x: Hir, how: How, form: &Form<'_>, span: SpanId) -> R<StmtId> {
        let choices = match self.form_choices(form, span)? {
            Ok(c) => c,
            Err(u) => return Ok(self.stmt(StmtKind::Unknown(u), span)),
        };
        let target = self.target(x, span)?;
        let to = Assigned {
            target,
            sub: self.target_sub(x, target)?,
            how,
            span,
        };
        self.form(&to, form, choices)
    }

    /// The simple, conditional or selected assignment `form`, the last two
    /// as the if and case statements they are equivalent to (LRM 10.5.2 to
    /// 10.5.4, 10.6.2 to 10.6.4).
    pub(super) fn form(
        &mut self,
        to: &Assigned,
        form: &Form<'_>,
        choices: Vec<Vec<Choice>>,
    ) -> R<StmtId> {
        match form {
            Form::Simple(s) => self.side(to, *s),
            Form::Conditional(list) => {
                let mut branches = Vec::with_capacity(list.len());
                let mut otherwise = Vec::new();
                for (s, c) in list {
                    let condition = match c {
                        Some(c) => Some(self.condition(*c, "a condition of the assignment")?),
                        None => None,
                    };
                    let body = vec![self.side(to, *s)?];
                    match condition {
                        Some(condition) => branches.push(Branch { condition, body }),
                        None => otherwise = body,
                    }
                }
                let kind = StmtKind::If {
                    branches,
                    otherwise,
                };
                Ok(self.stmt(kind, to.span))
            }
            Form::Selected {
                selector,
                matching,
                alternatives,
            } => {
                let selector = self.actual(*selector, None, None, "the selector")?;
                let mut out = Vec::with_capacity(alternatives.len());
                for ((s, _), choices) in alternatives.iter().zip(choices) {
                    let body = vec![self.side(to, *s)?];
                    out.push(Alternative { choices, body });
                }
                let kind = StmtKind::Case {
                    matching: *matching,
                    selector,
                    alternatives: out,
                };
                Ok(self.stmt(kind, to.span))
            }
        }
    }

    /// The assignment of one alternative.
    fn side(&mut self, to: &Assigned, s: Side<'_>) -> R<StmtId> {
        let target = to.target;
        let kind = match (to.how, s) {
            (How::Signal(delay), Side::Waveform(w)) => {
                let waveform = self.waveform(to, w)?;
                StmtKind::SignalAssign {
                    target,
                    delay,
                    waveform,
                }
            }
            (How::Variable, Side::Value(x)) => StmtKind::VariableAssign {
                target,
                value: self.assigned(to, x)?,
            },
            (How::Force { effective }, Side::Value(x)) => StmtKind::Force {
                target,
                effective,
                value: self.assigned(to, x)?,
            },
            _ => return broken("an assignment assigns what its target cannot have"),
        };
        Ok(self.stmt(kind, to.span))
    }

    /// The choices of each alternative of a case statement or selected
    /// assignment of the selector `of`, or why one is not known.
    fn choices<'s>(
        &mut self,
        of: Hir,
        alternatives: impl Iterator<Item = &'s [hir::Choice]>,
        what: &str,
        span: SpanId,
    ) -> R<Result<Vec<Vec<Choice>>, UnknownId>> {
        let arena = self.statement_arena();
        let mut lists = Vec::new();
        for choices in alternatives {
            let mut out = Vec::with_capacity(choices.len());
            for c in choices {
                out.push(match c {
                    hir::Choice::Others => Choice::Others,
                    hir::Choice::Expr(x) => match self.case_choice(arena, *x)? {
                        Ok(c) => c,
                        Err(stop) => {
                            let at = self.at_expr(arena, *x, span);
                            // The selector gives a choice its type.
                            let gap = Gap::Read {
                                at: vec![(arena, Loc::Expr(*x)), (arena, Loc::Expr(of))],
                                around: self.around.clone(),
                                stop,
                                limit: None,
                            };
                            return Ok(Err(self.unknown(gap, what.to_owned(), at)));
                        }
                    },
                });
            }
            lists.push(out);
        }
        Ok(Ok(lists))
    }

    /// The iteration scheme of a loop, with the object that is its parameter
    /// (LRM 10.10).
    fn scheme(&mut self, scheme: &hir::Scheme, span: SpanId) -> R<Result<Scheme, Gap>> {
        let d = match scheme {
            hir::Scheme::Forever => return Ok(Ok(Scheme::Forever)),
            hir::Scheme::While(x) => {
                let what = "the condition of the loop";
                return Ok(Ok(Scheme::While(self.condition(*x, what)?)));
            }
            hir::Scheme::For { parameter, .. } => *parameter,
        };
        let arena = self.statement_arena();
        let source = self.source(arena);
        let (Some(DeclData::Parameter(x)), Some(key)) =
            (source.data().get(d.0 as usize), source.table.key(d))
        else {
            // Without a name, which is an error.
            let s = self.statement_of(span)?;
            return Ok(Err(self.wrong(s, Stop::NotStatic(Why::Typing))));
        };
        let (x, key) = (*x, key.clone());
        let range = match self.loop_range(arena, x)? {
            Ok(r) => r,
            Err(stop) => return Ok(Err(self.read(arena, x, stop, self.around.clone()))),
        };
        // The type of the parameter is the base type of the range.
        let base = match (self.indication(&key), &range) {
            (Some(d), _) => d.base,
            (None, Repeated::Static(_, t)) => t.clone(),
            (None, _) => {
                let stop = Stop::NotStatic(Why::Typing);
                return Ok(Err(self.read(arena, x, stop, self.around.clone())));
            }
        };
        let range = self.bounds_of(range, "the loop range")?;
        let at = self.span(&key);
        let ty = self.first(&base, &format!("loop parameter {}", key.name), at)?;
        let object = Object {
            name: key.name.clone(),
            kind: ObjectKind::LoopParameter,
            ty,
            init: None,
            region: self.region,
            package: None,
            span: at,
        };
        let parameter = self.object(&key, object);
        Ok(Ok(Scheme::For { parameter, range }))
    }

    /// The range `r`, with the expressions of its bounds where these have no
    /// value.
    pub(super) fn bounds_of(&mut self, r: Repeated, what: &str) -> R<Bounds> {
        Ok(match r {
            Repeated::Static(r, _) => Bounds::Static(r),
            Repeated::Bounds(left, direction, right) => {
                let left = self.actual(left, None, None, &format!("the left bound of {what}"))?;
                let right =
                    self.actual(right, None, None, &format!("the right bound of {what}"))?;
                Bounds::Dynamic(DynamicRange::Bounds {
                    left,
                    direction,
                    right,
                })
            }
            Repeated::Attribute {
                prefix,
                dimension,
                reverse,
            } => Bounds::Dynamic(DynamicRange::Attribute {
                prefix: {
                    let what = format!("the array that gives {what}");
                    let expr = self.actual(prefix, None, None, &what)?;
                    let ty = self.exprs[expr.index()].ty;
                    self.through_access(Named { expr, ty }).expr
                },
                dimension,
                reverse,
            }),
        })
    }

    /// The discrete range `x` of a loop.
    pub(super) fn loop_range(&mut self, arena: Arena, x: Hir) -> R<Result<Repeated, Stop>> {
        let mut x = x;
        let inside = self.is_inside();
        loop {
            let written = self.replay()?.ev(arena).expr_of(x);
            // Evaluation of a bound without a static class could copy a large
            // constant before it finds out.
            let mut stop = Stop::NotStatic(Why::Object);
            if self.has_class(arena, x)? || !matches!(written, HirExpr::Range { .. }) {
                let ev = self.replay()?.ev(arena);
                let found = ev.discrete_range(x);
                ev.take_issues();
                match found.map(|s| (s.range.bounds(), s.ty)) {
                    Ok((Some(b), t)) => return Ok(Ok(Repeated::Static(range(&b), t))),
                    Ok((None, _)) => stop = Stop::NotStatic(Why::Typing),
                    Err(s) => stop = s,
                }
            }
            let ev = self.replay()?.ev(arena);
            match written {
                HirExpr::Paren(y) => x = y,
                HirExpr::Range {
                    left,
                    direction,
                    right,
                } => {
                    let direction = match direction {
                        hir::Direction::To => Direction::To,
                        hir::Direction::Downto => Direction::Downto,
                    };
                    return Ok(Ok(Repeated::Bounds(left, direction, right)));
                }
                HirExpr::Subtype(s) => match s.constraint {
                    Some(hir::Constraint::Range(y)) => x = y,
                    _ => return Ok(Err(stop)),
                },
                HirExpr::Attribute { .. } | HirExpr::Apply { .. } => {
                    let (attribute, dimension) = match &written {
                        HirExpr::Apply { prefix, args } => match args.as_slice() {
                            [
                                hir::Assoc {
                                    formal: None,
                                    actual: hir::Actual::Expr(n),
                                },
                            ] => (*prefix, ev.expr_in(*n, None).map(|n| n.int())),
                            _ => return Ok(Err(stop)),
                        },
                        _ => (x, Ok(Some(1))),
                    };
                    ev.take_issues();
                    let HirExpr::Attribute {
                        prefix,
                        designator: Some(name),
                        ..
                    } = ev.expr_of(attribute)
                    else {
                        return Ok(Err(stop));
                    };
                    let reverse = match name.as_str() {
                        "range" => false,
                        "reverse_range" => true,
                        _ => return Ok(Err(stop)),
                    };
                    let dimension = match dimension {
                        Ok(Some(n)) => u32::try_from(n).ok().and_then(|n| n.checked_sub(1)),
                        _ => None,
                    };
                    return Ok(match dimension {
                        Some(dimension)
                            if ev.is_typed(prefix) && (stop != Stop::Failed || inside) =>
                        {
                            Ok(Repeated::Attribute {
                                prefix,
                                dimension,
                                reverse,
                            })
                        }
                        _ => Err(stop),
                    });
                }
                _ => return Ok(Err(stop)),
            }
        }
    }
}
