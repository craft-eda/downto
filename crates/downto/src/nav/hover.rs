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

/// A subprogram, enumeration literal or predefined operation in the words
/// `downto exprs` names the overload it chose: `lib.unit.name[n]`, or
/// `implicit NAME [PARAMETER TYPES] of TYPE`. `None` for another target.
pub fn overload_text(db: &dyn Db, project: Project, target: &Target) -> Option<String> {
    let ty_text = |t: &crate::ty::Ty| match t {
        crate::ty::Ty::Decl(k) => {
            let text = resolve::describe(db, &Def::Decl(k.clone()), &k.name);
            text.rsplit_once('@')
                .map_or(text.clone(), |(p, _)| p.to_owned())
        }
        crate::ty::Ty::UniversalInteger => "universal_integer".into(),
        crate::ty::Ty::UniversalReal => "universal_real".into(),
        crate::ty::Ty::Error => "?".into(),
    };
    match target {
        Target::Def(Def::Decl(k)) => {
            let text = resolve::describe(db, &Def::Decl(k.clone()), &k.name);
            Some(
                text.rsplit_once('@')
                    .map_or(text.clone(), |(p, _)| p.to_owned()),
            )
        }
        Target::Implicit(t, i) => {
            let ops = crate::ty::implicit_ops(db, project, t);
            let op = ops.get(*i as usize)?;
            let params: Vec<String> = op.signature().params.iter().map(ty_text).collect();
            Some(format!(
                "implicit {} [{}] of {}",
                op.name,
                params.join(", "),
                ty_text(t)
            ))
        }
        Target::Def(_) => None,
    }
}

/// What an alias declaration with a signature denotes: the subprogram,
/// enumeration literal or predefined operation its signature selects.
pub fn alias_target(db: &dyn Db, project: Project, target: &Target) -> Option<Target> {
    let Target::Def(Def::Decl(k)) = target else {
        return None;
    };
    match crate::ty::decl_type(db, project, k) {
        crate::ty::DeclTy::Alias(crate::ty::AliasTy::Subprogram { target, .. }) => {
            Some(match target {
                crate::ty::Overload::Decl(k) => Target::Def(Def::Decl(k)),
                crate::ty::Overload::Implicit(t, n) => Target::Implicit(t, n),
            })
        }
        _ => None,
    }
}
