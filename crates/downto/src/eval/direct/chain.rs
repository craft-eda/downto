//! Long chains of operators. The left operand of `a + b + c` is the
//! operator `a + b` (LRM 9.1), so a chain is a tree as deep as it has
//! operators. The evaluator walks its left spine with a stack of its own:
//! each operator waits there for the value of its left operand, then
//! evaluates its right operand, unless the left one cuts a short-circuit
//! operation short (LRM 9.2.1), exactly as [`Ev::expr_in`] does for one
//! operator. A declared operator, such as one of NUMERIC_STD, is called
//! with its left operand evaluated already: the call reads that value
//! instead of evaluating the operand, so each call returns before the
//! next one starts and the native stack does not grow with the chain. The
//! outermost declared operator starts the run, as its call would: every
//! call of the chain reports failures at it and counts against one budget.
//! Each call finds its body while the spine is walked, outermost first,
//! before any operand is evaluated, as nested calls do: during library
//! elaboration, the bodies are asked for in the same order and number.
use super::*;

/// An operator on the left spine, waiting for its left operand.
enum Pending {
    Predefined {
        e: ExprId,
        sig: Rc<OpSig>,
        rhs: ExprId,
        t: Box<Typed>,
    },
    Declared {
        e: ExprId,
        lhs: ExprId,
        key: DeclKey,
        t: Box<Typed>,
        /// What the call found before its actuals.
        found: Option<R<(hir::BodyId, super::super::interp::Link)>>,
    },
}

/// Where the walk down the left spine ended.
enum Walk {
    /// At the first operand, evaluated once the walk is over.
    Leaf(ExprId),
    /// With the value of the operand below the last operator.
    Done(R<Value>),
    /// At a call that fails before its actuals, which are not evaluated.
    Unread,
}

impl Ev<'_> {
    /// Whether `e` is a binary operator whose left operand is a binary
    /// operator: the shape [`Ev::chain_value`] walks.
    pub(super) fn chained(&self, e: ExprId) -> bool {
        matches!(self.cx.src.expr(e), Expr::Binary { lhs, .. }
            if matches!(self.cx.src.expr(*lhs), Expr::Binary { .. }))
    }

    /// The value given for `e` of the arena being evaluated, if a chain
    /// computed it before the call that reads it.
    pub(super) fn take_given(&mut self, e: ExprId) -> Option<R<Value>> {
        let arena = self.cx.arena;
        let i = self
            .given
            .iter()
            .rposition(|(a, x, _)| *a == arena && *x == e)?;
        Some(self.given.remove(i).2)
    }

    /// The value of the operator chain `e`, evaluated as [`Ev::expr_in`]
    /// evaluates each operator of it.
    pub(super) fn chain_value(&mut self, e: ExprId) -> R<Value> {
        let mut stack: Vec<Pending> = Vec::new();
        // The index on the stack of the operator that started the run.
        let mut started: Option<usize> = None;
        let mut cur = e;
        let walk = loop {
            if !self.chained(cur) {
                break Walk::Leaf(cur);
            }
            if let Err(s) = self.rejected(cur) {
                break Walk::Done(Err(s));
            }
            if !self.run.frames.is_empty()
                && let Some(v) = self.ready(cur)
            {
                break Walk::Done(Ok(v));
            }
            let cx = self.cx.clone();
            let Some(Fact::Typed(t)) = cx.infer.fact(cur) else {
                break Walk::Done(Err(self.untyped(cur)));
            };
            let Expr::Binary { lhs, rhs, .. } = *cx.src.expr(cur) else {
                unreachable!("a chained operator is binary");
            };
            if let Via::Overload(Overload::Decl(k)) = &t.via {
                let found = self.chain_callee(cur, k);
                let fails = matches!(found, Some(Err(_)));
                if started.is_none() && !fails {
                    let body = match &found {
                        Some(Ok((b, _))) => Some(*b),
                        _ => None,
                    };
                    if self.chain_site(cur, k, body) {
                        started = Some(stack.len());
                    }
                }
                stack.push(Pending::Declared {
                    e: cur,
                    lhs,
                    key: k.clone(),
                    t: t.clone(),
                    found,
                });
                if fails {
                    break Walk::Unread;
                }
            } else {
                match self.implicit_op(cur, t) {
                    Ok(sig) => stack.push(Pending::Predefined {
                        e: cur,
                        sig,
                        rhs,
                        t: t.clone(),
                    }),
                    Err(s) => break Walk::Done(Err(s)),
                }
            }
            cur = lhs;
        };
        // What evaluating the operands changes from here, so that a declared
        // operator whose call is not carried out leaves no trace of its left
        // operand, which the call would not have evaluated. A call that is
        // carried out evaluates its actuals (LRM 9.3.4), so what they report
        // stands whether or not the body reads them.
        let (issues, effects, global) = (self.issues.len(), self.effects.len(), self.global);
        let mut result = match walk {
            Walk::Leaf(x) => self.expr_in(x, None),
            Walk::Done(r) => r,
            // Never read: the call fails before its actuals.
            Walk::Unread => Err(Stop::NotStatic(Why::Order)),
        };
        while let Some(p) = stack.pop() {
            let starter = started == Some(stack.len());
            result = match p {
                Pending::Predefined { e, sig, rhs, t } => self
                    .apply_left(e, &sig, result, rhs)
                    .and_then(|v| self.converted(e, &t, v)),
                Pending::Declared {
                    e,
                    lhs,
                    key,
                    t,
                    found,
                } => {
                    let arena = self.cx.arena;
                    self.given.push((arena, lhs, result));
                    let (ib, eb, gb) = (self.issues.len(), self.effects.len(), self.global);
                    let r = self
                        .call_decl_found(e, &key, found)
                        .and_then(|v| self.converted(e, &t, v));
                    if let Some(i) = self
                        .given
                        .iter()
                        .rposition(|(a, x, _)| *a == arena && *x == lhs)
                    {
                        // The call was not carried out: its left operand
                        // is left unread.
                        let _ = self.given.remove(i);
                        self.issues.drain(issues..ib);
                        self.effects.drain(effects..eb);
                        self.global = global || (self.global && !gb);
                    }
                    if starter {
                        self.run.site = None;
                    }
                    r
                }
            };
        }
        result
    }

    /// The rest of [`Ev::apply_binary`] once the left operand is
    /// evaluated to `left`.
    fn apply_left(&mut self, e: ExprId, sig: &OpSig, left: R<Value>, rhs: ExprId) -> R<Value> {
        let name = sig.name.as_str();
        let l = match left {
            Ok(l) => l,
            // The right operand of a short-circuit operation may not be
            // evaluated (LRM 9.2.1); that of any other one is.
            Err(s) if logic_op(name).is_none() => return Err(self.probe_rest(s, [rhs])),
            Err(s) => return Err(s),
        };
        if let (Some(op), Value::Int(a)) = (logic_op(name), &l)
            && let Some(r) = ops::short_circuit(op, *a == 1)
        {
            return Ok(Value::boolean(r));
        }
        let r = self.expr_in(rhs, None)?;
        self.binary_values(e, sig, l, r)
    }

    /// `v`, the value of `e`, as [`Ev::expr_in`] returns it: an implicitly
    /// converted universal operand must be a value of its target type
    /// (LRM 9.3.6).
    fn converted(&mut self, e: ExprId, t: &Typed, v: Value) -> R<Value> {
        if t.universal.is_some() && t.universal.as_ref() != Some(&t.ty) {
            return self.implicit(e, v, &t.ty);
        }
        Ok(v)
    }
}
