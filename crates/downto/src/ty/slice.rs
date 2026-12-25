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

/// How many aliases of a name are followed.
const ALIASES: u32 = 64;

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
/// prefix: the index range differs, but not the elements'. `aliases` is how
/// many were followed to it.
fn object(t: &mut Typer<'_>, e: ExprId, aliases: u32) -> Option<Subtype> {
    let (db, project) = (t.db(), t.project());
    // The object that is no part of another, then its parts from the
    // outermost inwards.
    let mut parts = Vec::new();
    let mut x = e;
    let mut of = loop {
        db.note_steps("sliced object", 1);
        x = match t.expr(x) {
            Expr::Paren(y) => y,
            Expr::Name(_) | Expr::Selected { .. }
                if matches!(t.res_of(x), Some(Res::Def(Def::Decl(_)))) =>
            {
                break declared(t, x, aliases)?;
            }
            Expr::Selected {
                prefix,
                suffix: Some(n),
                all: false,
            } => {
                parts.push(Some(n));
                prefix
            }
            Expr::Apply { prefix, args } if !matches!(t.expr(prefix), Expr::Attribute { .. }) => {
                // A slice has the elements of its prefix.
                if !t.is_slice(&args) {
                    parts.push(None);
                }
                prefix
            }
            _ => break t.object_subtype(x)?,
        };
    };
    for part in parts.into_iter().rev() {
        of = match part {
            Some(n) => field_subtype(&of, &n, &mut |k| decl_type(db, project, k))?,
            None => element_subtype(&of, &mut |k| decl_type(db, project, k))?,
        };
    }
    Some(of)
}

/// The subtype of the declared object that `e` names. For an alias without
/// a subtype indication, that of the object it names, where it is declared.
fn declared(t: &mut Typer<'_>, e: ExprId, aliases: u32) -> Option<Subtype> {
    let (db, project) = (t.db(), t.project());
    let Some(Res::Def(Def::Decl(k))) = t.res_of(e).cloned() else {
        return None;
    };
    let (DeclTy::Object(s) | DeclTy::Alias(AliasTy::Object(s))) = decl_type(db, project, &k) else {
        return None;
    };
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
        if aliases == ALIASES {
            return None;
        }
        let mut seen = DeclTy::Object(object(there, target, aliases + 1)?);
        super::generic::seen_through(db, project, &mut seen, &k);
        let DeclTy::Object(s) = seen else {
            return None;
        };
        return Some(s);
    }
    Some(s)
}
