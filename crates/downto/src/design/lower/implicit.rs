//! What an association of a port does that the connection of the design does
//! not show: whether an anonymous signal stands between the port and an
//! expression (LRM 6.5.6.3, 14.3.5). The word stage reads it.
use super::block::Formals;
use super::*;
use crate::eval::{ExtBind, ExtWhat};
use crate::hir::{Actual as HirActual, Expr as HirExpr, Mode as HirMode};
use crate::infer::{StaticClass, Via};

/// A statement with a port map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Site {
    Block(RegionId),
    Instance(InstanceId),
}

/// An association that needs more than its connection says.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Implicit {
    pub site: Site,
    /// The position of the connection.
    pub connection: u32,
    pub kind: ImplicitKind,
}

/// What it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImplicitKind {
    /// The actual is the value that an anonymous signal is assigned.
    Anonymous {
        /// The subtype of the formal, which is that of the signal.
        sub: Sub,
        /// Whether a function other than that of the logic package resolves
        /// the signal, or whether that is not known.
        resolved: bool,
    },
    /// There is such a signal, and its subtype is not known.
    NoSubtype,
    /// It is not known whether there is such a signal.
    Unclear,
    /// The port of the component between the port and its actual is resolved by
    /// a function other than that of the logic package, or it is not known how.
    Local,
}

/// How the actual of a port of mode `in` is read (LRM 6.5.7.1).
enum Reading {
    /// A signal, or a conversion of one, or a value that elaboration gives.
    Direct,
    Expression,
    Unclear,
}

