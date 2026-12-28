//! The report of the type stage with its expressions: per unit, every
//! typed expression with its type and the overload chosen, and the
//! diagnostics and counts of expression typing added to those of typing
//! declarations.
use super::infer_arena;
use super::model::*;
use crate::base::{Diagnostic, Span};
use crate::db::{Db, Origin, Project};
use crate::hir::{self, BodyId, ExprId, SourceMap};
use crate::index::{UnitId, UnitKind, UnitSource, file_units};
use crate::resolve::{self, Arena, Def};
use crate::ty::{self, Overload, Ty, TypesReport};
use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::Arc;

/// The typed expressions of one design unit and its bodies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprsUnit {
    pub id: UnitId,
    pub path: Arc<str>,
    /// One line per expression with a fact, in source order, outer
    /// expressions first.
    pub lines: Vec<String>,
    pub metrics: ExprMetrics,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExprsReport {
    /// The declarations of the type stage. Its diagnostics include those
    /// of expression typing.
    pub types: TypesReport,
    /// Sorted like the units of `types`.
    pub units: Vec<ExprsUnit>,
    /// Counts over the host's units.
    pub metrics: ExprMetrics,
    /// Counts over the bundled units, when they were typed.
    pub bundled_metrics: ExprMetrics,
}

fn sort(list: &mut Vec<(Arc<str>, Diagnostic)>) {
    list.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    list.dedup();
}

/// The unit's arena, then every body, nested bodies after their parent.
pub(crate) fn arenas(db: &dyn Db, unit: UnitSource) -> Vec<Arena> {
    let mut out = vec![Arena::Unit(unit)];
    fn walk(db: &dyn Db, unit: UnitSource, b: BodyId, out: &mut Vec<Arena>, depth: u32) {
        out.push(Arena::Body(b));
        if depth > 256 {
            return;
        }
        let body = hir::body(db, b);
        for n in hir::nested_bodies(&body, unit) {
            walk(db, unit, n, out, depth + 1);
        }
    }
    for &b in hir::bodies(db, unit).iter() {
        walk(db, unit, b, &mut out, 0);
    }
    out
}

/// Type every declaration and expression of the host's units, and with
/// `bundled` of the bundled units too.
pub fn report(
    db: &dyn Db,
    project: Project,
    bundled: bool,
    probe: &[crate::base::Name],
) -> ExprsReport {
    report_with(db, project, bundled, probe, true)
}

