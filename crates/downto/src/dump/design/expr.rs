//! Expressions as text.
use super::{Text, direction, static_range, type_ref, unknown};
use crate::design::{
    Association, BinaryOp, Bounds, Call, Callee, Choice, DynamicRange, ExprId, ExprKind, Known,
    Operation, TypeId, TypeKind, UnaryOp, Value,
};
use std::fmt::Write as _;

/// A piece of the text of an expression.
pub(super) enum Piece {
    Text(String),
    Expr(ExprId),
}

pub(super) fn text(s: &str) -> Piece {
    Piece::Text(s.to_owned())
}

/// The pieces of `items` between parentheses.
fn list(items: impl IntoIterator<Item = Vec<Piece>>, out: &mut Vec<Piece>) {
    out.push(text("("));
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            out.push(text(", "));
        }
        out.extend(item);
    }
    out.push(text(")"));
}

pub(super) fn dynamic(r: &DynamicRange) -> Vec<Piece> {
    match r {
        DynamicRange::Bounds {
            left,
            direction: d,
            right,
        } => vec![
            Piece::Expr(*left),
            Piece::Text(format!(" {} ", direction(*d))),
            Piece::Expr(*right),
        ],
        DynamicRange::Attribute {
            prefix,
            dimension,
            reverse,
        } => {
            let word = if *reverse { "reverse_range" } else { "range" };
            vec![
                Piece::Expr(*prefix),
                Piece::Text(format!("'{word}({})", dimension + 1)),
            ]
        }
    }
}

