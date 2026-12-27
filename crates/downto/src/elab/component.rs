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
use super::block::{ChildKind, Elab, Through, component_of};
use super::config::{CompItem, Conf};
use super::header::{self, Actuals, Local, Locals, Slot};
use super::typed::{BoundPort, Component, TypeScope};
use super::{ElabIssue, code};
use crate::base::{FastMap, Name};
use crate::db::{Db, Project};
use crate::eval::{Env, Ev, Severity};
use crate::hir::{
    self, DeclData, DeclId, DeclKind, EntityAspect, EntryKind, ExprId, ItemTree, ListKind, Mode,
    RegionId, Src,
};
use crate::index::UnitSource;
use crate::resolve::{self, Arena, DeclKey, Def, Frame, Pos, Res};
use crate::ty::{self, DeclTy, Ty};
use std::rc::Rc;
use std::sync::Arc;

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

/// `t` with each generic package it is seen through replaced by the package
/// `actual` gives it (LRM 6.5.5). None when one is left, whose package is
/// not known.
fn seen_through(
    db: &dyn Db,
    t: Ty,
    actual: &dyn Fn(&DeclKey) -> Option<resolve::Container>,
) -> Option<Ty> {
    let Ty::Decl(k) = &t else { return Some(t) };
    let Some(i) = &k.instance else {
        return Some(t);
    };
    fn walk(
        db: &dyn Db,
        c: &resolve::Container,
        actual: &dyn Fn(&DeclKey) -> Option<resolve::Container>,
    ) -> Option<resolve::Container> {
        let resolve::Container::Decl(k) = c else {
            return Some(c.clone());
        };
        if matches!(decl_kind(db, k), Some(DeclKind::InterfacePackage { .. })) {
            return actual(k);
        }
        let Some(j) = &k.instance else {
            return Some(c.clone());
        };
        Some(resolve::Container::Decl(DeclKey {
            instance: Some(std::sync::Arc::new(resolve::Instance::new(
                walk(db, &j.container, actual)?,
                j.depth,
            ))),
            ..k.clone()
        }))
    }
    Some(Ty::Decl(DeclKey {
        instance: Some(std::sync::Arc::new(resolve::Instance::new(
            walk(db, &i.container, actual)?,
            i.depth,
        ))),
        ..k.clone()
    }))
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

/// A binding indication and the unit that holds it: the architecture, for
/// a configuration specification, or a configuration declaration, for a
/// component configuration.
struct Spec {
    binding: hir::Binding,
    unit: UnitSource,
}

impl Spec {
    /// The places of its names and expressions.
    fn places(&self) -> impl Iterator<Item = (Arena, crate::eval::Loc)> {
        let aspect = match &self.binding.aspect {
            Some(EntityAspect::Entity { name: x, .. } | EntityAspect::Configuration(x)) => Some(*x),
            Some(EntityAspect::Open) | None => None,
        };
        let maps = [&self.binding.generic_map, &self.binding.port_map];
        let maps = maps.into_iter().flatten().flatten().flat_map(|a| {
            let actual = match a.actual {
                hir::Actual::Expr(x) | hir::Actual::Inertial(x) => Some(x),
                _ => None,
            };
            a.formal.into_iter().chain(actual)
        });
        let arena = Arena::Unit(self.unit);
        aspect
            .into_iter()
            .chain(maps)
            .map(move |x| (arena, crate::eval::Loc::Expr(x)))
    }
}

/// The component configuration that applies to an instance (LRM 3.4.3).
struct Cc {
    /// The block configuration that holds it.
    conf: Conf,
    item: CompItem,
}

impl Cc {
    /// The block configuration nested in it.
    fn block(&self) -> Option<Conf> {
        self.item.block.map(|region| Conf {
            unit: self.conf.unit,
            region,
        })
    }

    fn issue(&self, code: &'static str, message: String) -> ElabIssue {
        ElabIssue {
            arena: Arena::Unit(self.conf.unit),
            at: crate::eval::Loc::Region(self.item.region),
            code,
            severity: Severity::Error,
            message,
            related: None,
            more: Vec::new(),
        }
    }
}

/// The form of an entity aspect, for the comparison of an incremental
/// binding indication with the primary one (LRM 7.3.2.1).
#[derive(PartialEq, Eq)]
enum Form {
    Entity(UnitSource, Option<Name>),
    Configuration(UnitSource),
    Open,
    Unknown,
}

/// The configuration specifications of a declarative region, in order.
#[derive(Default)]
pub(super) struct Specs {
    of: Vec<SpecAt>,
    /// Those whose instantiation list names a label, by label.
    listed: FastMap<Name, Vec<usize>>,
    /// Those for `all` or `others`, by the component they name.
    rest: FastMap<DeclKey, Vec<usize>>,
}

struct SpecAt {
    decl: DeclId,
    /// The component its name denotes, through aliases or not.
    component: Option<DeclKey>,
    others: bool,
}

impl Specs {
    /// The specifications that apply to the instance `label` of `comp`, in
    /// order: `others` stands for the labels that no specification before it
    /// names (LRM 7.3.1).
    fn applying(&self, label: &Name, comp: &DeclKey) -> Vec<DeclId> {
        let listed = self.listed.get(label).map_or(&[][..], Vec::as_slice);
        let named = listed.first().copied();
        let rest = self
            .rest
            .get(comp)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&i| !(self.of[i].others && named.is_some_and(|n| n < i)));
        let mut at: Vec<usize> = listed
            .iter()
            .copied()
            .filter(|&i| self.of[i].component.as_ref() == Some(comp))
            .chain(rest)
            .collect();
        at.sort_unstable();
        at.into_iter().map(|i| self.of[i].decl).collect()
    }
}

