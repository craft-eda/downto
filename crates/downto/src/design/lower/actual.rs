//! The instances of a unit with their associations, and the expressions
//! these are made of: names of objects and values (LRM 6.5.7, 7.3.3, 8).
use super::block::{Formals, MAX_PACKAGES, default_value};
use super::subprogram::{Shaped, UNINSTANTIATED};
use super::*;
use crate::elab::{BoundPort, Child, ChildKind, Component, Slot};
use crate::hir::{Actual as HirActual, Assoc, Expr as HirExpr, StmtKind};
use crate::infer::Via;

/// A name of an object being lowered, from the inside out.
#[derive(Clone, Copy)]
pub(super) struct Named {
    pub expr: ExprId,
    /// The subtype of the object it denotes so far.
    pub ty: Known<TypeId>,
}

/// What stands for the value of a port while the conversion of it in a formal
/// part is lowered, and what that conversion is found to be.
pub(super) struct PortValue {
    /// The formal designator.
    pub at: (Arena, hir::ExprId),
    pub named: Named,
    /// The shape of the last call.
    pub shaped: Option<Shaped>,
    pub converted: Option<Converted>,
}

/// A conversion, by what it is made of again.
pub(super) enum Converted {
    /// A call of `callee`, which gave `made`.
    Call {
        callee: SubActual,
        outside: bool,
        made: Callee,
        shaped: Option<Shaped>,
    },
    /// One to a subtype, with the index range of the operand where it takes
    /// that.
    Type(Sub, Subtype, Option<IndexRange>),
}

/// What has the generics and ports that the maps of a statement associate.
pub(super) struct Receiver<'s> {
    pub generics: &'s [(DeclKey, elab::Generic)],
    pub ports: &'s [(DeclKey, Result<Sub, Stop>)],
    /// What the generic types and those of generic packages denote.
    pub types: Option<&'s Arc<TypeScope>>,
    /// Where they are declared.
    pub region: (UnitSource, hir::RegionId),
}

/// The package instance that declares the component `c`, if one does, with
/// the arena of its declaration.
fn declared_in(c: &Component) -> Option<(Arena, Arc<Instance>)> {
    (c.key.instance.clone()).map(|i| (c.key.arena, i))
}

