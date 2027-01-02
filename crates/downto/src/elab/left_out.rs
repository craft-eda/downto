//! The signals that a process waits for although the rule of LRM 1076-2008
//! 10.2 for an implicit sensitivity set leaves them out, as they are in an
//! index expression in the prefix of a selected name or a slice name: `i` in
//! `mem(i).data` (decision 0073, DT0921).
//!
//! The rule gives the sets of `all` (11.3), of the concurrent statements that
//! are equivalent to a process (11.4 to 11.6), of an actual that is an
//! expression (6.5.6.3) and of a wait statement with a condition and no
//! sensitivity clause. Each signal that one of them leaves out is an issue.
use super::process::{self, Also, Lsp, Rule, Sens};
use super::reads;
use crate::base::{Diagnostic, FastMap, FastSet, strict};
use crate::db::{Db, Origin, Project, SourceFile};
use crate::eval::{Issue, Loc, Severity};
use crate::hir::{self, Actual, BodyId, Expr, ExprId, StmtKind};
use crate::index::{FileAstId, UnitSource, file_units};
use crate::resolve::{self, Arena};
use crate::validate::{self, Call, EvalReport, body_calls};
use std::sync::Arc;

/// [`validate::report`] with the signals that the sets leave out, which are
/// looked for in strict mode only.
pub fn eval_report(db: &dyn Db, project: Project, bundled: bool) -> EvalReport {
    let mut out = validate::report(db, project, bundled);
    if !project.strict(db) {
        return out;
    }
    let types = &mut out.exprs.types;
    for &file in project.files(db).iter() {
        let list = match file.origin(db) {
            Origin::Bundled(_) if !bundled => continue,
            Origin::Bundled(_) => &mut types.bundled,
            _ => &mut types.diagnostics,
        };
        let path = file.path(db);
        let own = of_file(db, project, file).into_iter();
        list.extend(own.map(|d| (path.clone(), d)));
    }
    validate::sort_by_path(&mut types.diagnostics);
    validate::sort_by_path(&mut types.bundled);
    out
}

/// [`validate::file_diagnostics_query`] with the same, equal to what
/// [`eval_report`] gives for the file.
#[salsa::tracked(returns(clone))]
pub fn file_report_query(db: &dyn Db, project: Project, file: SourceFile) -> Arc<Vec<Diagnostic>> {
    let out = validate::file_diagnostics_query(db, project, file);
    if !project.strict(db) || matches!(file.origin(db), Origin::Bundled(_)) {
        return out;
    }
    let path = file.path(db);
    let own = of_file(db, project, file).into_iter();
    let mut own: Vec<(Arc<str>, Diagnostic)> = own.map(|d| (path.clone(), d)).collect();
    if own.is_empty() {
        return out;
    }
    strict::apply(&mut own, true);
    own.extend(out.iter().map(|d| (path.clone(), d.clone())));
    validate::sort_by_path(&mut own);
    Arc::new(own.into_iter().map(|(_, d)| d).collect())
}

fn of_file(db: &dyn Db, project: Project, file: SourceFile) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for s in file_units(db, file).units() {
        if resolve::unit_id(db, UnitSource { file, ast: s.ast }).is_some() {
            out.extend(unit_query(db, project, file, s.ast).iter().cloned());
        }
    }
    out
}

/// The diagnostics of the unit `ast` of `file`.
#[salsa::tracked(returns(clone))]
pub fn unit_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<Vec<Diagnostic>> {
    let mut out = Vec::new();
    for arena in validate::arenas(db, UnitSource { file, ast }) {
        let own = issues(db, project, arena).into_iter();
        out.extend(own.map(|i| validate::issue_diagnostic(db, arena, i)));
    }
    Arc::new(out)
}

/// The issues of the statements of `arena`.
fn issues(db: &dyn Db, project: Project, arena: Arena) -> Vec<Issue> {
    let Arena::Body(id) = arena else {
        return Vec::new();
    };
    let body = hir::body(db, id);
    let mut out = Vec::new();
    let mut made = None;
    let new = || Rule::new(db, project, arena, None);
    let add = |also: &Also, out: &mut Vec<Issue>| {
        out.extend(also.names.iter().map(|l| issue(db, l, l.expr, None)));
    };
    if let BodyId::Concurrent(_) = id {
        for s in &body.stmts {
            match &s.kind {
                StmtKind::Instance { port_map, .. } | StmtKind::Block { port_map, .. } => {
                    for a in port_map.iter().flatten() {
                        if let Actual::Expr(e) | Actual::Inertial(e) = a.actual {
                            add(&made.get_or_insert_with(new).condition(e).2, &mut out);
                        }
                    }
                }
                StmtKind::Process { .. } => {}
                _ => {
                    let shape = made.get_or_insert_with(new).equivalent(s);
                    if let Some(Sens::Implicit { also, .. }) = shape.map(|s| s.sensitivity) {
                        add(&also, &mut out);
                    }
                }
            }
        }
        return out;
    }
    for s in &body.stmts {
        if let StmtKind::Wait {
            on, until: Some(e), ..
        } = &s.kind
            && on.is_empty()
        {
            add(&made.get_or_insert_with(new).condition(*e).2, &mut out);
        }
    }
    if matches!(body.sensitivity, Some(hir::Sensitivity::All))
        && leaves_out(db, project, id)
        && let (file, ast, Some(key)) = crate::infer::split(arena)
        && let Sens::All { also, .. } =
            &process::process_shape_query(db, project, file, ast, key).sensitivity
        && !also.names.is_empty()
    {
        let mut calls = None;
        for l in &also.names {
            if l.arena == arena {
                out.push(issue(db, l, l.expr, None));
                continue;
            }
            let calls = calls.get_or_insert_with(|| Calls::new(db, project, id));
            if let Some(at) = calls.to(l.arena) {
                out.push(issue(db, l, at, Some((l.arena, Loc::Expr(l.expr)))));
            }
        }
    }
    out
}