/// [`report`], with the line of each typed expression only when
/// `want_lines` asks for them.
pub(crate) fn report_with(
    db: &dyn Db,
    project: Project,
    bundled: bool,
    probe: &[crate::base::Name],
    want_lines: bool,
) -> ExprsReport {
    let mut out = ExprsReport {
        types: ty::report(db, project, bundled, probe),
        ..ExprsReport::default()
    };
    let mut keyed = Vec::new();
    let strict = project.strict(db);
    for &file in project.files(db).iter() {
        let path = file.path(db);
        let is_bundled = matches!(file.origin(db), Origin::Bundled(_));
        if is_bundled && !bundled {
            continue;
        }
        for s in file_units(db, file).units().iter() {
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = resolve::unit_id(db, unit) else {
                continue;
            };
            let rank = match s.kind {
                UnitKind::Architecture => 1,
                UnitKind::PackageBody => 2,
                _ => 0,
            };
            let key = (
                id.library.clone(),
                id.primary.clone(),
                rank,
                id.secondary.clone(),
                path.clone(),
                s.ordinal,
            );
            let mut r = Render {
                db,
                project,
                text: file.text(db),
                file: file.id(db),
                names: HashMap::new(),
            };
            let nodes = resolve::Nodes::default();
            let mut metrics = ExprMetrics::default();
            let mut lines: Vec<Line> = Vec::new();
            for arena in arenas(db, unit) {
                let inferred = infer_arena(db, project, arena);
                let map = source_map(db, arena);
                for f in &inferred.facts {
                    metrics.count(f);
                }
                let decl_issues = inferred.decl_issues.iter().map(|i| {
                    let (file, ast, key) = super::split(arena);
                    let span = resolve::table_query(db, file, ast, key)
                        .key(i.decl)
                        .and_then(|k| resolve::decl_span_in(db, &nodes, k))
                        .unwrap_or(Span {
                            source: r.file,
                            range: 0..0,
                        });
                    (i.code, span, &i.message)
                });
                let key_issues = inferred.key_issues.iter().map(|i| {
                    let span = resolve::decl_span_in(db, &nodes, &i.decl).unwrap_or(Span {
                        source: r.file,
                        range: 0..0,
                    });
                    (i.code, span, &i.message)
                });
                // The literal classification is computed for strict mode
                // alone (decision 0033).
                let literal = if strict {
                    let (file, ast, key) = super::split(arena);
                    super::strict_static_query(db, project, file, ast, key)
                } else {
                    Arc::default()
                };
                let rules = super::static_rules(db, project, arena);
                let expr_issues = inferred.issues.iter().chain(&rules.issues);
                let expr_issues = expr_issues.chain(literal.iter()).map(|i| {
                    let related = related_sites(db, &nodes, &i.related);
                    (i.code, r.span(&map, i.expr), &i.message, related)
                });
                let decl_issues = decl_issues.map(|(c, s, m)| (c, s, m, Vec::new()));
                let key_issues = key_issues.map(|(c, s, m)| (c, s, m, Vec::new()));
                for (code, span, message, related) in expr_issues
                    .collect::<Vec<_>>()
                    .into_iter()
                    .chain(decl_issues)
                    .chain(key_issues)
                {
                    let mut d = Diagnostic::error(code, span, message.clone());
                    d.related = related;
                    // An expression the parser could not take whole was
                    // reported by the parser.
                    let syntax = out.types.diagnostics.iter().any(|(p, x)| {
                        *p == path
                            && (x.code.starts_with("DT00") || x.code.starts_with("DT01"))
                            && x.span.range.start >= d.span.range.start
                            && x.span.range.end <= d.span.range.end
                    });
                    if syntax {
                        continue;
                    }
                    if is_bundled {
                        out.types.bundled.push((path.clone(), d));
                    } else {
                        out.types.typing.push((path.clone(), d.clone()));
                        out.types.diagnostics.push((path.clone(), d));
                    }
                }
                let calls = super::effects::call_rules(db, project, arena);
                for issue in inferred.stmt_issues.iter().chain(calls.iter()) {
                    let span = r.stmt_span(&map, issue.stmt);
                    let d = Diagnostic::error(issue.code, span, issue.message.clone());
                    if is_bundled {
                        out.types.bundled.push((path.clone(), d));
                    } else {
                        out.types.typing.push((path.clone(), d.clone()));
                        out.types.diagnostics.push((path.clone(), d));
                    }
                }
                if want_lines && !is_bundled {
                    r.lines(&inferred, &map, &mut lines);
                }
            }
            if is_bundled {
                out.bundled_metrics.add(&metrics);
            } else {
                out.metrics.add(&metrics);
            }
            keyed.push((
                key,
                ExprsUnit {
                    id,
                    path: path.clone(),
                    lines: render(&r.text, lines),
                    metrics,
                },
            ));
        }
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    out.units = keyed.into_iter().map(|(_, u)| u).collect();
    sort(&mut out.types.diagnostics);
    sort(&mut out.types.typing);
    sort(&mut out.types.bundled);
    out
}

fn source_map(db: &dyn Db, arena: Arena) -> Arc<SourceMap> {
    match arena {
        Arena::Unit(u) => hir::decl_exprs_with_source_map(db, u).1,
        Arena::Body(b) => hir::body_with_source_map(db, b).1,
    }
}

struct Render<'a> {
    db: &'a dyn Db,
    project: Project,
    text: Arc<str>,
    file: crate::SourceId,
    names: HashMap<Ty, String>,
}