impl Build<'_> {
    /// Note what the design does not say of the association of the port `formal`
    /// of `of`, or a part of it, of the subtype `sub`, with the expression `x`,
    /// which is lowered to `actual` and will be the connection `at`.
    pub(super) fn note_actual(
        &mut self,
        of: &Formals<'_>,
        (formal, sub): (&DeclKey, Option<&Sub>),
        (x, inertial): (hir::ExprId, bool),
        actual: ExprId,
        at: usize,
    ) -> R<()> {
        // What is not known refuses the association as it is.
        if matches!(self.exprs[actual.index()].kind, ExprKind::Unknown(_)) {
            return Ok(());
        }
        let arena = self.statement_arena();
        let reading = match inertial {
            true => Reading::Expression,
            false if self.is_plain(arena, x, actual)? => return Ok(()),
            false => {
                let (source, d) = self.declaration_of(&formal.uninstantiated())?;
                let DeclKind::InterfaceObject {
                    mode: HirMode::In, ..
                } = source.tree().decl(d).kind
                else {
                    return Ok(());
                };
                self.reading(arena, x)?
            }
        };
        let kind = match (reading, sub) {
            (Reading::Direct, _) => return Ok(()),
            (Reading::Expression, Some(sub)) => ImplicitKind::Anonymous {
                sub: sub.clone(),
                resolved: self.is_resolved_by_user(of, formal)?,
            },
            (Reading::Expression, None) => ImplicitKind::NoSubtype,
            (Reading::Unclear, _) => ImplicitKind::Unclear,
        };
        self.associated.push((at as u32, kind));
        Ok(())
    }

    /// Whether the expression is a literal or the simple name of a signal, as
    /// most actuals are.
    fn is_plain(&mut self, arena: Arena, x: hir::ExprId, actual: ExprId) -> R<bool> {
        let expr = self.replay()?.ev(arena).expr_of(x);
        Ok(match (expr, &self.exprs[actual.index()].kind) {
            (HirExpr::Literal(_), ExprKind::Value(_)) => true,
            (HirExpr::Name(_), ExprKind::Object(o)) => matches!(
                self.objects[o.index()].kind,
                ObjectKind::Port { .. } | ObjectKind::Signal { .. }
            ),
            _ => false,
        })
    }

    /// Note a port of the component of an instance that drives its actual and
    /// whose resolution is not that of the design entity.
    pub(super) fn note_local(&mut self, of: &Formals<'_>, local: &DeclKey, at: usize) -> R<()> {
        let (source, d) = self.declaration_of(&local.uninstantiated())?;
        let DeclKind::InterfaceObject { mode, .. } = source.tree().decl(d).kind else {
            return Ok(());
        };
        if mode != HirMode::In && self.is_resolved_by_user(of, local)? {
            self.associated.push((at as u32, ImplicitKind::Local));
        }
        Ok(())
    }

    /// Give what was noted of the associations of a statement to it.
    pub(super) fn give_associated(&mut self, site: Site) {
        let list = self.associated.drain(..);
        self.implicit
            .extend(list.map(|(connection, kind)| Implicit {
                site,
                connection,
                kind,
            }));
    }

    /// Whether a function other than RESOLVED of the logic package resolves the
    /// port or a part of it, or whether that is not known.
    fn is_resolved_by_user(&mut self, of: &Formals<'_>, port: &DeclKey) -> R<bool> {
        if of.types.is_none()
            && let Some(known) = self.resolved_ports.get(port)
        {
            return Ok(*known);
        }
        let outer = std::mem::replace(&mut self.seen, of.seen.clone());
        let indication = self.indication(port);
        self.seen = outer;
        let Some(indication) = indication else {
            return Ok(true);
        };
        let mark = self.mark();
        let found = self.within(of.types.cloned(), |b| b.resolution(&indication, 0))?;
        let is =
            |s: &Segment, n: &str| matches!(s, Segment::Name { name, .. } if name.as_str() == n);
        let mut by_user = found.is_none();
        let mut todo: Vec<&Resolution> = found.iter().collect();
        while let Some(r) = todo.pop() {
            match r {
                Resolution::Unresolved => {}
                Resolution::Unknown(_) => by_user = true,
                Resolution::Elements(r) => todo.push(r),
                Resolution::Fields(list) => todo.extend(list),
                Resolution::Function(f) => {
                    let d = &self.declarations[f.index()];
                    by_user |= d.library.as_str() != "ieee"
                        || !matches!(d.path.as_slice(), [p, f, ..]
                            if is(p, "std_logic_1164") && is(f, "resolved"));
                }
            }
        }
        self.undo(&mark);
        if of.types.is_none() {
            self.resolved_ports.insert(port.clone(), by_user);
        }
        Ok(by_user)
    }

    /// How the actual part `x` for a port of mode `in` is read.
    fn reading(&mut self, arena: Arena, x: hir::ExprId) -> R<Reading> {
        // The form of a call with one parameter or of a type conversion is a
        // conversion if the operand is a signal name, and an expression
        // otherwise. Parentheses make an expression of a name.
        for x in [Some(x), self.converted_operand(arena, x)?]
            .into_iter()
            .flatten()
        {
            match self.signal_name(arena, x)? {
                Some(StaticClass::Global | StaticClass::Local) => return Ok(Reading::Direct),
                Some(StaticClass::Unknown) => return Ok(Reading::Unclear),
                // Only a static name can denote the actual as a signal.
                Some(StaticClass::None) => return Ok(Reading::Expression),
                None => {}
            }
        }
        Ok(match self.class(arena, x) {
            StaticClass::Global | StaticClass::Local => Reading::Direct,
            StaticClass::None => Reading::Expression,
            StaticClass::Unknown if self.reads_external_signal(arena, x)? => Reading::Expression,
            StaticClass::Unknown => Reading::Unclear,
        })
    }

    /// Whether the value of `x` is that of an external signal name, or is made
    /// of one. A signal is no primary of a static expression (LRM 9.4.3).
    fn reads_external_signal(&mut self, arena: Arena, x: hir::ExprId) -> R<bool> {
        let mut todo = vec![x];
        while let Some(x) = todo.pop() {
            let expr = self.replay()?.ev(arena).expr_of(x);
            match &expr {
                HirExpr::External { class, .. } => {
                    if *class == hir::ExternalClass::Signal {
                        return Ok(true);
                    }
                }
                HirExpr::Name(_) => {
                    if let Some(ExtBind {
                        what: ExtWhat::Object { key, .. },
                        ..
                    }) = self.external_bound(arena, x)?
                        && matches!(
                            ty::decl_kind(self.db, &key),
                            Some(DeclKind::Signal(_) | DeclKind::InterfaceObject { .. })
                        )
                    {
                        return Ok(true);
                    }
                }
                // An attribute of a signal can be static.
                HirExpr::Attribute { .. } => {}
                expr => crate::infer::expr_children(expr, &mut todo),
            }
        }
        Ok(false)
    }

    /// The operand of the conversion function or type conversion that `x` has
    /// the form of.
    fn converted_operand(&mut self, arena: Arena, x: hir::ExprId) -> R<Option<hir::ExprId>> {
        let (db, project) = (self.db, self.project);
        let ev = self.replay()?.ev(arena);
        let HirExpr::Apply { args, .. } = ev.expr_of(x) else {
            return Ok(None);
        };
        let is_name = |e| matches!(ev.expr_of(e), HirExpr::Name(_));
        let Some(operand) = hir::only_operand(&args, is_name) else {
            return Ok(None);
        };
        let converts = match ev.seen_via(x) {
            Some(Via::Conversion) => true,
            // One with more parameters has no default for them.
            Some(Via::Overload(ty::Overload::Implicit(..))) => true,
            Some(Via::Overload(ty::Overload::Decl(k))) => {
                let p = ty::decl_type(db, project, &k);
                matches!(p, DeclTy::Subprogram(p) if p.params.len() == 1)
            }
            _ => false,
        };
        Ok(converts.then_some(operand))
    }

    /// Whether the signal name `x` is static (LRM 8.1); none if it is no signal
    /// name.
    fn signal_name(&mut self, arena: Arena, x: hir::ExprId) -> R<Option<StaticClass>> {
        let ev = self.replay()?.ev(arena);
        if matches!(ev.expr_of(x), HirExpr::Paren(_)) {
            return Ok(None);
        }
        let (mut root, links) = ev.parts(x);
        // An attribute that is a signal, with or without its time (LRM 16.2.4).
        let mut attribute = match ev.expr_of(root) {
            HirExpr::Apply { prefix, .. } => prefix,
            _ => root,
        };
        let mut argument = false;
        while let HirExpr::Attribute {
            prefix, designator, ..
        } = ev.expr_of(attribute)
        {
            let is_signal = designator.is_some_and(|d| {
                matches!(d.as_str(), "delayed" | "stable" | "quiet" | "transaction")
            });
            if !is_signal {
                break;
            }
            argument = true;
            (root, attribute) = (prefix, prefix);
        }
        let found = ev.actual_sub(root);
        ev.take_issues();
        match found {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(None),
            // It can be a signal of a subtype that is not known.
            Err(_) => return Ok(Some(StaticClass::Unknown)),
        }
        if argument && !links.is_empty() {
            return Ok(Some(StaticClass::Unknown));
        }
        let mut class = StaticClass::Local;
        for l in links {
            let ev = self.replay()?.ev(arena);
            let (via, expr) = (ev.seen_via(l), ev.expr_of(l));
            let (Some(Via::Index | Via::Slice), HirExpr::Apply { args, .. }) = (&via, expr) else {
                continue;
            };
            for a in args {
                let HirActual::Expr(i) = a.actual else {
                    return Ok(Some(StaticClass::Unknown));
                };
                class = class.min(match via {
                    Some(Via::Slice) => self.range_class(arena, i),
                    _ => self.class(arena, i),
                });
            }
        }
        Ok(Some(class))
    }
}
