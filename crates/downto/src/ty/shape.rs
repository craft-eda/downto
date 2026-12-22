//! Where the declarations of an instance of a generic package or
//! subprogram are, and the generic map that associates its formals (LRM
//! 1076-2008 4.4, 4.9, 6.5.7.2). Evaluation and static classification
//! both see an instance's declarations through this shape.
use super::Uninstantiated;
use crate::db::{Db, Project};
use crate::hir::{
    self, Actual as HirActual, Assoc, DeclData, DeclId, DeclKind, ExprId, ItemTree, RegionData,
    SubprogramForm,
};
use crate::index::{Expect, UnitLookup};
use crate::resolve::{Arena, Container, DeclKey, Def, Instance, RegionSeg, Res, table_query};
use std::sync::Arc;

/// Where the declarations of an instance are, in the arenas of the
/// uninstantiated package or subprogram.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Shape {
    /// The instance the declarations are seen through.
    pub inst: Arc<Instance>,
    /// The arena that declares the uninstantiated package or subprogram.
    pub spec: Arena,
    /// The region path of its generics and declarations in `spec`.
    pub prefix: Arc<[RegionSeg]>,
    /// The package body of a library package.
    pub body: Option<Arena>,
    /// For an instance of a subprogram, the uninstantiated subprogram.
    pub subprogram: Option<DeclKey>,
}

impl Shape {
    /// Whether `k`, seen through no instance, is a declaration of the
    /// uninstantiated package or subprogram or of the package body.
    pub(crate) fn inside(&self, k: &DeclKey) -> bool {
        k.instance.is_none()
            && ((k.arena == self.spec && k.region.starts_with(&self.prefix))
                || Some(k.arena) == self.body)
    }
}

/// The arenas, region and identity of the declarations of an instance.
pub(crate) fn shape(
    db: &dyn Db,
    project: Project,
    site: &Container,
    of: &Uninstantiated,
) -> Option<Shape> {
    let below = |k: &DeclKey| -> Arc<[RegionSeg]> {
        let mut p = k.region.to_vec();
        p.push(RegionSeg::Decl(k.name.clone(), k.which.clone()));
        p.into()
    };
    let (spec, prefix, body, subprogram) = match of {
        Uninstantiated::Package(Container::Unit(u)) => {
            let id = crate::resolve::unit_id(db, *u)?;
            let body = match crate::index::lookup_unit(
                db,
                project,
                id.library.clone(),
                Expect::PackageBody,
                id.primary.clone(),
                None,
            ) {
                UnitLookup::Found(_, b) => Some(Arena::Unit(b)),
                _ => None,
            };
            (Arena::Unit(*u), Arc::from(Vec::new()), body, None)
        }
        Uninstantiated::Package(Container::Decl(k)) => {
            // A generic package declared in a declarative part: its
            // declarations, below its region. Its body lies in the same
            // arena, under the region of the body, and a call finds it.
            let k = k.uninstantiated();
            (k.arena, below(&k), None, None)
        }
        Uninstantiated::Subprogram(k) => {
            let k = k.uninstantiated();
            (k.arena, below(&k), None, Some(k))
        }
    };
    let depth = prefix.len() as u32;
    Some(Shape {
        inst: Arc::new(Instance {
            container: site.clone(),
            depth,
        }),
        spec,
        prefix,
        body,
        subprogram,
    })
}

/// The data of a declaration of an arena.
fn decl_data(db: &dyn Db, arena: Arena, d: DeclId) -> Option<DeclData> {
    match arena {
        Arena::Unit(u) => hir::decl_exprs(db, u).decls.get(d.0 as usize).cloned(),
        Arena::Body(b) => hir::body(db, b).decl_data.get(d.0 as usize).cloned(),
    }
}

pub(crate) fn decl_kind(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
    let base = k.uninstantiated();
    crate::resolve::decl_kind_query(db, base.arena.unit().file, base)
}

/// The arena of an instantiation, the name of the uninstantiated unit in
/// it and its generic map. None for an interface package, whose actual
/// instance is known only where it is associated, and for a package or
/// subprogram whose header maps its own generics, which evaluation does
/// not follow.
pub(crate) fn generic_map(db: &dyn Db, site: &Container) -> Option<(Arena, ExprId, Vec<Assoc>)> {
    match site {
        Container::Unit(u) => match hir::decl_exprs(db, *u)
            .regions
            .get(ItemTree::ROOT.0 as usize)
        {
            Some(RegionData::Instance {
                uninstantiated,
                generic_map,
            }) => Some((
                Arena::Unit(*u),
                *uninstantiated,
                generic_map.clone().unwrap_or_default(),
            )),
            _ => None,
        },
        Container::Decl(k) => {
            let base = k.uninstantiated();
            let (file, ast, key) = super::arena::split(base.arena);
            let d = table_query(db, file, ast, key).find(&base)?;
            match (decl_kind(db, &base)?, decl_data(db, base.arena, d)?) {
                (
                    DeclKind::PackageInstance,
                    DeclData::Package {
                        uninstantiated: Some(u),
                        generic_map,
                    },
                )
                | (
                    DeclKind::Subprogram {
                        form: SubprogramForm::Instance,
                        ..
                    },
                    DeclData::Subprogram {
                        uninstantiated: Some(u),
                        generic_map,
                        ..
                    },
                ) => Some((base.arena, u, generic_map.unwrap_or_default())),
                _ => None,
            }
        }
    }
}

/// The association of formal `i`, whose key is `formal`, in `map`: named
/// by the formal's name, else at its position.
pub(crate) fn association<'m>(
    res: impl Fn(ExprId) -> Option<Res>,
    map: &'m [Assoc],
    i: usize,
    formal: &DeclKey,
) -> Option<&'m HirActual> {
    let mut position = 0;
    for a in map {
        match a.formal {
            None => {
                if position == i {
                    return Some(&a.actual);
                }
                position += 1;
            }
            Some(f) => {
                if let Some(Res::Formal(Some(Def::Decl(k)))) = res(f)
                    && k.uninstantiated() == *formal
                {
                    return Some(&a.actual);
                }
            }
        }
    }
    None
}
