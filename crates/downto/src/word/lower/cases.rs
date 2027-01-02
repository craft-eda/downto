//! Case statements, matching ones too (WS-9), and values that are known
//! before the design runs.
//!
//! A case statement is executed as an if statement whose conditions ask whether
//! the selector has one of the choices of an alternative. Such a condition is a
//! `case` expression with the values TRUE and FALSE. So a case statement takes
//! part in all that is known of conditions: which of them hold in a branch, what
//! a latch or an asynchronous branch depends on, and whether a second run finds
//! the same. In the end each choice by such conditions on one selector is a
//! `case` with its choices again.
use super::process::Run;
use super::settled::Check;
use super::{Faults, Lower, later, same};
use crate::base::FastMap;
use crate::design::{
    self, BinaryOp, Callee, Choice, Elements, ExprId, Init, Known, ObjectKind, Operation, SpanId,
    StmtId, TypeId, TypeKind, UnaryOp, Value,
};
use crate::word::model::{Alternative, Arm, ExprKind, Item, ItemKind, Reason};
use crate::word::names::{length, position};

/// What decides about a branch.
pub(super) enum Test {
    /// A condition of the design.
    Condition(ExprId),
    /// Whether the selector of a case statement has a choice of an
    /// alternative; none with a fault.
    Chosen(Option<ExprId>),
}

/// The case statements that a process executes.
#[derive(Default)]
pub(super) struct Cases {
    /// By the conditions of all alternatives but the last one, with the choices
    /// of that.
    list: Vec<(Vec<ExprId>, Vec<Choice>)>,
    known: FastMap<Vec<ExprId>, usize>,
    /// Each condition with the first statement that has it, and its place there.
    of: FastMap<ExprId, Vec<(usize, usize)>>,
}

impl Cases {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn add(&mut self, conditions: Vec<ExprId>, last: &[Choice]) {
        let next = self.list.len();
        if *self.known.entry(conditions.clone()).or_insert(next) != next {
            return;
        }
        for (i, c) in conditions.iter().enumerate() {
            self.of.entry(*c).or_default().push((next, i));
        }
        self.list.push((conditions, last.to_vec()));
    }

    /// How many of `arms` from the right ask for alternatives of one case
    /// statement in their order, and which one.
    fn group(&self, arms: &[Arm]) -> Option<(usize, usize)> {
        let last = self.of.get(&arms.last()?.condition)?;
        let count = |&(s, at): &(usize, usize)| {
            let mut before = at;
            let more = arms.iter().rev().skip(1).take_while(|a| {
                let own = self.of.get(&a.condition);
                let own = own.and_then(|l| l.iter().find(|(t, i)| *t == s && *i < before));
                own.inspect(|(_, i)| before = *i).is_some()
            });
            (1 + more.count(), s)
        };
        // Of several statements, the first one.
        last.iter()
            .map(count)
            .reduce(|a, b| if b.0 > a.0 { b } else { a })
    }
}

/// A case statement: whether it is a matching one, its selector and its
/// alternatives.
type Case<'a> = (bool, ExprId, &'a [design::Alternative]);

