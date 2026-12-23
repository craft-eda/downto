//! Static classes of the declarations of an instance of a generic package
//! or subprogram (LRM 1076-2008 4.4, 4.9, 9.4.2 c, 9.4.3 c).
//!
//! A declaration seen through an instance is classified as the
//! uninstantiated declaration is, except that each formal generic of the
//! instance has the class its association gives it:
//!
//! - a formal generic constant declared with a locally static subtype and
//!   associated with a locally static actual is locally static (LRM 9.4.2
//!   c); one declared with a globally static subtype is otherwise globally
//!   static (LRM 9.4.3 c). A formal left unassociated, or associated with
//!   `open`, has no associated actual (LRM 6.5.7.2), so it is at best
//!   globally static whatever its default;
//! - a formal generic type is a locally or globally static subtype as its
//!   actual subtype is (LRM 9.4.2, 9.4.3).
//!
//! The classes of the formals are one query per instantiation, keyed by
//! the instantiation; the classes of the other declarations are the
//! classes of the declarations keyed by the instance, so an edit of the
//! actuals of one instance reclassifies the declarations of that instance
//! only.
use super::{DeclStatic, Elements, Open, Shape, Stat, Static};
use crate::db::{Db, Project};
use crate::hir::{Actual as HirActual, DeclData, DeclKind, ObjectClass};
use crate::resolve::{Container, DeclKey, Def, Res};
use crate::ty;
use crate::ty::{
    Shape as InstanceShape, association as instance_association, decl_kind as instance_decl_kind,
    generic_map as instance_generic_map, shape as instance_shape,
};
use std::sync::Arc;

/// The classes of the formal generics of an instantiation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub(crate) struct InstanceStatic {
    /// Where the declarations of the instance are; None when the
    /// instantiation names no uninstantiated unit.
    shape: Option<InstanceShape>,
    /// Whether the associations were followed: false for an interface
    /// package, whose actual is known only where it is associated, for a
    /// package or subprogram whose header maps its own generics, and for a
    /// generic map with a formal name that did not resolve. The
    /// declarations of such an instance have no class here.
    known: bool,
    /// The class of each formal generic constant and generic type, by its
    /// key in the uninstantiated unit.
    generics: Vec<(DeclKey, DeclStatic)>,
}

impl InstanceStatic {
    /// The class of formal generic `k`, a key of the uninstantiated unit.
    pub(super) fn generic(&self, k: &DeclKey) -> Option<DeclStatic> {
        self.generics
            .iter()
            .find(|(g, _)| g == k)
            .map(|(_, s)| s.clone())
    }

    /// `k`, a declaration of the uninstantiated unit or its body, seen
    /// through the instance.
    pub(super) fn lift(&self, k: &DeclKey) -> Option<DeclKey> {
        let shape = self.shape.as_ref()?;
        shape.inside(k).then(|| DeclKey {
            instance: Some(shape.inst.clone()),
            ..k.clone()
        })
    }
}

pub(super) fn instance_static(
    db: &dyn Db,
    project: Project,
    site: Container,
) -> Arc<InstanceStatic> {
    instance_static_query(db, project, site)
}

#[salsa::tracked(returns(clone), cycle_result = instance_static_cycle)]
pub(crate) fn instance_static_query(
    db: &dyn Db,
    project: Project,
    site: Container,
) -> Arc<InstanceStatic> {
    db.note_execution("instance_static");
    Arc::new(classify_generics(db, project, &site).unwrap_or_default())
}

fn instance_static_cycle(
    db: &dyn Db,
    _id: salsa::Id,
    _project: Project,
    _site: Container,
) -> Arc<InstanceStatic> {
    db.note_execution("instance static cycle");
    Arc::default()
}

/// The instance `key` is seen through, with the uninstantiated key, or the
/// class of `key` itself when it is a formal generic of the instance or
/// has no class here.
pub(super) fn scope(
    db: &dyn Db,
    project: Project,
    key: &DeclKey,
) -> Result<(DeclKey, Arc<InstanceStatic>), DeclStatic> {
    let Some(inst) = &key.instance else {
        return Err(DeclStatic::default());
    };
    let is = instance_static(db, project, inst.container.clone());
    if !is.known {
        return Err(DeclStatic::default());
    }
    let base = key.uninstantiated();
    if let Some(g) = is.generic(&base) {
        return Err(g);
    }
    match &is.shape {
        Some(s) if s.inst == *inst && s.inside(&base) => Ok((base, is)),
        _ => Err(DeclStatic::default()),
    }
}

