//! Agreement of static evaluation with the static classification of
//! typing (LRM 9.4): evaluation computes a value only for a constant whose
//! name typing classifies as static, and calls it globally static exactly
//! when typing does.
use super::{DeclVal, arena_values};
use crate::db::{Db, Origin, Project};
use crate::hir::DeclId;
use crate::index::{UnitSource, file_units};
use crate::infer::{Static, arena_static, arenas};

/// Check every evaluated constant of the project's units, the bundled ones
/// included when `bundled`; return how many were checked by class.
pub(crate) fn check(
    db: &dyn Db,
    project: Project,
    bundled: bool,
    problems: &mut Vec<String>,
) -> (usize, usize) {
    let (mut local, mut global) = (0, 0);
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) && !bundled {
            continue;
        }
        for s in file_units(db, file).units() {
            let unit = UnitSource { file, ast: s.ast };
            for arena in arenas(db, unit) {
                let values = arena_values(db, project, arena);
                let classes = arena_static(db, project, arena);
                for (i, v) in values.decls.iter().enumerate() {
                    let DeclVal::Constant(Ok(c)) = v else {
                        continue;
                    };
                    let class = classes.decls.get(i).map(|s| s.value);
                    let fits = match class {
                        Some(Static::Local) => !c.global,
                        Some(Static::Global) => c.global,
                        _ => false,
                    };
                    if fits {
                        if c.global {
                            global += 1;
                        } else {
                            local += 1;
                        }
                    } else {
                        problems.push(format!(
                            "{}: declaration {:?} of {arena:?} evaluated (global {}) but classified {class:?}",
                            file.path(db),
                            DeclId(i as u32),
                            c.global
                        ));
                    }
                }
            }
        }
    }
    (local, global)
}
