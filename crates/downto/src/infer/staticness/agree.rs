//! The decision of [`Statics`] beside the class that typing gives, for each
//! index and range of a name in the bodies of a project.
use super::{Stat, Static, Statics, dynamic, stat_all_children};
use crate::db::{Db, Origin, Project};
use crate::hir::{self, BodyId, DeclKind, Expr, ExprId, ListKind};
use crate::index::{UnitSource, file_units};
use crate::infer::model::{Fact, Via};
use crate::resolve::{Arena, DeclKey};

/// An index or range with both answers to whether it is static.
pub(crate) struct Index {
    pub(crate) text: String,
    /// By its class alone: static unless a part is not, or it has an attribute
    /// of an object that a call elaborates.
    pub(crate) typing: bool,
    pub(crate) decided: Option<bool>,
}

pub(crate) fn indexes(
    db: &dyn Db,
    project: Project,
    is_generic: fn(&dyn Db, Project, BodyId) -> bool,
) -> Vec<Index> {
    let mut out = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        let text = file.text(db);
        for s in file_units(db, file).units() {
            let unit = UnitSource { file, ast: s.ast };
            for arena in crate::infer::arenas(db, unit) {
                let Arena::Body(b) = arena else { continue };
                let (body, map) = hir::body_with_source_map(db, b);
                let mut stat = Stat::lazy(db, project, arena);
                let mut statics = Statics::new(db, project, arena, None, is_generic);
                for (i, expr) in body.exprs.iter().enumerate() {
                    let e = ExprId(i as u32);
                    let Expr::Apply { args, .. } = expr else {
                        continue;
                    };
                    let range = match stat.fact(e) {
                        Fact::Typed(t) if matches!(t.via, Via::Slice) => true,
                        Fact::Typed(t) if matches!(t.via, Via::Index) => false,
                        _ => continue,
                    };
                    for x in args.iter().filter_map(|a| super::actual(&a.actual)) {
                        let class = if range { stat.range(x) } else { stat.expr(x) };
                        let typing = class == Static::Local
                            || class != Static::None && !has_attribute_of_a_call(&stat, x);
                        let at = map.expr_node(x).map(|(a, z, _)| &text[a..z]);
                        out.push(Index {
                            text: at.unwrap_or_default().to_owned(),
                            typing,
                            decided: statics.is_static(x, range),
                        });
                    }
                }
            }
        }
    }
    out
}

fn has_attribute_of_a_call(s: &Stat<'_>, e: ExprId) -> bool {
    let mut todo = vec![e];
    while let Some(e) = todo.pop() {
        if let Expr::Attribute { prefix, .. } = s.src.expr(e) {
            let mut root = *prefix;
            while let Some(x) = s.whole(root) {
                root = x;
            }
            if s.res_decl(root)
                .is_some_and(|k| is_object_of_a_call(s.db, &k))
            {
                return true;
            }
        }
        stat_all_children(&s.src, e, &mut todo);
    }
    false
}

fn is_object_of_a_call(db: &dyn Db, k: &DeclKey) -> bool {
    match super::call::kind_of(db, k) {
        Some(DeclKind::InterfaceObject {
            list: ListKind::Parameter,
            ..
        }) => true,
        Some(DeclKind::Constant { .. } | DeclKind::Variable { .. } | DeclKind::Alias { .. }) => {
            dynamic(db, k.arena)
        }
        _ => false,
    }
}
