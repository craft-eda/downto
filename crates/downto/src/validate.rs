//! Static obligations discharged by evaluation, and the report of the eval
//! stage.
//!
//! [`crate::eval::arena_values`] evaluates the constants, types, subtypes
//! and physical units of every arena and checks what their values must
//! satisfy: the compatibility of range and index constraints with their
//! type marks (LRM 5.2.1, 5.3.2.2, 14.4.2.4) and the conversion of each
//! initial value to the constant's subtype (LRM 5.3.2.2, 9.3.6). Here the
//! initial values of explicitly declared signals and variables are checked
//! the same way when they and their subtypes are static, since a value
//! that does not belong to its subtype fails whenever the declaration is
//! elaborated (LRM 14.4.2.5 b). Declarations elaborated only in some
//! circumstances, in generate statement bodies, subprograms and protected
//! type bodies, are left to elaboration. The default expression of a
//! generic, port or parameter is not checked: 14.4.2.5 does not apply to
//! interface declarations, and a default is evaluated only where the
//! interface object is left unassociated (LRM 6.5.6.2, 6.5.6.3, 14.3.3.1,
//! 14.6), which elaboration and calls decide.
use crate::base::{Diagnostic, FastMap, Span};
use crate::db::{Db, Origin, Project};
use crate::eval::{
    self, ArenaValues, Const, DeclVal, Ev, Kind, Stop, Sub, Value, Why, arena_values,
    value::ArrayData,
};
use crate::hir::{self, BodyId, DeclData, DeclId, DeclKind, SourceMap};
use crate::index::{UnitId, UnitKind, UnitSource, file_units};
use crate::infer::ExprsReport;
use crate::resolve::{self, Arena, Def};
use crate::ty::{self, Ty, TypeKind};
use std::collections::BTreeMap;
use std::sync::Arc;

mod calls;
mod files;
mod parents;
pub(crate) use calls::{
    BodyCalls, Call, Callee, actuals_of, body_calls, callee, in_generic_subprogram, is_generic,
};
pub use calls::{body_calls_query, package_calls_query};
pub(crate) use files::issue_diagnostic;
pub use files::{
    FileLinks, cycle_notes, file_diagnostics_query, file_links_query, project_cycles, shared_paths,
    unit_cycle_notes_query, unit_diagnostics_query, unit_links_query,
};
pub use parents::{all_calls_query, readers_query};
pub(crate) use parents::{calls_of_processes, leading};

/// Counts of static evaluation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EvalMetrics {
    /// Constants with an initial value, and object aliases.
    pub constants: usize,
    /// Constants evaluated to a locally static value.
    pub local: usize,
    /// Constants evaluated to a globally static value, such as one of
    /// type TIME (LRM 9.4.2 a).
    pub global: usize,
    /// Constants not evaluated in static mode, by reason.
    pub deferred: BTreeMap<&'static str, usize>,
    /// Constants whose evaluation failed with a diagnostic.
    pub failed: usize,
    /// Initial values of other objects checked against their subtypes.
    pub checked: usize,
    pub diagnostics: usize,
}

impl EvalMetrics {
    pub fn add(&mut self, other: &Self) {
        self.constants += other.constants;
        self.local += other.local;
        self.global += other.global;
        self.failed += other.failed;
        self.checked += other.checked;
        self.diagnostics += other.diagnostics;
        for (k, v) in &other.deferred {
            *self.deferred.entry(k).or_default() += v;
        }
    }

    pub fn deferred_total(&self) -> usize {
        self.deferred.values().sum()
    }
}