/// The class of an object of a subtype of class `s` as a prefix.
fn object(s: Static) -> Static {
    if s == Static::Local {
        s
    } else {
        Static::Global
    }
}

fn classify_generics(db: &dyn Db, project: Project, site: &Container) -> Option<InstanceStatic> {
    // A unit that depends on itself (LRM 13.5, reported as DT0211) gives
    // its instances no classes: classifying them would need themselves.
    if crate::resolve::site_depends_on_itself(db, project, site) {
        return None;
    }
    let types = ty::instance_types(db, project, site.clone());
    let of = types.of.clone()?;
    let shape = instance_shape(db, project, site, &of)?;
    let mut out = InstanceStatic {
        shape: Some(shape.clone()),
        known: false,
        generics: Vec::new(),
    };
    let interface = matches!(
        site,
        Container::Decl(k)
            if matches!(instance_decl_kind(db, k), Some(DeclKind::InterfacePackage { .. }))
    );
    if interface {
        return Some(out);
    }
    let Some((arena, _, map)) = instance_generic_map(db, site) else {
        return Some(out);
    };
    // The actuals are classified where the instantiation is, seen through
    // the instance that declaration belongs to, if any.
    let mut at = Stat::lazy(db, project, arena);
    if let Container::Decl(k) = site
        && let Some(o) = &k.instance
    {
        at.inst = Some(instance_static(db, project, o.container.clone()));
    }
    if map.iter().any(|a| {
        a.formal
            .is_some_and(|f| !matches!(at.res(f), Some(Res::Formal(Some(Def::Decl(_))))))
    }) {
        return Some(out);
    }
    out.known = true;
    // The formals' subtypes are classified in the uninstantiated unit,
    // where they may name the formals before them.
    let mut formals = Stat::lazy(db, project, shape.spec);
    for (i, f) in types.formals.iter().enumerate() {
        let actual = instance_association(|e| at.res(e).cloned(), &map, i, &f.key).cloned();
        let class = match &f.kind {
            DeclKind::InterfaceType => {
                let shape = match actual {
                    Some(HirActual::Expr(x)) => at.subtype_shape(x),
                    _ => Shape::default(),
                };
                let (s, open) = (shape.class, shape.open);
                {
                    let cyclic = s == Static::Unknown
                        && matches!(actual, Some(HirActual::Expr(x)) if at.names_cyclic(x));
                    DeclStatic {
                        cyclic,
                        value: Static::Unknown,
                        subtype: s,
                        open,
                        prefix: if cyclic {
                            Static::Unknown
                        } else if open == Open::Closed {
                            object(s)
                        } else {
                            Static::Global
                        },
                        elements: shape.elements,
                    }
                }
            }
            DeclKind::InterfaceObject {
                class: ObjectClass::Constant,
                ..
            } => {
                let Some(d) = formals.table.find(&f.key) else {
                    continue;
                };
                let DeclData::Object { subtype, .. } = formals.src.decl(d).clone() else {
                    continue;
                };
                formals.inst = Some(Arc::new(out.clone()));
                let (sub, open) = formals.subtype_full(subtype);
                // A formal whose subtype is not fully constrained takes its
                // constraints from its actual (LRM 6.5.6.2): it is declared
                // with no static subtype, so neither LRM 9.4.2 c nor 9.4.3 c
                // makes it static.
                let have = if open == Open::Closed {
                    sub
                } else {
                    Static::None
                };
                let value = match actual {
                    Some(HirActual::Expr(x)) => {
                        let a = at.expr(x);
                        if have == Static::Local && a == Static::Local {
                            Static::Local
                        } else if have == Static::Local && a == Static::Unknown {
                            Static::Unknown
                        } else {
                            have.min(Static::Global)
                        }
                    }
                    _ => have.min(Static::Global),
                };
                DeclStatic {
                    cyclic: false,
                    value,
                    subtype: have,
                    open: Open::Closed,
                    prefix: object(have),
                    elements: Elements::default(),
                }
            }
            _ => continue,
        };
        out.generics.push((f.key.clone(), class));
    }
    Some(out)
}
