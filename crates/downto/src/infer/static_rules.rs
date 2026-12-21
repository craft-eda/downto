//! The places where the language requires a static expression, range or
//! subtype, checked with the classification of [`super::staticness`]:
//!
//! - the bounds of an integer, floating or physical type definition are
//!   locally static (LRM 5.2.3.1, 5.2.4.1, 5.2.5.1);
//! - the choices of a case statement, and of the selected signal, variable
//!   and force assignments a case statement is equivalent to, are locally
//!   static (LRM 10.9, 10.5.4, 10.6.4, 11.6);
//! - the discrete range of a for generate statement and the conditions of
//!   an if generate statement are static, and the expression and choices
//!   of a case generate statement globally static (LRM 11.8);
//! - the time expression of a disconnection specification is static (LRM
//!   7.4).
//!
//! An expression whose class is unknown here, because typing deferred it
//! or its class depends on what this stage does not follow, is never
//! reported.
use super::code;
use super::engine::{Engine, Src};
use super::model::Issue;
use super::staticness::{Stat, Static};
use crate::hir::{
    Choice, DeclData, DeclId, DeclKind, Expr, ExprId, StmtKind, TypeDef as HirTypeDef, Values,
    Waveforms,
};
use crate::resolve::{Def, Res};
use crate::ty::{self, Class, DeclTy};

/// One place that requires a class, with the clause and what it is.
struct Need {
    e: ExprId,
    want: Static,
    /// A discrete range rather than an expression.
    range: bool,
    what: &'static str,
    clause: &'static str,
}

impl Engine<'_> {
    /// Check every place of the arena that requires a static expression.
    pub(super) fn stat_rules(&mut self) {
        let mut needs = Vec::new();
        let tree = super::stmt::arena_tree(self.db, self.arena);
        for (i, decl) in tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            self.stat_decl(d, &decl.kind, &mut needs);
        }
        if let Src::Body(body) = &self.src {
            let body = body.clone();
            for s in &body.stmts {
                stat_stmt(&s.kind, &mut needs);
            }
        }
        if needs.is_empty() {
            return;
        }
        let ranges: Vec<bool> = needs
            .iter()
            .map(|n| n.range || self.stat_is_range(n.e))
            .collect();
        let mut issues = Vec::new();
        {
            let mut stat = Stat::new(
                self.db,
                self.project,
                self.arena,
                &self.src,
                &self.out.facts,
                &self.res,
            );
            for (n, &range) in needs.iter().zip(&ranges) {
                let got = if range {
                    stat.range(n.e)
                } else {
                    stat.expr(n.e)
                };
                if got == Static::Unknown || got >= n.want {
                    continue;
                }
                let why = stat
                    .why(n.e, n.want)
                    .map_or_else(String::new, |w| format!(", as {w}"));
                let class = if got == Static::Global {
                    "only globally static"
                } else {
                    "not static"
                };
                issues.push(Issue {
                    code: code::NOT_STATIC,
                    expr: n.e,
                    message: format!(
                        "{} is {class}{why}: it must be {} (LRM {})",
                        n.what,
                        n.want.required(),
                        n.clause
                    ),
                });
            }
        }
        self.out.issues.extend(issues);
    }

    fn stat_decl(&mut self, d: DeclId, kind: &DeclKind, needs: &mut Vec<Need>) {
        match (kind, self.src.decl(d).clone()) {
            (DeclKind::Type(_), DeclData::Type(HirTypeDef::Range(e) | HirTypeDef::Physical(e))) => {
                let class = self.table.key(d).cloned().and_then(|k| {
                    match ty::decl_type(self.db, self.project, &k) {
                        DeclTy::Type(t) => Some(t.class()),
                        _ => None,
                    }
                });
                let (what, clause) = match class {
                    Some(Class::Integer) => {
                        ("a bound of an integer type definition", "5.2.3.1, 9.4.2")
                    }
                    Some(Class::Physical) => {
                        ("a bound of a physical type definition", "5.2.4.1, 9.4.2")
                    }
                    Some(Class::Floating) => {
                        ("a bound of a floating type definition", "5.2.5.1, 9.4.2")
                    }
                    _ => return,
                };
                match self.src.expr(e).clone() {
                    Expr::Range { left, right, .. } => {
                        for b in [left, right] {
                            needs.push(Need {
                                e: b,
                                want: Static::Local,
                                range: false,
                                what,
                                clause,
                            });
                        }
                    }
                    _ => needs.push(Need {
                        e,
                        want: Static::Local,
                        range: true,
                        what: "the range of a type definition",
                        clause,
                    }),
                }
            }
            (DeclKind::GenerateParameter, DeclData::Parameter(e)) => needs.push(Need {
                e,
                want: Static::Global,
                range: true,
                what: "the discrete range of a for generate statement",
                clause: "11.8, 9.4",
            }),
            (DeclKind::Disconnection, DeclData::Disconnection { after, .. }) => needs.push(Need {
                e: after,
                want: Static::Global,
                range: false,
                what: "the time of a disconnection specification",
                clause: "7.4, 9.4",
            }),
            _ => {}
        }
    }

    /// Whether choice `x` is a discrete range rather than an expression: a
    /// range, a subtype indication or a type mark.
    fn stat_is_range(&self, x: ExprId) -> bool {
        match self.src.expr(x) {
            Expr::Range { .. } | Expr::Subtype(_) => true,
            Expr::Attribute {
                designator: Some(n),
                ..
            } => matches!(n.as_str(), "range" | "reverse_range"),
            Expr::Name(_) | Expr::Selected { .. } => match self.res.get(&x) {
                Some(Res::Def(Def::Decl(k))) => matches!(
                    super::stmt::kind_of(self.db, k),
                    Some(DeclKind::Type(_) | DeclKind::Subtype)
                ),
                _ => false,
            },
            _ => false,
        }
    }
}