/// The evaluated declarations of one design unit and its bodies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalUnit {
    pub id: UnitId,
    pub path: Arc<str>,
    pub lines: Vec<String>,
    /// The effects of evaluating declarations of the unit, by the path of
    /// the declaration, in the order the declarations are evaluated; each
    /// list is shared with the evaluated values, not copied.
    pub effects: Vec<(String, Arc<[eval::Effect]>)>,
    pub metrics: EvalMetrics,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EvalReport {
    /// The expressions of the type stage, with their metrics but without
    /// the per-expression lines, which [`crate::api::Session::exprs`]
    /// gives; its diagnostics include those of evaluation.
    pub exprs: ExprsReport,
    /// Sorted like the units of the type stage.
    pub units: Vec<EvalUnit>,
    pub metrics: EvalMetrics,
    pub bundled_metrics: EvalMetrics,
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

fn source_map(db: &dyn Db, arena: Arena) -> Arc<SourceMap> {
    match arena {
        Arena::Unit(u) => hir::decl_exprs_with_source_map(db, u).1,
        Arena::Body(b) => hir::body_with_source_map(db, b).1,
    }
}

/// The obligations of one arena that no value depends on: the initial
/// values of explicitly declared signals and variables.
fn obligations(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    values: &Arc<ArenaValues>,
    metrics: &mut EvalMetrics,
) -> Vec<eval::Issue> {
    let mut ev = Ev::reading(db, project, arena, values.clone());
    for (i, v) in values.decls.iter().enumerate() {
        let DeclVal::Object(Ok(sub)) = v else {
            continue;
        };
        let d = DeclId(i as u32);
        let object = matches!(
            ev.tree_decl(d).kind,
            DeclKind::Signal(_) | DeclKind::Variable { .. }
        );
        let Some(DeclData::Object {
            init: Some(init), ..
        }) = ev.decl_data(d)
        else {
            continue;
        };
        if !object {
            continue;
        }
        ev.global = false;
        if let Ok(value) = ev.expr_in(init, Some(sub)) {
            metrics.checked += 1;
            let _ = ev.convert_to(init, value, sub);
        }
    }
    std::mem::take(&mut ev.issues)
}

/// What a diagnostic says of the place in a called body that it refers to.
fn related_note(severity: eval::Severity, code: &str) -> &'static str {
    use crate::base::strict::{ENTITY_READER, INDEX_IN_PREFIX};
    if [
        eval::ops::code::PARENT_READS,
        ENTITY_READER,
        INDEX_IN_PREFIX,
    ]
    .contains(&code)
    {
        "the signal is read here"
    } else if severity == eval::Severity::Warning || crate::base::strict::row(code).is_some() {
        // A deviation of the strict table lets evaluation continue too.
        "reported here"
    } else {
        "evaluation stopped here"
    }
}

