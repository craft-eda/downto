//! Long chains of operators. A chain such as `a + b + c + ...` is a tree
//! as deep as it has operators, its left operand nested in the left
//! operand (LRM 9.1). The passes of typing that follow operands, bottom up
//! and top down, walk the left spine of such a tree with a stack of their
//! own, so that a chain of any length is typed with the stack of one
//! operator, in work linear in its operands:
//!
//! - the candidate types, the unknown operands and the sums of
//!   interpretations of each operator are computed deepest first, each
//!   through its memo, so the walk of the operator above stops at once at
//!   its left operand;
//! - an operator is checked against its context in two halves, before and
//!   after its left operand, kept on an explicit stack;
//! - the conversions an interpretation applies are kept as a tree over the
//!   operands, shared rather than copied up the chain, and the conversions
//!   all interpretations of an operator apply are found by walking two such
//!   trees side by side, once per pair.
use super::*;

/// The implicit conversions one interpretation of an expression applies:
/// its own, and per operand those of the operand's interpretation. Each
/// conversion lies at the node of the expression it converts, reached
/// through the operands in between, so two sets of one expression are
/// compared node by node.
#[derive(Debug)]
pub(super) struct Convs {
    at: Option<Conv>,
    parts: Vec<(ExprId, Rc<Convs>)>,
    len: usize,
}

/// A set of conversions: `None` when empty.
pub(super) type ConvSet = Option<Rc<Convs>>;

/// The number of conversions in `s`.
pub(super) fn conv_len(s: &ConvSet) -> usize {
    s.as_ref().map_or(0, |c| c.len)
}

impl Convs {
    /// The set of the conversion `at` and the conversions of the operands.
    pub(super) fn node(at: Option<Conv>, parts: Vec<(ExprId, ConvSet)>) -> ConvSet {
        let parts: Vec<(ExprId, Rc<Convs>)> = parts
            .into_iter()
            .filter_map(|(x, s)| Some((x, s?)))
            .collect();
        let len = usize::from(at.is_some()) + parts.iter().map(|(_, p)| p.len).sum::<usize>();
        if len == 0 {
            return None;
        }
        Some(Rc::new(Convs { at, parts, len }))
    }
}

impl Drop for Convs {
    /// Release a deep tree with a stack of its own.
    fn drop(&mut self) {
        let mut stack: Vec<Rc<Convs>> = std::mem::take(&mut self.parts)
            .into_iter()
            .map(|(_, p)| p)
            .collect();
        while let Some(p) = stack.pop() {
            if let Ok(mut inner) = Rc::try_unwrap(p) {
                stack.extend(std::mem::take(&mut inner.parts).into_iter().map(|(_, p)| p));
            }
        }
    }
}

/// A pair of sets met already, kept alive while the memo names them.
pub(super) type Met = HashMap<(usize, usize), (Rc<Convs>, Rc<Convs>, ConvSet)>;

fn key(a: &Rc<Convs>, b: &Rc<Convs>) -> (usize, usize) {
    (Rc::as_ptr(a) as usize, Rc::as_ptr(b) as usize)
}