/// The instance being bound: its label, component, locals, the name of
/// its component and the component configuration that applies to it.
struct InstanceAt<'x> {
    label: &'x Name,
    comp: &'x DeclKey,
    locals: &'x Locals,
    name: ExprId,
    /// The component as the design stage reads it, not bound yet.
    component: Component,
    cc: Option<&'x Cc>,
    /// The place within a configuration declaration of the component
    /// configuration of the instance, explicit or implicit, which holds the
    /// implicit block configuration of the design entity it is bound to
    /// (3.4.2, 3.4.3).
    place: Option<Conf>,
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
        let Some(comp) = component_of(self.db, self.project, &self.res, name) else {
            return ChildKind::Failed;
        };
        let Some(locals) = self.locals(&comp, name, generic_map, port_map, issues) else {
            return ChildKind::Failed;
        };
        // The number of scalars of each local port, which bounds the part
        // of its actual it is associated with (LRM 6.5.7.1).
        self.local_sizes = Some(
            locals
                .ports
                .iter()
                .map(|l| {
                    let size = l
                        .port
                        .as_ref()
                        .and_then(|r| r.as_ref().ok())
                        .and_then(crate::eval::scalars);
                    (l.key.clone(), size)
                })
                .collect(),
        );
        let primary = match self.specification(label, &comp, region, issues) {
            Ok(s) => s,
            Err(()) => return ChildKind::Failed,
        };
        // The component configuration of the instance, whose binding
        // indication implies a configuration specification elaborated after
        // those of the block (LRM 3.4.3, 14.5.2).
        let cc = self
            .comp_conf(label, &comp, primary.is_some(), issues)
            .map(|(unit, item)| Cc {
                conf: Conf {
                    unit,
                    region: item.region,
                },
                item,
            });
        let implied = cc.as_ref().and_then(|c| {
            c.item.binding.clone().map(|binding| Spec {
                binding,
                unit: c.conf.unit,
            })
        });
        self.bindings.extend(implied.iter().flat_map(Spec::places));
        // The architecture a nested block configuration names (LRM 3.4.2).
        let nested = cc.as_ref().and_then(Cc::block);
        self.bindings
            .extend(nested.map(|c| (Arena::Unit(c.unit), crate::eval::Loc::Region(c.region))));
        let at = InstanceAt {
            label,
            comp: &comp,
            locals: &locals,
            name,
            component: component(&comp, &locals),
            cc: cc.as_ref(),
            place: cc.as_ref().map(|c| c.conf).or(self.scope),
        };
        let bound = match (primary, implied) {
            (Some(p), Some(inc)) => self.incremental(&at, &p, &inc, issues),
            (Some(p), None) => self.explicit(&at, &p, None, issues),
            (None, Some(b)) if b.binding.aspect.is_none() => {
                if let Some(c) = &cc {
                    issues.push(c.issue(
                        code::BINDING_CONFLICT,
                        format!(
                            "the binding indication of this component configuration has no entity aspect, and no configuration specification binds instance {label} of component {} (LRM 7.3.2.1)",
                            comp.name
                        ),
                    ));
                }
                ChildKind::Failed
            }
            (None, Some(b)) => self.explicit(&at, &b, None, issues),
            (None, None) => self.default_binding(&at, issues),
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
        // Those of one declared in a package instance are evaluated in that
        // instance (LRM 4.9), as this block has it.
        let mut inside = match &comp.instance {
            Some(i) => {
                let env = Rc::new(self.copy_env());
                Ev::in_instance(
                    self.db,
                    self.project,
                    &i.container,
                    comp.arena,
                    &decls,
                    env,
                    &mut self.cxs,
                )
            }
            None => None,
        };
        let elaborated = if let Some(ev) = &mut inside {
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
                    types: &self.sigs.types,
                    scope: self.typing.scope(Some(name)),
                    generic_map,
                    port_map,
                },
                issues,
            )
        } else if own {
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
                    types: &self.sigs.types,
                    scope: self.typing.scope(Some(name)),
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
            // A default of the component may read a library package (LRM
            // 14.2).
            let lib = Env {
                lib: self.env.lib_values(),
                ..Env::default()
            };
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
            ev.set_env(Rc::new(lib));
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
                    types: &self.sigs.types,
                    scope: self.typing.scope(Some(name)),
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
        let types = TypeScope::new(elaborated.types, None);
        Some(Locals {
            types,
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
                        names: None,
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
                        names: None,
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
        &mut self,
        label: &Name,
        comp: &DeclKey,
        region: RegionId,
        issues: &mut Vec<ElabIssue>,
    ) -> Result<Option<Spec>, ()> {
        let specs = self.region_specs(region);
        if specs.of.is_empty() {
            return Ok(None);
        }
        let mut first: Option<Spec> = None;
        for d in specs.applying(label, comp) {
            self.db.note_steps("applied specification", 1);
            self.bindings
                .push((Arena::Unit(self.arch), crate::eval::Loc::Decl(d)));
            let Some(DeclData::ConfigurationSpec { component, binding }) =
                self.data.decls.get(d.0 as usize)
            else {
                continue;
            };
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
                    more: Vec::new(),
                });
                return Err(());
            }
            first = Some(Spec {
                binding: binding.clone(),
                unit: self.arch,
            });
        }
        Ok(first)
    }

    /// The configuration specifications of `region`, collected once for all
    /// its instances.
    fn region_specs(&mut self, region: RegionId) -> Rc<Specs> {
        if let Some(s) = self.specs.get(&region) {
            return s.clone();
        }
        let mut out = Specs::default();
        let entries = &self.tree.region(region).entries;
        self.db.note_steps("specification search", entries.len());
        for e in entries {
            let EntryKind::Decl(d) = e.kind else {
                continue;
            };
            let DeclKind::ConfigurationSpec { instances } = &self.tree.decl(d).kind else {
                continue;
            };
            let Some(DeclData::ConfigurationSpec { component, .. }) =
                self.data.decls.get(d.0 as usize)
            else {
                continue;
            };
            let i = out.of.len();
            let component = component_of(self.db, self.project, &self.unit_res, *component);
            match instances {
                hir::Instances::List(labels) => {
                    for l in labels.iter().flatten() {
                        let at = out.listed.entry(l.clone()).or_default();
                        // A label written twice in one list.
                        if at.last() != Some(&i) {
                            at.push(i);
                        }
                    }
                }
                hir::Instances::All | hir::Instances::Others => {
                    if let Some(k) = &component {
                        out.rest.entry(k.clone()).or_default().push(i);
                    }
                }
            }
            out.of.push(SpecAt {
                decl: d,
                component,
                others: matches!(instances, hir::Instances::Others),
            });
        }
        let out = Rc::new(out);
        self.specs.insert(region, out.clone());
        out
    }

    /// The library unit the name `e` of an entity aspect in `unit` denotes.
    fn aspect_unit(&mut self, unit: UnitSource, e: ExprId) -> Option<UnitSource> {
        let r = if unit == self.arch {
            self.unit_res.get(&e).cloned()
        } else {
            self.conf_unit(unit).res.get(&e).cloned()
        };
        match r {
            Some(Res::Def(Def::Unit(u))) => Some(u),
            _ => None,
        }
    }

    /// The form of the entity aspect of `spec`.
    fn form_of(&mut self, spec: &Spec) -> Form {
        match &spec.binding.aspect {
            Some(EntityAspect::Entity { name, architecture }) => self
                .aspect_unit(spec.unit, *name)
                .map_or(Form::Unknown, |u| Form::Entity(u, architecture.clone())),
            Some(EntityAspect::Configuration(e)) => self
                .aspect_unit(spec.unit, *e)
                .map_or(Form::Unknown, Form::Configuration),
            Some(EntityAspect::Open) => Form::Open,
            None => Form::Unknown,
        }
    }

    /// An entity aspect of the form `form`, as a message names it.
    fn form_text(&self, form: &Form) -> String {
        let unit = |u: UnitSource| {
            resolve::unit_id(self.db, u).map_or_else(
                || "?".to_owned(),
                |i| format!("{}.{}", i.library, i.primary),
            )
        };
        match form {
            Form::Entity(u, Some(a)) => format!("entity {}({a})", unit(*u)),
            Form::Entity(u, None) => format!("entity {}", unit(*u)),
            Form::Configuration(u) => format!("configuration {}", unit(*u)),
            Form::Open => "open".to_owned(),
            Form::Unknown => "?".to_owned(),
        }
    }

    /// The slots of a binding's generic map from `unit`, each actual other
    /// than a local evaluated there, in the environment of the block that
    /// holds the instance, and associated as a local of its own appended
    /// to `extra` after the component's locals (LRM 7.3.2.1, 14.3.3.2).
    #[allow(clippy::too_many_arguments)]
    fn bound_generics(
        &mut self,
        unit: UnitSource,
        slots: Vec<Slot>,
        formals: &[(DeclId, DeclKey)],
        locals: &Locals,
        extra: &mut Vec<Local>,
        issues: &mut Vec<ElabIssue>,
    ) -> Vec<Slot> {
        let mut out = Vec::with_capacity(slots.len());
        for (s, (_, k)) in slots.into_iter().zip(formals) {
            let Slot::Whole(x) = s else {
                out.push(s);
                continue;
            };
            let (generic, names) = match self.binding_package(unit, x) {
                Some((p, site)) => {
                    let fits = super::typed::instance_for(self.db, self.project, k, &site);
                    let p = p.filter(|_| fits);
                    let names = super::typed::package_names(
                        self.db,
                        self.project,
                        k,
                        &site,
                        self.typing.types.as_ref(),
                        &self.typing.subs,
                        &self.cev,
                    );
                    let other = super::block::Generic::Other;
                    let g = p.map_or(other, super::block::Generic::Package);
                    (g, fits.then_some(names))
                }
                None => {
                    let v = self.binding_actual(unit, x, issues);
                    (super::block::Generic::Value(v), None)
                }
            };
            out.push(Slot::Local(locals.generics.len() + extra.len()));
            extra.push(Local {
                key: k.clone(),
                mode: Mode::In,
                generic: Some(generic),
                port: None,
                arena: Arena::Unit(unit),
                at: x,
                names,
            });
        }
        out
    }

    /// The package the actual `x` of a binding indication of `unit` names,
    /// if it names one, where it is known, and that name.
    fn binding_package(
        &mut self,
        unit: UnitSource,
        x: ExprId,
    ) -> Option<(Option<crate::eval::PackageActual>, resolve::Container)> {
        let def = if unit == self.arch {
            self.unit_res.get(&x).cloned()
        } else {
            self.conf_unit(unit).res.get(&x).cloned()
        };
        let Some(Res::Def(def)) = def else {
            return None;
        };
        let c = resolve::container_of(self.db, self.project, &def)?;
        let env = self.env.clone();
        let ev = if unit == self.arch {
            self.uev.set_env(env);
            &mut self.uev
        } else {
            self.conf_ev(unit)
        };
        Some((ev.passed_package(&c), c))
    }

    /// The value of the actual `x` of a binding indication of `unit`.
    fn binding_actual(
        &mut self,
        unit: UnitSource,
        x: ExprId,
        issues: &mut Vec<ElabIssue>,
    ) -> Result<crate::eval::Const, crate::eval::Stop> {
        let env = self.env.clone();
        let ev = if unit == self.arch {
            self.uev.set_env(env);
            &mut self.uev
        } else {
            self.conf_ev(unit)
        };
        if !ev.is_typed(x) {
            return Err(crate::eval::Stop::NotStatic(crate::eval::Why::Typing));
        }
        ev.global = false;
        let value = ev.expr_in(x, None).and_then(|v| {
            let ty = ev
                .type_of(x)
                .ok_or(crate::eval::Stop::NotStatic(crate::eval::Why::Typing))?;
            let sub = ev.first_subtype(&ty)?;
            Ok(crate::eval::Const {
                value: v,
                sub,
                global: ev.global,
            })
        });
        issues.extend(
            ev.take_issues()
                .into_iter()
                .map(|i| ElabIssue::of(Arena::Unit(unit), i)),
        );
        value
    }

    /// The association of `formals` with the map `map` of a binding
    /// indication of `unit`. None when the map names a formal that is not
    /// one, which name resolution reported.
    fn bind_slots(
        &mut self,
        unit: UnitSource,
        formals: &[(DeclId, DeclKey)],
        map: &[hir::Assoc],
        locals: &[Local],
    ) -> Option<Vec<Slot>> {
        let cu;
        let (exprs, res) = if unit == self.arch {
            (&self.data.exprs, &self.unit_res)
        } else {
            cu = self.conf_unit(unit);
            (&cu.data.exprs, &cu.res)
        };
        if header::names_no_formal(exprs, res, formals, map) {
            return None;
        }
        Some(header::associate(
            exprs,
            res,
            formals,
            Some(map),
            Some(locals),
        ))
    }

    /// Whether the component configuration `cc`, which holds a block
    /// configuration, binds the instance to the design entity of `entity`
    /// as it binds the instances before it (LRM 3.4.3).
    fn same_entity(
        &mut self,
        cc: &Cc,
        at: &InstanceAt<'_>,
        entity: UnitSource,
        issues: &mut Vec<ElabIssue>,
    ) -> bool {
        match self.cc_bound.get(&cc.conf) {
            Some(&first) if first != entity => {
                let name = |u: UnitSource| {
                    resolve::unit_id(self.db, u).map_or_else(
                        || "?".to_owned(),
                        |i| format!("{}.{}", i.library, i.primary),
                    )
                };
                issues.push(cc.issue(
                    code::NOT_FULLY_BOUND,
                    format!(
                        "this component configuration holds a block configuration, so it binds all its instances to one design entity, but instance {} of component {} is bound to entity {} and an instance before it to entity {} (LRM 3.4.3)",
                        at.label,
                        at.comp.name,
                        name(entity),
                        name(first)
                    ),
                ));
                false
            }
            Some(_) => true,
            None => {
                self.cc_bound.insert(cc.conf, entity);
                true
            }
        }
    }

    /// The instance bound by a configuration specification `primary` and,
    /// incrementally, by the binding indication `inc` of a component
    /// configuration (LRM 7.3.2.1), which has a generic map or a port map
    /// aspect, as one without binds the instance again (7.3.1): an entity
    /// aspect in `inc` names the same entity and architecture, or the same
    /// configuration, as that of `primary`, unless `primary` is `open`: a
    /// deferred binding, which an entity aspect in `inc` completes.
    fn incremental(
        &mut self,
        at: &InstanceAt<'_>,
        primary: &Spec,
        inc: &Spec,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let Some(cc) = at.cc else {
            return ChildKind::Failed;
        };
        // The component configuration implies a configuration specification
        // (3.4.3), which may name a label bound already only when its
        // binding indication is incremental (7.3.1): one with a generic map
        // or a port map aspect (7.3.2.1). A binding to open is a binding.
        if inc.binding.aspect.is_some()
            && inc.binding.generic_map.is_none()
            && inc.binding.port_map.is_none()
        {
            issues.push(cc.issue(
                code::BINDING_CONFLICT,
                format!(
                    "a configuration specification binds instance {} of component {} already, and the binding indication of this component configuration has neither a generic map nor a port map aspect, so it is not incremental and binds the instance again (LRM 3.4.3, 7.3.1, 7.3.2.1)",
                    at.label, at.comp.name
                ),
            ));
            return ChildKind::Failed;
        }
        let pform = self.form_of(primary);
        // A binding deferred by `open` (7.3.2.2) is completed by an entity
        // aspect of the component configuration, which the rules for the
        // first two forms do not constrain.
        if pform == Form::Open && inc.binding.aspect.is_some() {
            return self.explicit(at, inc, None, issues);
        }
        if pform == Form::Open {
            issues.push(cc.issue(
                code::BINDING_CONFLICT,
                format!(
                    "a configuration specification binds instance {} of component {} to open, so the binding indication of this component configuration cannot bind it incrementally (LRM 7.3.2.1)",
                    at.label, at.comp.name
                ),
            ));
            return ChildKind::Failed;
        }
        if inc.binding.aspect.is_some() {
            let iform = self.form_of(inc);
            // An entity aspect name resolution reported is not compared.
            let conforms = pform == Form::Unknown || iform == Form::Unknown || pform == iform;
            if !conforms {
                issues.push(cc.issue(
                    code::BINDING_CONFLICT,
                    format!(
                        "the entity aspect of this component configuration is {}, but the configuration specification that binds instance {} of component {} has {}; an incremental binding indication names the same entity and architecture, or the same configuration (LRM 7.3.2.1)",
                        self.form_text(&iform),
                        at.label,
                        at.comp.name,
                        self.form_text(&pform)
                    ),
                ));
                return ChildKind::Failed;
            }
        }
        self.explicit(at, primary, Some(inc), issues)
    }

    /// The instance bound as the explicit binding indication `spec` says
    /// (LRM 7.3.2): its entity aspect, and its maps, or the default maps
    /// for those it lacks (7.3.3); then the maps of the incremental binding
    /// indication `inc`, which rebind generics and bind ports `spec` leaves
    /// open (7.3.2.1).
    fn explicit(
        &mut self,
        at: &InstanceAt<'_>,
        spec: &Spec,
        inc: Option<&Spec>,
        issues: &mut Vec<ElabIssue>,
    ) -> ChildKind {
        let comp = at.comp;
        let locals = at.locals;
        let nested = at.cc.and_then(Cc::block);
        let (entity, architecture, aspect_at, configuration, conf) = match &spec.binding.aspect {
            Some(EntityAspect::Entity {
                name: e,
                architecture,
            }) => {
                let Some(u) = self.aspect_unit(spec.unit, *e) else {
                    return ChildKind::Failed;
                };
                (u, architecture.clone(), *e, None, nested)
            }
            Some(EntityAspect::Open) => {
                if let Some(cc) = at.cc
                    && nested.is_some()
                {
                    issues.push(cc.issue(
                        code::NOT_FULLY_BOUND,
                        format!(
                            "instance {} of component {} is bound to open, so it is not fully bound, as the block configuration of this component configuration requires (LRM 3.4.2, 7.3.2.2)",
                            at.label, comp.name
                        ),
                    ));
                }
                return ChildKind::Unbound {
                    component: at.component.clone(),
                };
            }
            Some(EntityAspect::Configuration(e)) => {
                let Some(cfg) = self.aspect_unit(spec.unit, *e) else {
                    return ChildKind::Failed;
                };
                if let Some(cc) = at.cc
                    && nested.is_some()
                {
                    issues.push(cc.issue(
                        code::NOT_FULLY_BOUND,
                        format!(
                            "instance {} of component {} is bound through a configuration, so it is not fully bound, as the block configuration of this component configuration requires (LRM 3.4.2, 7.3.2.2)",
                            at.label, comp.name
                        ),
                    ));
                    return ChildKind::Failed;
                }
                let Some(c) = super::config::configured(self.db, self.project, cfg) else {
                    return ChildKind::Failed;
                };
                (c.entity, c.arch, *e, Some(cfg), c.conf)
            }
            // A configuration specification needs an entity aspect
            // (7.3.2.1), which typing reports; the instance has no binding.
            None => return ChildKind::Failed,
        };
        if let Some(cc) = at.cc
            && nested.is_some()
            && !self.same_entity(cc, at, entity, issues)
        {
            return ChildKind::Failed;
        }
        // A binding without a map takes the default one, with its checks
        // (7.3.3).
        let which = (
            spec.binding.generic_map.is_none(),
            spec.binding.port_map.is_none(),
        );
        let packages = self.formal_packages(entity, locals, Some(spec));
        if self.default_map_faults(comp, (entity, &packages), locals, which, at.name, issues) {
            return ChildKind::Failed;
        }
        let etree = hir::item_tree(self.db, entity);
        let (file, ast, key) = crate::infer::split(Arena::Unit(entity));
        let etable = resolve::table_query(self.db, file, ast, key);
        let fg = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Generic);
        let fp = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Port);
        // The actuals of the binding's generic maps other than locals, as
        // locals of their own after those of the component.
        let mut extra: Vec<Local> = Vec::new();
        let mut generics = match &spec.binding.generic_map {
            Some(m) => {
                let Some(s) = self.bind_slots(spec.unit, &fg, m, &locals.generics) else {
                    return ChildKind::Failed;
                };
                self.bound_generics(spec.unit, s, &fg, locals, &mut extra, issues)
            }
            None => by_name(self.db, self.project, &fg, &locals.generics),
        };
        // The actuals of the binding's port maps other than locals.
        let mut others = vec![None; fp.len()];
        let mut ports = match &spec.binding.port_map {
            Some(m) => match self.bind_slots(spec.unit, &fp, m, &locals.ports) {
                Some(s) => ports_of(s, spec.unit, &mut others),
                None => return ChildKind::Failed,
            },
            None => by_name(self.db, self.project, &fp, &locals.ports),
        };
        if let (Some(inc), Some(cc)) = (inc, at.cc) {
            if let Some(m) = &inc.binding.generic_map {
                let Some(s) = self.bind_slots(inc.unit, &fg, m, &locals.generics) else {
                    return ChildKind::Failed;
                };
                let s = self.bound_generics(inc.unit, s, &fg, locals, &mut extra, issues);
                for (j, x) in s.into_iter().enumerate() {
                    if !matches!(x, Slot::Open) {
                        generics[j] = x;
                    }
                }
            }
            if let Some(m) = &inc.binding.port_map {
                let Some(s) = self.bind_slots(inc.unit, &fp, m, &locals.ports) else {
                    return ChildKind::Failed;
                };
                let s = ports_of(s, inc.unit, &mut others);
                let mut rebound = false;
                for (j, x) in s.into_iter().enumerate() {
                    if matches!(x, Slot::Open) {
                        continue;
                    }
                    if matches!(ports[j], Slot::Open) {
                        ports[j] = x;
                        continue;
                    }
                    issues.push(cc.issue(
                        code::PORT_REBOUND,
                        format!(
                            "the port map of this component configuration associates port {} of the bound entity, which the configuration specification that binds instance {} of component {} associates already (LRM 7.3.2.1)",
                            fp[j].1.name, at.label, comp.name
                        ),
                    ));
                    rebound = true;
                }
                if rebound {
                    return ChildKind::Failed;
                }
            }
        }
        // An actual that is no local comes after the locals, with its place.
        let of_component = locals.generics.len();
        let bound_generics: Arc<[BoundPort]> = associated(&generics, &[])
            .iter()
            .map(|g| match g {
                BoundPort::Local(i) if *i as usize >= of_component => {
                    let actual = extra.get(*i as usize - of_component);
                    BoundPort::Other(actual.map(|l| (l.arena.unit(), l.at)))
                }
                g => *g,
            })
            .collect();
        let with_actuals;
        let locals = if extra.is_empty() {
            locals
        } else {
            let mut l = locals.clone();
            l.generics.extend(extra);
            with_actuals = l;
            &with_actuals
        };
        self.bound_ports = Some(bound_locals(&ports));
        self.bind_entity(
            entity,
            architecture.as_ref(),
            (Arena::Unit(spec.unit), aspect_at),
            Through {
                component: Some(bound(&at.component, &ports, &others, bound_generics)),
                configuration,
                conf,
                place: at.place,
            },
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

    /// The instance bound by the default binding indication (LRM 7.3.3),
    /// whose visibility checks are made at the component configuration
    /// that lacks a binding indication, explicit or implicit (3.4.2,
    /// 3.4.3), or else at the instance.
    fn default_binding(&mut self, at: &InstanceAt<'_>, issues: &mut Vec<ElabIssue>) -> ChildKind {
        let comp = at.comp;
        let locals = at.locals;
        let nested = at.cc.and_then(Cc::block);
        let entity = match (at.cc, self.scope) {
            (Some(cc), _) => resolve::default_entity(
                self.db,
                self.project,
                &[Frame::new(
                    Arena::Unit(cc.conf.unit),
                    cc.item.region,
                    Pos::END,
                )],
                false,
                comp,
            ),
            // An implicit component configuration follows the explicit
            // items of its block configuration (3.4.2). Within an explicit
            // one, that is the place. Within an implicit one, for a block
            // nested in an explicit one or for a design entity bound under
            // a component configuration (3.4.3), the place lies within the
            // scope of the declarations of the block and of the use clauses
            // of the explicit configuration item that holds it.
            (None, Some(s)) => {
                let conf = Frame::new(Arena::Unit(s.unit), s.region, Pos::END);
                let mut places = Vec::with_capacity(2);
                if self.conf.is_none()
                    && let Some(f) = self.frames.get(&at.name)
                {
                    places.push(*f);
                }
                places.push(conf);
                resolve::default_entity(self.db, self.project, &places, self.outside, comp)
            }
            (None, None) => self.visible_entity(at.name, comp),
        };
        let Some(entity) = entity else {
            if let Some(cc) = at.cc
                && nested.is_some()
            {
                issues.push(cc.issue(
                    code::NOT_FULLY_BOUND,
                    format!(
                        "no entity declaration named {} is visible, so the default binding of instance {} is open and it is not fully bound, as the block configuration of this component configuration requires (LRM 3.4.2, 7.3.3)",
                        comp.name, at.label
                    ),
                ));
            }
            return ChildKind::Unbound {
                component: at.component.clone(),
            };
        };
        if let Some(cc) = at.cc
            && nested.is_some()
            && !self.same_entity(cc, at, entity, issues)
        {
            return ChildKind::Failed;
        }
        let packages = self.formal_packages(entity, locals, None);
        if self.default_map_faults(
            comp,
            (entity, &packages),
            locals,
            (true, true),
            at.name,
            issues,
        ) {
            return ChildKind::Failed;
        }
        let etree = hir::item_tree(self.db, entity);
        let (file, ast, key) = crate::infer::split(Arena::Unit(entity));
        let etable = resolve::table_query(self.db, file, ast, key);
        let fg = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Generic);
        let fp = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Port);
        let generics = by_name(self.db, self.project, &fg, &locals.generics);
        let ports = by_name(self.db, self.project, &fp, &locals.ports);
        let bound_generics = associated(&generics, &[]);
        let carena = self.carena;
        self.bound_ports = Some(bound_locals(&ports));
        self.bind_entity(
            entity,
            None,
            (carena, at.name),
            Through {
                component: Some(bound(&at.component, &ports, &[], bound_generics)),
                configuration: None,
                conf: nested,
                place: at.place,
            },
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

    /// The entity declaration of the default binding indication of an
    /// instance of `comp` whose name is `name` (LRM 7.3.3 a to c).
    fn visible_entity(&self, name: ExprId, comp: &DeclKey) -> Option<UnitSource> {
        let at: Vec<Frame> = self.frames.get(&name).copied().into_iter().collect();
        resolve::default_entity(self.db, self.project, &at, false, comp)
    }

    /// The package each generic package of `entity` denotes in the binding
    /// `spec`, or in the default one, where it is known: that of its actual
    /// in the generic map, else that of the local of its name (LRM 6.5.5,
    /// 7.3.3).
    fn formal_packages(
        &mut self,
        entity: UnitSource,
        locals: &Locals,
        spec: Option<&Spec>,
    ) -> Vec<(DeclKey, resolve::Container)> {
        let etree = hir::item_tree(self.db, entity);
        if !etree
            .decls
            .iter()
            .any(|d| matches!(d.kind, DeclKind::InterfacePackage { .. }))
        {
            return Vec::new();
        }
        let (file, ast, key) = crate::infer::split(Arena::Unit(entity));
        let etable = resolve::table_query(self.db, file, ast, key);
        let formals = header::interface(&etree, &etable, ItemTree::ROOT, ListKind::Generic);
        let map = spec.and_then(|s| Some((s.unit, s.binding.generic_map.as_ref()?)));
        let slots = match map {
            Some((unit, m)) => match self.bind_slots(unit, &formals, m, &locals.generics) {
                Some(s) => s,
                None => return Vec::new(),
            },
            None => by_name(self.db, self.project, &formals, &locals.generics),
        };
        let mut out = Vec::new();
        for ((d, k), slot) in formals.into_iter().zip(slots) {
            if !matches!(etree.decl(d).kind, DeclKind::InterfacePackage { .. }) {
                continue;
            }
            let package = match (slot, map) {
                (Slot::Local(i), _) => match &locals.generics[i].generic {
                    Some(super::block::Generic::Package(p)) => p.container(),
                    _ => None,
                },
                (Slot::Whole(x), Some((unit, _))) => self
                    .binding_package(unit, x)
                    .and_then(|(p, c)| p.map_or(Some(c), |p| p.container())),
                _ => None,
            };
            out.extend(package.map(|c| (k, c)));
        }
        out
    }

    /// The base types of the formal `formal` of an entity whose generic
    /// packages denote `packages`, and of the local `local`, each as the
    /// binding has it, when both are known.
    fn bound_types(
        &self,
        packages: &[(DeclKey, resolve::Container)],
        locals: &Locals,
        formal: &DeclKey,
        local: &DeclKey,
    ) -> Option<(Ty, Ty)> {
        let ft = base_type(self.db, self.project, formal)?;
        let lt = base_type(self.db, self.project, local)?;
        if ft == lt {
            return Some((ft, lt));
        }
        let of_entity = |k: &DeclKey| {
            packages
                .iter()
                .find(|(f, _)| f == k)
                .map(|(_, c)| c.clone())
        };
        // A generic package of the component, or one of the design entity or
        // a block around the instance.
        let of_component = |k: &DeclKey| {
            let bare = k.uninstantiated();
            let own = locals
                .generics
                .iter()
                .find(|l| l.key.uninstantiated() == bare)
                .and_then(|l| match &l.generic {
                    Some(super::block::Generic::Package(p)) => p.container(),
                    _ => None,
                });
            own.or_else(|| {
                let around = resolve::Container::Decl(k.clone());
                self.cev.package_declared(&around)
            })
        };
        Some((
            seen_through(self.db, ft, &of_entity)?,
            seen_through(self.db, lt, &of_component)?,
        ))
    }

    /// The checks of the default map aspects of a binding of an instance of
    /// `comp` to `entity`, for the generic map when `which.0` and the port
    /// map when `which.1`: each local needs a formal of its simple name,
    /// both constants, of one base type where each generic package denotes
    /// its actual (6.5.5), those of the entity as given, and for a port of a
    /// mode the association allows (7.3.3, 6.5.6.3). Whether one failed.
    fn default_map_faults(
        &self,
        comp: &DeclKey,
        (entity, packages): (UnitSource, &[(DeclKey, resolve::Container)]),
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
        let all = locals;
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
                        more: Vec::new(),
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
                        more: Vec::new(),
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
                // The type of a local of a component declared in a package
                // instance is that of the instance (LRM 4.9).
                let local = DeclKey {
                    instance: comp.instance.clone(),
                    ..l.key.clone()
                };
                if let Some((ft, lt)) = self.bound_types(packages, all, k, &local)
                    && ft != lt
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
                        more: Vec::new(),
                    });
                    faults = true;
                }
            }
        }
        faults
    }
}

