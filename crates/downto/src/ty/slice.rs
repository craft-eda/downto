//! What an object gives the elements of a slice of it, for the types dump.
//!
//! Typing gives a slice the base type of its prefix (LRM 8.5), whose
//! element subtype lacks the constraints that the object imposes beyond
//! those of the type (LRM 5.3.2.1). This finds them from the name of the
//! object: a record element, an array element, a slice or an alias of one,
//! in whatever arena it is declared.
use super::arena::Typer;
use super::decl_type;
use super::element::{element_subtype, field_subtype, given};
use super::model::{AliasTy, ConstraintShape, DeclTy, Subtype};
use crate::db::{Db, Project};
use crate::hir::{DeclData, Expr, ExprId};
use crate::resolve::{Arena, Def, Res};

/// How many prefixes and aliases of a name are followed.
const NAMES: u32 = 64;

/// The constraint that the object named by `prefix` in `arena` gives the
/// elements of a slice of it, or None where it gives none.
pub(super) fn element_constraint(
    db: &dyn Db,
    project: Project,
    arena: Arena,
    prefix: ExprId,
) -> Option<ConstraintShape> {
    let object = object(&mut Typer::open(db, project, arena), prefix, 0)?;
    let element = element_subtype(&object, &mut |k| decl_type(db, project, k))?;
    given(&element, &mut |k| decl_type(db, project, k))
}

/// The subtype of the object named by `e`, a slice with the subtype of its
/// prefix: the index range differs, but not the elements'.
fn object(t: &mut Typer<'_>, e: ExprId, depth: u32) -> Option<Subtype> {
    if depth > NAMES {
        return None;
    }
    let (db, project) = (t.db(), t.project());
    db.note_steps("sliced object", 1);
    match t.expr(e) {
        Expr::Paren(x) => object(t, x, depth + 1),
        Expr::Name(_) | Expr::Selected { .. }
            if matches!(t.res_of(e), Some(Res::Def(Def::Decl(_)))) =>
        {
            let Some(Res::Def(Def::Decl(k))) = t.res_of(e).cloned() else {
                return None;
            };
            let (DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s))) =
                decl_type(db, project, &k)
            else {
                return None;
            };
            // An alias without a subtype indication: the object it names,
            // where it is declared.
            let mut there;
            let there = if k.arena == t.arena() {
                &mut *t
            } else {
                there = Typer::open(db, project, k.arena);
                &mut there
            };
            if let Some(d) = there.table().find(&k)
                && let DeclData::Alias {
                    subtype: None,
                    target,
                    ..
                } = there.decl_data(d)
            {
                let mut seen = DeclTy::Object(object(there, target, depth + 1)?);
                super::generic::seen_through(db, project, &mut seen, &k);
                let DeclTy::Object(s) = seen else {
                    return None;
                };
                return Some(s);
            }
            Some(s)
        }
        Expr::Selected {
            prefix,
            suffix: Some(n),
            all: false,
        } => {
            let of = object(t, prefix, depth + 1)?;
            field_subtype(&of, &n, &mut |k| decl_type(db, project, k))
        }
        Expr::Apply { prefix, args } if !matches!(t.expr(prefix), Expr::Attribute { .. }) => {
            let of = object(t, prefix, depth + 1)?;
            if t.is_slice(&args) {
                return Some(of);
            }
            element_subtype(&of, &mut |k| decl_type(db, project, k))
        }
        _ => t.object_subtype(e, 0),
    }
}
