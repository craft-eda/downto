//! Component instances (LRM 11.7.2, 14.5.4): the block of the component
//! with its locals, and within it the block of the design entity it is
//! bound to, by a configuration specification of the same declarative
//! part (7.3.1, 7.3.2) or by the default binding indication (7.3.3, and
//! 14.2 for the hierarchy under a root design entity).
//!
//! The default entity aspect names the entity declaration of the
//! component's simple name that is directly visible at the instance, or
//! would be without the component declaration, or is in the library of the
//! design unit that declares the component; failing all three it is
//! `open` and the instance is unbound. Its architecture is named by the
//! host's policy, as for an entity instantiated without one. The binding
//! has a default generic map aspect when the entity has formal generics,
//! and a default port map aspect when it has formal ports; each associates
//! each local with the formal of the same simple name, which must exist and
//! have a type and mode the association allows, and every other formal is
//! `open`. A local of a kind the entity has no formals of is unconnected.
//! A configuration specification that binds a label already bound is an
//! error of its elaboration (7.3.1).
use super::block::{ChildKind, Elab, component_of};
use super::header::{self, Actuals, Local, Locals, Slot};
use super::{ElabIssue, code};
use crate::base::Name;
use crate::db::Db;
use crate::eval::{Env, Ev, Severity};
use crate::hir::{
    self, DeclData, DeclId, DeclKind, EntityAspect, EntryKind, ExprId, ItemTree, ListKind, Mode,
    RegionId, Src,
};
use crate::index::{self, Expect, UnitKind, UnitLookup, UnitSource};
use crate::resolve::{self, Arena, DeclKey, Def, Res};
use crate::ty::{DeclTy, Ty};
use std::rc::Rc;

/// The kind of the declaration `k`.
fn decl_kind(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
    let (file, ast, key) = crate::infer::split(k.arena);
    let table = resolve::table_query(db, file, ast, key);
    let d = table.find(k)?;
    Some(match k.arena {
        Arena::Unit(u) => hir::item_tree(db, u).decl(d).kind.clone(),
        Arena::Body(b) => hir::body(db, b).locals.decl(d).kind.clone(),
    })
}

/// The base type of an object declaration, unless it is unknown or a
/// generic type, which is not compared.
fn base_type(db: &dyn Db, project: crate::db::Project, k: &DeclKey) -> Option<Ty> {
    let DeclTy::Object(s) = crate::ty::decl_type(db, project, k) else {
        return None;
    };
    match &s.base {
        Ty::Decl(t) if !matches!(decl_kind(db, t), Some(DeclKind::InterfaceType)) => Some(s.base),
        _ => None,
    }
}

fn type_name(t: &Ty) -> String {
    match t {
        Ty::Decl(k) => k.name.to_string(),
        _ => "?".to_owned(),
    }
}

/// Whether a local port of mode `local` may be the actual of a formal port
/// of mode `formal` (LRM 6.5.6.3 a to e): the local is a port of the
/// component's block.
fn mode_allows(formal: Mode, local: Mode) -> bool {
    match formal {
        Mode::In => local != Mode::Linkage,
        Mode::Out | Mode::Inout | Mode::Buffer => {
            matches!(local, Mode::Out | Mode::Inout | Mode::Buffer)
        }
        Mode::Linkage => true,
    }
}

/// A configuration specification that applies to an instance.
struct Spec {
    binding: hir::Binding,
}

impl<'a> Elab<'a> {
    /// A component instantiation statement with label `label` whose
    /// component name is `name`, in the declarative region `region`.
    pub(super) fn component_instance(
        &mut self,
        label: &Name,
        name: ExprId,
        region: RegionId,
        generic_map: Option<&[hir::Assoc]>,
        port_map: Option<&[hir::Assoc]>,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let Some(comp) = component_of(self.db, &self.res, name) else {
            return ChildKind::Failed;
        };
        let Some(locals) = self.locals(&comp, name, generic_map, port_map, issues) else {
            return ChildKind::Failed;
        };
        let bound = match self.specification(label, &comp, region, issues) {
            Ok(Some(spec)) => self.explicit(&comp, &spec, &locals, name, issues),
            Ok(None) => self.default_binding(&comp, &locals, name, issues),
            Err(()) => ChildKind::Failed,
        };
        // A local generic without a value, after an error reported for it,
        // stops the instance as a failed generic stops an entity instance:
        // nothing beneath it is elaborated.
        let failed = locals.generics.iter().any(|l| {
            matches!(
                l.generic,
                Some(super::block::Generic::Value(Err(crate::eval::Stop::Failed)))
            )
        });
        match bound {
            ChildKind::Instance { .. } if failed => {
                ChildKind::Stopped("a local generic has no value")
            }
            k => k,
        }
    }

