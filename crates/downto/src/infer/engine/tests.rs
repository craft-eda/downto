//! Unknown is contagious: in every complete context of the corpus and of
//! the overload table, taking any one operand as unknown defers the whole
//! context, with no fact typed and no diagnostic in it.
use super::*;
use crate::api::Session;
use crate::db::Origin;
use crate::index::{UnitSource, file_units};
use std::collections::HashSet;
use std::path::Path;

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

/// Check every context of an arena with each of its leaves taken as
/// unknown in turn. Returns the number of contexts checked with a leaf.
fn arena(db: &dyn Db, project: Project, a: Arena, problems: &mut Vec<String>) -> usize {
    let mut base = super::super::run(db, project, a, |_| {});
    let mut contexts: Vec<Vec<ExprId>> = Vec::new();
    for c in std::mem::take(&mut base.contexts) {
        if !contexts.contains(&c) {
            contexts.push(c);
        }
    }
    let mut all: Vec<(Vec<ExprId>, Vec<ExprId>)> = Vec::new();
    for c in contexts {
        let mut l = Vec::new();
        for &r in &c {
            leaves(&mut base, r, &mut l, 0);
        }
        if !l.is_empty() {
            all.push((c, l));
        }
    }
    let passes = all.iter().map(|(_, l)| l.len()).max().unwrap_or(0);
    for k in 0..passes {
        let poison: Vec<ExprId> = all.iter().filter_map(|(_, l)| l.get(k).copied()).collect();
        let run = super::super::run(db, project, a, |e| e.poison = poison.clone());
        for (roots, l) in &all {
            let Some(&leaf) = l.get(k) else { continue };
            let mut nodes = Vec::new();
            for &r in roots {
                tree(&run, r, &mut nodes);
            }
            let nodes: HashSet<ExprId> = nodes.into_iter().collect();
            for &x in &nodes {
                if let Some(f @ (Fact::Typed(_) | Fact::Error)) = run.out.facts.get(x.0 as usize) {
                    problems.push(format!(
                        "{a:?} context {roots:?} with {leaf:?} unknown: {x:?} is {f:?}"
                    ));
                }
            }
            for i in &run.out.issues {
                if nodes.contains(&i.expr) {
                    problems.push(format!(
                        "{a:?} context {roots:?} with {leaf:?} unknown: {} {}",
                        i.code, i.message
                    ));
                }
            }
        }
    }
    all.len()
}

/// Check every arena of the host units of a session.
fn session(s: &Session, problems: &mut Vec<String>) -> usize {
    let (db, project) = s.internals();
    let mut checked = 0;
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        for stub in &file_units(db, file).units {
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

#[test]
fn an_unknown_operand_defers_its_whole_context() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut problems = Vec::new();
    let mut contexts = 0;
    let dir = root.join("corpus");
    let designs = downto_testdata::corpus::load(&dir.join("manifest.txt"), &dir)
        .unwrap_or_else(|e| panic!("{e}"));
    for d in &designs {
        let mut s = Session::default();
        for (i, f) in d.files.iter().enumerate() {
            s.set_file(
                crate::SourceId(i as u32),
                &f.path,
                &f.library,
                f.text.as_str(),
            );
        }
        contexts += session(&s, &mut problems);
    }
    let mut cases = 0;
    let mut files: Vec<_> = std::fs::read_dir(root.join("overloads"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for case in text.split("\n-- CASE: ").skip(1) {
            cases += 1;
            let mut s = Session::default();
            s.set_file(crate::SourceId(0), "t.vhd", "work", format!("-- {case}"));
            contexts += session(&s, &mut problems);
        }
    }
    println!(
        "{} designs and {cases} table cases: {contexts} contexts checked",
        designs.len()
    );
    assert!(contexts > 10_000, "{contexts}");
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems[..problems.len().min(40)].join("\n")
    );
}