impl<'a> Lower<'a> {
    /// The alternative of a case statement that is executed, as
    /// [`Lower::choose`] gives it. The outer none is one that takes too many
    /// steps.
    #[allow(clippy::option_option)]
    pub(super) fn case(
        &mut self,
        run: &mut Run<'a>,
        (matching, selector, alternatives): Case<'a>,
        span: SpanId,
        faults: &mut Faults<'_>,
    ) -> Option<Option<&'a [StmtId]>> {
        let choices = alternatives.iter().map(|a| a.choices.len()).sum();
        if !self.step(run, choices, span, faults) {
            return None;
        }
        let is_known =
            |c: &Choice| matches!(c, Choice::Value(_) | Choice::Range(_) | Choice::Others);
        if !alternatives.iter().flat_map(|a| &a.choices).all(is_known) {
            later(faults, span, "a case statement with a choice of this form");
            return Some(Some(&[]));
        }
        let x = self.evaluate(run, selector, faults);
        let Some((last, others)) = alternatives.split_last() else {
            return Some(Some(&[]));
        };
        if let Some(v) = x.and_then(|x| self.constant(x)) {
            // An array of another length than the choices is an error too.
            let ty = x.map_or(TypeId(0), |x| self.out.exprs[x.index()].ty);
            let mut found = None;
            let mut is_error = false;
            for a in alternatives {
                match self.is_chosen(&a.choices, v, ty, matching) {
                    Some(true) => {
                        found = Some(a.body.as_slice());
                        break;
                    }
                    Some(false) => {}
                    None => is_error = true,
                }
            }
            return Some(Some(match found {
                Some(body) if !is_error => body,
                _ => {
                    let message = "the selector of the case statement has a value that is an error \
                                   there (LRM 10.9)";
                    faults.add(Reason::Unknown, span, message);
                    &[]
                }
            }));
        }
        let mut conditions = Vec::with_capacity(others.len());
        for a in others {
            let c = x.map(|x| self.chosen_by(run, matching, x, &a.choices, span));
            if let Some(c) = c {
                self.note(run, Check::Operation(c));
            }
            conditions.push(c);
        }
        if let Some(all) = conditions.iter().copied().collect::<Option<Vec<_>>>()
            && !all.is_empty()
        {
            run.cases.add(all, &last.choices);
        }
        let bodies = others.iter().map(|a| a.body.as_slice());
        let branches = conditions.into_iter().map(Test::Chosen).zip(bodies);
        Some(self.choose(run, branches, &last.body, span, faults))
    }

    /// The condition that the selector `x` has one of `choices`.
    fn chosen_by(
        &mut self,
        run: &mut Run<'a>,
        matching: bool,
        x: ExprId,
        choices: &[Choice],
        span: SpanId,
    ) -> ExprId {
        // Without the type BOOLEAN in the unit another one stands for it, and no
        // such condition is left in the end.
        let ty = self.boolean().unwrap_or(self.out.exprs[x.index()].ty);
        let mut truth = |b: bool| {
            let kind = design::ExprKind::Value(Value::Integer(i64::from(b)));
            self.entry(&mut run.entries, ty, ExprKind::Design(kind), span)
        };
        let (yes, no) = (truth(true), truth(false));
        let kind = ExprKind::Case {
            matching,
            selector: x,
            alternatives: vec![
                Alternative {
                    choices: choices.to_vec(),
                    value: yes,
                },
                Alternative {
                    choices: vec![Choice::Others],
                    value: no,
                },
            ],
        };
        self.entry(&mut run.entries, ty, kind, span)
    }

    /// The value that an expression of the process has in every execution.
    pub(super) fn constant(&self, x: ExprId) -> Option<&Value> {
        let ExprKind::Design(k) = &self.out.exprs[x.index()].kind else {
            return None;
        };
        let (kind, init) = match k {
            design::ExprKind::Value(v) => return Some(v),
            design::ExprKind::Object(o) => {
                let o = &self.unit.objects[o.index()];
                (&o.kind, &o.init)
            }
            design::ExprKind::Global(g) => {
                let g = &self.unit.globals[g.index()];
                (&g.kind, &g.init)
            }
            _ => return None,
        };
        match (kind, init) {
            (ObjectKind::Constant, Some(Init::Value(Known::Known(v)))) => Some(v),
            _ => None,
        }
    }

    /// Whether the value `v` of the subtype `ty` is represented by one of
    /// `choices` (LRM 10.9). None if the execution of the case statement is an
    /// error for it.
    pub(super) fn is_chosen(
        &self,
        choices: &[Choice],
        v: &Value,
        ty: TypeId,
        matching: bool,
    ) -> Option<bool> {
        let is_logic = matching && self.is_logic(ty);
        // The place of `'-'` in the type.
        const ANY: i64 = 8;
        // The level of a value that `?=` gives '1' for (LRM 9.2.3).
        let level = |i: i64| match i {
            2 | 6 => Some(false),
            3 | 7 => Some(true),
            _ => None,
        };
        let equal = |v: i64, c: i64| c == ANY || level(v).is_some() && level(v) == level(c);
        if is_logic {
            let has_any = match v {
                Value::Integer(i) => *i == ANY,
                Value::Array(a) => match &a.elements {
                    Elements::Positions(list) => list.iter().any(|i| i64::from(*i) == ANY),
                    _ => return None,
                },
                _ => return None,
            };
            if has_any {
                return None;
            }
        }
        for c in choices {
            let is = match (c, v) {
                (Choice::Others, _) => true,
                (Choice::Value(Value::Integer(c)), Value::Integer(v)) if is_logic => equal(*v, *c),
                (Choice::Value(Value::Array(c)), Value::Array(v)) => {
                    match (&c.elements, &v.elements) {
                        (Elements::Positions(c), Elements::Positions(v)) => {
                            if c.len() != v.len() {
                                return None;
                            }
                            match is_logic {
                                true => (v.iter().zip(c))
                                    .all(|(v, c)| equal(i64::from(*v), i64::from(*c))),
                                false => v == c,
                            }
                        }
                        (c, v) => c == v,
                    }
                }
                (Choice::Value(c), v) => same(c, v),
                (Choice::Range(r), Value::Integer(i)) => position(r, *i).is_some(),
                _ => return None,
            };
            if is {
                return Some(true);
            }
        }
        Some(false)
    }

    /// Whether a type is STD_ULOGIC or an array of it.
    fn is_logic(&self, ty: TypeId) -> bool {
        let of = self.types.get(ty);
        let of = match &of.kind {
            TypeKind::Array { element, .. } => self.types.get(*element),
            _ => of,
        };
        matches!(of.base, design::BaseType::Declared(d) if Some(d) == self.logic)
    }

    /// The value that a `case` chooses for the value `v` of its selector `x`.
    pub(super) fn alternative(
        &self,
        matching: bool,
        x: ExprId,
        v: &Value,
        alternatives: &[Alternative],
    ) -> Option<ExprId> {
        let ty = self.out.exprs[x.index()].ty;
        for a in alternatives {
            if self.is_chosen(&a.choices, v, ty, matching)? {
                return Some(a.value);
            }
        }
        None
    }

    /// Whether a `case` is an error for no value of its selector: a selector of
    /// a matching one can have `'-'` in it, and an array another length than the
    /// choices.
    pub(super) fn takes_all(
        &self,
        matching: bool,
        x: ExprId,
        alternatives: &[Alternative],
    ) -> bool {
        let ty = self.out.exprs[x.index()].ty;
        if matching && self.is_logic(ty) {
            return false;
        }
        if !matches!(self.types.get(ty).kind, TypeKind::Array { .. }) {
            return true;
        }
        let count = self.types.range(ty.into()).map(|r| length(&r));
        let fits = |c: &Choice| match c {
            Choice::Value(Value::Array(a)) => {
                let own = a.ranges.first().map(length);
                own.is_some() && own == count
            }
            Choice::Others => true,
            _ => false,
        };
        alternatives.iter().flat_map(|a| &a.choices).all(fits)
    }

    /// The entry of an expression whose operands have their values, in a process
    /// with a loop: its value where that is static. An operation that is an
    /// error stays.
    pub(super) fn computed_entry(
        &mut self,
        run: &mut Run<'a>,
        ty: TypeId,
        mut kind: design::ExprKind,
        span: SpanId,
    ) -> Option<ExprId> {
        if let design::ExprKind::Object(o) = &kind
            && self.unit.objects[o.index()].kind == ObjectKind::LoopParameter
        {
            kind = design::ExprKind::Value(Value::Integer(run.parameter(*o)?));
        }
        // `and` and `or` of BOOLEAN evaluate their right operand only where the
        // left one does not decide (LRM 9.2.2). Where the right one decides, every
        // execution in which the left one is no error has its value.
        if let design::ExprKind::Call(c) = &kind {
            if let Some(x) = self.deciding(c, ty, &|x| x) {
                return Some(x);
            }
            if let (Callee::Operation(Operation::Binary(op)), [Some(a), Some(b)]) =
                (&c.callee, c.arguments.as_slice())
                && matches!(op, BinaryOp::And | BinaryOp::Or)
                && self.boolean() == Some(ty)
                && self.constant(*a).is_some()
            {
                return Some(*b);
            }
        }
        let ty = self.fixed_ranges(&run.entries, &mut kind, ty);
        if let Some(v) = self.static_value(&kind, ty) {
            let size = match &v {
                Value::Array(a) => a.ranges.iter().map(length).product(),
                _ => 0,
            };
            // A value is copied each time.
            run.steps = run.steps.saturating_add((size / 64) as u64);
            kind = design::ExprKind::Value(v);
        }
        Some(self.entry(&mut run.entries, ty, ExprKind::Design(kind), span))
    }

    /// The operand of an `and` or `or` of BOOLEAN that alone decides about the
    /// result, each with the value that `of` gives.
    pub(super) fn deciding(
        &self,
        c: &design::Call,
        ty: TypeId,
        of: &dyn Fn(ExprId) -> ExprId,
    ) -> Option<ExprId> {
        let (Callee::Operation(Operation::Binary(op)), [Some(a), Some(b)]) =
            (&c.callee, c.arguments.as_slice())
        else {
            return None;
        };
        if !matches!(op, BinaryOp::And | BinaryOp::Or) || !self.is_boolean(ty) {
            return None;
        }
        let decides = |x: &&ExprId| match self.constant(of(**x)) {
            Some(Value::Integer(i)) => (*i != 0) == (*op == BinaryOp::Or),
            _ => false,
        };
        [a, b].into_iter().find(decides).copied()
    }

    /// The value of an operation whose operands are static.
    fn static_value(&self, kind: &design::ExprKind, ty: TypeId) -> Option<Value> {
        use design::ExprKind as Kind;
        let is_open = matches!(kind, Kind::Value(_) | Kind::Object(_) | Kind::Global(_));
        if is_open || self.is_numeric(ty) {
            return None;
        }
        let mut below = Vec::new();
        super::operands(kind, &mut below);
        let is_static = |x: &ExprId| {
            !self.is_numeric(self.out.exprs[x.index()].ty) && self.constant(*x).is_some()
        };
        if !below.iter().all(is_static) {
            return None;
        }
        let of = |x: &ExprId| self.constant(*x);
        let v = match kind {
            Kind::Index { .. } | Kind::Slice { .. } | Kind::Field { .. } => {
                self.computed_design(kind, ty, &of)?
            }
            _ => match &self.types.get(ty).kind {
                TypeKind::Integer { .. } => match self.integer_value(kind) {
                    Some(i) => Value::Integer(i),
                    None => self.computed_design(kind, ty, &of)?,
                },
                TypeKind::Enumeration { .. } => match self.integer_value(kind) {
                    // An operation of the type is none with integers.
                    Some(i) if self.is_attribute(kind) => Value::Integer(i),
                    _ => self.computed_design(kind, ty, &of)?,
                },
                _ => return None,
            },
        };
        // A value outside the subtype is an error of the source.
        let range = match &self.types.get(ty).kind {
            TypeKind::Integer { range } | TypeKind::Enumeration { range, .. } => range,
            _ => return Some(v),
        };
        match (range, &v) {
            (design::Bounds::Static(r), Value::Integer(i)) => position(r, *i).map(|_| v),
            _ => None,
        }
    }

    /// Put a `case` in place of each choice by the conditions of a case
    /// statement in the items, whose expressions stand from `first` on. None if a
    /// condition is left whose type the unit does not have.
    pub(super) fn with_cases(
        &mut self,
        run: &mut Run<'a>,
        items: &mut [Item],
        first: usize,
        faults: &mut Faults<'_>,
    ) {
        if run.cases.is_empty() {
            return;
        }
        let end = self.out.exprs.len();
        let mut used = vec![false; end - first];
        let mut below = Vec::new();
        items.iter().for_each(|i| i.operands(&mut below));
        for i in (first..end).rev() {
            // Each stands after those it uses.
            below
                .drain(..)
                .for_each(|x: ExprId| used[x.index() - first] = true);
            if used[i - first] {
                self.out.exprs[i].kind.operands(&mut below);
            }
        }
        let mut to: Vec<ExprId> = Vec::with_capacity(end - first);
        for i in first..end {
            let own = ExprId(i as u32);
            if !used[i - first] {
                to.push(own);
                continue;
            }
            let e = &self.out.exprs[i];
            below.clear();
            e.kind.operands(&mut below);
            let is_same = below.iter().all(|x| to[x.index() - first] == *x);
            let is_choice = matches!(e.kind, ExprKind::Select { .. });
            if is_same && !is_choice {
                to.push(own);
                continue;
            }
            let (ty, span) = (e.ty, e.span);
            let ExprKind::Select { arms, otherwise } = &e.kind else {
                let kind = e.kind.renamed(&|x| to[x.index() - first]);
                to.push(self.entry(&mut run.entries, ty, kind, span));
                continue;
            };
            let mut arms = arms.clone();
            let mut last = to[otherwise.index() - first];
            let new = |x: ExprId| to[x.index() - first];
            // From the right, as each choice is the last value of the one before.
            let mut left: Vec<Arm> = Vec::new();
            while !arms.is_empty() {
                let Some((count, of)) = run.cases.group(&arms) else {
                    left.extend(arms.pop());
                    continue;
                };
                if !left.is_empty() {
                    left.reverse();
                    last = self.select(run, ty, std::mem::take(&mut left), last, &new, span);
                }
                let own = arms.split_off(arms.len() - count);
                let (conditions, choices) = &run.cases.list[of];
                let mut alternatives = Vec::with_capacity(own.len() + 1);
                let (mut is_matching, mut selector) = (false, last);
                for a in &own {
                    let ExprKind::Case {
                        matching,
                        selector: x,
                        alternatives: list,
                    } = &self.out.exprs[a.condition.index()].kind
                    else {
                        unreachable!("a condition of a case statement");
                    };
                    (is_matching, selector) = (*matching, *x);
                    alternatives.push(Alternative {
                        choices: list[0].choices.clone(),
                        value: new(a.value),
                    });
                }
                alternatives.push(Alternative {
                    choices: match own.len() == conditions.len() {
                        true => choices.clone(),
                        false => vec![Choice::Others],
                    },
                    value: last,
                });
                let kind = ExprKind::Case {
                    matching: is_matching,
                    selector: new(selector),
                    alternatives,
                };
                last = self.entry(&mut run.entries, ty, kind, span);
            }
            if !left.is_empty() {
                left.reverse();
                last = self.select(run, ty, left, last, &new, span);
            }
            to.push(last);
        }
        if self.boolean().is_none() {
            self.without_boolean(items, &to, first, faults);
        }
        items
            .iter_mut()
            .for_each(|i| i.rename(&|x| to[x.index() - first]));
    }

    fn select(
        &mut self,
        run: &mut Run<'a>,
        ty: TypeId,
        arms: Vec<Arm>,
        otherwise: ExprId,
        new: &dyn Fn(ExprId) -> ExprId,
        span: SpanId,
    ) -> ExprId {
        let arms = arms.into_iter().map(|a| Arm {
            condition: new(a.condition),
            value: new(a.value),
        });
        let kind = ExprKind::Select {
            arms: arms.collect(),
            otherwise,
        };
        self.entry(&mut run.entries, ty, kind, span)
    }

    /// Look for a condition in the items of a unit that has no type for it.
    fn without_boolean(
        &self,
        items: &[Item],
        to: &[ExprId],
        first: usize,
        faults: &mut Faults<'_>,
    ) {
        let what = "a condition that a case statement makes in a design unit without the type \
                    BOOLEAN";
        let mut todo = Vec::new();
        items.iter().for_each(|i| i.operands(&mut todo));
        todo.iter_mut().for_each(|x| *x = to[x.index() - first]);
        let mut seen = crate::base::FastSet::default();
        while let Some(x) = todo.pop() {
            if seen.insert(x) {
                let e = &self.out.exprs[x.index()];
                if let ExprKind::Select { .. } = e.kind {
                    later(faults, e.span, what);
                }
                e.kind.operands(&mut todo);
            }
        }
        for i in items {
            if let ItemKind::Latch { enable, .. } | ItemKind::Tristate { enable, .. } = &i.kind {
                later(faults, self.out.exprs[enable.index()].span, what);
            }
        }
    }

    /// The value of a predefined operation whose operands are integers, or of
    /// `pos` or `val`.
    fn integer_value(&self, kind: &design::ExprKind) -> Option<i64> {
        let design::ExprKind::Call(c) = kind else {
            return None;
        };
        let of = |x: &Option<ExprId>| match self.constant((*x)?)? {
            Value::Integer(i) => Some(*i),
            _ => None,
        };
        let Callee::Operation(o) = &c.callee else {
            return None;
        };
        match (o, c.arguments.as_slice()) {
            (Operation::Binary(op), [a, b]) => {
                let (a, b) = (of(a)?, of(b)?);
                match op {
                    BinaryOp::Add => a.checked_add(b),
                    BinaryOp::Sub => a.checked_sub(b),
                    BinaryOp::Mul => a.checked_mul(b),
                    // The signs of the results are those of LRM 9.2.7.
                    BinaryOp::Div => a.checked_div(b),
                    BinaryOp::Rem => a.checked_rem(b),
                    BinaryOp::Mod => {
                        let r = a.checked_rem(b)?;
                        Some(if r != 0 && (r < 0) != (b < 0) {
                            r + b
                        } else {
                            r
                        })
                    }
                    BinaryOp::Pow => a.checked_pow(u32::try_from(b).ok()?),
                    _ => None,
                }
            }
            (Operation::Unary(op), [a]) => match op {
                UnaryOp::Minus => of(a)?.checked_neg(),
                UnaryOp::Plus => of(a),
                UnaryOp::Abs => of(a)?.checked_abs(),
                _ => None,
            },
            (Operation::Attribute { .. }, [a]) if self.is_attribute(kind) => of(a),
            _ => None,
        }
    }

    /// Whether it is `pos` or `val`, which keep the position number.
    fn is_attribute(&self, kind: &design::ExprKind) -> bool {
        matches!(kind, design::ExprKind::Call(c)
            if matches!(&c.callee, Callee::Operation(Operation::Attribute { attribute, .. })
                if matches!(attribute.as_str(), "pos" | "val")))
    }
}
