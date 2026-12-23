//! The words that describe what a name denotes: the lines the `types` and
//! `eval` actions print for its declaration.
use super::marks::Target;
use crate::db::{Db, Project};
use crate::resolve::{self, Def};

/// The lines that describe a target: for a declaration, the line `downto
/// types` prints for it, or its kind and name where that prints none, then
/// the line `downto eval` prints for its value, where it has one; for a
/// design unit or library, its kind and name; for a predefined operation,
/// its profile as `downto types` prints it under its type.
pub fn hover(db: &dyn Db, project: Project, target: &Target) -> Vec<String> {
    match target {
        Target::Def(Def::Decl(k)) => {
            let mut lines = vec![
                crate::ty::decl_line(db, project, k)
                    .unwrap_or_else(|| named(db, &Def::Decl(k.clone()), &k.name)),
            ];
            lines.extend(crate::validate::decl_value_line(db, project, k));
            lines
        }
        Target::Def(Def::Implicit(k)) => {
            vec![named(db, &Def::Implicit(k.clone()), &k.name)]
        }
        Target::Def(d) => {
            let name = match d {
                Def::Library(l) => l.clone(),
                _ => crate::base::Name::new(""),
            };
            vec![named(db, d, &name)]
        }
        Target::Implicit(ty, n) => crate::ty::implicit_line(db, project, ty, *n)
            .into_iter()
            .collect(),
    }
}

/// `kind lib.unit.name`, from the description name resolution gives.
fn named(db: &dyn Db, def: &Def, name: &crate::base::Name) -> String {
    let text = resolve::describe(db, def, name);
    match text.rsplit_once('@') {
        Some((path, kind)) => format!("{kind} {path}"),
        None => text,
    }
}