/// Whether the process `id` with `all` or a subprogram that it is a parent of
/// can have a read that the rule leaves out. The set of a process follows all
/// of its calls, and is asked for only then.
fn leaves_out(db: &dyn Db, project: Project, id: BodyId) -> bool {
    let calls = &body_calls(db, project, id).calls;
    let of = || left_out_query(db, project);
    has_left_out(db, project, id) || calls.iter().any(|c| of().contains(&c.body))
}

/// The subprogram bodies that the processes with `all` are a parent of for
/// which [`has_left_out`] holds, or which lead to one.
#[salsa::tracked(returns(ref))]
pub fn left_out_query(db: &dyn Db, project: Project) -> FastSet<BodyId> {
    db.note_execution("left out of sensitivity");
    let calls = validate::calls_of_processes(db, project);
    let calls: Vec<&Call> = calls.iter().flat_map(|c| c.iter()).collect();
    validate::leading(db, project, &calls, |b| has_left_out(db, project, b))
}

/// Whether the body `id` itself can have a read that the rule leaves out. A
/// call of a formal subprogram can lead to one.
fn has_left_out(db: &dyn Db, project: Project, id: BodyId) -> bool {
    let (file, ast, Some(key)) = crate::infer::split(Arena::Body(id)) else {
        return false;
    };
    let own = reads::reads_query(db, project, file, ast, key, None);
    own.by_instance
        || own.names.iter().any(|(read, _)| read.also)
        || own
            .calls
            .iter()
            .any(|c| matches!(c, reads::Called::Formal(..)))
}

fn issue(db: &dyn Db, l: &Lsp, at: ExprId, related: Option<(Arena, Loc)>) -> Issue {
    let name = signal_name(db, l);
    Issue {
        code: strict::INDEX_IN_PREFIX,
        severity: Severity::Error,
        expr: at,
        message: format!(
            "the implicit sensitivity set does not have the signal {name}, which is in an index \
             expression in the prefix of a selected name or a slice name (LRM 10.2)"
        ),
        related,
    }
}

/// The name of the signal that `l` is a part of.
fn signal_name(db: &dyn Db, l: &Lsp) -> String {
    let Arena::Body(b) = l.arena else {
        return String::new();
    };
    let body = hir::body(db, b);
    let mut e = l.expr;
    loop {
        e = match body.expr(e) {
            Expr::Name(n) => return n.to_string(),
            Expr::Selected {
                suffix: Some(n), ..
            } => return n.to_string(),
            Expr::Apply { prefix, .. } | Expr::Attribute { prefix, .. } => *prefix,
            Expr::Paren(x) => *x,
            Expr::External { path, .. } => {
                let last = path.segments.last().and_then(|s| s.name.as_ref());
                return last.map(ToString::to_string).unwrap_or_default();
            }
            _ => return String::new(),
        };
    }
}

/// By body, the first call of a process that leads to it.
struct Calls {
    first: Option<ExprId>,
    to: FastMap<BodyId, ExprId>,
}

impl Calls {
    fn new(db: &dyn Db, project: Project, id: BodyId) -> Self {
        let own = body_calls(db, project, id);
        let mut to = FastMap::default();
        for c in &own.calls {
            let mut todo = vec![c.body];
            while let Some(b) = todo.pop() {
                if to.contains_key(&b) {
                    continue;
                }
                to.insert(b, c.at);
                let calls = &body_calls(db, project, b).calls;
                db.note_steps("sensitivity of calls", 1 + calls.len());
                todo.extend(calls.iter().map(|c| c.body));
            }
        }
        let first = own.calls.first().map(|c| c.at);
        Self {
            first: first.or(own.formals.first().map(|f| f.2)),
            to,
        }
    }

    /// The call that leads to `arena`, or the first one where that is not
    /// known, as with the actual of a formal subprogram.
    fn to(&self, arena: Arena) -> Option<ExprId> {
        match arena {
            Arena::Body(b) => self.to.get(&b).copied().or(self.first),
            Arena::Unit(_) => self.first,
        }
    }
}