/// The default map aspect: each formal associated with the local of its
/// simple name, and every other formal `open` (LRM 7.3.3). Of the locals of
/// one designator, which generic subprograms can share (LRM 12.3), it is the
/// one with as many parameters; where that tells no single one, the formal is
/// left unknown.
fn by_name(
    db: &dyn Db,
    project: Project,
    formals: &[(DeclId, DeclKey)],
    locals: &[Local],
) -> Vec<Slot> {
    let named = |n: &Name| {
        (0..locals.len())
            .filter(|&i| locals[i].key.name == *n)
            .collect()
    };
    let params = |k: &DeclKey| match ty::decl_type(db, project, k) {
        DeclTy::Subprogram(p) => Some(p.params.len()),
        _ => None,
    };
    let mut names: FastMap<&Name, u32> = FastMap::default();
    for (_, k) in formals {
        *names.entry(&k.name).or_default() += 1;
    }
    formals
        .iter()
        .map(|(_, k)| {
            let mut found: Vec<usize> = named(&k.name);
            let single = names.get(&k.name).is_none_or(|n| *n == 1);
            if found.is_empty() || (single && found.len() == 1) {
                return found.first().map_or(Slot::Open, |&i| Slot::Local(i));
            }
            let n = params(k);
            found.retain(|&i| params(&locals[i].key) == n);
            let same = (formals.iter()).filter(|(_, x)| x.name == k.name && params(x) == n);
            match (found.as_slice(), same.count()) {
                ([], _) => Slot::Open,
                ([one], 1) => Slot::Local(*one),
                _ => Slot::Parts,
            }
        })
        .collect()
}