/// Evaluate every declaration of the host's units, and with `bundled` of
/// the bundled units too.
pub fn report(db: &dyn Db, project: Project, bundled: bool) -> EvalReport {
    let mut out = EvalReport {
        exprs: crate::infer::report_with(db, project, bundled, &[], false),
        ..EvalReport::default()
    };
    for unit in ty::units_in_order(db, project) {
        let _ = arena_values(db, project, Arena::Unit(unit));
        if resolve::unit_id(db, unit).is_some_and(|u| u.kind == UnitKind::PackageInstance) {
            let _ = eval::instance_issues(db, project, Arena::Unit(unit));
        }
    }
    let mut keyed = Vec::new();
    for &file in project.files(db).iter() {
        let path = file.path(db);
        let is_bundled = matches!(file.origin(db), Origin::Bundled(_));
        if is_bundled && !bundled {
            continue;
        }
        let file_id = file.id(db);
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
            let mut metrics = EvalMetrics::default();
            let mut lines = Vec::new();
            let mut effects = Vec::new();
            let printer = Printer { db, project };
            for arena in arenas(db, unit) {
                let values = arena_values(db, project, arena);
                let mut issues = values.issues.clone();
                issues.extend(eval::instance_issues(db, project, arena));
                issues.extend(eval::statement_issues(db, project, arena).iter().cloned());
                issues.extend(eval::alias_issues(db, project, arena).iter().cloned());
                issues.extend(obligations(db, project, arena, &values, &mut metrics));
                issues.extend(parents::issues(db, project, arena));
                let map = source_map(db, arena);
                for issue in issues {
                    let range = map.expr_node(issue.expr).map_or(0..0, |(s, e, _)| s..e);
                    let mut d = Diagnostic::error(
                        issue.code,
                        Span {
                            source: file_id,
                            range,
                        },
                        issue.message,
                    );
                    d.severity = issue.severity;
                    if let Some((at, loc)) = issue.related {
                        // Where in the called body evaluation stopped, or a
                        // warning that let it continue was raised.
                        let m = source_map(db, at);
                        let node = match loc {
                            eval::Loc::Expr(x) => m.expr_node(x),
                            eval::Loc::Stmt(s) => m.stmt_node(s),
                            eval::Loc::Region(_) | eval::Loc::Decl(_) => None,
                        };
                        if let Some((s, e, _)) = node {
                            let source = match at {
                                Arena::Unit(u) => u.file,
                                Arena::Body(b) => b.unit().file,
                            };
                            d.related.push((
                                Span {
                                    source: source.id(db),
                                    range: s..e,
                                },
                                related_note(issue.severity, issue.code).to_owned(),
                            ));
                        }
                    }
                    metrics.diagnostics += 1;
                    if is_bundled {
                        out.exprs.types.bundled.push((path.clone(), d));
                    } else {
                        out.exprs.types.diagnostics.push((path.clone(), d));
                    }
                }
                let (file, ast, key) = crate::infer::split(arena);
                let effects_of: BTreeMap<DeclId, &Arc<[eval::Effect]>> =
                    values.effects.iter().map(|(d, l)| (*d, l)).collect();
                let shape_of: FastMap<DeclId, &Sub> =
                    values.shapes.iter().map(|(d, s)| (*d, s)).collect();
                let table = resolve::table_query(db, file, ast, key);
                for (i, v) in values.decls.iter().enumerate() {
                    let Some(k) = table.key(DeclId(i as u32)) else {
                        continue;
                    };
                    let line = match v {
                        DeclVal::Constant(c) => {
                            count(&mut metrics, c);
                            let p = printer.path(k);
                            match c {
                                Ok(c) => {
                                    format!("constant {p} = {}", printer.value(&c.value, &c.sub))
                                }
                                Err(Stop::NotStatic(w)) => {
                                    format!("constant {p} : deferred ({})", w.word())
                                }
                                Err(Stop::Failed) => format!("constant {p} : error"),
                            }
                        }
                        DeclVal::Deferred(Why::DeferredConstant) => {
                            metrics.constants += 1;
                            *metrics
                                .deferred
                                .entry(Why::DeferredConstant.word())
                                .or_default() += 1;
                            format!(
                                "constant {} : deferred (deferred-constant)",
                                printer.path(k)
                            )
                        }
                        DeclVal::Subtype(s) => {
                            let p = printer.path(k);
                            let kind = match &ty::decl_type(db, project, k) {
                                ty::DeclTy::Type(_) => "type",
                                _ => "subtype",
                            };
                            match s {
                                Ok(s) => match printer.sub(s) {
                                    Some(text) => format!("{kind} {p} = {text}"),
                                    None => continue,
                                },
                                Err(Stop::NotStatic(w)) => {
                                    // The index ranges, when only the
                                    // element subtype is unknown.
                                    let d = DeclId(i as u32);
                                    let shape = shape_of.get(&d).and_then(|s| printer.sub(s));
                                    match shape {
                                        Some(text) => format!("{kind} {p} = {text}"),
                                        None => format!("{kind} {p} : deferred ({})", w.word()),
                                    }
                                }
                                Err(Stop::Failed) => format!("{kind} {p} : error"),
                            }
                        }
                        DeclVal::Unit(Ok(u)) => {
                            let p = printer.path(k);
                            match ty::decl_type(db, project, k) {
                                ty::DeclTy::Unit(t) => {
                                    format!(
                                        "unit {p} = {}",
                                        printer.scalar(&Value::Int(*u), &t, Kind::Phys)
                                    )
                                }
                                _ => continue,
                            }
                        }
                        _ => continue,
                    };
                    if !is_bundled {
                        lines.push(line);
                        // What evaluating the declaration wrote, recorded and
                        // never performed.
                        let d = DeclId(i as u32);
                        if let Some(list) = effects_of.get(&d) {
                            for fx in list.iter() {
                                lines.push(format!("  effect: {}", effect_text(fx)));
                            }
                            effects.push((printer.path(k), Arc::clone(list)));
                        }
                    }
                }
            }
            if is_bundled {
                out.bundled_metrics.add(&metrics);
            } else {
                out.metrics.add(&metrics);
            }
            keyed.push((
                key,
                EvalUnit {
                    id,
                    path: path.clone(),
                    lines,
                    effects,
                    metrics,
                },
            ));
        }
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    out.units = keyed.into_iter().map(|(_, u)| u).collect();
    for list in [
        &mut out.exprs.types.diagnostics,
        &mut out.exprs.types.bundled,
    ] {
        sort_by_path(list);
    }
    out
}