impl Text<'_> {
    /// An expression: names and calls as the source could write them, an
    /// operator with its operands in parentheses, a package operation by its
    /// expanded name. A stack of its own holds what is left to print.
    pub(super) fn expr(&self, id: ExprId) -> String {
        self.pieces(vec![Piece::Expr(id)])
    }

    fn pieces(&self, mut todo: Vec<Piece>) -> String {
        let exprs = &self.unit.unit.exprs;
        let mut out = String::new();
        todo.reverse();
        while let Some(piece) = todo.pop() {
            let id = match piece {
                Piece::Expr(id) => id,
                Piece::Text(s) => {
                    out.push_str(&s);
                    continue;
                }
            };
            let e = &exprs[id.index()];
            let parts = self.form(&e.kind, &e.ty, &|e| exprs[e.index()].ty.known().copied());
            todo.extend(parts.into_iter().rev());
        }
        out
    }

    /// The pieces of an expression of the form `kind` and the subtype `ty`,
    /// where `of` gives the subtype of an operand.
    pub(super) fn form(
        &self,
        kind: &ExprKind,
        ty: &Known<TypeId>,
        of: &dyn Fn(ExprId) -> Option<TypeId>,
    ) -> Vec<Piece> {
        let unit = &self.unit.unit;
        let mut parts = Vec::new();
        match kind {
            ExprKind::Value(v) => {
                parts.push(Piece::Text(self.value(v, ty.known().copied())));
            }
            ExprKind::Object(o) => parts.push(text(unit.objects[o.index()].name.as_str())),
            ExprKind::Global(g) => parts.push(Piece::Text(format!("global {}", g.0))),
            ExprKind::Unknown(u) => parts.push(Piece::Text(unknown(*u))),
            ExprKind::Index { prefix, indexes } => {
                parts.push(Piece::Expr(*prefix));
                list(indexes.iter().map(|i| vec![Piece::Expr(*i)]), &mut parts);
            }
            ExprKind::Slice { prefix, range } => {
                parts.push(Piece::Expr(*prefix));
                let range = match range {
                    Bounds::Static(r) => vec![Piece::Text(static_range(r, i64::to_string))],
                    Bounds::Dynamic(r) => dynamic(r),
                };
                list([range], &mut parts);
            }
            ExprKind::Field { prefix, field } => {
                let of = of(*prefix);
                parts.push(Piece::Expr(*prefix));
                parts.push(Piece::Text(match of.map(|t| &self.entry(t).kind) {
                    Some(TypeKind::Record { fields }) => {
                        format!(".{}", fields[*field as usize].name)
                    }
                    _ => format!(".{field}"),
                }));
            }
            ExprKind::Convert(x) => {
                parts.push(Piece::Expr(*x));
                parts.push(Piece::Text(format!(" as {}", type_ref(ty))));
            }
            ExprKind::Qualify(x) => {
                parts.push(Piece::Text(format!("{}'", type_ref(ty))));
                list([vec![Piece::Expr(*x)]], &mut parts);
            }
            ExprKind::Dereference(x) => {
                parts.push(Piece::Expr(*x));
                parts.push(text(".all"));
            }
            ExprKind::Allocate(x) => {
                parts.push(Piece::Text(format!("new {}", type_ref(ty))));
                list(x.iter().map(|x| vec![Piece::Expr(*x)]), &mut parts);
            }
            ExprKind::Attribute {
                prefix,
                attribute,
                argument,
            } => {
                parts.push(Piece::Expr(*prefix));
                parts.push(Piece::Text(format!("'{attribute}")));
                if let Some(x) = argument {
                    list([vec![Piece::Expr(*x)]], &mut parts);
                }
            }
            ExprKind::Aggregate(associations) => {
                let index = match ty.known().map(|t| &self.entry(*t).kind) {
                    Some(TypeKind::Array { indexes, .. }) => indexes.first().map(|i| i.ty),
                    _ => None,
                };
                let one = |a: &Association| {
                    let mut p = self.choices(&a.choices, index);
                    if !a.choices.is_empty() {
                        p.push(text(" => "));
                    }
                    p.push(Piece::Expr(a.value));
                    p
                };
                list(associations.iter().map(one), &mut parts);
            }
            ExprKind::Call(c) => self.call(c, &mut parts),
        }
        parts
    }

    /// Choices of the subtype `t`.
    pub(super) fn choices(&self, choices: &[Choice], t: Option<TypeId>) -> Vec<Piece> {
        let mut p = Vec::new();
        for (i, c) in choices.iter().enumerate() {
            if i > 0 {
                p.push(text(" | "));
            }
            match c {
                Choice::Value(v) => p.push(Piece::Text(self.value(v, t))),
                Choice::Range(r) => {
                    let of = |i: &i64| self.value(&Value::Integer(*i), t);
                    p.push(Piece::Text(static_range(r, of)));
                }
                Choice::Field(i) => p.push(Piece::Text(format!(".{i}"))),
                Choice::Others => p.push(text("others")),
                Choice::Expr(x) => p.push(Piece::Expr(*x)),
                Choice::Dynamic(r) => p.extend(dynamic(r)),
            }
        }
        p
    }

    /// The choices of an alternative of a case statement whose selector is
    /// of the subtype `t`.
    pub(super) fn alternative(&self, choices: &[Choice], t: Option<TypeId>) -> String {
        self.pieces(self.choices(choices, t))
    }

    /// A range of values of the subtype `t`.
    pub(super) fn range(&self, r: &Bounds, t: Option<TypeId>) -> String {
        match r {
            Bounds::Static(r) => static_range(r, |i| self.value(&Value::Integer(*i), t)),
            Bounds::Dynamic(r) => self.pieces(dynamic(r)),
        }
    }

    /// The call of a procedure.
    pub(super) fn called(&self, c: &Call) -> String {
        let mut parts = Vec::new();
        self.call(c, &mut parts);
        self.pieces(parts)
    }

    fn call(&self, c: &Call, parts: &mut Vec<Piece>) {
        let argument = |a: &Option<ExprId>| match a {
            Some(x) => Piece::Expr(*x),
            None => text("open"),
        };
        if let Some(o) = c.object {
            parts.push(Piece::Expr(o));
            parts.push(text("."));
        }
        let callee = match (&c.callee, c.arguments.as_slice()) {
            (Callee::Operation(Operation::Unary(o)), [x]) => {
                parts.push(Piece::Text(format!("({} ", unary(*o))));
                parts.extend([argument(x), text(")")]);
                return;
            }
            (Callee::Operation(Operation::Binary(o)), [x, y]) => {
                parts.extend([text("("), argument(x)]);
                parts.push(Piece::Text(format!(" {} ", binary(*o))));
                parts.extend([argument(y), text(")")]);
                return;
            }
            (c, _) => self.callee_name(c),
        };
        parts.push(Piece::Text(callee));
        list(c.arguments.iter().map(|a| vec![argument(a)]), parts);
    }

    /// What is called, before its arguments.
    pub(super) fn callee_name(&self, c: &Callee) -> String {
        match c {
            Callee::Operation(Operation::Unary(o)) => unary(*o).to_owned(),
            Callee::Operation(Operation::Binary(o)) => binary(*o).to_owned(),
            Callee::Operation(Operation::Predefined(n)) => n.to_string(),
            Callee::Operation(Operation::Attribute { of, attribute }) => {
                format!("type {}'{attribute}", of.0)
            }
            Callee::Operation(Operation::Package { declaration, .. }) => self.name(*declaration),
            Callee::Subprogram(s) => format!("subprogram {}", s.0),
            Callee::Unknown(u) => unknown(*u),
        }
    }

    /// An expression with its subtype where it is no name and no value.
    pub(super) fn typed(&self, id: ExprId) -> String {
        let e = &self.unit.unit.exprs[id.index()];
        let mut out = self.expr(id);
        if matches!(
            e.kind,
            ExprKind::Call(_)
                | ExprKind::Aggregate(_)
                | ExprKind::Attribute { .. }
                | ExprKind::Qualify(_)
        ) {
            let _ = write!(out, " : {}", type_ref(&e.ty));
        }
        out
    }
}

fn unary(o: UnaryOp) -> &'static str {
    use UnaryOp as U;
    match o {
        U::Condition => "??",
        U::Plus => "+",
        U::Minus => "-",
        U::Abs => "abs",
        U::Not => "not",
        U::And => "and",
        U::Or => "or",
        U::Nand => "nand",
        U::Nor => "nor",
        U::Xor => "xor",
        U::Xnor => "xnor",
    }
}

fn binary(o: BinaryOp) -> &'static str {
    use BinaryOp as B;
    match o {
        B::And => "and",
        B::Or => "or",
        B::Nand => "nand",
        B::Nor => "nor",
        B::Xor => "xor",
        B::Xnor => "xnor",
        B::Eq => "=",
        B::Ne => "/=",
        B::Lt => "<",
        B::Le => "<=",
        B::Gt => ">",
        B::Ge => ">=",
        B::MatchEq => "?=",
        B::MatchNe => "?/=",
        B::MatchLt => "?<",
        B::MatchLe => "?<=",
        B::MatchGt => "?>",
        B::MatchGe => "?>=",
        B::Sll => "sll",
        B::Srl => "srl",
        B::Sla => "sla",
        B::Sra => "sra",
        B::Rol => "rol",
        B::Ror => "ror",
        B::Add => "+",
        B::Sub => "-",
        B::Concat => "&",
        B::Mul => "*",
        B::Div => "/",
        B::Mod => "mod",
        B::Rem => "rem",
        B::Pow => "**",
    }
}
