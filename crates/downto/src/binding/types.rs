//! Collect visible names before following type dependencies. No file order is required.
use super::{Links, Scope};
use crate::{Atom, Bounds, DeclKind, Declaration, Initializer, Name, Span};
use std::collections::{HashMap, HashSet};

/// Identity within a binding snapshot. Subtypes retain their parent's base.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    Integer,
    Declared(Span),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
    pub base: Base,
    /// Scalar constraint, or the index range for a constrained array.
    pub bounds: Option<Bounds>,
    pub element: Option<Base>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    Literal,
    Reference,
    Call,
    Index,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    Argument,
    Result,
    NotIndexable,
    MissingArgument,
    NotValue,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub declaration: Span,
    pub result: Option<Base>,
    pub rejection: Option<Rejection>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expression {
    pub span: Span,
    pub expected: Type,
    pub resolution: Option<Resolution>,
    pub candidates: Vec<Candidate>,
}

#[derive(Default)]
pub(super) struct Checker<'a> {
    declarations: Vec<&'a Declaration>,
    names: HashMap<Span, Vec<&'a Declaration>>,
    types: HashMap<Span, Option<Type>>,
    overloads: Vec<(&'a Declaration, Vec<&'a Declaration>)>,
}

fn is_function(d: &Declaration) -> bool {
    matches!(d.kind, DeclKind::Function { .. })
}
fn is_type(d: &Declaration) -> bool {
    matches!(
        d.kind,
        DeclKind::Integer(_) | DeclKind::Subtype { .. } | DeclKind::Array { .. }
    )
}
fn builtin() -> Type {
    Type {
        base: Base::Integer,
        bounds: None,
        element: None,
    }
}

impl<'a> Checker<'a> {
    pub(super) fn collect(
        &mut self,
        links: &mut Links,
        d: &'a Declaration,
        local: &Scope<'a>,
        imported: &Scope<'a>,
    ) {
        let prior = local.get(&d.name);
        if !prior.is_empty() {
            if is_function(d) && prior.iter().all(|other| is_function(other)) {
                self.overloads.push((d, prior.to_vec()));
            } else {
                links.error(&d.name.span, "DT0208", "duplicate declaration");
            }
        }
        self.declarations.push(d);
        let mut record = |name: &Name, mark: bool| {
            let local_names = local.get(name);
            let visible = if local_names.is_empty() {
                imported.get(name)
            } else {
                local_names
            };
            if mark {
                match visible {
                    [] if name.text.eq_ignore_ascii_case("integer") => {
                        self.types.insert(name.span.clone(), Some(builtin()));
                        return;
                    }
                    [] => links.error(&name.span, "DT0300", "type is not visible here"),
                    [only] if is_type(only) => links.link(name, only),
                    [_] => links.error(&name.span, "DT0301", "expected a type or subtype"),
                    _ => links.error(&name.span, "DT0207", "ambiguous type mark"),
                }
            } else if visible.is_empty() {
                links.error(&name.span, "DT0206", "name is not visible here");
            }
            self.names.insert(name.span.clone(), visible.to_vec());
        };
        match &d.kind {
            DeclKind::Integer(_) => {}
            DeclKind::Subtype { parent, .. } => record(parent, true),
            DeclKind::Array { element, .. } => record(element, true),
            DeclKind::Function { parameter, result } => {
                if let Some(p) = parameter {
                    record(p, true)
                }
                record(result, true);
            }
            DeclKind::Constant { mark, initializer } => {
                record(mark, true);
                let atom = match initializer {
                    Initializer::Simple(a) => a,
                    Initializer::Apply {
                        prefix, argument, ..
                    } => {
                        record(prefix, false);
                        argument
                    }
                };
                if let Atom::Reference(n) = atom {
                    record(n, false)
                }
            }
        }
    }