fn choices(
    list: &[Choice],
    want: Static,
    what: &'static str,
    clause: &'static str,
    needs: &mut Vec<Need>,
) {
    for c in list {
        if let Choice::Expr(x) = c {
            needs.push(Need {
                e: *x,
                want,
                range: false,
                what,
                clause,
            });
        }
    }
}

fn stat_stmt(kind: &StmtKind, needs: &mut Vec<Need>) {
    match kind {
        StmtKind::Case { alternatives, .. } => {
            for (list, _) in alternatives {
                choices(list, Static::Local, "this choice", "9.4.2, 10.9", needs);
            }
        }
        StmtKind::SignalAssign {
            value: Waveforms::Selected { alternatives, .. },
            ..
        } => {
            for (_, list) in alternatives {
                choices(
                    list,
                    Static::Local,
                    "this choice",
                    "9.4.2, 10.5.4, 10.9",
                    needs,
                );
            }
        }
        StmtKind::VariableAssign {
            value: Values::Selected { alternatives, .. },
            ..
        } => {
            for (_, list) in alternatives {
                choices(
                    list,
                    Static::Local,
                    "this choice",
                    "9.4.2, 10.6.4, 10.9",
                    needs,
                );
            }
        }
        StmtKind::Force {
            value: Values::Selected { alternatives, .. },
            ..
        } => {
            for (_, list) in alternatives {
                choices(
                    list,
                    Static::Local,
                    "this choice",
                    "9.4.2, 10.5.4, 10.9",
                    needs,
                );
            }
        }
        StmtKind::IfGenerate { alternatives } => {
            for c in alternatives.iter().filter_map(|(c, _, _)| *c) {
                needs.push(Need {
                    e: c,
                    want: Static::Global,
                    range: false,
                    what: "the condition of an if generate statement",
                    clause: "11.8, 9.4",
                });
            }
        }
        StmtKind::CaseGenerate {
            selector,
            alternatives,
        } => {
            needs.push(Need {
                e: *selector,
                want: Static::Global,
                range: false,
                what: "the expression of a case generate statement",
                clause: "11.8, 9.4.3",
            });
            for (list, _, _) in alternatives {
                choices(list, Static::Global, "this choice", "11.8, 9.4.3", needs);
            }
        }
        _ => {}
    }
}
