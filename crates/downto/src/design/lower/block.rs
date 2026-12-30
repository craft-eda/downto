//! The blocks of a unit: their objects, the instances in them and the
//! blocks within them (LRM 14.4, 14.5), walked with a stack of their own in
//! the order the walk of the hierarchy took.
use super::super::lower;
use super::actual::Receiver;
use super::*;
use crate::elab::{Child, ChildKind, Typed};
use crate::eval::Ev;
use crate::hir::{EntryKind, StmtKind};

/// The position in a declarative region whose objects are being lowered.
struct Declaring {
    source: Rc<Source>,
    region: hir::RegionId,
    next: usize,
    /// The package or package body it is, or lies in.
    package: Option<Package>,
    /// The package instance it is seen through.
    instance: Option<Arc<Instance>>,
    /// How many package instances it lies in, each declared in the next.
    depth: u32,
}

/// What an object of a package names as its package.
#[derive(Clone)]
enum Package {
    /// A package, package body or package instance.
    Declared(DeclKey),
    /// The body of this package instance, which is that of its
    /// uninstantiated package.
    InstanceBody(DeclKey, Container),
}

/// What is left to do in the blocks entered.
enum Step<'r> {
    /// The children of a block from this one on.
    Children(&'r elab::Region, usize, RegionId),
    /// The blocks a generate statement represents from this one on, and the
    /// place of its label once there is one.
    Blocks(&'r Child, usize, RegionId, Option<SpanId>),
    /// Leave a block.
    Leave(elab::Outer, Option<Arc<TypeScope>>, Marks),
}

/// What describes an object, wherever it is declared.
pub(super) struct Described {
    pub kind: ObjectKind,
    pub ty: Known<TypeId>,
    pub init: Option<Init>,
}

/// The package instances of one unit whose declarations are lowered. Packages
/// that hold two instances of the next one each make their number double at
/// every step, where elaboration takes each different one once.
pub(super) const MAX_PACKAGES: u32 = 1 << 16;

impl<'a> Build<'a> {
    /// The objects of the declarative part `t` of the block being lowered,
    /// and of the packages in it (LRM 14.4.2).
    pub(super) fn declared(&mut self, t: &Typed) -> R<()> {
        self.declare_all(Arena::Unit(t.unit), t.region, &t.inits)
    }

    /// The objects of the declarative region `region` of `arena`, with the
    /// initial values that elaboration evaluated.
    pub(super) fn declare_all(
        &mut self,
        arena: Arena,
        region: hir::RegionId,
        inits: &[(DeclKey, Result<eval::Value, Stop>)],
    ) -> R<()> {
        let inits: FastMap<&DeclKey, &Result<eval::Value, Stop>> =
            inits.iter().map(|(k, v)| (k, v)).collect();
        // The full declarations of deferred constants, which declare no
        // constant of their own (LRM 4.8, 6.4.2.2).
        let mut full: FastSet<(Arena, DeclId)> = FastSet::default();
        let mut stack = vec![Declaring {
            source: self.source(arena),
            region,
            next: 0,
            package: None,
            instance: None,
            depth: 0,
        }];
        let deepest = self.project.max_nesting(self.db);
        while let Some(top) = stack.last_mut() {
            let source = top.source.clone();
            let entry = source.tree().region(top.region).entries.get(top.next);
            let Some(entry) = entry else {
                stack.pop();
                continue;
            };
            top.next += 1;
            let (package, instance) = (top.package.clone(), top.instance.clone());
            let depth = top.depth;
            let inside = |region, package| Declaring {
                source: source.clone(),
                region,
                next: 0,
                package,
                instance: instance.clone(),
                depth,
            };
            let d = match entry.kind {
                EntryKind::Decl(d) => d,
                // The generics of a package; those of a block are lowered
                // with its header.
                EntryKind::Interface(l) if package.is_some() => {
                    let list = inside(l, package);
                    stack.push(list);
                    continue;
                }
                _ => continue,
            };
            let Some(key) = source.table.key(d) else {
                continue;
            };
            let key = DeclKey {
                instance: instance.clone(),
                ..key.clone()
            };
            let decl = source.tree().decl(d);
            match (&decl.kind, decl.region) {
                (DeclKind::Constant { .. }, _) if full.contains(&(source.arena, d)) => {}
                (
                    DeclKind::Constant { .. }
                    | DeclKind::Signal(_)
                    | DeclKind::Variable { .. }
                    | DeclKind::File
                    | DeclKind::InterfaceObject { .. },
                    _,
                ) => {
                    if let DeclKind::Constant { deferred: true } = decl.kind {
                        full.extend(eval::deferred_full_query(
                            self.db,
                            self.project,
                            key.uninstantiated(),
                        ));
                    }
                    let init = inits.get(&key).copied();
                    let package = match package {
                        Some(Package::Declared(p)) => Some(self.declaration(&p)?),
                        Some(Package::InstanceBody(i, body)) => {
                            Some(self.instance_body(&i, &body)?)
                        }
                        None => None,
                    };
                    self.declare(&key, &decl.kind, init, package)?;
                }
                (DeclKind::Package { generic: false }, Some(r)) => {
                    let within = inside(r, Some(Package::Declared(key)));
                    stack.push(within);
                }
                (DeclKind::PackageBody, Some(r)) if !self.of_generic_package(&source, d) => {
                    let within = inside(r, Some(Package::Declared(key)));
                    stack.push(within);
                }
                (DeclKind::PackageInstance, _)
                    if self.instantiated == MAX_PACKAGES || depth >= deepest =>
                {
                    if self.regions[self.region.index()].undeclared.is_none() {
                        let span = self.span(&key);
                        let name = &key.name;
                        let (what, why) = if depth >= deepest {
                            (
                                format!("what package instance {name} and any as deep declare"),
                                "is beyond the limit on how deep package instances nest",
                            )
                        } else {
                            (
                                format!("what package instance {name} and any after it declare"),
                                "is beyond the limit of 65536 package instances in a design unit",
                            )
                        };
                        let gap = Gap::Unsupported(why);
                        let u = self.unknown(gap, what, span);
                        self.regions[self.region.index()].undeclared = Some(u);
                    }
                }
                (DeclKind::PackageInstance, _) => {
                    self.instantiated += 1;
                    let parts = self.instance_parts(&key, depth + 1)?;
                    // An instance that leads to another of its own package
                    // has no end; its values are not known (LRM 4.9).
                    let endless = parts.iter().any(|p| {
                        stack
                            .iter()
                            .any(|o| Rc::ptr_eq(&o.source, &p.source) && o.region == p.region)
                    });
                    if !endless {
                        stack.extend(parts);
                    }
                }
                // Those of a subprogram are elaborated at each call (LRM 14.6).
                (DeclKind::AttributeSpec { .. }, _) if !self.is_inside() => {
                    self.specified(&source, d, instance.as_ref())?;
                }
                (DeclKind::Subtype, _) if self.is_inside() && key.instance.is_none() => {
                    if let Some(DeclData::Subtype(x)) = source.data().get(d.0 as usize) {
                        self.local_subtype(&key, *x)?;
                    }
                }
                (DeclKind::Alias { .. }, _) if self.is_inside() && key.instance.is_none() => {
                    if let Some(DeclData::Alias {
                        subtype: Some(x), ..
                    }) = source.data().get(d.0 as usize)
                    {
                        self.local_alias(&key, *x)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether the package body `d` is that of a generic package, which each
    /// instance elaborates (LRM 4.9).
    fn of_generic_package(&self, source: &Source, d: DeclId) -> bool {
        let (file, ast, key) = crate::infer::split(source.arena);
        let bodies = resolve::package_bodies_in_query(self.db, self.project, file, ast, key);
        bodies.generic.contains(&d)
    }

    /// The declaration and the body of the package instance `key`, the one
    /// to lower first last.
    fn instance_parts(&mut self, key: &DeclKey, depth: u32) -> R<Vec<Declaring>> {
        let site = Container::Decl(key.clone());
        let types = ty::instance_types(self.db, self.project, site.clone());
        // An instantiation with an error names no package.
        let Some(of @ Uninstantiated::Package(_)) = &types.of else {
            return Ok(Vec::new());
        };
        let Some(shape) = ty::shape(self.db, self.project, &site, of) else {
            return Ok(Vec::new());
        };
        let body = shape.below.as_ref().map(|p| {
            let arena = shape.body.unwrap_or(shape.spec);
            (arena, p.clone())
        });
        let mut parts = Vec::new();
        for (arena, path) in body.into_iter().chain([(shape.spec, shape.prefix.clone())]) {
            let source = self.source(arena);
            // The package or package body at the path.
            let (at, is_body) = match path.split_last() {
                Some((RegionSeg::Decl(name, which), around)) => {
                    let k = DeclKey {
                        arena,
                        region: around.into(),
                        name: name.clone(),
                        which: which.clone(),
                        instance: None,
                    };
                    let is_body = matches!(ty::decl_kind(self.db, &k), Some(DeclKind::PackageBody));
                    (Container::Decl(k), is_body)
                }
                _ => {
                    let unit = arena.unit();
                    let kind = resolve::unit_id(self.db, unit).map(|u| u.kind);
                    (Container::Unit(unit), kind == Some(UnitKind::PackageBody))
                }
            };
            let region = match path.split_last() {
                None => hir::ItemTree::ROOT,
                Some((RegionSeg::Decl(name, which), around)) => {
                    let found = source.table.find_at(around, name, which);
                    match found.and_then(|d| source.tree().decl(d).region) {
                        Some(r) => r,
                        // `new` names a package instance, which is an error.
                        None => return Ok(Vec::new()),
                    }
                }
                Some(_) => return broken(format!("the package of {} has no name", key.name)),
            };
            parts.push(Declaring {
                source,
                region,
                next: 0,
                package: Some(match is_body {
                    true => Package::InstanceBody(key.clone(), at),
                    false => Package::Declared(key.clone()),
                }),
                instance: Some(shape.inst.clone()),
                depth,
            });
        }
        Ok(parts)
    }

    /// Add the object `key`, declared as `kind` in the block being lowered
    /// or in `package` there.
    fn declare(
        &mut self,
        key: &DeclKey,
        kind: &DeclKind,
        init: Option<&Result<eval::Value, Stop>>,
        package: Option<DeclarationId>,
    ) -> R<ObjectId> {
        let span = self.span(key);
        let d = self.describe(key, kind, init, span)?;
        let object = Object {
            name: key.name.clone(),
            kind: d.kind,
            ty: d.ty,
            init: d.init,
            region: self.region,
            package,
            span,
        };
        Ok(self.object(key, object))
    }

    /// What the object `key`, declared as `kind`, is; `init` is its initial
    /// value where elaboration evaluated it.
    pub(super) fn describe(
        &mut self,
        key: &DeclKey,
        kind: &DeclKind,
        init: Option<&Result<eval::Value, Stop>>,
        span: SpanId,
    ) -> R<Described> {
        let name = &key.name;
        let arena = self.declaring_arena(key);
        let v = match (kind, self.indication(key)) {
            // A file is of a file type, which has no constraint to evaluate
            // (LRM 6.4.2.5).
            (DeclKind::File, Some(d)) => {
                let sub = self.replay()?.ev(arena).first_subtype(&d.base);
                DeclVal::Object(sub)
            }
            _ => self.replay()?.ev(arena).decl_value(key),
        };
        let (source, d) = self.declaration_of(&key.uninstantiated())?;
        let data = source.data().get(d.0 as usize);
        let sub = match v {
            DeclVal::Constant(v) => {
                let what = match kind {
                    DeclKind::InterfaceObject { .. } => format!("generic {name}"),
                    DeclKind::GenerateParameter => format!("generate parameter {name}"),
                    _ => format!("constant {name}"),
                };
                let v = match self.is_completed_wrongly(key, kind) {
                    true => Err(Stop::Failed),
                    false => v,
                };
                if let (Err(stop), Some(DeclData::Object { init: Some(x), .. })) = (&v, data)
                    && self.reads(key, *x, *stop)?
                {
                    return self.constant_read(key, &what, data, span);
                }
                let (ty, value) = self.value_of(key, &what, &v, span)?;
                return Ok(Described {
                    kind: ObjectKind::Constant,
                    ty,
                    init: Some(Init::Value(value)),
                });
            }
            DeclVal::Object(s) => s,
            DeclVal::Deferred(w) => Err(Stop::NotStatic(w)),
            _ => Err(Stop::NotStatic(Why::Typing)),
        };
        let word = match kind {
            DeclKind::Constant { .. }
            | DeclKind::InterfaceObject { .. }
            | DeclKind::GenerateParameter => {
                let stop = sub.err().unwrap_or(Stop::NotStatic(Why::DeferredConstant));
                let what = format!("constant {name}");
                let (ty, value) = self.value_of(key, &what, &Err(stop), span)?;
                return Ok(Described {
                    kind: ObjectKind::Constant,
                    ty,
                    init: Some(Init::Value(value)),
                });
            }
            DeclKind::Variable { shared: true } => "shared variable",
            DeclKind::Variable { shared: false } => "variable",
            DeclKind::File => "file",
            _ => "signal",
        };
        let what = format!("{word} {name}");
        let sub = sub.as_ref().map_err(|s| *s);
        let (ty, resolution) = match kind {
            DeclKind::Signal(_) => {
                let ty = self.signal_type(key, &what, sub, span)?;
                (ty, self.signal_resolution(key, &what, &ty, span)?)
            }
            _ => (
                self.object_type(key, &what, sub, span)?,
                Resolution::Unresolved,
            ),
        };
        let given = match data {
            Some(DeclData::Object { init: Some(x), .. }) => {
                Some(self.initial(key, &what, *x, sub, &ty, init, span)?)
            }
            _ => None,
        };
        let kind = match kind {
            DeclKind::Variable { shared } => ObjectKind::Variable { shared: *shared },
            DeclKind::File => ObjectKind::File {
                open: self.file_open(key, data, span)?,
            },
            DeclKind::Signal(k) => ObjectKind::Signal {
                resolution,
                guarded: match k {
                    hir::SignalKind::Plain => None,
                    hir::SignalKind::Register => Some(SignalKind::Register),
                    hir::SignalKind::Bus => Some(SignalKind::Bus),
                },
            },
            _ => return broken(format!("{what} is no object")),
        };
        Ok(Described {
            kind,
            ty,
            init: given,
        })
    }

    /// The constant `key` of a process whose value, that of the expression in
    /// `data`, reads a signal or variable (LRM 6.4.2.2).
    fn constant_read(
        &mut self,
        key: &DeclKey,
        what: &str,
        data: Option<&DeclData>,
        span: SpanId,
    ) -> R<Described> {
        let Some(DeclData::Object {
            subtype,
            init: Some(x),
        }) = data
        else {
            return broken(format!("{what} has no value"));
        };
        let sub = self.evaluate(key, |ev| ev.indication(*subtype))?;
        let sub = sub.unwrap_or(Err(Stop::NotStatic(Why::Instance)));
        let at = self.at_expr(key.arena, *x, span);
        let value = format!("the value of {what}");
        let value = self.tree(key.arena, *x, sub.as_ref().ok(), &value, at)?;
        let before = self.mark();
        let mut holder = Holder::new(what, span);
        // Its value gives an index range left open (LRM 5.3.2.2).
        holder.free = true;
        let moving = match &sub {
            Ok(_) => None,
            Err(_) => self.dynamic(key, *subtype, what, span)?,
        };
        let ty = match (&sub, self.indication(key)) {
            (Ok(s), Some(d)) => self.subtype(s, &d, &mut holder)?,
            (Err(_), _) if let Some(t) = moving => t,
            (Ok(_), None) => return broken(format!("{what} has a subtype and no type")),
            (Err(stop), _) => {
                let gap = self.stopped(key, *stop, true);
                Known::Unknown(self.unknown(gap, format!("the subtype of {what}"), span))
            }
        };
        // Where the value has an index range before the design runs, that is it.
        let of = self.exprs[value.index()].ty;
        let ty = match (ty, of) {
            (Known::Known(own), Known::Known(v))
                if moving.is_none()
                    && self.is_open(ty)
                    && !self.is_open(of)
                    && self.types[own.index()].base == self.types[v.index()].base =>
            {
                let given = self.types[v.index()].clone();
                self.undo(&before);
                Known::Known(self.intern(Type {
                    mark: None,
                    ..given
                }))
            }
            _ => ty,
        };
        Ok(Described {
            kind: ObjectKind::Constant,
            ty,
            init: Some(Init::Expr(value)),
        })
    }

    /// Whether the full declaration of the deferred constant `key` is of
    /// another type, or the only one with a type (LRM 4.8), so that its value is none of `key`.
    fn is_completed_wrongly(&self, key: &DeclKey, kind: &DeclKind) -> bool {
        let DeclKind::Constant { deferred: true } = kind else {
            return false;
        };
        let full = eval::deferred_full_query(self.db, self.project, key.uninstantiated());
        let full = full.and_then(|(arena, d)| table(self.db, arena).key(d).cloned());
        let Some(DeclTy::Object(full)) = full.map(|k| ty::decl_type(self.db, self.project, &k))
        else {
            return false;
        };
        self.indication(&key.uninstantiated())
            .is_none_or(|own| own.base != full.base)
    }

    /// The subtype of an object that is not resolved.
    fn object_type(
        &mut self,
        key: &DeclKey,
        what: &str,
        sub: Result<&Sub, Stop>,
        span: SpanId,
    ) -> R<Known<TypeId>> {
        if let Ok(s) = sub
            && !is_evaluated(s)
        {
            let (source, d) = self.declaration_of(&key.uninstantiated())?;
            if let Some(DeclData::Object { subtype, .. }) = source.data().get(d.0 as usize)
                && let Some(t) = self.dynamic(key, *subtype, what, span)?
            {
                return Ok(t);
            }
        }
        match (sub, self.indication(key)) {
            (Ok(s), Some(d)) => {
                let mut holder = self.holder(key, what, span);
                self.subtype(s, &d, &mut holder)
            }
            (Ok(_), None) => broken(format!("{what} has a subtype and no type")),
            (Err(stop), _) => {
                let (source, d) = self.declaration_of(&key.uninstantiated())?;
                if let Some(DeclData::Object { subtype, .. }) = source.data().get(d.0 as usize)
                    && let Some(t) = self.dynamic(key, *subtype, what, span)?
                {
                    return Ok(t);
                }
                let gap = self.stopped(key, stop, true);
                let what = format!("the subtype of {what}");
                Ok(Known::Unknown(self.unknown(gap, what, span)))
            }
        }
    }

    /// The file open information of a file declaration (LRM 6.4.2.5).
    fn file_open(
        &mut self,
        key: &DeclKey,
        data: Option<&DeclData>,
        span: SpanId,
    ) -> R<Option<FileOpen>> {
        let Some(DeclData::File {
            open_kind,
            name: Some(logical),
            ..
        }) = data
        else {
            return Ok(None);
        };
        let what = format!("the logical name of file {}", key.name);
        let logical_name = self.constant_expr(key, *logical, &what, span)?;
        let kind = match open_kind {
            Some(x) => {
                let what = format!("the open kind of file {}", key.name);
                Some(self.constant_expr(key, *x, &what, span)?)
            }
            None => None,
        };
        Ok(Some(FileOpen { logical_name, kind }))
    }

    /// Use the evaluator of the declarative part that declares `key`: that
    /// of the package instance it is seen through, if any. None when
    /// evaluation does not follow the instance.
    pub(super) fn evaluate<T>(
        &mut self,
        key: &DeclKey,
        f: impl FnOnce(&mut Ev<'a>) -> T,
    ) -> R<Option<T>> {
        let replay = self.replay()?;
        let ev = match &key.instance {
            Some(i) => replay.inside(&i.container, key.arena),
            None => Some(replay.ev(key.arena)),
        };
        Ok(ev.map(|ev| {
            let out = f(ev);
            // Elaboration reports what it found itself.
            ev.take_issues();
            out
        }))
    }

    /// The initial value `x` of the object `key` of subtype `sub`, evaluated
    /// where elaboration has not (LRM 6.4.2.3, 14.4.2.5).
    #[allow(clippy::too_many_arguments)]
    fn initial(
        &mut self,
        key: &DeclKey,
        what: &str,
        x: hir::ExprId,
        sub: Result<&Sub, Stop>,
        ty: &Known<TypeId>,
        given: Option<&Result<eval::Value, Stop>>,
        span: SpanId,
    ) -> R<Init> {
        let sub = match (sub, ty) {
            // The subtype it must belong to is not known either.
            (_, Known::Unknown(u)) => return Ok(Init::Value(Known::Unknown(*u))),
            (Ok(s), _) => s,
            // Its index range is known only when the subprogram is called.
            (Err(_), Known::Known(_)) if self.is_inside() => {
                let at = self.at_expr(key.arena, x, span);
                let what = format!("the initial value of {what}");
                return Ok(Init::Expr(self.tree(key.arena, x, None, &what, at)?));
            }
            (Err(_), Known::Known(_)) => return broken(format!("{what} has no subtype")),
        };
        let v = match given {
            Some(v) => v.clone(),
            None => {
                let found = self.evaluate(key, |ev| {
                    let v = ev.expr_in(x, Some(sub))?;
                    Ok(ev.convert_to(x, v, sub)?.0)
                })?;
                found.unwrap_or(Err(Stop::NotStatic(Why::Instance)))
            }
        };
        let stop = match &v {
            Err(stop) => Some(*stop),
            // The object it designates is of the evaluation alone.
            Ok(v) if value(v).is_none() => Some(Stop::NotStatic(Why::Object)),
            Ok(_) => None,
        };
        if let Some(stop) = stop
            && self.reads(key, x, stop)?
        {
            let at = self.at_expr(key.arena, x, span);
            let what = format!("the initial value of {what}");
            return Ok(Init::Expr(self.tree(key.arena, x, Some(sub), &what, at)?));
        }
        let v = self.initial_value(key, what, "initial", v, span)?;
        Ok(Init::Value(v))
    }

    /// Whether the initial value `x` of the object `key` of a process, at
    /// which evaluation stopped, reads what has a value only once the design
    /// is elaborated, such as a signal.
    fn reads(&mut self, key: &DeclKey, x: hir::ExprId, stop: Stop) -> R<bool> {
        let local = matches!(key.arena, Arena::Body(_)) && key.instance.is_none();
        Ok(local
            && (matches!(stop, Stop::NotStatic(_)) || self.is_inside())
            && self.replay()?.ev(key.arena).is_typed(x)
            && self.runs(key.arena, x, stop)?)
    }

    /// The value of the default expression `x` of the port `key` of subtype
    /// `sub`. Of a port that takes its index ranges from an actual, a
    /// default with other ranges has its own: no instance of the unit leaves
    /// the port open then (LRM 5.3.2.2, 14.3.5).
    pub(super) fn default(
        &mut self,
        key: &DeclKey,
        what: &str,
        x: hir::ExprId,
        sub: Result<&Sub, Stop>,
        ty: &Known<TypeId>,
        span: SpanId,
    ) -> R<Known<Value>> {
        let sub = match (sub, ty) {
            (Ok(s), _) => s,
            (Err(_), Known::Unknown(u)) => return Ok(Known::Unknown(*u)),
            (Err(_), Known::Known(_)) => return broken(format!("{what} has no subtype")),
        };
        let open = self.indication(key).is_some_and(|d| {
            let mut of_key = |k: &DeclKey| ty::decl_type(self.db, self.project, k);
            ty::fully_constrained(&d, &mut of_key) == Some(false)
        });
        let v = self.evaluate(key, |ev| default_value(ev, x, sub, open))?;
        let v = v.unwrap_or(Err(Stop::NotStatic(Why::Instance)));
        self.initial_value(key, what, "default", v, span)
    }

    pub(super) fn initial_value(
        &mut self,
        key: &DeclKey,
        what: &str,
        word: &str,
        v: Result<eval::Value, Stop>,
        span: SpanId,
    ) -> R<Known<Value>> {
        let stop = match v {
            Ok(v) => match value(&v) {
                Some(v) => return Ok(Known::Known(v)),
                None => Stop::NotStatic(Why::Unsupported),
            },
            Err(stop) => stop,
        };
        let gap = self.stopped(key, stop, false);
        let what = format!("the {word} value of {what}");
        Ok(Known::Unknown(self.unknown(gap, what, span)))
    }

    /// Whether the walk elaborated no further instance or block.
    fn full(&self) -> bool {
        self.cut.admitted.is_some_and(|n| self.admitted >= n)
    }

    /// Whether the walk elaborated one more instance or block.
    fn admit(&mut self) -> bool {
        let one = !self.full();
        self.admitted += u32::from(one);
        one
    }

    /// The body of the statements being lowered.
    pub(super) fn statement_arena(&self) -> Arena {
        Arena::Body(self.body)
    }

    pub(super) fn maps(&mut self) -> Rc<Maps> {
        let (db, project, arch) = (self.db, self.project, self.arch);
        let new = || Rc::new(Maps::new(db, project, arch));
        self.maps.get_or_insert_with(new).clone()
    }

    /// The instances in the block `top` of the design entity and the blocks
    /// within it. With `dead`, elaboration did not enter it.
    pub(super) fn statements(&mut self, top: &elab::Region, dead: Option<UnknownId>) -> R<()> {
        // The passive statements of the entity come first (LRM 14.5.1).
        if let Some(entity) = self.entity {
            let arch = std::mem::replace(&mut self.body, hir::BodyId::Concurrent(entity));
            let body = hir::body(self.db, self.body);
            self.processes(&body.top, hir::ItemTree::ROOT, dead)?;
            self.body = arch;
        }
        let body = self.maps().body.clone();
        self.processes(&body.top, hir::ItemTree::ROOT, dead)?;
        let mut steps = vec![Step::Children(top, 0, RegionId(0))];
        while let Some(step) = steps.pop() {
            match step {
                Step::Children(r, next, id) => {
                    self.region = id;
                    let Some(c) = r.children.get(next) else {
                        continue;
                    };
                    steps.push(Step::Children(r, next + 1, id));
                    self.child(c, id, dead, &mut steps)?;
                }
                Step::Blocks(c, next, around, span) => {
                    self.region = around;
                    self.generated(c, next, span, &mut steps)?;
                }
                Step::Leave(outer, scope, marks) => {
                    self.end()?;
                    self.replay()?.leave(outer);
                    self.scope = scope;
                    self.own_marks = marks;
                }
            }
        }
        Ok(())
    }

    fn child<'r>(
        &mut self,
        c: &'r Child,
        around: RegionId,
        dead: Option<UnknownId>,
        steps: &mut Vec<Step<'r>>,
    ) -> R<()> {
        // A PSL directive is no block and no instance: it is among the
        // processes.
        let maps = self.maps();
        let stmt = &maps.body.stmt(c.stmt).kind;
        if matches!(stmt, StmtKind::Psl) {
            return Ok(());
        }
        let instance = matches!(
            stmt,
            StmtKind::Instance { .. } | StmtKind::InstanceOrCall(_)
        );
        if let (None, ChildKind::Generate { .. }) = (dead, &c.kind) {
            steps.push(Step::Blocks(c, 0, around, None));
            return Ok(());
        }
        let span = self.label(c);
        let reported = self.reported(c);
        self.named_statement = Some(c.label.clone());
        let gap = match &c.kind {
            _ if dead.is_some() => None,
            ChildKind::Instance { .. } => {
                let kid = self.met;
                self.met += 1;
                if self.cut.deep || !self.admit() {
                    Some(self.limit(c, self.cut.deep))
                } else if reported.is_some() {
                    reported
                } else {
                    return self.instance(c, Some(kid), span);
                }
            }
            ChildKind::Unbound { .. } => return self.instance(c, None, span),
            ChildKind::Block(_) if !self.admit() => Some(self.limit(c, false)),
            ChildKind::Block(r) => return self.block(c, r, around, span, steps),
            ChildKind::Generate { .. } => {
                return broken(format!("the blocks of {} are not met", c.label));
            }
            ChildKind::Pending(_, stop) => {
                Some(reported.unwrap_or_else(|| self.statement_gap(stmt, c, *stop)))
            }
            ChildKind::Failed | ChildKind::Stopped(_) => Some(match reported {
                Some(gap) => gap,
                None if self.full() => self.limit(c, false),
                None => self.statement_gap(stmt, c, Stop::Failed),
            }),
        };
        let label = &c.label;
        let what = match stmt {
            StmtKind::Block { .. } => format!("what block {label} holds"),
            _ if instance => format!("what instance {label} is bound to"),
            _ => format!("what generate statement {label} generates"),
        };
        let unknown = match (dead, gap) {
            (Some(u), _) => u,
            (None, Some(gap)) => self.unknown(gap, what, span),
            (None, None) => return broken(format!("{what} is not known for no reason")),
        };
        if instance {
            let id = InstanceId(self.instances.len() as u32);
            self.labels(Some(label), Attributed::Instance(id));
            self.instances.push(model::Instance {
                label: label.clone(),
                region: around,
                binding: Binding::Unknown(unknown),
                connections: Vec::new(),
                span,
            });
        } else {
            self.enter(c, RegionKind::Unknown(unknown), span);
        }
        Ok(())
    }

    /// The place of the label of a statement, which is lowered next.
    fn label(&mut self, c: &Child) -> SpanId {
        self.label = self.at(Place::Label(self.statement_arena(), c.stmt));
        self.label
    }

    /// The error elaboration reported for a child, if any.
    fn reported(&self, c: &Child) -> Option<Gap> {
        let error = |i: &&elab::ElabIssue| i.severity == eval::Severity::Error;
        c.issues.iter().find(error).map(|i| Gap::Reported {
            arena: i.arena,
            at: i.at,
            code: i.code,
            message: i.message.clone(),
        })
    }

    fn limit(&self, c: &Child, deep: bool) -> Gap {
        Gap::Limit {
            deep,
            arena: self.statement_arena(),
            at: c.at,
        }
    }

    /// The gap of a statement elaboration stopped at: what decides which
    /// blocks a generate statement has, the header of a block statement, or
    /// a whole component instantiation.
    fn statement_gap(&self, stmt: &StmtKind, c: &Child, stop: Stop) -> Gap {
        let arena = self.statement_arena();
        let expr = |x: &hir::ExprId| (arena, Loc::Expr(*x));
        let choices = |list: &[hir::Choice], at: &mut Vec<(Arena, Loc)>| {
            at.extend(list.iter().filter_map(|c| match c {
                hir::Choice::Expr(x) => Some(expr(x)),
                hir::Choice::Others => None,
            }));
        };
        let mut at = Vec::new();
        match stmt {
            StmtKind::ForGenerate {
                parameter: Some(d), ..
            } => at.push((Arena::Unit(self.arch), Loc::Decl(*d))),
            StmtKind::IfGenerate { alternatives } => {
                at.extend(alternatives.iter().filter_map(|a| a.0.as_ref()).map(expr));
            }
            StmtKind::CaseGenerate {
                selector,
                alternatives,
            } => {
                at.push(expr(selector));
                for (list, ..) in alternatives {
                    choices(list, &mut at);
                }
            }
            StmtKind::Block {
                generic_map,
                port_map,
                region,
                ..
            } => {
                let maps = [generic_map, port_map].into_iter().flatten().flatten();
                at.extend(maps.filter_map(|a| match &a.actual {
                    hir::Actual::Expr(x) | hir::Actual::Inertial(x) => Some(expr(x)),
                    _ => None,
                }));
                let tree = hir::item_tree(self.db, self.arch);
                let (file, ast, key) = crate::infer::split(Arena::Unit(self.arch));
                let table = resolve::table_query(self.db, file, ast, key);
                for list in [hir::ListKind::Generic, hir::ListKind::Port] {
                    let formals = elab::interface(&tree, &table, *region, list);
                    let arena = Arena::Unit(self.arch);
                    at.extend(formals.iter().map(|(d, _)| (arena, Loc::Decl(*d))));
                }
            }
            _ => {
                at.push((arena, Loc::Stmt(c.stmt)));
                at.extend_from_slice(&c.bindings);
            }
        }
        let generate = matches!(stmt, StmtKind::CaseGenerate { .. });
        Gap::Read {
            at,
            around: generate.then_some(Around::CaseGenerate),
            stop,
            limit: None,
        }
    }

    /// Add a block of the statement `c` within the one being lowered.
    fn enter(&mut self, c: &Child, kind: RegionKind, span: SpanId) -> RegionId {
        let id = RegionId(self.regions.len() as u32);
        self.labels(Some(&c.label), Attributed::Region(id));
        self.regions.push(Region {
            parent: Some(self.region),
            label: Some(c.label.clone()),
            kind,
            undeclared: None,
            span,
        });
        self.steps.push(lower::Step {
            path: format!(":{}", c.label),
            repeated: Vec::new(),
        });
        id
    }

    /// The block of a block statement (LRM 11.2, 14.5.2).
    fn block<'r>(
        &mut self,
        c: &Child,
        r: &'r elab::Region,
        around: RegionId,
        span: SpanId,
        steps: &mut Vec<Step<'r>>,
    ) -> R<()> {
        let maps = self.maps();
        let StmtKind::Block {
            guard,
            generic_map,
            port_map,
            region,
            body,
        } = &maps.body.stmt(c.stmt).kind
        else {
            return broken(format!("{} is no block statement", c.label));
        };
        let [t] = r.typed.as_slice() else {
            return broken(format!("block {} has no declarative part", c.label));
        };
        let outer_types = self.scope.clone();
        // The port map is read in the block around (LRM 11.2).
        let of = Formals {
            holder: format!("block {}", c.label),
            ports: self.formals(self.arch, *region)?,
            subs: &t.ports,
            types: t.types.as_ref().or(outer_types.as_ref()),
            seen: None,
        };
        let entry = self.open_maps(c, true);
        let connections = self.connections(&of, port_map.as_deref())?;
        let id = self.enter(c, RegionKind::DesignEntity, span);
        let outer = self.replay()?.enter(&r.typed, &c.label, None);
        let marks = std::mem::take(&mut self.own_marks);
        steps.push(Step::Leave(outer, self.scope.clone(), marks));
        self.region = id;
        self.give_associated(Site::Block(id));
        self.begin(Scope::Region(id), None);
        if t.types.is_some() {
            self.scope = t.types.clone();
        }
        let types = self.scope.clone();
        let formals = Receiver {
            generics: &t.generics,
            ports: &t.ports,
            types: types.as_ref(),
            region: (self.arch, *region),
        };
        let (generic_map, port_map) = (generic_map.as_deref(), port_map.as_deref());
        self.given[entry as usize].lacks =
            self.lacks(None, Some(&formals), generic_map, port_map)?;
        let generics = self.generics(&t.generics)?;
        let ports = t
            .ports
            .iter()
            .map(|(k, s)| self.port(k, s.as_ref().map_err(|e| *e)))
            .collect::<R<_>>()?;
        let guard = match guard {
            Some(x) => Some(self.guard(t, *x)?),
            None => None,
        };
        self.statement = None;
        self.named_statement = None;
        self.declared(t)?;
        self.regions[id.index()].kind = RegionKind::Block {
            guard,
            generics,
            ports,
            connections,
        };
        self.processes(body, *region, None)?;
        steps.push(Step::Children(r, 0, id));
        debug_assert!(self.regions[id.index()].parent == Some(around));
        Ok(())
    }

    /// The implicit signal GUARD of a block and its condition (LRM 11.2).
    fn guard(&mut self, t: &Typed, x: hir::ExprId) -> R<Guard> {
        let source = self.source(Arena::Unit(t.unit));
        let entries = &source.tree().region(t.region).entries;
        let key = entries.iter().find_map(|e| match e.kind {
            EntryKind::Decl(d) if source.tree().decl(d).kind == DeclKind::Guard => {
                source.table.key(d)
            }
            _ => None,
        });
        let Some(key) = key else {
            return broken("a guard condition declares no signal");
        };
        let arena = self.statement_arena();
        let what = "the guard condition";
        let condition = self.condition(x, what)?;
        // The signal has no text of its own.
        let span = self.at_expr(arena, x, self.label);
        let Some(d) = self.indication(key) else {
            return broken("the signal GUARD has no type");
        };
        let sub = self.replay()?.ev(arena).first_subtype(&d.base);
        let sub = sub.as_ref().map_err(|s| *s);
        let ty = self.object_type(key, "signal guard", sub, span)?;
        let object = Object {
            name: key.name.clone(),
            kind: ObjectKind::Signal {
                resolution: Resolution::Unresolved,
                guarded: None,
            },
            ty,
            init: None,
            region: self.region,
            package: None,
            span,
        };
        Ok(Guard {
            signal: self.object(key, object),
            condition,
        })
    }

    /// The block `next` of the generate statement `c` (LRM 14.5.3).
    fn generated<'r>(
        &mut self,
        c: &'r Child,
        next: usize,
        span: Option<SpanId>,
        steps: &mut Vec<Step<'r>>,
    ) -> R<()> {
        let ChildKind::Generate { blocks, param, .. } = &c.kind else {
            return broken(format!("{} is no generate statement", c.label));
        };
        // Elaboration makes no block after the limit is reached.
        let all = param.as_ref().map_or(blocks.len() as u64, |p| {
            let (low, high) = match p.ascending {
                true => (p.left, p.right),
                false => (p.right, p.left),
            };
            if low > high {
                0
            } else {
                high.abs_diff(low).saturating_add(1)
            }
        });
        let g = blocks.get(next);
        if g.is_none() && next as u64 >= all {
            return Ok(());
        }
        self.named_statement = Some(c.label.clone());
        let span = span.unwrap_or_else(|| self.label(c));
        let Some(g) = g.filter(|_| self.admit()) else {
            let gap = self.limit(c, false);
            let what = match next {
                0 => format!("what generate statement {} generates", c.label),
                n => format!(
                    "what generate statement {} generates after its first {n} blocks",
                    c.label
                ),
            };
            let u = self.unknown(gap, what, span);
            self.enter(c, RegionKind::Unknown(u), span);
            return Ok(());
        };
        steps.push(Step::Blocks(c, next + 1, self.region, Some(span)));
        let id = self.enter(c, RegionKind::DesignEntity, span);
        let index = g.index.as_deref();
        let outer = self.replay()?.enter(&g.region.typed, &c.label, index);
        let marks = std::mem::take(&mut self.own_marks);
        steps.push(Step::Leave(outer, self.scope.clone(), marks));
        self.region = id;
        self.begin(Scope::Region(id), None);
        self.named_statement = None;
        if let Some(i) = index {
            self.steps[id.index()].path.push_str(&format!("({i})"));
        }
        self.repeated(c, &g.region.issues);
        let [t] = g.region.typed.as_slice() else {
            return broken(format!("a block of {} has no declarative part", c.label));
        };
        self.regions[id.index()].kind = match (&g.alternative, t.decls.first()) {
            (Some((label, position)), _) => RegionKind::Alternative {
                label: label.clone(),
                position: (*position - 1) as u32,
            },
            (None, Some((k, _))) => RegionKind::ForGenerate {
                parameter: self.declare(k, &DeclKind::GenerateParameter, None, None)?,
            },
            (None, None) => return broken(format!("a block of {} has no parameter", c.label)),
        };
        self.declared(t)?;
        let maps = self.maps();
        let body = match (&maps.body.stmt(c.stmt).kind, &g.alternative) {
            (StmtKind::ForGenerate { body, .. }, _) => Some(body),
            (StmtKind::IfGenerate { alternatives }, Some((_, n))) => {
                alternatives.get(*n - 1).map(|a| &a.2)
            }
            (StmtKind::CaseGenerate { alternatives, .. }, Some((_, n))) => {
                alternatives.get(*n - 1).map(|a| &a.2)
            }
            _ => None,
        };
        let Some(body) = body else {
            return broken(format!("a block of {} has no statements", c.label));
        };
        self.processes(body, t.region, None)?;
        steps.push(Step::Children(&g.region, 0, id));
        Ok(())
    }

    /// Take note of the `issues` of the block being lowered, one of the
    /// generate statement `c`, that elaboration reports for an earlier one.
    fn repeated(&mut self, c: &Child, issues: &[elab::ElabIssue]) {
        for i in issues {
            let first = self
                .messages
                .entry((c.at, i.clone()))
                .or_insert(self.region);
            if *first != self.region {
                let step = &mut self.steps[self.region.index()];
                step.repeated.push((*first, i.code, i.message.clone()));
            }
        }
    }

    /// The formal ports of a design entity, block statement or component:
    /// those of the interface list of `region` of `unit`.
    pub(super) fn formals(
        &mut self,
        unit: UnitSource,
        region: hir::RegionId,
    ) -> R<Vec<(DeclId, DeclKey)>> {
        let s = self.source(Arena::Unit(unit));
        Ok(elab::interface(
            s.tree(),
            &s.table,
            region,
            hir::ListKind::Port,
        ))
    }
}

/// The value of the default `x` of a port of subtype `sub`, or where the
/// declaration of the port leaves index ranges `open` and the value does not
/// belong to `sub`, the value by itself.
pub(super) fn default_value(
    ev: &mut Ev<'_>,
    x: hir::ExprId,
    sub: &Sub,
    open: bool,
) -> Result<eval::Value, Stop> {
    let v = ev.expr_in(x, Some(sub));
    match v.and_then(|v| ev.convert_to(x, v, sub)) {
        Ok((v, _)) => Ok(v),
        Err(_) if open => ev.expr_in(x, None),
        Err(stop) => Err(stop),
    }
}

/// The ports a port map associates.
pub(super) struct Formals<'s> {
    /// What has them, in words.
    pub holder: String,
    pub ports: Vec<(DeclId, DeclKey)>,
    /// Their subtypes, in the same order.
    pub subs: &'s [(DeclKey, Result<Sub, Stop>)],
    /// What the generic types they are of denote.
    pub types: Option<&'s Arc<TypeScope>>,
    /// The package instance that declares the component that has them, and
    /// the arena of the component.
    pub seen: Option<(Arena, Arc<Instance>)>,
}
