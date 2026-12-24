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
use super::strict::StaticNeed;
use crate::base::strict;
use crate::hir::{
    Choice, Decl, DeclData, DeclId, DeclKind, Entities, EntityClass, Expr, ExprId, ListKind, Mode,
    ObjectClass, StmtKind, TypeDef as HirTypeDef, Values, Waveforms,
};
use crate::resolve::{Def, Res};
use crate::ty::{self, Class, DeclTy};

/// What the default of an interface object is called in messages. The
/// syntax of LRM 6.5.2 asks for a static expression there, by the italic
/// prefix of its category alone (LRM 1.3.2 g); a default that is not static
/// is a deviation, a warning outside strict mode (DT0902, decision 0033),
/// and is evaluated where it is used like any other default.
const DEFAULT_WHAT: &str = "the default expression of an interface object";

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
    #[inline(never)]
    pub(super) fn stat_rules(&mut self) {
        let mut needs = Vec::new();
        let tree = super::stmt::arena_tree(self.db, self.arena);
        for (i, decl) in tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            self.stat_decl(d, decl, &mut needs);
        }
        self.stat_exprs(&mut needs);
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
        // An expression already reported, as one of the wrong type, is not
        // reported again for its class. A deviation is no error of the
        // expression.
        let reported: crate::base::FastSet<ExprId> = self
            .out
            .issues
            .iter()
            .filter(|i| strict::row(i.code).is_none())
            .map(|i| i.expr)
            .collect();
        let mut issues = Vec::new();
        let mut passed = Vec::new();
        let mut unknown = Vec::new();
        {
            let mut stat = Stat::new(
                self.db,
                self.project,
                self.arena,
                &self.src,
                &self.out.facts,
                &self.out.external_facts,
                &self.res,
            );
            for (n, &range) in needs.iter().zip(&ranges) {
                if reported.contains(&n.e) {
                    continue;
                }
                let got = if range {
                    stat.range(n.e)
                } else {
                    stat.expr(n.e)
                };
                let need = || StaticNeed {
                    e: n.e,
                    want: n.want,
                    range,
                    what: n.what,
                    clause: n.clause,
                };
                if got == Static::Unknown {
                    // An external constant name is left unclassified; strict
                    // mode reads LRM 9.4.3 literally where a static or
                    // globally static expression is required (DT0912).
                    if n.want == Static::Global {
                        unknown.push(need());
                    }
                    continue;
                }
                if got >= n.want {
                    passed.push(need());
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
                let code = if n.what == DEFAULT_WHAT {
                    strict::DYNAMIC_DEFAULT
                } else {
                    code::NOT_STATIC
                };
                issues.push(Issue {
                    related: Vec::new(),
                    code,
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
        self.out.static_needs = passed;
        self.out.static_unknown = unknown;
    }

    fn stat_decl(&mut self, d: DeclId, decl: &Decl, needs: &mut Vec<Need>) {
        match (&decl.kind, self.src.decl(d).clone()) {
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
            // The default of an interface object is a static expression
            // (LRM 6.5.2, 9.4); a default the declaration cannot have at all
            // is reported as such (DT0387, DT0389).
            (
                DeclKind::InterfaceObject {
                    list, class, mode, ..
                },
                DeclData::Object { init: Some(x), .. },
            ) => {
                let forbidden = *mode == Mode::Linkage
                    || (*list == ListKind::Parameter
                        && (*class == ObjectClass::Signal
                            || (*class == ObjectClass::Variable && *mode != Mode::In)));
                if forbidden
                    || *class == ObjectClass::File
                    || self.stat_protected(d)
                    || self.stat_completes(d)
                {
                    return;
                }
                needs.push(Need {
                    e: x,
                    want: Static::Global,
                    range: false,
                    what: DEFAULT_WHAT,
                    clause: "6.5.2, 9.4",
                });
            }
            // The value of an attribute of a design unit, and of 'FOREIGN of
            // a subprogram, is locally static (LRM 7.2).
            (
                DeclKind::AttributeSpec { class, entities },
                DeclData::AttributeSpec { value, .. },
            ) => {
                let name = decl.name.clone();
                let unit = matches!(
                    class,
                    Some(
                        EntityClass::Entity
                            | EntityClass::Architecture
                            | EntityClass::Configuration
                    )
                ) || (*class == Some(EntityClass::Package)
                    && self.stat_package_unit(d, entities));
                let foreign = name.as_ref().is_some_and(|n| n.as_str() == "foreign")
                    && matches!(class, Some(EntityClass::Function | EntityClass::Procedure));
                if unit || foreign {
                    needs.push(Need {
                        e: value,
                        want: Static::Local,
                        range: false,
                        what: "the value of this attribute specification",
                        clause: "7.2, 9.4.2",
                    });
                }
            }
            _ => {}
        }
    }

    /// Whether interface object `d` is a parameter of a subprogram body
    /// that completes a declaration, whose own copy of the default is
    /// checked there (LRM 4.10).
    pub(super) fn stat_completes(&self, d: DeclId) -> bool {
        let tree = super::stmt::arena_tree(self.db, self.arena);
        let mut region = Some(tree.region_of_decl(d));
        for _ in 0..2 {
            let Some(r) = region else { break };
            if let crate::hir::Owner::Decl(sub) = tree.region(r).owner {
                let Some(k) = self.table.key(sub) else {
                    return false;
                };
                let narrowed = ty::narrowed(self.db, self.project, self.arena);
                return narrowed.specs.iter().any(|(body, _)| body == k);
            }
            region = tree.region(r).parent;
        }
        false
    }

    /// Whether interface object `d` is of a protected type, whose default
    /// is reported as such (DT0387).
    fn stat_protected(&self, d: DeclId) -> bool {
        let Some(k) = self.table.key(d) else {
            return false;
        };
        ty::decl_type(self.db, self.project, k)
            .subtype()
            .and_then(|s| ty::type_def(self.db, self.project, &s.base))
            .is_some_and(|t| t.class() == Class::Protected)
    }

    /// Whether attribute specification `d` of class package decorates the
    /// package declared as the design unit it appears in (LRM 7.2).
    fn stat_package_unit(&self, d: DeclId, entities: &Entities) -> bool {
        let crate::resolve::Arena::Unit(u) = self.arena else {
            return false;
        };
        let tree = super::stmt::arena_tree(self.db, self.arena);
        if tree.region(tree.region_of_decl(d)).parent.is_some() {
            return false;
        }
        let Some(id) = crate::resolve::unit_id(self.db, u) else {
            return false;
        };
        if id.kind != crate::index::UnitKind::Package {
            return false;
        }
        match entities {
            Entities::List(list) => list
                .iter()
                .any(|(n, _)| n.as_ref().is_some_and(|n| *n == id.primary)),
            _ => true,
        }
    }

    /// The parameters of the predefined attributes that LRM 16.2 requires
    /// to be static, and the generate indexes of external names (LRM 8.7).
    fn stat_exprs(&mut self, needs: &mut Vec<Need>) {
        for i in 0..self.src.len() {
            let e = ExprId(i as u32);
            match self.src.expr(e) {
                Expr::Apply { prefix, args } => {
                    let Expr::Attribute {
                        designator: Some(n),
                        ..
                    } = self.src.expr(*prefix)
                    else {
                        continue;
                    };
                    if !matches!(self.res.get(prefix), Some(Res::PredefinedAttribute)) {
                        continue;
                    }
                    let (want, what, clause) = match n.as_str() {
                        "left" | "right" | "high" | "low" | "range" | "reverse_range"
                        | "length" | "ascending" => (
                            Static::Local,
                            "the dimension of an array attribute",
                            "16.2.3, 9.4.2",
                        ),
                        "stable" | "quiet" | "delayed" => (
                            Static::Global,
                            "the time of a signal attribute",
                            "16.2.4, 9.4",
                        ),
                        _ => continue,
                    };
                    for a in args.iter() {
                        if let crate::hir::Actual::Expr(x) = a.actual {
                            needs.push(Need {
                                e: x,
                                want,
                                range: false,
                                what,
                                clause,
                            });
                        }
                    }
                }
                Expr::External { path, .. } => {
                    for x in path.segments.iter().filter_map(|s| s.index) {
                        needs.push(Need {
                            e: x,
                            want: Static::Global,
                            range: false,
                            what: "the generate index of an external name",
                            clause: "8.7, 9.4",
                        });
                    }
                }
                _ => {}
            }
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
