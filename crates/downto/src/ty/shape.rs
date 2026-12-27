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
    /// The arena of the package body, unless it is that of the declaration.
    pub body: Option<Arena>,
    /// The region path of the declarations of the package body in its arena.
    pub below: Option<Arc<[RegionSeg]>>,
    /// For an instance of a subprogram, the uninstantiated subprogram.
    pub subprogram: Option<DeclKey>,
}

impl Shape {
    /// Whether `k`, seen through no instance, is a declaration of the
    /// uninstantiated package or subprogram or of the package body.
    pub(crate) fn inside(&self, k: &DeclKey) -> bool {
        k.instance.is_none()
            && ((k.arena == self.spec && k.region.starts_with(&self.prefix))
                || (k.arena == self.body.unwrap_or(self.spec)
                    && self.below.as_ref().is_some_and(|p| k.region.starts_with(p))))
    }
}

/// The arenas, region and identity of the declarations of an instance.
pub(crate) fn shape(
    db: &dyn Db,
    project: Project,
    site: &Container,
    of: &Uninstantiated,
) -> Option<Shape> {
    let declared_in = |k: &DeclKey| -> Arc<[RegionSeg]> {
        let mut p = k.region.to_vec();
        p.push(RegionSeg::Decl(k.name.clone(), k.which.clone()));
        p.into()
    };
    let (spec, prefix, body, below, subprogram) = match of {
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
            let root: Arc<[RegionSeg]> = Arc::from(Vec::new());
            (
                Arena::Unit(*u),
                root.clone(),
                body,
                body.map(|_| root),
                None,
            )
        }
        Uninstantiated::Package(Container::Decl(k)) => {
            // A generic package declared in a declarative part: its
            // declarations, below its region. Its body lies in the same
            // declarative region (LRM 4.8): in the same arena, or in the
            // body of the library package that declares it.
            let k = k.uninstantiated();
            let (body, region) = local_body(db, project, &k).unzip();
            (
                k.arena,
                declared_in(&k),
                body.filter(|&b| b != k.arena),
                region,
                None,
            )
        }
        Uninstantiated::Subprogram(k) => {
            let k = k.uninstantiated();
            (k.arena, declared_in(&k), None, None, Some(k))
        }
    };
    let depth = prefix.len() as u32;
    Some(Shape {
        inst: Arc::new(Instance::new(site.clone(), depth)),
        spec,
        prefix,
        body,
        below,
        subprogram,
    })
}

/// The body of the package `k`, declared in a declarative part: its arena
/// and the region path of its declarations.
fn local_body(db: &dyn Db, project: Project, k: &DeclKey) -> Option<(Arena, Arc<[RegionSeg]>)> {
    let find = |a: Arena| {
        let (file, ast, key) = super::arena::split(a);
        crate::resolve::package_bodies_in_query(db, project, file, ast, key)
            .of
            .get(&(k.region.clone(), k.name.clone()))
            .map(|r| (a, r.clone()))
    };
    if let Some(found) = find(k.arena) {
        return Some(found);
    }
    let Arena::Unit(u) = k.arena else { return None };
    let id = crate::resolve::unit_id(db, u)?;
    if id.kind != crate::index::UnitKind::Package {
        return None;
    }
    match crate::index::lookup_unit(
        db,
        project,
        id.library,
        Expect::PackageBody,
        id.primary,
        None,
    ) {
        UnitLookup::Found(_, b) => find(Arena::Unit(b)),
        _ => None,
    }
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

/// Whether a formal part of `map` names no formal, which name resolution
/// reported: which formal its actual is for is unknown, and so is whether the
/// others take their defaults.
pub(crate) fn unknown_formal(res: impl Fn(ExprId) -> Option<Res>, map: &[Assoc]) -> bool {
    map.iter()
        .filter_map(|a| a.formal)
        .any(|f| !matches!(res(f), Some(Res::Formal(Some(Def::Decl(_))))))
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