    fn mark(&self, name: &Name) -> Option<&Type> {
        if let Some(t) = self.types.get(&name.span) {
            return t.as_ref();
        }
        match self.names.get(&name.span)?.as_slice() {
            [d] => self.types.get(&d.name.span)?.as_ref(),
            _ => None,
        }
    }

    // Every supported type declaration has at most one dependency. Walk it
    // iteratively so long subtype chains cannot exhaust the call stack.
    fn resolve_type(&mut self, links: &mut Links, mut d: &'a Declaration) {
        if self.types.contains_key(&d.name.span) {
            return;
        }
        let mut path = Vec::new();
        let mut seen = HashSet::new();
        while !self.types.contains_key(&d.name.span) {
            if !seen.insert(&d.name.span) {
                links.error(&d.name.span, "DT0306", "cyclic type declaration");
                break;
            }
            path.push(d);
            let parent = match &d.kind {
                DeclKind::Subtype { parent, .. } => parent,
                DeclKind::Array { element, .. } => element,
                _ => break,
            };
            let Some([next]) = self.names.get(&parent.span).map(Vec::as_slice) else {
                break;
            };
            if !is_type(next) {
                break;
            }
            d = next;
        }
        for item in path.into_iter().rev() {
            let base = Base::Declared(item.name.span.clone());
            let ty = match &item.kind {
                DeclKind::Integer(bounds) => Some(Type {
                    base,
                    bounds: Some(*bounds),
                    element: None,
                }),
                DeclKind::Array { index, element } => self.mark(element).map(|t| Type {
                    base,
                    bounds: Some(*index),
                    element: Some(t.base.clone()),
                }),
                DeclKind::Subtype { parent, constraint } => {
                    self.mark(parent).cloned().and_then(|mut t| {
                        if let Some(c) = constraint {
                            if t.element.is_some()
                                || (!c.is_null()
                                    && t.bounds.is_some_and(|b| {
                                        !b.contains(c.left) || !b.contains(c.right)
                                    }))
                            {
                                links.error(
                                    &item.name.span,
                                    "DT0303",
                                    "incompatible subtype constraint",
                                );
                                return None;
                            }
                            t.bounds = Some(*c);
                        }
                        Some(t)
                    })
                }
                _ => unreachable!(),
            };
            self.types.insert(item.name.span.clone(), ty);
        }
    }

    fn signature(&self, d: &Declaration) -> Option<(Option<&Base>, &Base)> {
        let DeclKind::Function { parameter, result } = &d.kind else {
            return None;
        };
        let param = match parameter {
            Some(p) => Some(&self.mark(p)?.base),
            None => None,
        };
        Some((param, &self.mark(result)?.base))
    }

    pub(super) fn finish(mut self, links: &mut Links) -> Vec<Expression> {
        let declarations = std::mem::take(&mut self.declarations);
        for &d in &declarations {
            if is_type(d) {
                self.resolve_type(links, d)
            }
        }
        for (d, prior) in &self.overloads {
            if let Some(sig) = self.signature(d)
                && prior.iter().any(|other| self.signature(other) == Some(sig))
            {
                links.error(&d.name.span, "DT0208", "duplicate function signature");
            }
        }
        let mut expressions = Vec::new();
        for d in declarations {
            if let DeclKind::Constant { mark, initializer } = &d.kind
                && let Some(expected) = self.mark(mark)
            {
                expressions.push(self.check(links, initializer, expected));
            }
        }
        expressions
    }
}

