//! Agreement of static evaluation with the static classification of
//! typing (LRM 9.4): evaluation computes a value only for a constant whose
//! name typing classifies as static, and calls it globally static exactly
//! when typing does. The constants of each package instance, seen through
//! it, are checked too (LRM 9.4.2 c, 9.4.3 c).
use super::instance::{instance_info, instance_values, is_package_instance};
use super::{DeclVal, arena_values};
use crate::db::{Db, Origin, Project};
use crate::hir::{DeclId, DeclKind};
use crate::index::{UnitSource, file_units};
use crate::infer::{Static, arena_static, arenas, stat_decl_query};
use crate::resolve::{Container, DeclKey, table_query};

/// Check every evaluated constant of the project's units, the bundled ones
/// included when `bundled`; return how many were checked by class.
pub(crate) fn check(
    db: &dyn Db,
    project: Project,
    bundled: bool,
    problems: &mut Vec<String>,
) -> (usize, usize) {
    let mut count = (0, 0);
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) && !bundled {
            continue;
        }
        for s in file_units(db, file).units() {
            let unit = UnitSource { file, ast: s.ast };
            let mut sites = Vec::new();
            if is_package_instance(db, unit) {
                sites.push(Container::Unit(unit));
            }
            for arena in arenas(db, unit) {
                let values = arena_values(db, project, arena);
                let classes = arena_static(db, project, arena);
                let (f, a, b) = crate::infer::split(arena);
                let table = table_query(db, f, a, b);
                for (i, v) in values.decls.iter().enumerate() {
                    let d = DeclId(i as u32);
                    if let Some(k) = table.key(d)
                        && matches!(
                            crate::resolve::decl_kind_query(db, file, k.clone()),
                            Some(DeclKind::PackageInstance)
                        )
                    {
                        sites.push(Container::Decl(k.clone()));
                    }
                    let class = classes.decls.get(i).map(|s| s.value);
                    let what = || format!("{}: declaration {d:?} of {arena:?}", file.path(db));
                    tally(v, class, what, &mut count, problems);
                }
            }
            for site in sites {
                check_instance(db, project, &site, &mut count, problems);
            }
        }
    }
    count
}

/// Check the constants of the instance `site`, each seen through it.
fn check_instance(
    db: &dyn Db,
    project: Project,
    site: &Container,
    count: &mut (usize, usize),
    problems: &mut Vec<String>,
) {
    let info = instance_info(db, project, site.clone());
    let Some(shape) = &info.shape else {
        return;
    };
    for arena in std::iter::once(shape.spec).chain(shape.body) {
        let values = instance_values(db, project, site.clone(), arena);
        let (f, a, b) = crate::infer::split(arena);
        let table = table_query(db, f, a, b);
        for (i, v) in values.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            let Some(k) = table.key(d).filter(|k| shape.inside(k)) else {
                continue;
            };
            let seen = DeclKey {
                instance: Some(shape.inst.clone()),
                ..k.clone()
            };
            let class = Some(stat_decl_query(db, project, seen).value);
            let what = || {
                format!(
                    "{}: {d:?} {} of {arena:?} through the instance {site:?}",
                    f.path(db),
                    k.name
                )
            };
            tally(v, class, what, count, problems);
        }
    }
}

fn tally(
    v: &DeclVal,
    class: Option<Static>,
    what: impl Fn() -> String,
    count: &mut (usize, usize),
    problems: &mut Vec<String>,
) {
    let DeclVal::Constant(Ok(c)) = v else {
        return;
    };
    let fits = match class {
        Some(Static::Local) => !c.global,
        Some(Static::Global) => c.global,
        _ => false,
    };
    if !fits {
        problems.push(format!(
            "{} evaluated (global {}) but classified {class:?}",
            what(),
            c.global
        ));
    } else if c.global {
        count.1 += 1;
    } else {
        count.0 += 1;
    }
}
