//! Collect visible names before following type dependencies. No file order is required.
use super::{Links, Scope};
use crate::{Bounds, DeclKind, Declaration, ExprKind, Name, Span};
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
    Arithmetic,
    Conversion,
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
pub struct Decision {
    pub resolution: Resolution,
    /// None denotes a universal integer before contextual conversion.
    pub base: Option<Base>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expression {
    /// One decision per syntax node in postorder for a uniquely resolved tree.
    pub decisions: Vec<Decision>,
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
    imports: Vec<(Span, Vec<&'a Declaration>)>,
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
                if name.text.eq_ignore_ascii_case("integer") {
                    self.types.insert(name.span.clone(), Some(builtin()));
                } else {
                    links.error(&name.span, "DT0206", "name is not visible here");
                }
            } else if !local_names.is_empty() && local_names.iter().all(|d| is_function(d)) {
                let extras: Vec<_> = imported
                    .get(name)
                    .iter()
                    .copied()
                    .filter(|d| is_function(d))
                    .collect();
                if !extras.is_empty() {
                    self.imports.push((name.span.clone(), extras));
                }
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
                for node in &initializer.nodes {
                    if let ExprKind::Name(n) | ExprKind::Apply { prefix: n, .. } = &node.kind {
                        record(n, false);
                    }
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
        // Only local homographs hide imported functions. Compare resolved
        // base types rather than spelling, so aliases share a profile.
        for (span, mut imported) in std::mem::take(&mut self.imports) {
            let local = &self.names[&span];
            imported.retain(|d| {
                self.signature(d)
                    .is_some_and(|sig| !local.iter().any(|l| self.signature(l) == Some(sig)))
            });
            self.names.get_mut(&span).unwrap().extend(imported);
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

mod expressions;