impl Engine<'_> {
    /// The conversions in both `a` and `b`, two sets of one expression.
    pub(super) fn meet(&mut self, a: &ConvSet, b: &ConvSet) -> ConvSet {
        let (Some(a), Some(b)) = (a, b) else {
            return None;
        };
        if Rc::ptr_eq(a, b) {
            return Some(a.clone());
        }
        let mut stack = vec![(a.clone(), b.clone(), false)];
        while let Some((x, y, expanded)) = stack.pop() {
            if self.met.contains_key(&key(&x, &y)) {
                continue;
            }
            let pairs: Vec<(ExprId, Rc<Convs>, Rc<Convs>)> = x
                .parts
                .iter()
                .filter_map(|(e, p)| {
                    let (_, q) = y.parts.iter().find(|(f, _)| f == e)?;
                    Some((*e, p.clone(), q.clone()))
                })
                .collect();
            if !expanded {
                stack.push((x, y, true));
                for (_, p, q) in pairs {
                    if !Rc::ptr_eq(&p, &q) && !self.met.contains_key(&key(&p, &q)) {
                        stack.push((p, q, false));
                    }
                }
                continue;
            }
            self.db.note_steps("typing conversion set", 1);
            let at = match (&x.at, &y.at) {
                (Some(c), Some(d)) if c == d => Some(c.clone()),
                _ => None,
            };
            let parts = pairs
                .into_iter()
                .map(|(e, p, q)| {
                    let s = if Rc::ptr_eq(&p, &q) {
                        Some(p)
                    } else {
                        self.met.get(&key(&p, &q)).and_then(|m| m.2.clone())
                    };
                    (e, s)
                })
                .collect();
            let s = Convs::node(at, parts);
            self.met.insert(key(&x, &y), (x, y, s));
        }
        self.met.get(&key(a, b)).and_then(|m| m.2.clone())
    }

    /// The interpretations of a node: the conversions all of `ranked`
    /// apply, and how many apply no other.
    pub(super) fn total(&mut self, ranked: &[Ranked]) -> Option<Sum> {
        let first = ranked.first()?;
        let mut conv = first.conv.clone();
        for r in &ranked[1..] {
            conv = self.meet(&conv, &r.conv);
        }
        let len = conv_len(&conv);
        let count = ranked
            .iter()
            .filter(|r| conv_len(&r.conv) == len)
            .fold(0u8, |a, r| a.saturating_add(r.count).min(2));
        Some(Sum { conv, count })
    }

    // Bottom up: candidate types and unknown operands.

    /// The operators on the left spine below `e` whose memo in `done`
    /// is empty, deepest first.
    fn uncached_spine(&self, e: ExprId, done: impl Fn(&Self, ExprId) -> bool) -> Vec<ExprId> {
        let mut spine = Vec::new();
        let mut x = e;
        while let Expr::Binary { lhs, .. } = self.src.expr(x) {
            if !matches!(self.src.expr(*lhs), Expr::Binary { .. }) || done(self, *lhs) {
                break;
            }
            spine.push(*lhs);
            x = *lhs;
        }
        spine.reverse();
        spine
    }

    /// Compute the candidate types of the operators on the left spine
    /// below `e`, deepest first.
    pub(super) fn chain_cands(&mut self, e: ExprId) {
        let spine =
            self.uncached_spine(e, |s, x| matches!(s.sets.get(x.0 as usize), Some(Some(_))));
        for x in spine {
            self.cands(x);
        }
    }

    /// Find whether the operators on the left spine below `e` have an
    /// unknown operand, deepest first.
    pub(super) fn chain_opaque(&mut self, e: ExprId) {
        let spine = self.uncached_spine(e, |s, x| s.opaques.contains_key(&x));
        for x in spine {
            self.opaque(x);
        }
    }

    /// Whether interpretation `i` of `e` takes part in its sum as a value
    /// of `want`: the result fits, or it is a universal bound of a range
    /// whose bounds are both universal (LRM 5.3.2.2).
    pub(super) fn ranks(&mut self, e: ExprId, i: &Interp, want: &Want) -> (bool, bool) {
        match i.result() {
            Some(r) => {
                let bound = r == Ty::UniversalInteger && self.universal_bounds.contains(&e);
                (bound || self.result_fits(i, &r, want), bound)
            }
            None => (true, false),
        }
    }

    /// Compute the sums the operators on the left spine below `e` take
    /// part in when `e` is a value of `t`, deepest first: the types each
    /// operator asks of its left operand are found top down first.
    pub(super) fn chain_sums(&mut self, e: ExprId, t: &Ty) {
        let mut levels: Vec<(ExprId, Vec<Ty>)> = vec![(e, vec![t.clone()])];
        loop {
            let (x, types) = levels.last().expect("a level");
            let x = *x;
            let Expr::Binary { lhs, .. } = *self.src.expr(x) else {
                break;
            };
            if !matches!(self.src.expr(lhs), Expr::Binary { .. }) {
                break;
            }
            let Some(i) = self.interps.get(&x).cloned() else {
                break;
            };
            let mut next: Vec<Ty> = Vec::new();
            for t in types.clone() {
                if levels.len() > 1 && self.sums.contains_key(&(x, t.clone())) {
                    continue;
                }
                let want = Want::Ty(t);
                for interp in &i.list {
                    let Interp::Call(c, map) = interp else {
                        continue;
                    };
                    if !self.ranks(x, interp, &want).0 {
                        continue;
                    }
                    if let Some(&p) = map.first() {
                        let ty = c.params[p].ty.clone();
                        if !next.contains(&ty) && !self.sums.contains_key(&(lhs, ty.clone())) {
                            next.push(ty);
                        }
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            levels.push((lhs, next));
        }
        for (x, types) in levels.into_iter().skip(1).rev() {
            for t in types {
                self.sum(x, &t);
            }
        }
    }
}

/// What remains of checking an operator once its left operand is checked.
enum After {
    /// The operator has a deferral of its own: its right operand is
    /// checked as unknown, and the operator deferred.
    Deferred(Deferral),
    /// No interpretation was chosen: the right operand is checked as
    /// unknown.
    Failed,
    /// Interpretation `c` with parameters `map` was chosen for `want`.
    Commit {
        c: Rc<Callee>,
        map: Vec<usize>,
        want: Want,
    },
}

/// An operator on the left spine, waiting for its left operand.
struct Pending {
    e: ExprId,
    args: [Assoc; 2],
    after: After,
}

impl Engine<'_> {
    /// Whether `e` is an operator whose left operand is an operator, the
    /// shape [`Engine::chain_check`] walks.
    pub(super) fn chained(&self, e: ExprId) -> bool {
        matches!(self.src.expr(e), Expr::Binary { lhs, .. }
            if matches!(self.src.expr(*lhs), Expr::Binary { .. }))
    }

    /// Check an operator chain inside a complete context, as
    /// [`Engine::check`] checks each of its operators, with a stack of
    /// operators waiting for their left operands instead of nested calls.
    pub(super) fn chain_check(&mut self, e: ExprId, want: &Want) -> Option<Ty> {
        if self.depth > MAX_DEPTH {
            self.defer_tree(e, Deferral::Depth);
            return None;
        }
        self.depth += 1;
        let mut stack: Vec<Pending> = Vec::new();
        let mut cur = e;
        let mut w = want.clone();
        let mut result = loop {
            if self.work > BUDGET {
                self.defer_tree(cur, Deferral::Budget);
                break None;
            }
            if !self.chained(cur) {
                break self.check_inner(cur, &w);
            }
            let Expr::Binary { op, lhs, rhs } = *self.src.expr(cur) else {
                unreachable!("a chained operator is binary");
            };
            self.cands(cur);
            let positional = |x: ExprId| Assoc {
                formal: None,
                actual: Actual::Expr(x),
            };
            let args = [positional(lhs), positional(rhs)];
            let i = self.interps.get(&cur).cloned().unwrap_or_default();
            if let Some(d) = i.deferral {
                stack.push(Pending {
                    e: cur,
                    args,
                    after: After::Deferred(d),
                });
                w = Want::Unknown;
                cur = lhs;
                continue;
            }
            match self.select(cur, &i.list, &args, &w) {
                Ok(k) => match &i.list[k] {
                    Interp::Call(c, map) => {
                        let (c, map) = (c.clone(), map.clone());
                        let p = map[0];
                        self.parameter_form(cur, &args[0], &c.params[p]);
                        let t = c.params[p].ty.clone();
                        let lw = if self.unknown(&t) {
                            Want::Unknown
                        } else {
                            Want::Ty(t)
                        };
                        stack.push(Pending {
                            e: cur,
                            args,
                            after: After::Commit { c, map, want: w },
                        });
                        w = lw;
                        cur = lhs;
                    }
                    other => {
                        let other = other.clone();
                        break self.commit(cur, &other, &args, &w);
                    }
                },
                Err(f) => {
                    let whole = if i.tainted {
                        self.set_fact(cur, Fact::Deferred(Deferral::Context));
                        false
                    } else {
                        let what = format!("operator \"{}\"", op.symbol());
                        self.failed(cur, f, &i.list, &args, &what, &w)
                    };
                    if whole {
                        break None;
                    }
                    stack.push(Pending {
                        e: cur,
                        args,
                        after: After::Failed,
                    });
                    w = Want::Unknown;
                    cur = lhs;
                }
            }
        };
        while let Some(Pending { e, args, after }) = stack.pop() {
            let [lhs, rhs] = &args;
            let (&Actual::Expr(lx), &Actual::Expr(rx)) = (&lhs.actual, &rhs.actual) else {
                unreachable!("operands are expressions");
            };
            result = match after {
                After::Deferred(d) => {
                    self.unknown_args(std::slice::from_ref(rhs));
                    self.defer_tree(e, d);
                    None
                }
                After::Failed => {
                    self.unknown_args(std::slice::from_ref(rhs));
                    None
                }
                After::Commit { c, map, want } => {
                    self.actual_aggregate(&c.ov, map[0], lhs.formal, lx);
                    let p = map[1];
                    self.parameter_form(e, rhs, &c.params[p]);
                    let t = c.params[p].ty.clone();
                    let rw = if self.unknown(&t) {
                        Want::Unknown
                    } else {
                        Want::Ty(t)
                    };
                    self.check(rx, &rw);
                    self.actual_aggregate(&c.ov, p, rhs.formal, rx);
                    let r = c.result.clone().unwrap_or(Ty::Error);
                    self.typed(e, r, &want, Via::Overload(c.ov.clone()))
                }
            };
        }
        self.depth -= 1;
        result
    }
}

impl Engine<'_> {
    /// Whether typing defers `e` as too deep: nested more than
    /// [`MAX_DEPTH`] levels, or the last of a chain of more than
    /// [`MAX_POSTFIX`] indexed names, slices, calls and selected names.
    pub(super) fn too_deep(&mut self, e: ExprId) -> bool {
        self.depth > MAX_DEPTH || self.postfix(e) > MAX_POSTFIX
    }

    /// How many indexed names, slices, calls and selected names `e` is the
    /// last of, counted with a memo along the chain of prefixes, so that a
    /// chain of any length costs time linear in its length.
    fn postfix(&mut self, e: ExprId) -> u32 {
        let prefix = |s: &Self, x: ExprId| match s.src.expr(x) {
            Expr::Apply { prefix, .. } | Expr::Selected { prefix, .. } => Some(*prefix),
            _ => None,
        };
        if prefix(self, e).is_none() {
            return 0;
        }
        let mut walk = Vec::new();
        let mut x = e;
        let mut n = loop {
            if let Some(&n) = self.postfix.get(&x) {
                break n;
            }
            match prefix(self, x) {
                Some(p) => {
                    walk.push(x);
                    x = p;
                }
                None => break 0,
            }
        };
        while let Some(x) = walk.pop() {
            n = n.saturating_add(1);
            self.postfix.insert(x, n);
        }
        n
    }
}