/// Put the diagnostics of several files in the order of a report.
pub(crate) fn sort_by_path(list: &mut Vec<(Arc<str>, Diagnostic)>) {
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

/// The constants the direct evaluator evaluated, compared with the same
/// initial values lowered with each operand an operation of its own and
/// run by the interpreter.
/// The line [`report`] prints for the declaration `key` when static
/// evaluation gives it a value: `constant lib.unit.name = value`, the range
/// of a type or subtype, or the position number of a physical unit. None
/// for a declaration in an instance and for any other outcome. For the
/// language server's hover.
pub fn decl_value_line(db: &dyn Db, project: Project, key: &resolve::DeclKey) -> Option<String> {
    let arena = key.arena;
    let (file, ast, k) = crate::infer::split(arena);
    let table = resolve::table_query(db, file, ast, k);
    let d = table.find(key)?;
    if table.key(d) != Some(key) {
        return None;
    }
    let values = arena_values(db, project, arena);
    let printer = Printer { db, project };
    let p = printer.path(key);
    match values.decls.get(d.0 as usize)? {
        DeclVal::Constant(Ok(c)) => Some(format!(
            "constant {p} = {}",
            printer.value(&c.value, &c.sub)
        )),
        DeclVal::Subtype(Ok(s)) => {
            let kind = match &ty::decl_type(db, project, key) {
                ty::DeclTy::Type(_) => "type",
                _ => "subtype",
            };
            printer.sub(s).map(|text| format!("{kind} {p} = {text}"))
        }
        DeclVal::Unit(Ok(u)) => match ty::decl_type(db, project, key) {
            ty::DeclTy::Unit(t) => Some(format!(
                "unit {p} = {}",
                printer.scalar(&Value::Int(*u), &t, Kind::Phys)
            )),
            _ => None,
        },
        _ => None,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lowered {
    pub compared: usize,
    /// Path and both results, for each constant where they differ.
    pub mismatches: Vec<String>,
}

/// Evaluate the initial value of every constant the direct evaluator
/// evaluated once more through [`crate::ir::thunk`] and the interpreter.
pub fn lowered(db: &dyn Db, project: Project, bundled: bool) -> Lowered {
    let mut out = Lowered::default();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) && !bundled {
            continue;
        }
        for s in file_units(db, file).units() {
            let unit = UnitSource { file, ast: s.ast };
            for arena in arenas(db, unit) {
                let values = arena_values(db, project, arena);
                let mut ev = Ev::reading(db, project, arena, values.clone());
                let (f, ast, key) = crate::infer::split(arena);
                let table = resolve::table_query(db, f, ast, key);
                for (i, v) in values.decls.iter().enumerate() {
                    let DeclVal::Constant(Ok(c)) = v else {
                        continue;
                    };
                    let d = DeclId(i as u32);
                    let Some(DeclData::Object {
                        subtype,
                        init: Some(init),
                    }) = ev.decl_data(d)
                    else {
                        continue;
                    };
                    let Ok(sub) = ev.indication(subtype) else {
                        continue;
                    };
                    let ir = Arc::new(crate::ir::thunk(db, project, arena, init, true));
                    let got = ev.run_thunk(ir, Some(sub));
                    out.compared += 1;
                    if got.as_ref().ok() != Some(&c.value) {
                        let path = table
                            .key(d)
                            .map_or_else(|| format!("{d:?}"), |k| Printer { db, project }.path(k));
                        out.mismatches
                            .push(format!("{path}: direct {:?}, lowered {got:?}", c.value));
                    }
                }
            }
        }
    }
    out
}

fn count(m: &mut EvalMetrics, c: &Result<Const, Stop>) {
    m.constants += 1;
    match c {
        Ok(c) if c.global => m.global += 1,
        Ok(_) => m.local += 1,
        Err(Stop::NotStatic(w)) => *m.deferred.entry(w.word()).or_default() += 1,
        Err(Stop::Failed) => m.failed += 1,
    }
}

/// Prints values with the names of their types.
pub(crate) struct Printer<'a> {
    pub(crate) db: &'a dyn Db,
    pub(crate) project: Project,
}

