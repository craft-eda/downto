//! The check behind the property that unknown is contagious: taking any
//! one operand of a complete context as unknown, or any one choice among
//! interpretations in it as disputed, defers the whole context, with no
//! fact typed and no diagnostic in it. The test that runs it over the
//! corpus and the overload table builds its sessions in `api`.
use super::*;
use crate::db::Origin;
use crate::index::{UnitSource, file_units};
use std::collections::HashSet;

/// The operands of a context that have no operands of their own.
fn leaves(e: &mut Engine, x: ExprId, out: &mut Vec<ExprId>, depth: u32) {
    if depth > MAX_DEPTH {
        return;
    }
    let ops = e.operands(x);
    if ops.is_empty() {
        if !matches!(e.expr(x), Expr::Range { .. } | Expr::Subtype(_)) {
            out.push(x);
        }
        return;
    }
    for o in ops {
        leaves(e, o, out, depth + 1);
    }
}

/// Every expression of a tree.
fn tree(e: &Engine, x: ExprId, out: &mut Vec<ExprId>) {
    let mut stack = vec![x];
    while let Some(x) = stack.pop() {
        out.push(x);
        children(&e.src.expr(x).clone(), &mut stack);
    }
}

/// An expression of a context to take as unknown (false) or, for a choice
/// among interpretations, as disputed (true).
type Probe = (ExprId, bool);

/// The nodes of a context that choose among interpretations.
fn choices(e: &Engine, roots: &[ExprId], out: &mut Vec<ExprId>) {
    let mut nodes = Vec::new();
    for &r in roots {
        tree(e, r, &mut nodes);
    }
    nodes.sort_unstable_by_key(|x| x.0);
    out.extend(nodes.into_iter().filter(|x| e.interps.contains_key(x)));
}

/// Check every context of an arena with each of its leaves taken as
/// unknown, and each of its choices among interpretations taken as
/// disputed, in turn. Returns the number of contexts checked.
fn arena(db: &dyn Db, project: Project, a: Arena, problems: &mut Vec<String>) -> usize {
    let mut base = super::super::run(db, project, a, |_| {});
    let mut contexts: Vec<Vec<ExprId>> = Vec::new();
    for c in std::mem::take(&mut base.contexts) {
        if !contexts.contains(&c) {
            contexts.push(c);
        }
    }
    // Each context with its leaves (false) and its choices (true).
    let mut all: Vec<(Vec<ExprId>, Vec<Probe>)> = Vec::new();
    for c in contexts {
        let mut l = Vec::new();
        for &r in &c {
            leaves(&mut base, r, &mut l, 0);
        }
        let mut ch = Vec::new();
        choices(&base, &c, &mut ch);
        let l: Vec<Probe> = l
            .into_iter()
            .map(|x| (x, false))
            .chain(ch.into_iter().map(|x| (x, true)))
            .collect();
        if !l.is_empty() {
            all.push((c, l));
        }
    }
    let passes = all.iter().map(|(_, l)| l.len()).max().unwrap_or(0);
    for k in 0..passes {
        let pick = |disputed: bool| -> Vec<ExprId> {
            all.iter()
                .filter_map(|(_, l)| l.get(k).filter(|(_, d)| *d == disputed).map(|(x, _)| *x))
                .collect()
        };
        let (poison, dispute) = (pick(false), pick(true));
        let run = super::super::run(db, project, a, |e| {
            e.poison = poison.clone();
            e.dispute = dispute.clone();
        });
        for (roots, l) in &all {
            let Some(&(leaf, disputed)) = l.get(k) else {
                continue;
            };
            let how = if disputed { "disputed" } else { "unknown" };
            let mut nodes = Vec::new();
            for &r in roots {
                tree(&run, r, &mut nodes);
            }
            let nodes: HashSet<ExprId> = nodes.into_iter().collect();
            for &x in &nodes {
                if let Some(f @ (Fact::Typed(_) | Fact::Error)) = run.out.facts.get(x.0 as usize) {
                    problems.push(format!(
                        "{a:?} context {roots:?} with {leaf:?} {how}: {x:?} is {f:?}"
                    ));
                }
            }
            let typed = || std::sync::Arc::new(run.out.clone());
            let rules = super::super::static_rules::check(db, project, a, typed);
            for i in run.out.issues.iter().chain(&rules.issues) {
                if nodes.contains(&i.expr) {
                    problems.push(format!(
                        "{a:?} context {roots:?} with {leaf:?} {how}: {} {}",
                        i.code, i.message
                    ));
                }
            }
        }
    }
    all.len()
}

/// Check every arena of the host units of a project. Returns the number of
/// contexts checked and pushes one line per problem found.
pub(crate) fn check(db: &dyn Db, project: Project, problems: &mut Vec<String>) -> usize {
    let mut checked = 0;
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        for stub in file_units(db, file).units().iter() {
            let unit = UnitSource {
                file,
                ast: stub.ast,
            };
            for a in super::super::report::arenas(db, unit) {
                checked += arena(db, project, a, problems);
            }
        }
    }
    checked
}