impl Checker<'_> {
    fn check(&self, links: &mut Links, init: &Initializer, expected: &Type) -> Expression {
        let span = match init {
            Initializer::Simple(a) => a.span(),
            Initializer::Apply { span, .. } => span,
        };
        let mut expr = Expression {
            span: span.clone(),
            expected: expected.clone(),
            resolution: None,
            candidates: vec![],
        };
        let (prefix, argument) = match init {
            Initializer::Simple(Atom::Decimal { value, .. }) => {
                if expected.element.is_some() {
                    links.error(
                        span,
                        "DT0302",
                        "expected an array, found an integer literal",
                    );
                } else if expected.bounds.is_some_and(|b| !b.contains(*value)) {
                    links.error(span, "DT0304", "literal outside subtype range");
                } else {
                    expr.resolution = Some(Resolution::Literal);
                }
                return expr;
            }
            Initializer::Simple(Atom::Reference(n)) => (n, None),
            Initializer::Apply {
                prefix, argument, ..
            } => (prefix, Some(argument)),
        };
        let visible = &self.names[&prefix.span];
        if visible.is_empty() {
            return expr;
        }
        if visible.len() > 1 && !visible.iter().all(|d| is_function(d)) {
            links.error(&prefix.span, "DT0207", "ambiguous reference");
            return expr;
        }
        let arg_type = if let Some(Atom::Reference(n)) = argument {
            match self.names[&n.span].as_slice() {
                [] => return expr,
                [only] => {
                    let DeclKind::Constant { mark, .. } = &only.kind else {
                        links.error(&n.span, "DT0301", "expected a constant argument");
                        return expr;
                    };
                    links.link(n, only);
                    let Some(t) = self.mark(mark) else {
                        return expr;
                    };
                    Some(&t.base)
                }
                _ => {
                    links.error(&n.span, "DT0207", "ambiguous argument");
                    return expr;
                }
            }
        } else {
            None
        };
        let mut matches = Vec::new();
        let mut invalid = false;
        for &d in visible {
            let mut candidate = Candidate {
                declaration: d.name.span.clone(),
                result: None,
                rejection: None,
            };
            let mut kind = Resolution::Reference;
            let mut index = None;
            let result = match &d.kind {
                DeclKind::Function { parameter, result } => {
                    kind = Resolution::Call;
                    if let Some(p) = parameter {
                        let Some(t) = self.mark(p) else {
                            invalid = true;
                            continue;
                        };
                        if argument.is_none() {
                            candidate.rejection = Some(Rejection::MissingArgument)
                        } else if arg_type.map_or(t.element.is_some(), |a| *a != t.base) {
                            candidate.rejection = Some(Rejection::Argument)
                        }
                    }
                    self.mark(result)
                }
                DeclKind::Constant { mark, .. } => self.mark(mark),
                _ => {
                    candidate.rejection = Some(Rejection::NotValue);
                    expr.candidates.push(candidate);
                    continue;
                }
            };
            let Some(result) = result else {
                invalid = true;
                continue;
            };
            let applied = matches!(
                d.kind,
                DeclKind::Function {
                    parameter: Some(_),
                    ..
                }
            );
            if argument.is_some() && !applied {
                kind = Resolution::Index;
                candidate.result = result.element.clone();
                index = result.bounds;
                if result.element.is_none() {
                    candidate.rejection = Some(Rejection::NotIndexable)
                } else if arg_type.is_some_and(|a| *a != Base::Integer) {
                    candidate.rejection = Some(Rejection::Argument)
                }
            } else {
                candidate.result = Some(result.base.clone());
            }
            if candidate.rejection.is_none() {
                if candidate.result.as_ref() != Some(&expected.base) {
                    candidate.rejection = Some(Rejection::Result)
                } else {
                    matches.push((d, kind, index))
                }
            }
            expr.candidates.push(candidate);
        }
        match matches.as_slice() {
            [(d, kind, index)] => {
                links.link(prefix, d);
                expr.resolution = Some(*kind);
                if let (Some(b), Some(Atom::Decimal { value, span })) = (index, argument)
                    && !b.contains(*value)
                {
                    links.error(span, "DT0304", "index outside array range");
                }
            }
            [] if invalid => {}
            [] => {
                if let [only] = visible.as_slice() {
                    links.link(prefix, only)
                }
                links.error(
                    span,
                    "DT0302",
                    "no interpretation matches the required types",
                );
            }
            _ => links.error(span, "DT0305", "ambiguous expression"),
        }
        expr
    }
}
