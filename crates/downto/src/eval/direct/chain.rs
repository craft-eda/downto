//! Long chains of predefined operators. The left operand of `a + b + c` is
//! the operator `a + b` (LRM 9.1), so a chain is a tree as deep as it has
//! operators. The evaluator walks its left spine with a stack of its own:
//! each operator waits there for the value of its left operand, then
//! evaluates its right operand, unless the left one cuts a short-circuit
//! operation short (LRM 9.2.1), exactly as [`Ev::expr_in`] does for one
//! operator.
use super::*;

/// A predefined operator on the left spine, waiting for its left operand.
struct Pending {
    e: ExprId,
    sig: Rc<OpSig>,
    rhs: ExprId,
    t: Box<Typed>,
}

impl Ev<'_> {
    /// Whether `e` is a binary operator whose left operand is a binary
    /// operator: the shape [`Ev::chain_value`] walks.
    pub(super) fn chained(&self, e: ExprId) -> bool {
        matches!(self.cx.src.expr(e), Expr::Binary { lhs, .. }
            if matches!(self.cx.src.expr(*lhs), Expr::Binary { .. }))
    }

    /// The value of the operator chain `e`, evaluated as [`Ev::expr_in`]
    /// evaluates each operator of it.
    pub(super) fn chain_value(&mut self, e: ExprId) -> R<Value> {
        let mut stack: Vec<Pending> = Vec::new();
        let mut cur = e;
        let mut result = loop {
            if !self.chained(cur) {
                break self.expr_in(cur, None);
            }
            if let Err(s) = self.rejected(cur) {
                break Err(s);
            }
            if !self.run.frames.is_empty()
                && let Some(v) = self.ready(cur)
            {
                break Ok(v);
            }
            let cx = self.cx.clone();
            let Some(Fact::Typed(t)) = cx.infer.fact(cur) else {
                break Err(self.untyped(cur));
            };
            let Expr::Binary { lhs, rhs, .. } = *cx.src.expr(cur) else {
                unreachable!("a chained operator is binary");
            };
            if let Via::Overload(Overload::Decl(k)) = &t.via {
                break self
                    .call_decl(cur, k)
                    .and_then(|v| self.converted(cur, t, v));
            }
            match self.implicit_op(cur, t) {
                Ok(sig) => stack.push(Pending {
                    e: cur,
                    sig,
                    rhs,
                    t: t.clone(),
                }),
                Err(s) => break Err(s),
            }
            cur = lhs;
        };
        while let Some(Pending { e, sig, rhs, t }) = stack.pop() {
            result = self
                .apply_left(e, &sig, result, rhs)
                .and_then(|v| self.converted(e, &t, v));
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