impl Printer<'_> {
    fn path(&self, k: &resolve::DeclKey) -> String {
        let text = resolve::describe(self.db, &Def::Decl(k.clone()), &k.name);
        text.rsplit_once('@')
            .map_or(text.clone(), |(p, _)| p.to_owned())
    }

    pub(crate) fn literals(&self, ty: &Ty) -> Arc<[crate::base::Name]> {
        match ty::type_def(self.db, self.project, ty).map(|d| d.kind) {
            Some(TypeKind::Enumeration { literals }) => literals,
            _ => Arc::default(),
        }
    }

    pub(crate) fn primary(&self, ty: &Ty) -> String {
        match ty::type_def(self.db, self.project, ty).map(|d| d.kind) {
            Some(TypeKind::Physical { units }) => {
                units.first().map(ToString::to_string).unwrap_or_default()
            }
            _ => String::new(),
        }
    }

    pub(crate) fn scalar(&self, v: &Value, ty: &Ty, kind: Kind) -> String {
        match (kind, v) {
            (Kind::Enum(_), Value::Int(i)) => self
                .literals(ty)
                .get(*i as usize)
                .map_or_else(|| i.to_string(), ToString::to_string),
            (Kind::Phys, Value::Int(i)) => format!("{i} {}", self.primary(ty)),
            (_, Value::Int(i)) => i.to_string(),
            (_, Value::Real(r)) => format!("{:?}", r.get()),
            _ => "?".into(),
        }
    }

    /// A value: a scalar as a literal, an array of a character type as a
    /// string, other arrays as a parenthesized list, followed by the index
    /// ranges.
    pub(crate) fn value(&self, v: &Value, sub: &Sub) -> String {
        match (sub, v) {
            (Sub::Scalar(s), _) => self.scalar(v, &s.ty, s.kind),
            (Sub::Array(a), Value::Array(x)) => {
                let el = a.element.ty();
                let lits = self.literals(el);
                // The character of each literal that is a character literal.
                let glyphs: Vec<Option<&str>> = lits
                    .iter()
                    .map(|l| l.as_str().strip_prefix('\'')?.strip_suffix('\''))
                    .collect();
                let glyph = |i: Value| {
                    i.int()
                        .and_then(|i| usize::try_from(i).ok())
                        .and_then(|i| glyphs.get(i).copied().flatten())
                };
                // A string when every element is a character literal.
                let chars = !lits.is_empty()
                    && match &x.data {
                        ArrayData::Bytes(b) => b
                            .iter()
                            .all(|&i| glyphs.get(usize::from(i)).is_some_and(Option::is_some)),
                        d => d.iter().all(|i| glyph(i).is_some()),
                    };
                let mut text = if chars {
                    let mut s = String::with_capacity(x.len() + 2);
                    s.push('"');
                    match &x.data {
                        ArrayData::Bytes(b) => {
                            for &i in b {
                                s.push_str(glyphs[usize::from(i)].unwrap_or_default());
                            }
                        }
                        d => {
                            for item in d.iter() {
                                s.push_str(glyph(item).unwrap_or_default());
                            }
                        }
                    }
                    s.push('"');
                    s
                } else {
                    let items: Vec<String> =
                        x.data.iter().map(|i| self.value(&i, &a.element)).collect();
                    format!("({})", items.join(", "))
                };
                for (d, b) in x.dims.iter().enumerate() {
                    let idx = a.index.get(d);
                    let show = |p: i64| match idx {
                        Some(s) => self.scalar(&Value::Int(p), &s.ty, s.kind),
                        None => p.to_string(),
                    };
                    text.push_str(&format!(
                        " ({} {} {})",
                        show(b.left),
                        b.dir.word(),
                        show(b.right)
                    ));
                }
                text
            }
            // A record as a named aggregate.
            (Sub::Record(r), Value::Record(x)) => {
                let items: Vec<String> = r
                    .fields
                    .iter()
                    .zip(x.iter())
                    .map(|((n, s), v)| format!("{n} => {}", self.value(v, s)))
                    .collect();
                format!("({})", items.join(", "))
            }
            _ => "?".into(),
        }
    }

    /// A subtype: the range of a scalar subtype, the index ranges of an
    /// array subtype; None for other subtypes.
    fn sub(&self, s: &Sub) -> Option<String> {
        match s {
            Sub::Scalar(s) => {
                let show = |n: eval::Num| self.scalar(&n.value(), &s.ty, s.kind);
                Some(format!(
                    "range {} {} {}",
                    show(s.range.left),
                    s.range.dir.word(),
                    show(s.range.right)
                ))
            }
            Sub::Array(a) => {
                let dims: Vec<String> = match &a.bounds {
                    Some(b) => b
                        .iter()
                        .zip(&a.index)
                        .map(|(b, i)| {
                            let show = |p: i64| self.scalar(&Value::Int(p), &i.ty, i.kind);
                            format!("{} {} {}", show(b.left), b.dir.word(), show(b.right))
                        })
                        .collect(),
                    None => a.index.iter().map(|_| "<>".to_owned()).collect(),
                };
                Some(format!("array ({})", dims.join(", ")))
            }
            Sub::Record(_) | Sub::Other(_) => None,
        }
    }
}

/// An effect as the `eval` dump shows it: a quote in text is doubled, as in
/// a string literal.
fn effect_text(e: &eval::Effect) -> String {
    let q = |s: &str| s.replace('"', "\"\"");
    match e {
        eval::Effect::Open { file, append } => format!(
            "open \"{}\" for {}",
            q(file),
            if *append { "appending" } else { "writing" }
        ),
        eval::Effect::Line { file, text } => format!("line \"{}\" to \"{}\"", q(text), q(file)),
    }
}