/// The slots of a binding's port map: an actual other than a local leaves
/// the formal unknown, and is kept in `others` with the unit it is in.
fn ports_of(
    slots: Vec<Slot>,
    unit: UnitSource,
    others: &mut [Option<(UnitSource, ExprId)>],
) -> Vec<Slot> {
    slots
        .into_iter()
        .zip(others)
        .map(|(s, other)| match s {
            Slot::Whole(x) => {
                *other = Some((unit, x));
                Slot::Parts
            }
            s => s,
        })
        .collect()
}

/// For each port of a bound entity, the local port of the component it
/// is associated with as a whole, if any.
fn bound_locals(ports: &[Slot]) -> Vec<Option<usize>> {
    ports
        .iter()
        .map(|s| match s {
            Slot::Local(i) => Some(*i),
            _ => None,
        })
        .collect()
}

/// The component `key` with the locals of an instance of it, not bound.
fn component(key: &DeclKey, locals: &Locals) -> Component {
    let other = || super::block::Generic::Other;
    let unknown = || Err(crate::eval::Stop::NotStatic(crate::eval::Why::Unsupported));
    Component {
        key: key.clone(),
        generics: locals
            .generics
            .iter()
            .map(|l| (l.key.clone(), l.generic.clone().unwrap_or_else(other)))
            .collect(),
        ports: locals
            .ports
            .iter()
            .map(|l| (l.key.clone(), l.port.clone().unwrap_or_else(unknown)))
            .collect(),
        types: locals.types.clone(),
        bound: Arc::default(),
        bound_generics: Arc::default(),
    }
}

/// How the slots of a binding associate the formals of a design entity,
/// with the actuals in `others` that are no local.
fn associated(slots: &[Slot], others: &[Option<(UnitSource, ExprId)>]) -> Arc<[BoundPort]> {
    let of = |(i, s): (usize, &Slot)| match s {
        Slot::Open => BoundPort::Open,
        Slot::Local(i) => BoundPort::Local(*i as u32),
        Slot::Whole(_) | Slot::Inertial(_) | Slot::Parts => {
            BoundPort::Other(others.get(i).copied().flatten())
        }
    };
    slots.iter().enumerate().map(of).collect()
}

/// The component `c` bound to a design entity with ports associated so,
/// with the actuals in `others` that are no local, and with generics.
fn bound(
    c: &Component,
    ports: &[Slot],
    others: &[Option<(UnitSource, ExprId)>],
    generics: Arc<[BoundPort]>,
) -> Component {
    Component {
        bound: associated(ports, others),
        bound_generics: generics,
        ..c.clone()
    }
}