impl Render<'_> {
    fn span(&self, map: &SourceMap, e: ExprId) -> Span {
        match map.expr_node(e) {
            Some((s, e, _)) => Span {
                source: self.file,
                range: s..e,
            },
            None => Span {
                source: self.file,
                range: 0..0,
            },
        }
    }

    fn stmt_span(&self, map: &SourceMap, s: crate::hir::StmtId) -> Span {
        let (start, end) = map.stmt_node(s).map_or((0, 0), |(s, e, _)| (s, e));
        Span {
            source: self.file,
            range: start..end,
        }
    }

    fn ty(&mut self, t: &Ty) -> String {
        if let Some(n) = self.names.get(t) {
            return n.clone();
        }
        let n = match t {
            Ty::Decl(k) => {
                let text = resolve::describe(self.db, &Def::Decl(k.clone()), &k.name);
                text.rsplit_once('@')
                    .map_or(text.clone(), |(p, _)| p.to_owned())
            }
            Ty::UniversalInteger => "universal_integer".into(),
            Ty::UniversalReal => "universal_real".into(),
            Ty::Error => "?".into(),
        };
        self.names.insert(t.clone(), n.clone());
        n
    }

    fn overload(&mut self, o: &Overload) -> String {
        match o {
            Overload::Decl(k) => {
                let text = resolve::describe(self.db, &Def::Decl(k.clone()), &k.name);
                text.rsplit_once('@')
                    .map_or(text.clone(), |(p, _)| p.to_owned())
            }
            Overload::Implicit(t, i) => {
                let ops = ty::implicit_ops(self.db, self.project, t);
                let name = ops
                    .get(*i as usize)
                    .map_or_else(String::new, |op| op.name.to_string());
                let sig = ops.get(*i as usize).map(|op| op.signature());
                let params = sig.map_or_else(String::new, |s| {
                    let p: Vec<String> = s.params.iter().map(|t| self.ty(t)).collect();
                    format!(" [{}]", p.join(", "))
                });
                format!("implicit {name}{params} of {}", self.ty(t))
            }
        }
    }

    fn lines(&mut self, inferred: &Inferred, map: &SourceMap, out: &mut Vec<Line>) {
        for (i, f) in inferred.facts.iter().enumerate() {
            let Some((start, end, _)) = map.expr_node(ExprId(i as u32)) else {
                continue;
            };
            let what = match f {
                Fact::None => continue,
                Fact::Typed(t) => {
                    let (ty, universal, via) = (&t.ty, &t.universal, &t.via);
                    // A procedure call has no type.
                    let mut s = match (ty, via) {
                        (Ty::Error, Via::Overload(_)) => "procedure".into(),
                        _ => self.ty(ty),
                    };
                    if let Some(u) = universal {
                        s.push_str(&format!(" (from {})", self.ty(u)));
                    }
                    match via {
                        Via::Value => {}
                        Via::Overload(o) => {
                            s.push_str(" via ");
                            s.push_str(&self.overload(o));
                        }
                        Via::Index => s.push_str(" index"),
                        Via::Slice => s.push_str(" slice"),
                        Via::Conversion => s.push_str(" conversion"),
                        Via::Qualified => s.push_str(" qualified"),
                        Via::Element(n) => s.push_str(&format!(" element {n}")),
                        Via::Dereference => s.push_str(" dereference"),
                        Via::Attribute(n) => s.push_str(&format!(" attribute {n}")),
                        Via::Range => s.push_str(" range"),
                        Via::Subaggregate => s.push_str(" subaggregate"),
                    }
                    s
                }
                Fact::Deferred(d) => format!("deferred ({})", d.word()),
                Fact::Error => "error".into(),
            };
            out.push(Line {
                start,
                end,
                outer: false,
                order: out.len(),
                source: Some(""),
                what,
            });
        }
        for (e, o) in &inferred.conditions {
            let Some((start, end, _)) = map.expr_node(*e) else {
                continue;
            };
            let o = self.overload(o);
            out.push(Line {
                start,
                end,
                outer: true,
                order: out.len(),
                source: Some("?? "),
                what: format!("condition via {o}"),
            });
        }
    }
}

/// The diagnostics of typing the expressions and statements of one unit
/// and its bodies, in the order [`report`] adds them. Each is paired with
/// whether [`report`] drops it when a lexical or syntax error of the same
/// path lies within its range.
pub fn unit_diagnostics(
    db: &dyn Db,
    project: Project,
    unit: UnitSource,
) -> Vec<(Diagnostic, bool)> {
    let strict = project.strict(db);
    let file = unit.file.id(db);
    let span = |map: &SourceMap, e: ExprId| Span {
        source: file,
        range: map.expr_node(e).map_or(0..0, |(s, e, _)| s..e),
    };
    let nodes = resolve::Nodes::default();
    let mut out = Vec::new();
    for arena in arenas(db, unit) {
        let inferred = infer_arena(db, project, arena);
        let map = source_map(db, arena);
        let (f, ast, key) = super::split(arena);
        let literal = if strict {
            super::strict_static_query(db, project, f, ast, key)
        } else {
            Arc::default()
        };
        let rules = super::static_rules(db, project, arena);
        let issues = inferred.issues.iter().chain(&rules.issues);
        for i in issues.chain(literal.iter()) {
            let mut d = Diagnostic::error(i.code, span(&map, i.expr), i.message.clone());
            d.related = related_sites(db, &nodes, &i.related);
            out.push((d, true));
        }
        for i in &inferred.decl_issues {
            let span = resolve::table_query(db, f, ast, key)
                .key(i.decl)
                .and_then(|k| resolve::decl_span_in(db, &nodes, k))
                .unwrap_or(Span {
                    source: file,
                    range: 0..0,
                });
            out.push((Diagnostic::error(i.code, span, i.message.clone()), true));
        }
        for i in &inferred.key_issues {
            let span = resolve::decl_span_in(db, &nodes, &i.decl).unwrap_or(Span {
                source: file,
                range: 0..0,
            });
            out.push((Diagnostic::error(i.code, span, i.message.clone()), true));
        }
        let calls = super::effects::call_rules(db, project, arena);
        for issue in inferred.stmt_issues.iter().chain(calls.iter()) {
            let (start, end) = map.stmt_node(issue.stmt).map_or((0, 0), |(s, e, _)| (s, e));
            let d = Diagnostic::error(
                issue.code,
                Span {
                    source: file,
                    range: start..end,
                },
                issue.message.clone(),
            );
            out.push((d, false));
        }
    }
    out
}

