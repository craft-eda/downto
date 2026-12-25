//! The instances of a unit with their associations, and the expressions
//! these are made of: names of objects and values (LRM 6.5.7, 7.3.3, 8).
use super::block::{Formals, default_value};
use super::*;
use crate::elab::{BoundPort, Child, ChildKind, Component, Slot};
use crate::hir::{Actual as HirActual, Assoc, Expr as HirExpr, StmtKind};
use crate::infer::Via;

/// A name of an object being lowered, from the inside out.
struct Named {
    expr: ExprId,
    /// The subtype of the object it denotes so far.
    ty: Known<TypeId>,
}

/// What has the generics and ports that the maps of a statement associate.
pub(super) struct Receiver<'s> {
    pub generics: &'s [(DeclKey, elab::Generic)],
    pub ports: &'s [(DeclKey, Result<Sub, Stop>)],
    /// Where they are declared, unless `component` stands between.
    pub region: (UnitSource, hir::RegionId),
    pub component: Option<&'s Component>,
    pub bindings: &'s [(Arena, Loc)],
}

impl Build<'_> {
    /// The component instantiation statement `c`, bound to a design entity
    /// that is the instance `kid` of the walk, or to none (LRM 11.7).
    pub(super) fn instance(&mut self, c: &Child, kid: Option<u32>, span: SpanId) -> R<()> {
        self.statement = Some(c.stmt);
        let maps = self.maps();
        let (generic_map, map) = match &maps.body.stmt(c.stmt).kind {
            StmtKind::Instance {
                generic_map,
                port_map,
                ..
            } => (generic_map.as_deref(), port_map.as_deref()),
            _ => (None, None),
        };
        let holder = format!("instance {}", c.label);
        let (binding, connections) = match &c.kind {
            ChildKind::Instance {
                header,
                component,
                configuration,
                ..
            } => {
                let of = Formals {
                    holder,
                    ports: self.formals(header.entity, hir::ItemTree::ROOT)?,
                    subs: &header.ports,
                };
                let connections = match component {
                    None => self.connections(&of, map)?,
                    Some(c) => self.bound_connections(&of, c, map, span)?,
                };
                let lacks = self.lacks(
                    &Receiver {
                        generics: &header.generics,
                        ports: &header.ports,
                        region: (header.entity, hir::ItemTree::ROOT),
                        component: component.as_ref(),
                        bindings: &c.bindings,
                    },
                    generic_map,
                    map,
                )?;
                let component = match component {
                    Some(c) => Some(self.declaration(&c.key)?),
                    None => None,
                };
                let configuration = match configuration {
                    Some(u) => Some(self.container(&Container::Unit(*u))?),
                    None => None,
                };
                let Some(kid) = kid else {
                    return broken(format!("instance {} is of no design entity", c.label));
                };
                let unit = ChildId(self.kids.len() as u32);
                self.kids.push(kid);
                self.given.push(Given {
                    arena: self.statement_arena(),
                    stmt: c.stmt,
                    lacks,
                });
                let binding = Binding::Unit {
                    unit,
                    component,
                    configuration,
                };
                (binding, connections)
            }
            ChildKind::Unbound { component } => {
                let of = Formals {
                    holder,
                    ports: self.component_ports(component)?,
                    subs: &component.ports,
                };
                (
                    self.black_box(component, generic_map, map)?,
                    self.connections(&of, map)?,
                )
            }
            _ => return broken(format!("instance {} is not elaborated", c.label)),
        };
        self.statement = None;
        self.instances.push(model::Instance {
            label: c.label.clone(),
            region: self.region,
            binding,
            connections,
            span,
        });
        Ok(())
    }

    /// The actuals the maps of a statement associate with the generics and
    /// ports that a region of a unit declares.
    fn actuals_of(
        &mut self,
        (unit, region): (UnitSource, hir::RegionId),
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
    ) -> FastMap<DeclKey, hir::ExprId> {
        let maps = self.maps();
        let s = self.source(unit);
        let mut out = FastMap::default();
        for (list, map) in [
            (hir::ListKind::Generic, generic_map),
            (hir::ListKind::Port, port_map),
        ] {
            let formals = elab::interface(&s.tree, &s.table, region, list);
            let slots = maps.associate(&formals, map);
            for ((_, k), slot) in formals.into_iter().zip(slots) {
                if let Slot::Whole(x) | Slot::Inertial(x) = slot {
                    out.insert(k, x);
                }
            }
        }
        out
    }

    /// The generics and ports a statement does not give the unit or block
    /// `h`, with what gives them: the actual, or the generic or port of the
    /// component.
    pub(super) fn lacks(
        &mut self,
        h: &Receiver<'_>,
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
    ) -> R<Vec<Lack>> {
        let lacks = |g: &elab::Generic| match g {
            elab::Generic::Value(Err(stop)) => Some(*stop),
            elab::Generic::Other => Some(Stop::NotStatic(Why::Typing)),
            _ => None,
        };
        let known = h.generics.iter().all(|(_, g)| lacks(g).is_none())
            && h.ports.iter().all(|(_, s)| s.is_ok());
        if known {
            return Ok(Vec::new());
        }
        let (unit, region) = match h.component {
            None => h.region,
            Some(c) => {
                let key = c.key.uninstantiated();
                let (source, d) = self.declaration_of(&key)?;
                match source.tree.decl(d).region {
                    Some(r) => (key.arena.unit(), r),
                    None => return broken(format!("component {} has no declarations", key.name)),
                }
            }
        };
        let maps = self.maps();
        let s = self.source(unit);
        let mut out = Vec::new();
        for (list, map) in [
            (hir::ListKind::Generic, generic_map),
            (hir::ListKind::Port, port_map),
        ] {
            let formals = elab::interface(&s.tree, &s.table, region, list);
            let slots = maps.associate(&formals, map);
            let whole = || -> Vec<hir::ExprId> {
                let list = map.into_iter().flatten();
                let of = |a: &Assoc| match a.actual {
                    HirActual::Expr(x) | HirActual::Inertial(x) => Some(x),
                    _ => None,
                };
                list.flat_map(|a| a.formal.into_iter().chain(of(a)))
                    .collect()
            };
            let position: FastMap<&Name, usize> = (0..)
                .zip(&formals)
                .map(|(i, (_, k))| (&k.name, i))
                .collect();
            let mut lack = |key: &DeclKey, stop: Stop| {
                let i = position.get(&key.name).copied();
                let from = match i.map(|i| (slots[i], &formals[i].1)) {
                    Some((Slot::Whole(x) | Slot::Inertial(x), _)) => Some(Origin::Actual(x)),
                    Some((_, k)) if h.component.is_some() => Some(Origin::Local(k.clone())),
                    _ => None,
                };
                out.push(Lack {
                    key: key.clone(),
                    stop,
                    from,
                    map: whole(),
                    bindings: h.bindings.to_vec(),
                });
            };
            match list {
                hir::ListKind::Generic => {
                    for (k, g) in h.generics.iter() {
                        if let Some(stop) = lacks(g) {
                            lack(k, stop);
                        }
                    }
                }
                _ => {
                    for (k, s) in h.ports.iter() {
                        if let Err(stop) = s {
                            lack(k, *stop);
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    /// The gap where the expression `x` of a port map, or of a guard
    /// condition, has no value.
    fn read(&self, arena: Arena, x: hir::ExprId, stop: Stop) -> Gap {
        Gap::Read {
            at: vec![(arena, Loc::Expr(x))],
            within: self.statement.filter(|_| arena == self.statement_arena()),
            stop,
        }
    }

    /// The formal ports of a component.
    fn component_ports(&mut self, c: &Component) -> R<Vec<(DeclId, DeclKey)>> {
        let key = c.key.uninstantiated();
        let (source, d) = self.declaration_of(&key)?;
        match source.tree.decl(d).region {
            Some(r) => self.formals(key.arena.unit(), r),
            None => broken(format!("component {} has no declarations", key.name)),
        }
    }

    /// The generics and ports of a component bound to no design entity (LRM
    /// 7.3.3, 14.5.4).
    fn black_box(
        &mut self,
        c: &Component,
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
    ) -> R<Binding> {
        let component = self.declaration(&c.key)?;
        let outer = std::mem::replace(&mut self.scope, c.types.clone());
        let key = c.key.uninstantiated();
        let (source, d) = self.declaration_of(&key)?;
        if let Some(r) = source.tree.decl(d).region {
            let actuals = self.actuals_of((key.arena.unit(), r), generic_map, port_map);
            self.actuals = Some(actuals);
        }
        self.seen = c.key.instance.clone().map(|i| (c.key.arena, i));
        let known = self.packages.clone();
        for (k, g) in c.generics.iter() {
            if let elab::Generic::Package(p) = g {
                self.name_package(k, p);
            }
        }
        let mut generics = Vec::with_capacity(c.generics.len());
        for (k, g) in c.generics.iter() {
            generics.push(self.black_box_generic(k, g)?);
        }
        let mut ports = Vec::with_capacity(c.ports.len());
        for (i, (k, s)) in c.ports.iter().enumerate() {
            let span = self.span(k);
            let what = format!("port {} of component {}", k.name, c.key.name);
            let sub = s.as_ref().map_err(|e| *e);
            let (ty, _) = self.signal(k, &what, sub, span)?;
            let (source, d) = self.declaration_of(&k.uninstantiated())?;
            let DeclKind::InterfaceObject { mode, .. } = source.tree.decl(d).kind else {
                return broken(format!("{what} is no port"));
            };
            let default = self.local_default(c, i, &ty, span)?;
            ports.push(BlackBoxPort {
                name: k.name.clone(),
                mode: mode.into(),
                ty,
                default,
                span,
            });
        }
        self.packages = known;
        self.scope = outer;
        self.seen = None;
        self.actuals = None;
        Ok(Binding::BlackBox {
            component,
            generics,
            ports,
        })
    }

    fn black_box_generic(&mut self, key: &DeclKey, g: &elab::Generic) -> R<BlackBoxGeneric> {
        let span = self.span(key);
        let (source, d) = self.declaration_of(&key.uninstantiated())?;
        let class = class_word(&source.tree.decl(d).kind);
        let kind = match (self.actual_of(key, g)?, class) {
            (Actual::Value(v), _) => {
                let what = format!("generic {}", key.name);
                let (ty, value) = self.value_of(key, &what, v, span)?;
                BlackBoxGenericKind::Constant { ty, value }
            }
            (Actual::Type(s, a), _) => {
                BlackBoxGenericKind::Type(self.actual_type(key, s, *a, span)?)
            }
            (Actual::Subprogram(s), _) => {
                BlackBoxGenericKind::Subprogram(Known::Known(self.subprogram_actual(s)?))
            }
            (Actual::Package(eval::PackageActual::Named(c)), _) => {
                BlackBoxGenericKind::Package(Known::Known(self.container(c)?))
            }
            (Actual::Package(eval::PackageActual::Elaborated(p)), _) => match p.site() {
                Some(c) => BlackBoxGenericKind::Package(Known::Known(self.container(c)?)),
                None => return broken(format!("generic package {} is no instance", key.name)),
            },
            (Actual::NotElaborated, Some(class)) => {
                let u = self.not_elaborated(class, key, span);
                match class {
                    "type" => BlackBoxGenericKind::Type(Known::Unknown(u)),
                    "package" => BlackBoxGenericKind::Package(Known::Unknown(u)),
                    _ => BlackBoxGenericKind::Subprogram(Known::Unknown(u)),
                }
            }
            (Actual::NotElaborated, None) => {
                return broken(format!("generic {} has no value", key.name));
            }
        };
        Ok(BlackBoxGeneric {
            name: key.name.clone(),
            kind,
            span,
        })
    }

    /// The value of the default expression of the port at `i` of the
    /// component `c`, whose subtype is `ty`; none when it has none.
    fn local_default(
        &mut self,
        c: &Component,
        i: usize,
        ty: &Known<TypeId>,
        span: SpanId,
    ) -> R<Option<Known<Value>>> {
        let (key, sub) = &c.ports[i];
        let (source, d) = self.declaration_of(&key.uninstantiated())?;
        let linkage = matches!(
            source.tree.decl(d).kind,
            DeclKind::InterfaceObject {
                mode: hir::Mode::Linkage,
                ..
            }
        );
        let Some(DeclData::Object { init: Some(x), .. }) = source.data.decls.get(d.0 as usize)
        else {
            return Ok(None);
        };
        if linkage {
            return Ok(None);
        }
        let sub = match (sub, ty) {
            (Ok(s), _) => s,
            (Err(_), Known::Unknown(u)) => return Ok(Some(Known::Unknown(*u))),
            (Err(_), _) => return broken(format!("port {} has no subtype", key.name)),
        };
        let open = self.indication(key).is_some_and(|d| {
            let mut of_key = |k: &DeclKey| ty::decl_type(self.db, self.project, k);
            ty::fully_constrained(&d, &mut of_key) == Some(false)
        });
        let v = match self.replay()?.component(c) {
            Some(ev) => {
                let v = default_value(ev, *x, sub, open);
                ev.take_issues();
                v
            }
            None => Err(Stop::NotStatic(Why::Instance)),
        };
        let what = format!("port {} of component {}", key.name, c.key.name);
        Ok(Some(self.initial_value(key, &what, "default", v, span)?))
    }

    /// The associations of the ports `of` with the port map `map` of a
    /// statement (LRM 6.5.7.1).
    pub(super) fn connections(
        &mut self,
        of: &Formals<'_>,
        map: Option<&[Assoc]>,
    ) -> R<Vec<Connection>> {
        if of.subs.len() != of.ports.len() {
            return broken(format!("the ports of {} are not all elaborated", of.holder));
        }
        let slots = self.maps().associate(&of.ports, map);
        let mut out = Vec::with_capacity(slots.len());
        for (i, slot) in slots.into_iter().enumerate() {
            let what = actual_of(&of.ports[i].1, &of.holder);
            let formal = (&of.ports[i].1, of.subs[i].1.as_ref().ok());
            let actual = self.slot(slot, map, formal, &what)?;
            out.push(connection(i, actual));
        }
        Ok(out)
    }

    /// The associations of the ports `of` a design entity with the actuals
    /// of an instance of the component `c` bound to it: through the port map
    /// of the binding and then that of the instance (LRM 11.7.2).
    fn bound_connections(
        &mut self,
        of: &Formals<'_>,
        c: &Component,
        map: Option<&[Assoc]>,
        span: SpanId,
    ) -> R<Vec<Connection>> {
        let locals = self.component_ports(c)?;
        if c.bound.len() != of.ports.len() || locals.len() != c.ports.len() {
            return broken(format!("the ports of {} are not all associated", of.holder));
        }
        let slots = self.maps().associate(&locals, map);
        let mut out = Vec::with_capacity(of.ports.len());
        for (i, b) in c.bound.iter().enumerate() {
            let formal = &of.ports[i].1;
            let what = actual_of(formal, &of.holder);
            let actual = match b {
                BoundPort::Open => None,
                BoundPort::Other(None) => {
                    let gap = Gap::Unsupported(
                        "is not lowered where a binding associates parts of the port or a conversion of it",
                    );
                    Some(self.unknown_expr(gap, what, span))
                }
                BoundPort::Other(Some((unit, x))) => {
                    let gap = Gap::Binding {
                        arena: Arena::Unit(*unit),
                        at: Loc::Expr(*x),
                    };
                    Some(self.unknown_expr(gap, what, span))
                }
                BoundPort::Local(j) => {
                    let j = *j as usize;
                    match (slots.get(j), locals.get(j)) {
                        (Some(Slot::Open), Some((_, local))) => {
                            self.open_local(c, j, local, span)?
                        }
                        (Some(slot), Some((_, local))) => {
                            let formal = (local, c.ports[j].1.as_ref().ok());
                            self.slot(*slot, map, formal, &what)?
                        }
                        _ => return broken(format!("{what} is no port of the component")),
                    }
                }
            };
            out.push(connection(i, actual));
        }
        Ok(out)
    }

    /// The value a port of mode in of a component has when an instance leaves
    /// it open: that of its default (LRM 6.5.6.3).
    fn open_local(
        &mut self,
        c: &Component,
        j: usize,
        local: &DeclKey,
        span: SpanId,
    ) -> R<Option<ExprId>> {
        let (source, d) = self.declaration_of(local)?;
        if !matches!(
            source.tree.decl(d).kind,
            DeclKind::InterfaceObject {
                mode: hir::Mode::In,
                default: true,
                ..
            }
        ) {
            return Ok(None);
        }
        let (key, sub) = &c.ports[j];
        let what = format!("port {} of component {}", key.name, c.key.name);
        let sub = sub.as_ref().map_err(|e| *e);
        let ty = self
            .within(c.types.clone(), |b| b.signal(key, &what, sub, span))?
            .0;
        let value = self.local_default(c, j, &ty, span)?;
        Ok(value.map(|v| match v {
            Known::Known(v) => self.expr(ty, ExprKind::Value(v), span),
            Known::Unknown(u) => self.expr(ty, ExprKind::Unknown(u), span),
        }))
    }

    /// The actual a slot of an association gives the port `formal`.
    fn slot(
        &mut self,
        slot: Slot,
        map: Option<&[Assoc]>,
        (formal, sub): (&DeclKey, Option<&Sub>),
        what: &str,
    ) -> R<Option<ExprId>> {
        Ok(match slot {
            Slot::Open => None,
            Slot::Whole(x) | Slot::Inertial(x) => Some(self.actual(x, sub, what)?),
            Slot::Parts => {
                let maps = self.maps();
                let Some(x) = map.and_then(|m| maps.formal_part(formal, m)) else {
                    return broken(format!("{what} is of no association"));
                };
                let span = self.at(Place::Expr(self.statement_arena(), x));
                let gap = Gap::Unsupported(
                    "is not lowered where the parts of the port or a conversion of it are associated",
                );
                Some(self.unknown_expr(gap, what.to_owned(), span))
            }
            Slot::Local(_) => return broken(format!("{what} is a port of a component")),
        })
    }

    pub(super) fn expr(&mut self, ty: Known<TypeId>, kind: ExprKind, span: SpanId) -> ExprId {
        self.exprs.push(Expr { ty, kind, span });
        ExprId((self.exprs.len() - 1) as u32)
    }

    fn unknown_expr(&mut self, gap: Gap, what: String, span: SpanId) -> ExprId {
        let u = self.unknown(gap, what, span);
        self.expr(Known::Unknown(u), ExprKind::Unknown(u), span)
    }

    /// The expression `x` of the statements of the architecture: the name of
    /// an object, or the value of an expression that has one, which belongs
    /// to the subtype `sub` of the port it is the actual of.
    pub(super) fn actual(&mut self, x: hir::ExprId, sub: Option<&Sub>, what: &str) -> R<ExprId> {
        let (db, project) = (self.db, self.project);
        let arena = self.statement_arena();
        let span = self.at(Place::Expr(arena, x));
        let ev = self.replay()?.ev(arena);
        let object = match ev.is_typed(x) {
            true => ev.actual_sub(x),
            false => Err(Stop::NotStatic(Why::Typing)),
        };
        ev.take_issues();
        // A whole composite constant is named, so that its value is there
        // once.
        let (root, links) = ev.parts(x);
        let composite = |t: Ty| {
            matches!(
                ty::type_def(db, project, &t).map(|d| d.kind),
                Some(ty::TypeKind::Array { .. } | ty::TypeKind::Record { .. })
            )
        };
        let constant = |k: DeclKey| {
            matches!(
                ty::decl_kind(db, &k),
                Some(
                    DeclKind::Constant { .. }
                        | DeclKind::InterfaceObject {
                            class: hir::ObjectClass::Constant,
                            ..
                        }
                )
            )
        };
        // An alias a package declares, which has no subtype of its own there.
        let alias = |k: DeclKey| {
            matches!(ty::decl_kind(db, &k), Some(DeclKind::Alias { .. }))
                && eval::library_key(db, &k)
                && matches!(
                    ty::decl_type(db, project, &k),
                    DeclTy::Alias(AliasTy::Object(_))
                )
        };
        let aliased = ev.fact_via(root) == Some(Via::Value) && ev.denotes(root).is_some_and(alias);
        let whole = links.is_empty()
            && ev.fact_via(root) == Some(Via::Value)
            && ev.type_of(root).is_some_and(composite)
            && ev.denotes(root).is_some_and(constant);
        match object {
            Ok(Some(_)) => self.name(arena, x, what, span),
            Ok(None) if whole => self.name(arena, x, what, span),
            Ok(None) if aliased => {
                let value = self.replay()?.ev(arena).expr_in(x, sub);
                match value {
                    Err(Stop::NotStatic(Why::Object)) => self.name(arena, x, what, span),
                    _ => self.value_expr(arena, x, sub, what, span),
                }
            }
            Ok(None) => self.value_expr(arena, x, sub, what, span),
            Err(stop) => {
                let gap = self.read(arena, x, stop);
                Ok(self.unknown_expr(gap, what.to_owned(), span))
            }
        }
    }

    /// The value of the expression `x`, of a declaration or a statement, in
    /// the block being lowered.
    pub(super) fn constant_expr(&mut self, key: &DeclKey, x: hir::ExprId, what: &str) -> R<ExprId> {
        let span = self.at(Place::Expr(key.arena, x));
        if key.instance.is_some() {
            let gap = Gap::Unsupported("is not lowered in a package instance");
            return Ok(self.unknown_expr(gap, what.to_owned(), span));
        }
        self.value_expr(key.arena, x, None, what, span)
    }

    /// The value of `x` as one of the subtype `sub`, or of its own type.
    fn value_expr(
        &mut self,
        arena: Arena,
        x: hir::ExprId,
        sub: Option<&Sub>,
        what: &str,
        span: SpanId,
    ) -> R<ExprId> {
        let ev = self.replay()?.ev(arena);
        let ty = ev.type_of(x);
        let sub = match (sub, &ty) {
            (Some(s), _) => Ok(s.clone()),
            (None, Some(t)) => ev.first_subtype(t),
            (None, None) => Err(Stop::NotStatic(Why::Typing)),
        };
        let found = sub.and_then(|s| {
            let v = ev.expr_in(x, Some(&s))?;
            ev.convert_to(x, v, &s)
        });
        ev.take_issues();
        let known = found.and_then(|(v, s)| match value(&v) {
            Some(known) => Ok((known, constrained(&s, &v))),
            None => Err(Stop::NotStatic(Why::Unsupported)),
        });
        match (known, ty) {
            (Ok((v, s)), Some(t)) => {
                let mut holder = Holder::new(what, span);
                holder.gap = Gap::Unsupported(NO_ELEMENT);
                let ty = self.subtype(&s, &Subtype::of(t), &mut holder)?;
                Ok(self.expr(ty, ExprKind::Value(v), span))
            }
            (Err(stop), _) => {
                let gap = match stop {
                    // What it reads has no value before the design runs.
                    Stop::NotStatic(Why::Object) => {
                        Gap::Unsupported("is an expression of signals, which is not lowered")
                    }
                    stop => self.read(arena, x, stop),
                };
                Ok(self.unknown_expr(gap, what.to_owned(), span))
            }
            (Ok(_), None) => broken(format!("{what} has a value and no type")),
        }
    }

    /// The name `x` of an object or of a part of one (LRM 8), through the
    /// aliases it names (LRM 6.6.2). Each alias stands after what it names,
    /// so the names end.
    fn name(&mut self, arena: Arena, x: hir::ExprId, what: &str, span: SpanId) -> R<ExprId> {
        // The names whose prefix is an alias, the outermost first: the parts
        // each names and the alias.
        let mut aliases: Vec<(Arena, Vec<hir::ExprId>, DeclKey)> = Vec::new();
        let (mut arena, mut x) = (arena, x);
        let (key, links) = loop {
            let ev = self.replay()?.ev(arena);
            let (root, links) = ev.parts(x);
            if matches!(ev.expr_of(root), HirExpr::External { .. }) {
                let gap = Gap::Unsupported("is an external name, which is not lowered");
                return Ok(self.unknown_expr(gap, what.to_owned(), span));
            }
            let Some(key) = ev.denotes(root) else {
                return broken(format!("{what} is the name of no object"));
            };
            if !matches!(ty::decl_kind(self.db, &key), Some(DeclKind::Alias { .. })) {
                break (key, links);
            }
            if key.instance.is_some() {
                let gap =
                    Gap::Unsupported("is an alias of a package instance, which is not followed");
                return Ok(self.unknown_expr(gap, what.to_owned(), span));
            }
            let (source, d) = self.declaration_of(&key)?;
            let Some(DeclData::Alias { target, .. }) = source.data.decls.get(d.0 as usize) else {
                return broken(format!("alias {} names nothing", key.name));
            };
            aliases.push((arena, links, key.clone()));
            (arena, x) = (key.arena, *target);
        };
        let mut n = self.object_name(&key, span)?;
        for l in links {
            n = match self.part(arena, l, n, what, span)? {
                Ok(n) => n,
                Err(e) => return Ok(e),
            };
        }
        while let Some((arena, links, alias)) = aliases.pop() {
            n = self.view(&alias, n, what, span)?;
            for l in links {
                n = match self.part(arena, l, n, what, span)? {
                    Ok(n) => n,
                    Err(e) => return Ok(e),
                };
            }
        }
        Ok(n.expr)
    }

    /// The name of the whole object `key`.
    fn object_name(&mut self, key: &DeclKey, span: SpanId) -> R<Named> {
        let (ty, kind) = match self.named.get(key) {
            Some(&o) => (self.objects[o.index()].ty, ExprKind::Object(o)),
            None => {
                let g = self.global(key)?;
                (self.globals[g.index()].ty, ExprKind::Global(g))
            }
        };
        let expr = self.expr(ty, kind, span);
        Ok(Named { expr, ty })
    }

    /// The entry of an object outside the unit: of a package, or of the
    /// package instance a generic package denotes.
    fn global(&mut self, key: &DeclKey) -> R<GlobalId> {
        let canonical = key.instance.as_ref().and_then(|i| {
            let Container::Decl(c) = &i.container else {
                return None;
            };
            let site = self.packages.get(c)?;
            let outside = match site {
                Container::Unit(_) => true,
                Container::Decl(k) => eval::library_key(self.db, k),
            };
            outside.then(|| DeclKey {
                instance: Some(Arc::new(Instance::new(site.clone(), i.depth))),
                ..key.clone()
            })
        });
        let through = canonical.is_none() && key.instance.is_some();
        let key = canonical.as_ref().unwrap_or(key);
        if let Some(&g) = self.global.get(key) {
            return Ok(g);
        }
        if !through && !eval::library_key(self.db, key) {
            return broken(format!("the object {} is not of the unit", key.name));
        }
        let Some(kind) = ty::decl_kind(self.db, key) else {
            return broken(format!("the object {} is not declared", key.name));
        };
        let origin = GlobalOrigin::Package(self.declaration(key)?);
        let span = self.span(key);
        let d = self.describe(key, &kind, None, span)?;
        let id = GlobalId(self.globals.len() as u32);
        self.globals.push(Global {
            origin,
            kind: d.kind,
            ty: d.ty,
            init: d.init,
            span,
        });
        self.global.insert(key.clone(), id);
        Ok(id)
    }

    /// The object `n` as the alias `key` views it: with the index ranges of
    /// the alias where these differ (LRM 6.6.2).
    fn view(&mut self, key: &DeclKey, n: Named, what: &str, span: SpanId) -> R<Named> {
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        let sub = match ev.env_alias(key) {
            Some(s) => Ok(s),
            None => match ev.decl_value(key) {
                DeclVal::Constant(c) => c.map(|c| c.sub),
                DeclVal::Object(s) => s,
                _ => Err(Stop::NotStatic(Why::Alias)),
            },
        };
        // An alias of a package: elaboration views no object with it.
        let sub = match sub {
            Err(Stop::NotStatic(Why::Alias)) => {
                let (source, d) = self.declaration_of(key)?;
                match source.data.decls.get(d.0 as usize) {
                    Some(DeclData::Alias {
                        subtype: Some(x), ..
                    }) => self
                        .evaluate(key, |ev| ev.indication(*x))?
                        .unwrap_or(Err(Stop::NotStatic(Why::Instance))),
                    // It has the subtype of the object (LRM 6.6.2).
                    _ => return Ok(n),
                }
            }
            sub => sub,
        };
        let d = match ty::decl_type(self.db, self.project, key) {
            DeclTy::Alias(AliasTy::Object(s)) => s,
            _ => return broken(format!("alias {} is of no object", key.name)),
        };
        let ty = match sub {
            Ok(s) => self.subtype(&s, &d, &mut Holder::new(what, span))?,
            Err(stop) => {
                let gap = self.stopped(key, stop, false);
                let what = format!("the subtype of alias {}", key.name);
                Known::Unknown(self.unknown(gap, what, span))
            }
        };
        let shape = |b: &Self, t: &Known<TypeId>| match t {
            Known::Known(t) => match &b.types[t.index()].kind {
                TypeKind::Array { indexes, .. } => {
                    Some(indexes.iter().map(|i| i.range).collect::<Vec<_>>())
                }
                _ => None,
            },
            Known::Unknown(_) => None,
        };
        if matches!(ty, Known::Known(_)) && shape(self, &ty) == shape(self, &n.ty) {
            return Ok(n);
        }
        let expr = self.expr(ty, ExprKind::Convert(n.expr), span);
        Ok(Named { expr, ty })
    }

    /// The part of the object `n` that the element, slice or record element
    /// `l` names, or the unknown expression in its place.
    fn part(
        &mut self,
        arena: Arena,
        l: hir::ExprId,
        n: Named,
        what: &str,
        span: SpanId,
    ) -> R<Result<Named, ExprId>> {
        let base = match n.ty {
            Known::Known(t) => self.types[t.index()].clone(),
            Known::Unknown(u) => {
                return Ok(Err(self.expr(n.ty, ExprKind::Unknown(u), span)));
            }
        };
        let ev = self.replay()?.ev(arena);
        let args = match ev.expr_of(l) {
            HirExpr::Apply { args, .. } => args,
            _ => Vec::new(),
        };
        let args: Vec<hir::ExprId> = args
            .iter()
            .filter_map(|a| match a.actual {
                HirActual::Expr(x) => Some(x),
                _ => None,
            })
            .collect();
        match (ev.fact_via(l), &base.kind) {
            (Some(Via::Element(name)), TypeKind::Record { fields }) => {
                let Some(i) = fields.iter().position(|f| f.name == name) else {
                    return broken(format!("{what} names no element {name}"));
                };
                let ty = Known::Known(fields[i].ty);
                let kind = ExprKind::Field {
                    prefix: n.expr,
                    field: i as u32,
                };
                let expr = self.expr(ty, kind, span);
                Ok(Ok(Named { expr, ty }))
            }
            (Some(Via::Index), TypeKind::Array { indexes, element })
                if args.len() == indexes.len() =>
            {
                let values: Result<Vec<i64>, Stop> = args
                    .iter()
                    .map(|x| {
                        let v = ev.expr_in(*x, None)?;
                        v.int().ok_or(Stop::NotStatic(Why::Typing))
                    })
                    .collect();
                ev.take_issues();
                let values = match values {
                    Ok(v) => v,
                    Err(stop) => return Ok(Err(self.not_static(arena, l, stop, what, span))),
                };
                let mut list = Vec::with_capacity(values.len());
                for ((v, i), x) in values.into_iter().zip(indexes).zip(&args) {
                    let at = self.at(Place::Expr(arena, *x));
                    let v = ExprKind::Value(Value::Integer(v));
                    list.push(self.expr(Known::Known(i.ty), v, at));
                }
                let ty = Known::Known(*element);
                let kind = ExprKind::Index {
                    prefix: n.expr,
                    indexes: list,
                };
                let expr = self.expr(ty, kind, span);
                Ok(Ok(Named { expr, ty }))
            }
            (Some(Via::Slice), TypeKind::Array { indexes, element }) => {
                let ([index], [x]) = (indexes.as_slice(), args.as_slice()) else {
                    return broken(format!("{what} is a slice of an array of more dimensions"));
                };
                let bounds = ev.discrete_range(*x).and_then(|s| {
                    let bounds = s.range.bounds();
                    bounds.ok_or(Stop::NotStatic(Why::Typing))
                });
                ev.take_issues();
                let range = match bounds {
                    Ok(b) => range(&b),
                    Err(stop) => return Ok(Err(self.not_static(arena, l, stop, what, span))),
                };
                let ty = Known::Known(self.intern(Type {
                    base: base.base,
                    mark: None,
                    kind: TypeKind::Array {
                        indexes: vec![Index {
                            ty: index.ty,
                            range: IndexRange::Static(range),
                        }],
                        element: *element,
                    },
                }));
                let kind = ExprKind::Slice {
                    prefix: n.expr,
                    range: Bounds::Static(range),
                };
                let expr = self.expr(ty, kind, span);
                Ok(Ok(Named { expr, ty }))
            }
            _ => broken(format!("{what} names a part of an object that has none")),
        }
    }

    fn not_static(
        &mut self,
        arena: Arena,
        x: hir::ExprId,
        stop: Stop,
        what: &str,
        span: SpanId,
    ) -> ExprId {
        let gap = self.read(arena, x, stop);
        self.unknown_expr(gap, what.to_owned(), span)
    }
}

fn actual_of(port: &DeclKey, holder: &str) -> String {
    format!("the actual of port {} of {holder}", port.name)
}

/// The association of the whole port at `i`.
fn connection(i: usize, actual: Option<ExprId>) -> Connection {
    Connection {
        port: i as u32,
        part: Vec::new(),
        conversions: Vec::new(),
        actual,
    }
}
