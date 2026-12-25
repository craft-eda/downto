//! Long chains of names. The prefix of an indexed name, a slice or a
//! selected name is a name itself (LRM 8.1), so a chain such as
//! `c(1 to 6)(1 to 6)...` or `p.nxt.all.nxt...` is a tree as deep as it has
//! links. Its value, and what else evaluation finds for a name from what it
//! finds for its prefix, is computed from the innermost prefix outwards in a
//! loop, so that the native stack does not grow with the chain.
use super::*;

impl Ev<'_> {
    /// The prefix of `e` when `e` is an indexed name, a slice, a record
    /// element or a dereference.
    fn link(&self, e: ExprId) -> Option<ExprId> {
        let (Expr::Selected { prefix, .. } | Expr::Apply { prefix, .. }) = self.cx.src.expr(e)
        else {
            return None;
        };
        matches!(
            self.fact(e).map(|t| &t.via),
            Some(Via::Index | Via::Slice | Via::Element(_) | Via::Dereference)
        )
        .then_some(*prefix)
    }

    /// The object or value that the elements, slices and record elements of
    /// `e` are parts of, and the names of those parts, the outermost part
    /// first. Parentheses are left out.
    pub(in crate::eval) fn parts(&self, e: ExprId) -> (ExprId, Vec<ExprId>) {
        let mut links = Vec::new();
        let mut x = e;
        while let Some(t) = self.fact(x) {
            x = match (self.cx.src.expr(x), &t.via) {
                (Expr::Paren(y), _) => *y,
                (Expr::Selected { prefix, .. }, Via::Element(_))
                | (Expr::Apply { prefix, .. }, Via::Index | Via::Slice) => {
                    links.push(x);
                    *prefix
                }
                _ => break,
            };
        }
        self.db.note_steps("evaluated name link", links.len());
        links.reverse();
        (x, links)
    }

    /// The value of the prefix `p` of a name, evaluated as [`Ev::expr_in`]
    /// evaluates it, with a stack of the names that wait for their
    /// prefixes. A prefix is no operand of an operator, whose value a chain
    /// of operators could have given, of no universal type, and no
    /// expression whose place requires a static one.
    pub(super) fn prefix_value(&mut self, p: ExprId) -> R<Value> {
        let mut stack = Vec::new();
        let mut cur = p;
        let mut v = loop {
            let Some(prefix) = self.link(cur) else {
                break self.expr_in(cur, None)?;
            };
            if !self.run.frames.is_empty()
                && let Some(v) = self.ready(cur)
            {
                break v;
            }
            stack.push((cur, prefix));
            cur = prefix;
        };
        let cx = self.cx.clone();
        while let Some((e, prefix)) = stack.pop() {
            let Some(Fact::Typed(t)) = cx.infer.fact(e) else {
                return Err(self.untyped(e));
            };
            v = self.part_of(&cx, e, prefix, t, v)?;
        }
        Ok(v)
    }

    /// The value of the indexed name, slice, record element or dereference
    /// `e`, whose prefix has value `p`.
    pub(super) fn part_of(
        &mut self,
        cx: &Cx,
        e: ExprId,
        prefix: ExprId,
        t: &Typed,
        p: Value,
    ) -> R<Value> {
        self.db.note_steps("evaluated name link", 1);
        match (cx.src.expr(e), &t.via) {
            (Expr::Apply { args, .. }, Via::Index) => self.index(prefix, args, p),
            (Expr::Apply { args, .. }, Via::Slice) => self.slice(e, prefix, args, p),
            (_, Via::Element(name)) => self.record_element(prefix, name, p),
            // `.all`: the object the prefix designates (LRM 8.3).
            (_, Via::Dereference) => Ok(self.designated(prefix, &p)?.0),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }
}