/// The sites of the definitions an issue names as related, with their
/// notes, each site once: the types of two instances of one generic
/// package share their declaration. An issue names a bounded number of
/// definitions. A definition without a span is left out.
fn related_sites(
    db: &dyn Db,
    nodes: &resolve::Nodes,
    related: &[(Def, &'static str)],
) -> Vec<(Span, String)> {
    let mut sites: Vec<(Span, String)> = Vec::new();
    for (d, note) in related {
        if let Some(span) = resolve::def_span_in(db, nodes, d)
            && !sites.iter().any(|(s, _)| *s == span)
        {
            sites.push((span, (*note).to_owned()));
        }
    }
    sites
}

/// From how many expressions around it on the source text of an
/// expression is cut. An expression nested so deeply is printed with the
/// start of its text, so that the lines of a chain of expressions grow with
/// its length, not with the square of it.
const WHOLE_TEXT_DEPTH: usize = 64;
/// How many characters of the text of a more deeply nested expression are
/// printed.
const SHORT_TEXT: usize = 40;

/// One line of a unit's report of expressions, before its text is made.
pub(super) struct Line {
    pub start: usize,
    pub end: usize,
    /// Whether the line belongs before that of an expression of its range.
    pub outer: bool,
    /// Orders lines of one range.
    pub order: usize,
    /// What precedes the source text of the range; None for a line that
    /// shows no range and no source text.
    pub source: Option<&'static str>,
    pub what: String,
}

/// The lines in source order, outer expressions first, each with the
/// source text of its expression: whole, or its start when
/// [`WHOLE_TEXT_DEPTH`] or more of the expressions of `lines` enclose it.
pub(super) fn render(text: &str, mut lines: Vec<Line>) -> Vec<String> {
    lines.sort_by(|a, b| {
        let key = |l: &Line| {
            (
                l.start,
                Reverse(l.end.saturating_add(usize::from(l.outer))),
                l.order,
            )
        };
        (key(a), &a.what).cmp(&(key(b), &b.what))
    });
    let mut around: Vec<usize> = Vec::new();
    lines
        .into_iter()
        .map(|l| {
            let Some(head) = l.source else {
                return l.what;
            };
            while around.last().is_some_and(|&end| end <= l.start) {
                around.pop();
            }
            let raw = text.get(l.start..l.end).unwrap_or("");
            let source = if around.len() < WHOLE_TEXT_DEPTH {
                words(raw)
            } else {
                short(raw)
            };
            // The line of a converted condition shows no expression of its own.
            if !l.outer {
                around.push(l.end);
            }
            format!("{}..{} {head}{source} : {}", l.start, l.end, l.what)
        })
        .collect()
}

/// The start of the source text `raw` on one line, followed by ` ...` when
/// it leaves anything out.
fn short(raw: &str) -> String {
    // Enough of the source for the text unless a comment fills it.
    let window = &raw[..raw.floor_char_boundary(16 * SHORT_TEXT)];
    let text = words(window);
    if window.len() == raw.len() && text.chars().count() <= SHORT_TEXT {
        return text;
    }
    let start: String = text.chars().take(SHORT_TEXT).collect();
    format!("{} ...", start.trim_end())
}

/// Source text on one line, comments dropped.
fn words(raw: &str) -> String {
    let mut out = String::new();
    for line in raw.lines() {
        let line = match line.find("--") {
            Some(i) if !line[..i].contains('"') => &line[..i],
            _ => line,
        };
        for word in line.split_whitespace() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(word);
        }
    }
    out
}