impl Build<'_> {
    /// The component instantiation statement `c`, bound to a design entity
    /// that is the instance `kid` of the walk, or to none (LRM 11.7).
    pub(super) fn instance(&mut self, c: &Child, kid: Option<u32>, span: SpanId) -> R<()> {
        let entry = self.open_maps(c, false);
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
                    types: header.types.as_ref(),
                    seen: None,
                };
                let connections = match component {
                    None => self.connections(&of, map)?,
                    Some(c) => self.bound_connections(&of, c, map, span)?,
                };
                let formals = Receiver {
                    generics: &header.generics,
                    ports: &header.ports,
                    types: header.types.as_ref(),
                    region: (header.entity, hir::ItemTree::ROOT),
                };
                let lacks = self.lacks(component.as_ref(), Some(&formals), generic_map, map)?;
                let tie = self.tie(header, component.as_ref(), &lacks)?;
                self.given[entry as usize].lacks = lacks;
                let component = match component {
                    Some(c) => Some(self.declaration(&c.key)?),
                    None => None,
                };
                let configuration = match configuration {
                    Some(u) => Some(self.container(&Container::Unit(*u))?),
                    None => None,
                };
                let Some(node) = kid else {
                    return broken(format!("instance {} is of no design entity", c.label));
                };
                let unit = ChildId(self.kids.len() as u32);
                self.kids.push(Kid {
                    node,
                    maps: entry,
                    tie,
                });
                let binding = Binding::Unit {
                    unit,
                    component,
                    configuration,
                };
                (binding, connections)
            }
            ChildKind::Unbound { component } => {
                let lacks = self.lacks(Some(component), None, generic_map, map)?;
                self.given[entry as usize].lacks = lacks;
                let of = Formals {
                    holder,
                    ports: self.component_ports(component)?,
                    subs: &component.ports,
                    types: component.types.as_ref(),
                    seen: declared_in(component),
                };
                (self.black_box(component)?, self.connections(&of, map)?)
            }
            _ => return broken(format!("instance {} is not elaborated", c.label)),
        };
        self.statement = None;
        let id = InstanceId(self.instances.len() as u32);
        self.labels(Some(&c.label), Attributed::Instance(id));
        self.give_associated(Site::Instance(id));
        self.instances.push(model::Instance {
            label: c.label.clone(),
            region: self.region,
            binding,
            connections,
            span,
        });
        Ok(())
    }

    /// Add the entry of the statement `c`, whose maps are being lowered, to
    /// the statements with maps.
    pub(super) fn open_maps(&mut self, c: &Child, block: bool) -> u32 {
        let entry = self.given.len() as u32;
        self.given.push(Given {
            arena: self.statement_arena(),
            stmt: c.stmt,
            within: self.within_statement(),
            block,
            lacks: Vec::new(),
        });
        self.statement = Some(entry);
        entry
    }

    /// The generics and ports the maps of a statement leave without a value
    /// or subtype: those of the component, if there is one, then those of
    /// the unit or block.
    pub(super) fn lacks(
        &mut self,
        component: Option<&Component>,
        h: Option<&Receiver<'_>>,
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
    ) -> R<Vec<Lack>> {
        let mut out = Vec::new();
        if let Some(c) = component {
            let key = c.key.uninstantiated();
            let (source, d) = self.declaration_of(&key)?;
            let Some(region) = source.tree().decl(d).region else {
                return broken(format!("component {} has no declarations", key.name));
            };
            let formals = Receiver {
                generics: &c.generics,
                ports: &c.ports,
                types: c.types.as_ref(),
                region: (key.arena.unit(), region),
            };
            self.lacks_of(&formals, generic_map, port_map, &mut out);
        }
        match (component, h) {
            (None, Some(h)) => self.lacks_of(h, generic_map, port_map, &mut out),
            (Some(c), Some(h)) => {
                // Through the binding. A formal it associates with nothing
                // has its default or an error where it is declared, and one
                // it associates by parts is not lowered.
                let from =
                    |b: Option<&BoundPort>, locals: &dyn Fn(usize) -> Option<DeclKey>| match b? {
                        BoundPort::Local(i) => Some(Origin::Local(locals(*i as usize)?)),
                        BoundPort::Other(Some((unit, x))) => Some(Origin::Binding(*unit, *x)),
                        BoundPort::Open | BoundPort::Other(None) => None,
                    };
                for (i, (k, g)) in h.generics.iter().enumerate() {
                    let local = |i: usize| c.generics.get(i).map(|(k, _)| k.clone());
                    if let Some(from) = from(c.bound_generics.get(i), &local) {
                        self.generic_lacks(k, g, h.types, &from, &mut out);
                    }
                }
                for (i, (k, s)) in h.ports.iter().enumerate() {
                    let local = |i: usize| c.ports.get(i).map(|(k, _)| k.clone());
                    if let Err(stop) = s
                        && let Some(from) = from(c.bound.get(i), &local)
                    {
                        out.push(Lack {
                            key: k.clone(),
                            stop: *stop,
                            from,
                        });
                    }
                }
            }
            (_, None) => {}
        }
        Ok(out)
    }

    /// Those of the formals `h` that the maps associate themselves.
    fn lacks_of(
        &mut self,
        h: &Receiver<'_>,
        generic_map: Option<&[Assoc]>,
        port_map: Option<&[Assoc]>,
        out: &mut Vec<Lack>,
    ) {
        let given = |g: &elab::Generic| match g {
            elab::Generic::Value(v) => v.is_ok(),
            elab::Generic::Package(_) | elab::Generic::Other => false,
            _ => true,
        };
        if h.generics.iter().all(|(_, g)| given(g)) && h.ports.iter().all(|(_, s)| s.is_ok()) {
            return;
        }
        let maps = self.maps();
        let (unit, region) = h.region;
        let s = self.source(Arena::Unit(unit));
        let associations = |list: hir::ListKind, map: Option<&[Assoc]>| {
            let formals = elab::interface(s.tree(), &s.table, region, list);
            let mut by = map.map_or_else(FastMap::default, |m| maps.by_formal(&formals, m));
            let ports = list == hir::ListKind::Port;
            let s = s.clone();
            move |k: &DeclKey| match by.remove(k) {
                Some(list) => Some(Origin::Map(list)),
                // The default has the reason itself.
                None if s
                    .table
                    .find(k)
                    .is_some_and(|d| has_default(&s.tree().decl(d).kind)) =>
                {
                    None
                }
                None => Some(Origin::Missing { ports }),
            }
        };
        let mut generics = associations(hir::ListKind::Generic, generic_map);
        let mut ports = associations(hir::ListKind::Port, port_map);
        for (k, g) in h.generics {
            if !given(g)
                && let Some(from) = generics(k)
            {
                self.generic_lacks(k, g, h.types, &from, out);
            }
        }
        for (k, s) in h.ports {
            if let Err(stop) = s
                && let Some(from) = ports(k)
            {
                out.push(Lack {
                    key: k.clone(),
                    stop: *stop,
                    from,
                });
            }
        }
    }

    /// What is not known of the generic `key`: of a generic package, each of
    /// the generics of the package it denotes.
    fn generic_lacks(
        &self,
        key: &DeclKey,
        g: &elab::Generic,
        types: Option<&Arc<TypeScope>>,
        from: &Origin,
        out: &mut Vec<Lack>,
    ) {
        let mut lack = |key: DeclKey, stop: Stop, from: Origin| out.push(Lack { key, stop, from });
        let first = match g {
            elab::Generic::Value(Err(stop)) => return lack(key.clone(), *stop, from.clone()),
            elab::Generic::Other => {
                return lack(key.clone(), Stop::NotStatic(Why::Typing), from.clone());
            }
            elab::Generic::Package(p) => p.clone(),
            _ => return,
        };
        // Nesting ends with that of the declarations.
        let mut todo = vec![(key.clone(), first, from.clone())];
        while let Some((key, p, from)) = todo.pop() {
            let p = match p {
                eval::PackageActual::Elaborated(p) => p,
                eval::PackageActual::Named(c) | eval::PackageActual::Block(c, _) => {
                    for (k, stop, from) in self.library_lacks(&key, &c) {
                        lack(k, stop, from);
                    }
                    continue;
                }
            };
            let site = Container::Decl(key);
            let list = ty::instance_types(self.db, self.project, site.clone());
            let shape =
                (list.of.as_ref()).and_then(|of| ty::shape(self.db, self.project, &site, of));
            let (Some(shape), Some(actual)) = (shape, p.site()) else {
                continue;
            };
            let instance = Arc::new(Instance::new(site, shape.inst.depth));
            for f in &list.formals {
                let k = DeclKey {
                    instance: Some(instance.clone()),
                    ..f.key.clone()
                };
                let from = Origin::Package(Box::new(from.clone()), actual.clone(), f.key.clone());
                match (p.generic(self.db, &f.key), p.generic_package(&f.key)) {
                    (Some(DeclVal::Constant(Err(stop))), _) => lack(k, *stop, from),
                    (_, Some(p)) => todo.push((k, p, from)),
                    _ => {
                        let known = match f.kind {
                            DeclKind::InterfaceType => types.is_some_and(|s| s.get(&k).is_some()),
                            DeclKind::InterfaceSubprogram { .. } => {
                                types.is_some_and(|s| s.subprogram(&k).is_some())
                            }
                            _ => true,
                        };
                        if !known {
                            lack(k, Stop::NotStatic(Why::Typing), from);
                        }
                    }
                }
            }
        }
    }

    /// The generic constants without a value of the package instance `c`,
    /// whose values static evaluation gives, as the generic package `key`
    /// names them.
    fn library_lacks(&self, key: &DeclKey, c: &Container) -> Vec<(DeclKey, Stop, Origin)> {
        let (db, project) = (self.db, self.project);
        let info = eval::instance_info_query(db, project, c.clone());
        let mut out = Vec::new();
        if info
            .values
            .iter()
            .all(|(_, v)| !matches!(v, DeclVal::Constant(Err(_))))
        {
            return out;
        }
        let site = Container::Decl(key.clone());
        let types = ty::instance_types(db, project, site.clone());
        let Some(shape) = (types.of.as_ref()).and_then(|of| ty::shape(db, project, &site, of))
        else {
            return out;
        };
        let instance = Arc::new(Instance::new(site, shape.inst.depth));
        for f in &types.formals {
            let d = table(db, f.key.arena).find(&f.key);
            let value = info.values.iter().find(|(x, _)| Some(*x) == d);
            if let Some((_, DeclVal::Constant(Err(stop)))) = value {
                let k = DeclKey {
                    instance: Some(instance.clone()),
                    ..f.key.clone()
                };
                out.push((k, *stop, Origin::Library(c.clone(), f.key.clone())));
            }
        }
        out
    }

    /// What the unit of an instance depends on beside its content (DS-2).
    fn tie(&mut self, h: &Header, c: Option<&Component>, lacks: &[Lack]) -> R<Option<Tie>> {
        if lacks_differ(h, c, lacks) {
            return Ok(Some(Tie::Instance(self.kids.len() as u32)));
        }
        let types = h.types.as_ref();
        let mut deepest = None;
        let mut note = |depth: Option<usize>| deepest = deepest.max(depth);
        for (_, g) in h.generics.iter() {
            match g {
                elab::Generic::Subprogram(SubActual::Declared(k)) => note(self.local(k)),
                elab::Generic::Package(eval::PackageActual::Elaborated(p)) => {
                    if let Some(Container::Decl(k)) = p.site() {
                        note(self.local(k));
                    }
                }
                _ => {}
            }
        }
        for s in types.iter().flat_map(|t| t.subprograms()) {
            if let SubActual::Declared(k) = s {
                note(self.local(k));
            }
        }
        for a in types.iter().flat_map(|t| t.types()) {
            note(self.local_resolution(a)?);
        }
        let Some(depth) = deepest else {
            return Ok(None);
        };
        // The block around the statement at that depth.
        let mut around = vec![self.region];
        while let Some(r) = around.last().and_then(|r| self.regions[r.index()].parent) {
            around.push(r);
        }
        let at = around.len() - 1 - depth.min(around.len() - 1);
        Ok(Some(Tie::Block(around[at])))
    }

    /// How many blocks lie around the declaration `k` within the design
    /// entity that declares it; none for one of a package of a library. One
    /// of another design entity was handed down to this one, which depends
    /// on it as a whole.
    fn local(&self, k: &DeclKey) -> Option<usize> {
        let mut k = k;
        while let Some(i) = &k.instance {
            match &i.container {
                Container::Decl(c) => k = c,
                Container::Unit(_) => return None,
            }
        }
        let unit = k.arena.unit();
        let kind = resolve::unit_id(self.db, unit)?.kind;
        if !matches!(kind, UnitKind::Entity | UnitKind::Architecture) {
            return None;
        }
        let own = unit == self.arch || Some(unit) == self.entity;
        let blocks = k.region.iter().filter(|s| matches!(s, RegionSeg::Ast(_)));
        Some(if own { blocks.count() } else { 0 })
    }

    /// The same for the functions that resolve the signals of the subtype a
    /// generic type denotes.
    fn local_resolution(&mut self, a: &TypeActual) -> R<Option<usize>> {
        let mark = self.mark();
        let found = self.within(a.scope.clone(), |b| b.resolution(&a.subtype, 0))?;
        let mut functions = Vec::new();
        let mut todo: Vec<&Resolution> = found.iter().collect();
        while let Some(r) = todo.pop() {
            match r {
                Resolution::Function(f) => functions.push(self.declarations[f.index()].span),
                Resolution::Elements(r) => todo.push(r),
                Resolution::Fields(list) => todo.extend(list),
                Resolution::Unresolved | Resolution::Unknown(_) => {}
            }
        }
        let of = functions
            .iter()
            .filter_map(|s| match &self.places[s.index()] {
                Place::Decl(k) => self.local(k),
                _ => None,
            });
        let deepest = of.max();
        self.undo(&mark);
        Ok(deepest)
    }

    /// The gap where the expression `x` of a statement or declaration has
    /// no value.
    pub(super) fn read(
        &self,
        arena: Arena,
        x: hir::ExprId,
        stop: Stop,
        around: Option<Around>,
    ) -> Gap {
        Gap::Read {
            at: vec![(arena, Loc::Expr(x))],
            around,
            stop,
            limit: self.no_value(stop),
        }
    }

    /// The formal ports of a component.
    fn component_ports(&mut self, c: &Component) -> R<Vec<(DeclId, DeclKey)>> {
        let key = c.key.uninstantiated();
        let (source, d) = self.declaration_of(&key)?;
        match source.tree().decl(d).region {
            Some(r) => self.formals(key.arena.unit(), r),
            None => broken(format!("component {} has no declarations", key.name)),
        }
    }

    /// The generics and ports of a component bound to no design entity (LRM
    /// 7.3.3, 14.5.4).
    fn black_box(&mut self, c: &Component) -> R<Binding> {
        let component = self.declaration(&c.key)?;
        let outer = std::mem::replace(&mut self.scope, c.types.clone());
        self.component = self.statement;
        self.seen = declared_in(c);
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
            let ty = self.signal_type(k, &what, sub, span)?;
            let (source, d) = self.declaration_of(&k.uninstantiated())?;
            let DeclKind::InterfaceObject { mode, .. } = source.tree().decl(d).kind else {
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
        self.component = None;
        Ok(Binding::BlackBox {
            component,
            generics,
            ports,
        })
    }

    fn black_box_generic(&mut self, key: &DeclKey, g: &elab::Generic) -> R<BlackBoxGeneric> {
        let span = self.span(key);
        let (source, d) = self.declaration_of(&key.uninstantiated())?;
        let class = class_word(&source.tree().decl(d).kind);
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
            (
                Actual::Package(eval::PackageActual::Named(c) | eval::PackageActual::Block(c, _)),
                _,
            ) => BlackBoxGenericKind::Package(Known::Known(self.container(c)?)),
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
            // Declared as a signal, variable or file, which is an error.
            (Actual::NotElaborated, None) => {
                let what = format!("generic {}", key.name);
                let (ty, value) = self.value_of(key, &what, &Err(Stop::Failed), span)?;
                BlackBoxGenericKind::Constant { ty, value }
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
            source.tree().decl(d).kind,
            DeclKind::InterfaceObject {
                mode: hir::Mode::Linkage,
                ..
            }
        );
        let Some(DeclData::Object { init: Some(x), .. }) = source.data().get(d.0 as usize) else {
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
        let mut named = None;
        for (i, slot) in slots.into_iter().enumerate() {
            let what = actual_of(&of.ports[i].1, &of.holder);
            let sub = of.subs[i].1.as_ref().map_err(|e| *e);
            let port = (i, &of.ports[i].1, sub);
            let to = (of, (i, sub));
            self.slot(slot, (map, &mut named), port, to, &what, &mut out)?;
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
        let locals = Formals {
            holder: String::new(),
            ports: locals,
            subs: &c.ports,
            types: c.types.as_ref(),
            seen: declared_in(c),
        };
        let mut out = Vec::with_capacity(of.ports.len());
        let mut named = None;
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
                    match (slots.get(j), locals.ports.get(j)) {
                        (Some(Slot::Open), Some((_, local))) => {
                            self.open_local(c, j, local, span)?
                        }
                        (Some(slot), Some((_, local))) => {
                            let port = (j, local, c.ports[j].1.as_ref().map_err(|e| *e));
                            let to = (i, of.subs[i].1.as_ref().map_err(|e| *e));
                            let at = out.len();
                            let to = (&locals, to);
                            self.slot(*slot, (map, &mut named), port, to, &what, &mut out)?;
                            for at in at..out.len() {
                                self.note_local(&locals, local, at)?;
                            }
                            continue;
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
            source.tree().decl(d).kind,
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
        self.component = self.statement;
        let ty = self.within(c.types.clone(), |b| b.signal_type(key, &what, sub, span))?;
        let value = self.local_default(c, j, &ty, span)?;
        self.component = None;
        Ok(value.map(|v| match v {
            Known::Known(v) => self.expr(ty, ExprKind::Value(v), span),
            Known::Unknown(u) => self.expr(ty, ExprKind::Unknown(u), span),
        }))
    }

    /// The connections that a slot of an association with the port `formal` of
    /// the map at `at` gives the port `to` of the design entity, the same one
    /// or one bound to it as a whole.
    fn slot(
        &mut self,
        slot: Slot,
        (map, named): (Option<&[Assoc]>, &mut Option<elab::ByFormal>),
        (at, formal, sub): (usize, &DeclKey, Result<&Sub, Stop>),
        (of, (to, bound)): (&Formals<'_>, (usize, Result<&Sub, Stop>)),
        what: &str,
        out: &mut Vec<Connection>,
    ) -> R<()> {
        let actual = match slot {
            Slot::Open => None,
            Slot::Whole(x) | Slot::Inertial(x) => {
                let actual = match sub {
                    Ok(s) if self.other_lengths(x, formal, s, false)? => {
                        self.half_converted(x, what)
                    }
                    _ => self.actual(x, Some(formal), sub.ok(), what)?,
                };
                let source = (x, matches!(slot, Slot::Inertial(_)));
                self.note_actual(of, (formal, sub.ok()), source, actual, out.len())?;
                Some(actual)
            }
            Slot::Parts => {
                let Some(map) = map else {
                    return broken(format!("{what} is of no association"));
                };
                let maps = self.maps();
                let named = named.get_or_insert_with(|| maps.named(map));
                let list = named.get(formal).map_or(&[][..], Vec::as_slice);
                let Some(first) = list.first().and_then(|i| map[*i].formal) else {
                    return broken(format!("{what} is of no association"));
                };
                match self.parts((of, out.len()), map, (at, list), (formal, sub), bound, what)? {
                    Ok(pieces) => {
                        out.extend(pieces.into_iter().map(|(part, conversions, actual)| {
                            Connection {
                                port: to as u32,
                                part,
                                conversions,
                                actual: Some(actual),
                            }
                        }));
                        return Ok(());
                    }
                    // One unknown stands for all of them.
                    Err((mut at, stop)) => {
                        let arena = self.statement_arena();
                        at.push(first);
                        let gap = Gap::Read {
                            at: at.into_iter().map(|x| (arena, Loc::Expr(x))).collect(),
                            around: self
                                .statement
                                .map(|s| Around::Statement(s, Some(formal.clone()))),
                            stop,
                            limit: Some(PARTS),
                        };
                        let span = self.at_expr(arena, first, self.label);
                        Some(self.unknown_expr(gap, what.to_owned(), span))
                    }
                }
            }
            Slot::Local(_) => return broken(format!("{what} is a port of a component")),
        };
        out.push(connection(to, actual));
        Ok(())
    }

    /// The parts of the port `formal` of the subtype `sub` that the
    /// associations at `list` of the map are for, each as the part of the port
    /// of the subtype `bound` that matches it (LRM 6.5.7.1, 9.2.3), with the
    /// conversions of its formal part and its actual, in the order of the
    /// source. Where they are not known, the places that can say why.
    #[allow(clippy::type_complexity)]
    fn parts(
        &mut self,
        (of, first): (&Formals<'_>, usize),
        map: &[Assoc],
        (at, list): (usize, &[usize]),
        (formal, sub): (&DeclKey, Result<&Sub, Stop>),
        bound: Result<&Sub, Stop>,
        what: &str,
    ) -> R<Result<Vec<(Vec<Selector>, Vec<Conversion>, ExprId)>, (Vec<hir::ExprId>, Stop)>> {
        let arena = self.statement_arena();
        let maps = self.maps();
        // The formal and the actual part of an association.
        let sides = |i: &usize| {
            let actual = match map[*i].actual {
                HirActual::Expr(x) | HirActual::Inertial(x) => Some(x),
                _ => None,
            };
            map[*i].formal.into_iter().chain(actual)
        };
        let sub = match sub {
            Ok(s) => s,
            Err(stop) => {
                return Ok(Err((list.iter().flat_map(sides).collect(), stop)));
            }
        };
        let ev = self.replay()?.ev(arena);
        let found = maps.pieces(ev, map, (at, list), (formal, sub));
        ev.take_issues();
        let pieces = match found {
            Ok(p) => p,
            Err(f) => {
                let own = list.iter().filter(|i| map[**i].formal == Some(f.at));
                let own: Vec<_> = own.flat_map(sides).collect();
                let at = if own.is_empty() { vec![f.at] } else { own };
                return Ok(Err((at, f.stop)));
            }
        };
        let bound = match bound {
            Ok(b) => b,
            Err(stop) => return Ok(Err((Vec::new(), stop))),
        };
        let mut places = Vec::with_capacity(pieces.len());
        for (p, placed) in &pieces {
            match matching(&placed.path, sub, bound, p.converted) {
                Some(m) => places.push(m),
                None => return Ok(Err((vec![p.at], Stop::NotStatic(Why::Unsupported)))),
            }
        }
        let mut out = Vec::with_capacity(pieces.len());
        for ((p, placed), (part, shifted)) in pieces.into_iter().zip(places) {
            let mut conversions = Vec::new();
            let actual = match p.converted {
                _ if self.other_lengths(p.actual, formal, &placed.sub, p.converted)? => {
                    self.half_converted(p.actual, what)
                }
                false => self.actual(p.actual, Some(formal), Some(&placed.sub), what)?,
                true => match self.formal_conversion(arena, &p, &placed.sub, shifted, what)? {
                    Ok(list) => {
                        conversions = list;
                        self.actual(p.actual, Some(formal), None, what)?
                    }
                    Err(u) => {
                        let span = self.at_expr(arena, p.at, self.label);
                        self.expr(Known::Unknown(u), ExprKind::Unknown(u), span)
                    }
                },
            };
            if !p.converted {
                let source = (p.actual, p.inertial);
                let formal = (formal, Some(&placed.sub));
                self.note_actual(of, formal, source, actual, first + out.len())?;
            }
            out.push((part, conversions, actual));
        }
        Ok(Ok(out))
    }

    /// Whether a port that reads and drives its actual, or a part of it, of
    /// the subtype `sub` has a conversion in one direction alone, and the
    /// object in the actual part `x` has other lengths. Where the
    /// object has more elements, the text does not say what the other direction
    /// gives (LRM 6.5.7.1); where it has fewer, the association is an error
    /// that elaboration does not report (LRM 14.3.5).
    fn other_lengths(
        &mut self,
        x: hir::ExprId,
        formal: &DeclKey,
        sub: &Sub,
        formal_part: bool,
    ) -> R<bool> {
        if !matches!(sub, Sub::Array(_) | Sub::Record(_)) {
            return Ok(false);
        }
        let (source, d) = self.declaration_of(&formal.uninstantiated())?;
        let DeclKind::InterfaceObject {
            mode: hir::Mode::Inout | hir::Mode::Linkage,
            ..
        } = source.tree().decl(d).kind
        else {
            return Ok(false);
        };
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        if !ev.is_typed(x) {
            return Ok(false);
        }
        let converted = elab::converted_object(ev, x);
        let object = match (formal_part, converted) {
            (false, Some(s)) => Some(s),
            (true, None) => ev.actual_sub(x).ok().flatten(),
            _ => None,
        };
        ev.take_issues();
        Ok(object.is_some_and(|o| same_ranges(sub, &o).is_none()))
    }

    /// The actual of such an association.
    fn half_converted(&mut self, x: hir::ExprId, what: &str) -> ExprId {
        let span = self.at_expr(self.statement_arena(), x, self.label);
        let gap = Gap::Unsupported(
            "is not lowered where a conversion of one direction alone is between objects of other lengths",
        );
        self.unknown_expr(gap, what.to_owned(), span)
    }

    /// The conversions of the formal part of `p`, which is for a part of a
    /// port of the subtype `sub`, or why they are not known. With `shifted`
    /// the port that the value comes from has other index ranges, and takes
    /// those of `sub` before.
    fn formal_conversion(
        &mut self,
        arena: Arena,
        p: &elab::Piece,
        sub: &Sub,
        shifted: bool,
        what: &str,
    ) -> R<Result<Vec<Conversion>, UnknownId>> {
        let before = self.mark();
        let span = self.at_expr(arena, p.at, self.label);
        let Some(t) = self.replay()?.ev(arena).seen_type(p.designator) else {
            let stop = Stop::NotStatic(Why::Typing);
            return Ok(Err(self.not_static(arena, p.at, stop, what, span)));
        };
        let of = Subtype::of(t);
        let ty = match self.shown(sub, &of, what, span)? {
            Known::Known(t) => t,
            Known::Unknown(u) => return Ok(Err(self.undo_but(&before, u))),
        };
        // The conversion is lowered with an expression that stands for the
        // value of the port. That goes with all that was made for it, and what
        // the conversion is remains to be made again.
        let stands = ExprId(self.exprs.len() as u32);
        self.expr(Known::Known(ty), ExprKind::Convert(stands), span);
        self.port_value = Some(PortValue {
            at: (arena, p.designator),
            named: Named {
                expr: stands,
                ty: Known::Known(ty),
            },
            shaped: None,
            converted: None,
        });
        let lowered = self.tree(arena, p.at, None, what, span);
        let converted = self.port_value.take().and_then(|v| v.converted);
        let lowered = &self.exprs[lowered?.index()];
        let unknown = match (&lowered.kind, lowered.ty) {
            (&ExprKind::Unknown(u), _) | (_, Known::Unknown(u)) => Some(u),
            (ExprKind::Call(_) | ExprKind::Convert(_), _) => None,
            _ => return broken(format!("{what} has a formal part that converts nothing")),
        };
        if let Some(u) = unknown {
            return Ok(Err(self.undo_but(&before, u)));
        }
        let Some(converted) = converted else {
            return broken(format!("{what} has a formal part without a conversion"));
        };
        // Of a callee that is not lowered, the reason remains.
        let missing = match &converted {
            Converted::Call {
                made: Callee::Unknown(u),
                ..
            } => Some(self.undo_but(&before, *u)),
            _ => {
                self.undo(&before);
                None
            }
        };
        let label = self.label;
        let mut out = Vec::with_capacity(2);
        if shifted && let Known::Known(t) = self.shown(sub, &of, what, label)? {
            out.push(Conversion::Type(t));
        }
        out.push(match (converted, missing) {
            (Converted::Call { callee, .. }, Some(u)) => {
                if let SubActual::Declared(k) = &callee {
                    self.note_not_lowered(k, u);
                }
                Conversion::Function(Callee::Unknown(u))
            }
            (
                Converted::Call {
                    callee,
                    outside,
                    made,
                    shaped,
                },
                None,
            ) => {
                Conversion::Function(match (shaped, made) {
                    (Some(s), _) => Callee::Subprogram(self.shaped_callee(s)?),
                    // One that an expression before calls.
                    (None, made @ Callee::Subprogram(_)) => made,
                    (None, _) => self.callee((&callee, outside), &[], &[], label)?,
                })
            }
            (Converted::Type(s, d, range), _) => {
                match self.ranged_type(&s, &d, range, what, label)? {
                    Known::Known(t) => Conversion::Type(t),
                    Known::Unknown(_) => return broken(format!("{what} loses a type")),
                }
            }
        });
        Ok(Ok(out))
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
    /// to the subtype `sub` of the port `formal` it is the actual of.
    pub(super) fn actual(
        &mut self,
        x: hir::ExprId,
        formal: Option<&DeclKey>,
        sub: Option<&Sub>,
        what: &str,
    ) -> R<ExprId> {
        let (db, project) = (self.db, self.project);
        let arena = self.statement_arena();
        let span = self.at_expr(arena, x, self.label);
        let around = (self.statement).map(|s| Around::Statement(s, formal.cloned()));
        let around = around.or_else(|| self.around.clone());
        let typed = self.replay()?.ev(arena).is_typed(x);
        let object = match typed {
            true => self.object_sub(arena, x)?,
            false => Err(Stop::NotStatic(Why::Typing)),
        };
        let ev = self.replay()?.ev(arena);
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
        let aliased =
            ev.seen_via(root) == Some(Via::Value) && ev.seen_decl(root).is_some_and(alias);
        let whole = links.is_empty()
            && ev.seen_via(root) == Some(Via::Value)
            && ev.seen_type(root).is_some_and(composite)
            && ev.seen_decl(root).is_some_and(constant);
        match object {
            Ok(Some(_)) => self.tree(arena, x, sub, what, span),
            // It has no value before the design runs, and evaluation could
            // copy a large constant before it finds out.
            Ok(None) if typed && !aliased && !self.can_know(arena, x)? => {
                self.tree(arena, x, sub, what, span)
            }
            Ok(None) if whole => self.tree(arena, x, sub, what, span),
            Ok(None) if aliased => {
                let value = self.replay()?.ev(arena).expr_in(x, sub);
                match value {
                    Err(Stop::NotStatic(Why::Object)) => self.tree(arena, x, sub, what, span),
                    _ => self.value_expr(arena, x, sub, around, what, span),
                }
            }
            Ok(None) => self.value_expr(arena, x, sub, around, what, span),
            Err(stop)
                if stop == Stop::NotStatic(Why::Object)
                    || (self.running && self.runs(arena, x, stop)?) =>
            {
                self.stopped_tree(arena, x, sub, stop, what, span)
            }
            Err(stop) => {
                let gap = self.read(arena, x, stop, around);
                Ok(self.unknown_expr(gap, what.to_owned(), span))
            }
        }
    }

    /// The value of the expression `x`, of a declaration or a statement, in
    /// the block being lowered.
    pub(super) fn constant_expr(
        &mut self,
        key: &DeclKey,
        x: hir::ExprId,
        what: &str,
        near: SpanId,
    ) -> R<ExprId> {
        let span = self.at_expr(key.arena, x, near);
        if key.instance.is_some() {
            let gap = Gap::Unsupported("is not lowered in a package instance");
            return Ok(self.unknown_expr(gap, what.to_owned(), span));
        }
        let around = Some(Around::Declaration(key.clone()));
        self.value_expr(key.arena, x, None, around, what, span)
    }

    /// The value of `x` as one of the subtype `sub`, or of its own type.
    pub(super) fn value_expr(
        &mut self,
        arena: Arena,
        x: hir::ExprId,
        sub: Option<&Sub>,
        around: Option<Around>,
        what: &str,
        span: SpanId,
    ) -> R<ExprId> {
        let ev = self.replay()?.ev(arena);
        let ty = ev.seen_type(x);
        let sub = match (sub, &ty) {
            (Some(s), _) => Ok(s.clone()),
            (None, Some(t)) => ev.first_subtype(t),
            (None, None) => Err(Stop::NotStatic(Why::Typing)),
        };
        let found = sub.clone().and_then(|s| {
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
                // A constraint of the context is one on the object that an
                // access value designates.
                let s = match s {
                    Sub::Other(_) => Sub::opaque(t.clone()),
                    s => s,
                };
                let mut holder = Holder::new(what, span);
                holder.gap = Gap::Unsupported(NO_ELEMENT);
                let ty = self.subtype(&s, &Subtype::of(t), &mut holder)?;
                Ok(self.expr(ty, ExprKind::Value(v), span))
            }
            (Err(stop), _) => {
                // What it reads has no value before the design runs.
                if self.runs(arena, x, stop)? {
                    return self.stopped_tree(arena, x, sub.as_ref().ok(), stop, what, span);
                }
                let gap = self.read(arena, x, stop, around);
                Ok(self.unknown_expr(gap, what.to_owned(), span))
            }
            (Ok(_), None) => broken(format!("{what} has a value and no type")),
        }
    }

    /// The name of the whole object `key`.
    pub(super) fn object_name(&mut self, key: &DeclKey, span: SpanId) -> R<Named> {
        let (ty, kind) = match self.named.get(key) {
            Some(&o) => (self.objects[o.index()].ty, ExprKind::Object(o)),
            // Of a subprogram in a process.
            None if matches!(key.arena, Arena::Body(_)) && key.instance.is_none() => {
                let gap = Gap::Unsupported("is of a body that is not lowered");
                let u = self.unknown(gap, format!("the object {}", key.name), span);
                (Known::Unknown(u), ExprKind::Unknown(u))
            }
            None if self.is_uninstantiated(key) => {
                let gap = Gap::Unsupported(UNINSTANTIATED);
                let u = self.unknown(gap, format!("the object {}", key.name), span);
                (Known::Unknown(u), ExprKind::Unknown(u))
            }
            None => match self.global(key)? {
                Some(g) => (self.globals[g.index()].ty, ExprKind::Global(g)),
                None => {
                    let gap = Gap::Unsupported("is of a package instance beyond a limit");
                    let u = self.unknown(gap, format!("the object {}", key.name), span);
                    (Known::Unknown(u), ExprKind::Unknown(u))
                }
            },
        };
        let expr = self.expr(ty, kind, span);
        Ok(Named { expr, ty })
    }

    /// The entry of an object outside the unit: of a package, or of the
    /// package instance a generic package denotes. None for one of the unit
    /// that is beyond the limit on package instances.
    fn global(&mut self, key: &DeclKey) -> R<Option<GlobalId>> {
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
            return Ok(Some(g));
        }
        if self.instantiated == MAX_PACKAGES
            && self.regions.iter().any(|r| r.undeclared.is_some())
            && canonical.is_none()
            && !eval::library_key(self.db, key)
        {
            return Ok(None);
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
        Ok(Some(id))
    }

    /// The object `n` as the alias `key` views it: with the index ranges of
    /// the alias where these differ (LRM 6.6.2).
    pub(super) fn view(&mut self, key: &DeclKey, n: Named, what: &str, span: SpanId) -> R<Named> {
        if let Some(&t) = self.dynamics.get(key) {
            let ty = Known::Known(t);
            let expr = self.expr(ty, ExprKind::Convert(n.expr), span);
            return Ok(Named { expr, ty });
        }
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
            // Nor is the value of one of a parameter known.
            Err(stop) if stop == Stop::NotStatic(Why::Alias) || self.is_inside() => {
                let (source, d) = self.declaration_of(key)?;
                match source.data().get(d.0 as usize) {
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
        let d = match self.decl_type(key) {
            DeclTy::Alias(AliasTy::Object(s)) => s,
            _ => return broken(format!("alias {} is of no object", key.name)),
        };
        let mark = self.mark();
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
            self.undo(&mark);
            return Ok(n);
        }
        let expr = self.expr(ty, ExprKind::Convert(n.expr), span);
        Ok(Named { expr, ty })
    }

    /// The part of the object `n` that the element, slice or record element
    /// `l` names, or why it is not known.
    pub(super) fn part(
        &mut self,
        arena: Arena,
        l: hir::ExprId,
        n: Named,
        what: &str,
        span: SpanId,
    ) -> R<Result<Named, UnknownId>> {
        let base = match n.ty {
            Known::Known(t) => self.types[t.index()].clone(),
            Known::Unknown(u) => return Ok(Err(u)),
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
        match (ev.seen_via(l), &base.kind) {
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
                    let at = self.at_expr(arena, *x, span);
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
    ) -> UnknownId {
        let gap = self.read(arena, x, stop, None);
        self.unknown(gap, what.to_owned(), span)
    }
}

/// Whether a generic or port can be left without an actual (LRM 6.5.6.2).
fn has_default(kind: &DeclKind) -> bool {
    match kind {
        DeclKind::InterfaceObject { default, .. } => *default,
        DeclKind::InterfaceSubprogram { default, .. } => *default != hir::SubprogramDefault::None,
        _ => false,
    }
}

/// Whether an unknown generic or port of the unit with the header `h` can
/// differ from that of another instance of equal content. One with the
/// default of the design entity does not. One of the component `c` can, even
/// with its default there: the interface of a component is elaborated with
/// each instance (LRM 14.5.4), where it can read a generic of the design
/// entity around it and other generics of the component.
fn lacks_differ(h: &Header, c: Option<&Component>, lacks: &[Lack]) -> bool {
    let Some(c) = c else {
        return lacks.iter().any(|l| !matches!(l.from, Origin::Library(..)));
    };
    let unknown =
        |g: &elab::Generic| matches!(g, elab::Generic::Value(Err(_)) | elab::Generic::Other);
    let given = |b: Option<&BoundPort>| !matches!(b, Some(BoundPort::Open) | None);
    let packages = lacks.iter().any(|l| matches!(l.from, Origin::Package(..)));
    let mut generics = h.generics.iter().zip(0..).filter(|((_, g), _)| unknown(g));
    let mut ports = h.ports.iter().zip(0..).filter(|((_, s), _)| s.is_err());
    packages
        || generics.any(|(_, i)| given(c.bound_generics.get(i)))
        || ports.any(|(_, i)| given(c.bound.get(i)))
}

/// The part of an object of the subtype `to` that matches the part `path` of
/// one of the subtype `from`: elements match by their position from the left
/// (LRM 9.2.3). With it, whether the index ranges of the two parts differ,
/// which matters where one is converted. None where a level that `path` leads
/// through, or with `whole` a level of the part, has another length in `to`.
fn matching(path: &[elab::At], from: &Sub, to: &Sub, whole: bool) -> Option<(Vec<Selector>, bool)> {
    let mut out = Vec::with_capacity(path.len());
    let (mut from, mut to) = (from.clone(), to.clone());
    let mut shifted = false;
    for at in path {
        let next = match (&from, &to) {
            (Sub::Record(f), Sub::Record(t)) => {
                let elab::At::Field(i) = *at else {
                    return None;
                };
                out.push(Selector::Field(i as u32));
                (f.fields.get(i)?.1.clone(), t.fields.get(i)?.1.clone())
            }
            (Sub::Array(f), Sub::Array(t)) => {
                let (f_dims, t_dims) = (f.bounds.as_ref()?, t.bounds.as_ref()?);
                if !lengths_equal(f_dims, t_dims) {
                    return None;
                }
                match at {
                    elab::At::Index(v) => {
                        let values = v.iter().zip(f_dims.iter().zip(t_dims));
                        let values = values.map(|(v, (f, t))| shift(*v, f, t));
                        out.push(Selector::Index(values.collect::<Option<_>>()?));
                    }
                    elab::At::Slice(b) => {
                        let ([f], [t]) = (f_dims.as_slice(), t_dims.as_slice()) else {
                            return None;
                        };
                        let b = match f == t {
                            true => *b,
                            false => eval::value::Bounds::new(
                                shift(b.left, f, t)?,
                                t.dir,
                                shift(b.right, f, t)?,
                            ),
                        };
                        shifted |= f != t;
                        out.push(Selector::Slice(range(&b)));
                    }
                    elab::At::Field(_) => return None,
                }
                (f.element.clone(), t.element.clone())
            }
            _ => return None,
        };
        (from, to) = next;
    }
    if whole {
        shifted |= !same_ranges(&from, &to)?;
    }
    Some((out, shifted))
}

/// The index value of the range `to` at the position that `v` has in `from`.
fn shift(v: i64, from: &eval::value::Bounds, to: &eval::value::Bounds) -> Option<i64> {
    if from == to {
        return Some(v);
    }
    let offset = i64::try_from(from.offset(v)?).ok()?;
    match to.dir {
        Dir::To => to.left.checked_add(offset),
        Dir::Downto => to.left.checked_sub(offset),
    }
}

fn lengths_equal(a: &[eval::value::Bounds], b: &[eval::value::Bounds]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.len() == b.len())
}

/// Whether two subtypes of one type have the same index ranges at every
/// level; none where they have other lengths.
fn same_ranges(a: &Sub, b: &Sub) -> Option<bool> {
    if a == b {
        return Some(true);
    }
    match (a, b) {
        (Sub::Array(a), Sub::Array(b)) => {
            let (x, y) = (a.bounds.as_ref()?, b.bounds.as_ref()?);
            if !lengths_equal(x, y) {
                return None;
            }
            Some(same_ranges(&a.element, &b.element)? && x == y)
        }
        (Sub::Record(a), Sub::Record(b)) => {
            let mut same = true;
            for ((_, a), (_, b)) in a.fields.iter().zip(&b.fields) {
                same &= same_ranges(a, b)?;
            }
            Some(same)
        }
        _ => Some(true),
    }
}

/// Why the associations of a port by its parts are not lowered where no error
/// is the reason.
const PARTS: &str =
    "is not lowered where the parts of the port or a conversion of it are associated";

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
