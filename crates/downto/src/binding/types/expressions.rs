//! Bottom-up possibilities, followed by one top-down walk of the selected
//! interpretation. Keep at most one path and an ambiguity bit per result type.
use super::{
    Base, Candidate, Checker, Decision, Expression, Links, Rejection, Resolution, Type,
    is_function, is_type,
};
use crate::{Bounds, DeclKind, Declaration, ExprKind, Initializer, Kind, Name};

#[derive(Clone)]
struct Choice<'a> {
    // None is a universal integer expression that can adopt a scalar context.
    base: Option<Base>,
    kind: Resolution,
    ambiguous: bool,
    target: Option<(&'a Name, &'a Declaration)>,
    children: Vec<(usize, usize)>,
    range: Option<(Bounds, usize)>,
}
impl<'a> Choice<'a> {
    fn new(base: Option<Base>, kind: Resolution) -> Self {
        Self {
            base,
            kind,
            ambiguous: false,
            target: None,
            children: vec![],
            range: None,
        }
    }
    fn with(mut self, node: usize, index: usize, child: &Self) -> Self {
        self.children.push((node, index));
        self.ambiguous |= child.ambiguous;
        self
    }
}
#[derive(Default)]
struct Options<'a> {
    choices: Vec<Choice<'a>>,
    candidates: Vec<Candidate>,
}
impl<'a> Options<'a> {
    fn insert(&mut self, c: Choice<'a>) {
        if let Some(old) = self.choices.iter_mut().find(|old| old.base == c.base) {
            old.ambiguous = true
        } else {
            self.choices.push(c)
        }
    }
}

// Parenthesized signs can turn i64::MIN into a positive magnitude that
// exceeds every supported bound. Do not confuse that with a nonliteral.
fn outside_literal(expr: &Initializer, mut id: usize, bounds: Bounds) -> bool {
    let mut negative = false;
    loop {
        match expr.nodes[id].kind {
            ExprKind::Decimal(n) => {
                let value = if negative { -(n as i128) } else { n as i128 };
                return !i64::try_from(value).is_ok_and(|v| bounds.contains(v));
            }
            ExprKind::Group(i) => id = i,
            ExprKind::Unary {
                op: op @ (Kind::Minus | Kind::Plus),
                operand,
            } => {
                negative ^= op == Kind::Minus;
                id = operand;
            }
            _ => return false,
        }
    }
}

impl<'a> Checker<'a> {
    fn scalar(&self, base: Option<&Base>) -> bool {
        match base {
            Some(Base::Declared(s)) => self
                .types
                .get(s)
                .and_then(Option::as_ref)
                .is_some_and(|t| t.element.is_none()),
            _ => true,
        }
    }
    fn accepts(&self, actual: &Option<Base>, expected: &Base) -> bool {
        actual
            .as_ref()
            .map_or_else(|| self.scalar(Some(expected)), |a| a == expected)
    }