    /// The block of the component declaration: its locals, with the
    /// values and subtypes the instance's maps give them (LRM 11.7.2).
    fn locals(
        &mut self,
        comp: &DeclKey,
        name: ExprId,
        generic_map: Option<&[hir::Assoc]>,
        port_map: Option<&[hir::Assoc]>,
        issues: &mut Vec<ElabIssue>,
    ) -> Option<Locals> {
        let Arena::Unit(unit) = comp.arena else {
            return None;
        };
        let tree = hir::item_tree(self.db, unit);
        let data = hir::decl_exprs(self.db, unit);
        let (file, ast, key) = crate::infer::split(comp.arena);
        let table = resolve::table_query(self.db, file, ast, key);
        let d = table.find(comp)?;
        let Src::Ast(ast) = tree.decl(d).src else {
            return None;
        };
        let region = tree.region_of_ast(ast)?;
        let formals: Vec<(DeclId, DeclKey)> =
            header::interface(&tree, &table, region, ListKind::Generic)
                .into_iter()
                .chain(header::interface(&tree, &table, region, ListKind::Port))
                .collect();
        let decls: Vec<DeclId> = formals.iter().map(|(d, _)| *d).collect();
        let body = self.body.clone();
        let carena = self.carena;
        // The defaults of the locals of a component declared in the
        // architecture see the environment of the instance's block.
        let own = unit == self.arch;
        let elaborated = if own {
            self.uev.forget(&decls);
            let copy = self.copy_env();
            self.uev.set_env(Rc::new(copy));
            let r = header::elaborate(
                self.db,
                self.project,
                &mut self.uev,
                unit,
                region,
                Actuals::Map {
                    ev: &mut self.cev,
                    arena: carena,
                    exprs: &body.exprs,
                    res: &self.res,
                    generic_map,
                    port_map,
                },
                issues,
            );
            let env = self.env.clone();
            self.put_env(env);
            r
        } else {
            let (db, project) = (self.db, self.project);
            let ev = match self.others.entry(unit) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => e.insert(Ev::elaborating(
                    db,
                    project,
                    comp.arena,
                    Rc::new(Env::default()),
                    &mut self.cxs,
                )),
            };
            ev.forget(&decls);
            ev.set_env(Rc::new(Env::default()));
            header::elaborate(
                self.db,
                self.project,
                ev,
                unit,
                region,
                Actuals::Map {
                    ev: &mut self.cev,
                    arena: carena,
                    exprs: &body.exprs,
                    res: &self.res,
                    generic_map,
                    port_map,
                },
                issues,
            )
        }
        .ok()?;
        // A local is reported at its subtype indication; one without, as an
        // interface type, at the instance.
        let carena = self.carena;
        let at = |k: &DeclKey| -> (Mode, Arena, ExprId) {
            let Some(d) = table.find(k) else {
                return (Mode::In, carena, name);
            };
            let mode = match tree.decl(d).kind {
                DeclKind::InterfaceObject { mode, .. } => mode,
                _ => Mode::In,
            };
            match data.decls.get(d.0 as usize) {
                Some(DeclData::Object { subtype, .. }) => (mode, comp.arena, *subtype),
                _ => (mode, carena, name),
            }
        };
        Some(Locals {
            generics: elaborated
                .generics
                .into_iter()
                .map(|(k, g)| {
                    let (mode, arena, e) = at(&k);
                    Local {
                        key: k,
                        mode,
                        generic: Some(g),
                        port: None,
                        arena,
                        at: e,
                    }
                })
                .collect(),
            ports: elaborated
                .ports
                .into_iter()
                .map(|(k, s)| {
                    let (mode, arena, e) = at(&k);
                    Local {
                        key: k,
                        mode,
                        generic: None,
                        port: Some(s),
                        arena,
                        at: e,
                    }
                })
                .collect(),
        })
    }

    /// The configuration specification of `region` that applies to the
    /// instance `label` of component `comp` (LRM 7.3.1): one that names the
    /// label, or `all`, or `others` when no specification before it names
    /// the label. A second one that applies binds the label again, an
    /// error of its elaboration (7.3.1).
    fn specification(
        &self,
        label: &Name,
        comp: &DeclKey,
        region: RegionId,
        issues: &mut Vec<ElabIssue>,
    ) -> Result<Option<Spec>, ()> {
        let mut named = false;
        let mut first: Option<Spec> = None;
        for e in &self.tree.region(region).entries {
            let EntryKind::Decl(d) = e.kind else {
                continue;
            };
            let DeclKind::ConfigurationSpec { instances } = &self.tree.decl(d).kind else {
                continue;
            };
            let Some(DeclData::ConfigurationSpec { component, binding }) =
                self.data.decls.get(d.0 as usize)
            else {
                continue;
            };
            let same = matches!(
                self.unit_res.get(component),
                Some(Res::Def(Def::Decl(k))) if k == comp
            );
            let applies = match instances {
                hir::Instances::List(labels) => {
                    let here = labels.iter().any(|l| l.as_ref() == Some(label));
                    named |= here;
                    here && same
                }
                hir::Instances::All => same,
                hir::Instances::Others => same && !named,
            };
            if !applies {
                continue;
            }
            if first.is_some() {
                issues.push(ElabIssue {
                    arena: Arena::Unit(self.arch),
                    at: crate::eval::Loc::Expr(*component),
                    code: code::BOUND_TWICE,
                    severity: Severity::Error,
                    message: format!(
                        "this configuration specification binds instance {label} of component {}, which a configuration specification before it binds already (LRM 7.3.1)",
                        comp.name
                    ),
                    related: None,
                });
                return Err(());
            }
            first = Some(Spec {
                binding: binding.clone(),
            });
        }
        Ok(first)
    }

    /// The instance bound as an explicit binding indication says (LRM
    /// 7.3.2): its entity aspect, and its maps, or the default maps for
    /// those it lacks (7.3.3).
    fn explicit(
        &mut self,
        comp: &DeclKey,
        spec: &Spec,
        locals: &Locals,
        name: ExprId,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let (entity, architecture, at) = match &spec.binding.aspect {
            Some(EntityAspect::Entity {
                name: e,
                architecture,
            }) => {
                let Some(Res::Def(Def::Unit(u))) = self.unit_res.get(e) else {
                    return ChildKind::Failed;
                };
                (*u, architecture.clone(), *e)
            }
            Some(EntityAspect::Open) => {
                return ChildKind::Unbound {
                    component: comp.name.clone(),
                };
            }
            Some(EntityAspect::Configuration(_)) => return ChildKind::Pending("configuration"),
            // A configuration specification needs an entity aspect
            // (7.3.2.1), which typing reports; the instance has no binding.
            None => return ChildKind::Failed,
        };
        // A binding without a map takes the default one, with its checks
        // (7.3.3).
        let which = (
            spec.binding.generic_map.is_none(),
            spec.binding.port_map.is_none(),
        );
        if self.default_map_faults(comp, entity, locals, which, name, issues) {
            return ChildKind::Failed;
        }
        let aarena = Arena::Unit(self.arch);
        let data = self.data.clone();
        self.bind_entity(
            entity,
            architecture.as_ref(),
            (aarena, at),
            Some(comp.name.clone()),
            issues,
            |el, ev, issues| {
                let etree = hir::item_tree(el.db, entity);
                let (file, ast, key) = crate::infer::split(Arena::Unit(entity));
                let etable = resolve::table_query(el.db, file, ast, key);
                let fg = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Generic);
                let fp = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Port);
                let generics = match &spec.binding.generic_map {
                    Some(m) => header::associate(
                        &data.exprs,
                        &el.unit_res,
                        &fg,
                        Some(m),
                        Some(&locals.generics),
                    ),
                    None => by_name(&fg, &locals.generics),
                };
                let ports = match &spec.binding.port_map {
                    Some(m) => header::associate(
                        &data.exprs,
                        &el.unit_res,
                        &fp,
                        Some(m),
                        Some(&locals.ports),
                    ),
                    None => by_name(&fp, &locals.ports),
                };
                header::elaborate(
                    el.db,
                    el.project,
                    ev,
                    entity,
                    ItemTree::ROOT,
                    Actuals::Bound {
                        locals,
                        generics,
                        ports,
                    },
                    issues,
                )
            },
        )
    }

    /// The entity declaration of the default binding indication of an
    /// instance of `comp` whose name is `name` (LRM 7.3.3 a to c).
    fn visible_entity(&self, name: ExprId, comp: &DeclKey) -> Option<UnitSource> {
        let db = self.db;
        let is_entity = |d: &Def| match d {
            Def::Unit(u) => resolve::unit_id(db, *u).is_some_and(|i| i.kind == UnitKind::Entity),
            _ => false,
        };
        let cname = comp.name.clone();
        if let Some(f) = self.frames.get(&name).copied() {
            let v = resolve::resolve_name_query(db, self.project, f.scope, f.pos, cname.clone());
            let seen: Vec<&Def> = v.direct.iter().chain(&v.via_use).collect();
            // a) An entity of the name directly visible at the instance.
            let direct: Vec<&Def> = seen.iter().copied().filter(|d| is_entity(d)).collect();
            if let [Def::Unit(u)] = direct.as_slice() {
                return Some(*u);
            }
            // b) One the component declaration hides: made potentially
            // visible by a use clause, with no other declaration of the
            // name, and so directly visible without the component.
            let hides = seen.iter().any(|d| matches!(d, Def::Decl(k) if k == comp));
            if hides {
                let mut found: Vec<Def> = Vec::new();
                let mut other = false;
                for fr in resolve::chain(db, self.project, f) {
                    let n = resolve::imports_before(db, fr.scope, fr.pos);
                    let root = fr.scope.region == ItemTree::ROOT
                        && matches!(fr.scope.arena, Arena::Unit(_));
                    if n == 0 && !root {
                        continue;
                    }
                    let imported =
                        resolve::imported_query(db, self.project, fr.scope, n, cname.clone());
                    for d in imported.plain() {
                        if is_entity(d) {
                            if !found.contains(d) {
                                found.push(d.clone());
                            }
                        } else if !matches!(d, Def::Decl(k) if matches!(decl_kind(db, k), Some(DeclKind::Component)))
                        {
                            other = true;
                        }
                    }
                }
                if !other && let [Def::Unit(u)] = found.as_slice() {
                    return Some(*u);
                }
            }
        }
        // c) The entity of the name in the library of the design unit that
        // declares the component.
        let library = resolve::unit_id(db, comp.arena.unit())?.library;
        match index::lookup_unit(db, self.project, library, Expect::Primary, cname, None) {
            UnitLookup::Found(id, src) if id.kind == UnitKind::Entity => Some(src),
            _ => None,
        }
    }

    /// The instance bound by the default binding indication (LRM 7.3.3).
    fn default_binding(
        &mut self,
        comp: &DeclKey,
        locals: &Locals,
        name: ExprId,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let Some(entity) = self.visible_entity(name, comp) else {
            return ChildKind::Unbound {
                component: comp.name.clone(),
            };
        };
        if self.default_map_faults(comp, entity, locals, (true, true), name, issues) {
            return ChildKind::Failed;
        }
        let etree = hir::item_tree(self.db, entity);
        let (file, ast, key) = crate::infer::split(Arena::Unit(entity));
        let etable = resolve::table_query(self.db, file, ast, key);
        let fg = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Generic);
        let fp = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Port);
        let at = (self.carena, name);
        let generics = by_name(&fg, &locals.generics);
        let ports = by_name(&fp, &locals.ports);
        self.bind_entity(
            entity,
            None,
            at,
            Some(comp.name.clone()),
            issues,
            |el, ev, issues| {
                header::elaborate(
                    el.db,
                    el.project,
                    ev,
                    entity,
                    ItemTree::ROOT,
                    Actuals::Bound {
                        locals,
                        generics,
                        ports,
                    },
                    issues,
                )
            },
        )
    }

    /// The checks of the default map aspects of a binding of an instance of
    /// `comp` to `entity`, for the generic map when `which.0` and the port
    /// map when `which.1`: each local needs a formal of its simple name,
    /// both constants, of one base type, and for a port of a mode the
    /// association allows (7.3.3, 6.5.6.3). Whether one failed.
    fn default_map_faults(
        &self,
        comp: &DeclKey,
        entity: UnitSource,
        locals: &Locals,
        which: (bool, bool),
        name: ExprId,
        issues: &mut Vec<ElabIssue>,
    ) -> bool {
        let Some(id) = resolve::unit_id(self.db, entity) else {
            return true;
        };
        let etree = hir::item_tree(self.db, entity);
        let (file, ast, key) = crate::infer::split(Arena::Unit(entity));
        let etable = resolve::table_query(self.db, file, ast, key);
        let fg = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Generic);
        let fp = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Port);
        let mut faults = false;
        for (locals, formals, word, checked) in [
            (&locals.generics, &fg, "generic", which.0),
            (&locals.ports, &fp, "port", which.1),
        ] {
            if !checked {
                continue;
            }
            for l in locals {
                // Without formals of this kind the binding has no default
                // map aspect of this kind (7.3.3), so nothing requires a
                // formal for the local: it is left unconnected.
                if formals.is_empty() {
                    issues.push(ElabIssue {
                        arena: l.arena,
                        at: crate::eval::Loc::Expr(l.at),
                        code: code::LOCAL_UNCONNECTED,
                        severity: Severity::Warning,
                        message: format!(
                            "local {word} {} of component {} is left unconnected: entity {}.{} has no formal {word}s, so the binding has no default {word} map aspect (LRM 7.3.3)",
                            l.key.name, comp.name, id.library, id.primary
                        ),
                        related: None,
                    });
                    continue;
                }
                let mut report = |code, message: String| {
                    issues.push(ElabIssue {
                        arena: l.arena,
                        at: crate::eval::Loc::Expr(l.at),
                        code,
                        severity: Severity::Error,
                        message,
                        related: None,
                    });
                };
                let Some((d, k)) = formals.iter().find(|(_, k)| k.name == l.key.name) else {
                    report(
                        code::NO_FORMAL,
                        format!(
                            "entity {}.{} has no {word} {}, so the default map aspect cannot associate local {word} {} of component {} (LRM 7.3.3)",
                            id.library, id.primary, l.key.name, l.key.name, comp.name
                        ),
                    );
                    faults = true;
                    continue;
                };
                let fkind = etree.decl(*d).kind.clone();
                let lkind = decl_kind(self.db, &l.key);
                let (fconst, lconst) = (
                    matches!(fkind, DeclKind::InterfaceObject { .. }),
                    matches!(lkind, Some(DeclKind::InterfaceObject { .. })),
                );
                if fconst != lconst {
                    report(
                        code::LOCAL_MISMATCH,
                        format!(
                            "local {word} {} of component {} and {word} {} of entity {}.{} are not both constants, so the default map aspect cannot associate them (LRM 7.3.3)",
                            l.key.name, comp.name, k.name, id.library, id.primary
                        ),
                    );
                    faults = true;
                    continue;
                }
                if !fconst {
                    continue;
                }
                if let (Some(ft), Some(lt)) = (
                    base_type(self.db, self.project, k),
                    base_type(self.db, self.project, &l.key),
                ) && ft != lt
                {
                    report(
                        code::LOCAL_MISMATCH,
                        format!(
                            "local {word} {} of component {} is of type {}, and {word} {} of entity {}.{} of type {}, so the default map aspect cannot associate them (LRM 7.3.3)",
                            l.key.name,
                            comp.name,
                            type_name(&lt),
                            k.name,
                            id.library,
                            id.primary,
                            type_name(&ft)
                        ),
                    );
                    faults = true;
                    continue;
                }
                if let DeclKind::InterfaceObject { mode, .. } = fkind
                    && word == "port"
                    && !mode_allows(mode, l.mode)
                {
                    report(
                        code::LOCAL_MISMATCH,
                        format!(
                            "local port {} of component {} is of mode {}, which cannot be the actual of port {} of mode {} of entity {}.{}, so the default map aspect cannot associate them (LRM 7.3.3, 6.5.6.3)",
                            l.key.name,
                            comp.name,
                            super::block::mode_word(l.mode),
                            k.name,
                            super::block::mode_word(mode),
                            id.library,
                            id.primary
                        ),
                    );
                    faults = true;
                }
            }
        }
        // A formal generic type or package, or a generic subprogram without
        // an interface subprogram default, that the default map aspect
        // leaves unassociated has no actual, which it needs (6.5.6.2). The
        // generic constants are checked with the header.
        if which.0 {
            for (d, k) in &fg {
                let what = match etree.decl(*d).kind {
                    DeclKind::InterfaceType => "type",
                    DeclKind::InterfacePackage { .. } => "package",
                    DeclKind::InterfaceSubprogram {
                        default: hir::SubprogramDefault::None,
                        ..
                    } => "subprogram",
                    _ => continue,
                };
                if !locals.generics.iter().any(|l| l.key.name == k.name) {
                    issues.push(ElabIssue {
                        arena: self.carena,
                        at: crate::eval::Loc::Expr(name),
                        code: code::UNASSOCIATED,
                        severity: Severity::Error,
                        message: format!(
                            "generic {what} {} of entity {}.{} has no actual in the binding of the component instance and no default (LRM 6.5.6.2, 7.3.3)",
                            k.name, id.library, id.primary
                        ),
                        related: None,
                    });
                    faults = true;
                }
            }
        }
        faults
    }
}

/// The default map aspect: each formal associated with the local of its
/// simple name, and every other formal `open` (LRM 7.3.3).
fn by_name(formals: &[(DeclId, DeclKey)], locals: &[Local]) -> Vec<Slot> {
    formals
        .iter()
        .map(|(_, k)| {
            locals
                .iter()
                .position(|l| l.key.name == k.name)
                .map_or(Slot::Open, Slot::Local)
        })
        .collect()
}