    fn arithmetic<'b>(
        &self,
        op: Kind,
        left: usize,
        right: Option<usize>,
        table: &[Options<'b>],
    ) -> Options<'b> {
        let mut out = Options::default();
        for (i, lhs) in table[left].choices.iter().enumerate() {
            if !self.scalar(lhs.base.as_ref()) {
                continue;
            }
            let start = Choice::new(lhs.base.clone(), Resolution::Arithmetic).with(left, i, lhs);
            let Some(r) = right else {
                out.insert(start);
                continue;
            };
            for (j, rhs) in table[r].choices.iter().enumerate() {
                if !self.scalar(rhs.base.as_ref()) {
                    continue;
                }
                let mut c = start.clone();
                if op == Kind::Power {
                    if !self.accepts(&rhs.base, &Base::Integer) {
                        continue;
                    }
                } else if c.base.is_none() {
                    c.base = rhs.base.clone();
                } else if rhs.base.is_some() && c.base != rhs.base {
                    continue;
                }
                out.insert(c.with(r, j, rhs));
            }
        }
        out
    }

    fn named<'b>(
        &'b self,
        links: &mut Links,
        name: &'b Name,
        argument: Option<usize>,
        table: &[Options<'b>],
    ) -> Options<'b> {
        let mut out = Options::default();
        let visible = &self.names[&name.span];
        if visible.len() > 1 && !visible.iter().all(|d| is_function(d)) {
            links.error(&name.span, "DT0207", "ambiguous reference");
            return out;
        }
        // Standard integer has no declaration span.
        if visible.is_empty() {
            if let Some(arg) = argument
                && self.types.contains_key(&name.span)
            {
                for (i, input) in table[arg].choices.iter().enumerate() {
                    if self.scalar(input.base.as_ref()) {
                        out.insert(
                            Choice::new(Some(Base::Integer), Resolution::Conversion)
                                .with(arg, i, input),
                        )
                    }
                }
            }
            return out;
        }
        for &d in visible {
            let mut candidate = Candidate {
                declaration: d.name.span.clone(),
                result: None,
                rejection: None,
            };
            let mut parameter = None;
            let mut range = None;
            let mut kind = Resolution::Reference;
            let value = match &d.kind {
                DeclKind::Function {
                    parameter: p,
                    result,
                } => {
                    kind = Resolution::Call;
                    if let Some(p) = p {
                        let Some(t) = self.mark(p) else { continue };
                        parameter = Some(&t.base);
                        if argument.is_none() {
                            candidate.rejection = Some(Rejection::MissingArgument)
                        }
                    }
                    self.mark(result)
                }
                DeclKind::Constant { mark, .. } => self.mark(mark),
                _ if is_type(d) && argument.is_some() => {
                    kind = Resolution::Conversion;
                    self.types.get(&d.name.span).and_then(Option::as_ref)
                }
                _ => {
                    candidate.rejection = Some(Rejection::NotValue);
                    out.candidates.push(candidate);
                    continue;
                }
            };
            let Some(t) = value else { continue };
            if argument.is_some() && parameter.is_none() && kind != Resolution::Conversion {
                kind = Resolution::Index;
                candidate.result = t.element.clone();
                range = t.bounds;
                parameter = Some(&Base::Integer);
                if candidate.result.is_none() {
                    candidate.rejection = Some(Rejection::NotIndexable)
                }
            } else {
                candidate.result = Some(t.base.clone());
            }
            if candidate.rejection.is_none() {
                let mut choice = Choice::new(candidate.result.clone(), kind);
                choice.target = Some((name, d));
                if let Some(arg) = argument {
                    candidate.rejection = Some(Rejection::Argument);
                    for (i, input) in table[arg].choices.iter().enumerate() {
                        let ok = match parameter {
                            Some(base) => self.accepts(&input.base, base),
                            None => t.element.is_none() && self.scalar(input.base.as_ref()),
                        };
                        if ok {
                            choice.range = range.map(|b| (b, arg));
                            out.insert(choice.clone().with(arg, i, input));
                            candidate.rejection = None;
                        }
                    }
                } else {
                    out.insert(choice)
                }
            }
            out.candidates.push(candidate);
        }
        out
    }

    pub(super) fn check(
        &self,
        links: &mut Links,
        init: &Initializer,
        expected: &Type,
    ) -> Expression {
        let root = init.nodes.len() - 1;
        let mut expr = Expression {
            span: init.nodes[root].span.clone(),
            expected: expected.clone(),
            resolution: None,
            candidates: vec![],
            decisions: vec![],
        };
        let mut table: Vec<Options<'_>> = Vec::with_capacity(root + 1);

        for node in &init.nodes {
            let before = links.diagnostics.len();
            let opts = match &node.kind {
                ExprKind::Decimal(_) => {
                    let mut opts = Options::default();
                    opts.insert(Choice::new(None, Resolution::Literal));
                    opts
                }
                ExprKind::Name(n) => self.named(links, n, None, &table),
                ExprKind::Apply { prefix, argument } => {
                    self.named(links, prefix, Some(*argument), &table)
                }
                ExprKind::Group(id) => {
                    let mut opts = Options::default();
                    for (i, c) in table[*id].choices.iter().enumerate() {
                        opts.insert(Choice::new(c.base.clone(), c.kind).with(*id, i, c))
                    }
                    opts.candidates = std::mem::take(&mut table[*id].candidates);
                    opts
                }
                ExprKind::Unary { op, operand } => self.arithmetic(*op, *operand, None, &table),
                ExprKind::Binary { op, left, right } => {
                    self.arithmetic(*op, *left, Some(*right), &table)
                }
            };
            // Suppress errors only along the failed operand's path. Sibling
            // expressions can still provide independent diagnostics.
            let failed = |id: usize| table[id].choices.is_empty();
            let blocked = match node.kind {
                ExprKind::Apply { argument, .. } => failed(argument),
                ExprKind::Group(id) | ExprKind::Unary { operand: id, .. } => failed(id),
                ExprKind::Binary { left, right, .. } => failed(left) || failed(right),
                _ => false,
            };
            if opts.choices.is_empty() && !blocked {
                let missing = match &node.kind {
                    ExprKind::Name(n) | ExprKind::Apply { prefix: n, .. } => {
                        opts.candidates.is_empty() && !self.types.contains_key(&n.span)
                    }
                    _ => false,
                };
                if !missing && links.diagnostics.len() == before {
                    links.error(
                        &node.span,
                        "DT0302",
                        "no interpretation matches the operand types",
                    );
                }
            }
            table.push(opts);
        }
        expr.candidates = std::mem::take(&mut table[root].candidates);
        if table[root].choices.is_empty() {
            return expr;
        }
        for c in &mut expr.candidates {
            if c.rejection.is_none() && c.result.as_ref() != Some(&expected.base) {
                c.rejection = Some(Rejection::Result)
            }
        }
        let Some((index, chosen)) = table[root]
            .choices
            .iter()
            .enumerate()
            .find(|(_, c)| self.accepts(&c.base, &expected.base))
        else {
            if let [c] = table[root].choices.as_slice()
                && !c.ambiguous
                && let Some((n, d)) = c.target
            {
                links.link(n, d)
            }
            links.error(
                &expr.span,
                "DT0302",
                "no interpretation matches the required types",
            );
            return expr;
        };
        if chosen.ambiguous {
            links.error(&expr.span, "DT0305", "ambiguous expression");
            return expr;
        }
        expr.resolution = Some(chosen.kind);
        if expected
            .bounds
            .is_some_and(|b| outside_literal(init, root, b))
        {
            links.error(&expr.span, "DT0304", "literal outside subtype range");
            expr.resolution = None;
        }
        let mut pending = vec![(root, index)];
        while let Some((node, index)) = pending.pop() {
            let c = &table[node].choices[index];
            expr.decisions.push(Decision {
                resolution: c.kind,
                base: c.base.clone(),
            });
            if let Some((name, d)) = c.target {
                links.link(name, d)
            }
            if let Some((b, id)) = c.range
                && outside_literal(init, id, b)
            {
                links.error(&init.nodes[id].span, "DT0304", "index outside array range")
            }
            pending.extend(c.children.iter().copied());
        }
        // The stack visits the right operand first. Reverse to align with
        // the parser's postorder node indices.
        expr.decisions.reverse();
        expr
    }
}
