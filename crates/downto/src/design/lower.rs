//! One design entity elaborated for one header, lowered to a [`Unit`].
//!
//! Evaluation gives each subtype its bounds, and typing says which
//! declarations it is made of: an evaluated subtype does not tell the types
//! of two instances of a package apart (LRM 4.9, 6.2). Both are walked
//! together.
use super::model::*;
use crate::base::{FastMap, Name};
use crate::db::{Db, Project};
use crate::elab::{self, Header, OpenPorts};
use crate::eval::subtype::{ArraySub, Scalar};
use crate::eval::value::{ArrayData, Dir};
use crate::eval::{self, DeclVal, Kind, Num, Stop, Sub};
use crate::hir::{DeclId, DeclKind};
use crate::index::{UnitKind, UnitSource};
use crate::resolve::{self, Arena, Container, DeclKey, Instance, RegionSeg, Table};
use crate::ty::{self, AliasTy, DeclTy, ResolutionInd, Subtype, Ty, Uninstantiated};
use std::sync::Arc;

/// What this version leaves out of every unit.
const PENDING: &[Part] = &[
    Part::PortDefaults,
    Part::DeclaredObjects,
    Part::Regions,
    Part::Instances,
    Part::Processes,
    Part::Subprograms,
    Part::Attributes,
];

/// Where an entry of a unit is in the sources, free of byte offsets.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Place {
    /// The defining name of a design unit.
    Unit(UnitSource),
    /// The defining name of a declaration.
    Decl(DeclKey),
}

/// Why something is not known, as far as lowering can tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gap {
    /// An index range that no actual gives.
    Open,
    /// Evaluation stopped at the declaration, in its subtype alone or in
    /// its value too.
    Stopped {
        key: DeclKey,
        stop: Stop,
        subtype: bool,
    },
    /// A legal construct that is not lowered, in words.
    Unsupported(&'static str),
}

/// A unit with the place of each [`SpanId`] and the gap behind each
/// [`UnknownId`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lowered {
    pub unit: Arc<Unit>,
    pub places: Vec<Place>,
    pub gaps: Vec<Gap>,
}

/// A fact of an earlier stage that lowering relies on does not hold: a
/// fault of the tool, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broken(pub String);

type R<T> = Result<T, Broken>;

fn broken<T>(what: impl Into<String>) -> R<T> {
    Err(Broken(what.into()))
}

/// The unit of the design entity elaborated with `header`, whose ports in
/// `open` leave an index range open.
#[salsa::tracked(returns(clone))]
pub fn design_unit_query(
    db: &dyn Db,
    project: Project,
    header: Header,
    open: OpenPorts,
) -> Result<Arc<Lowered>, Broken> {
    db.note_execution("design_unit");
    unit(db, project, &header, &open).map(Arc::new)
}

fn unit(db: &dyn Db, project: Project, h: &Header, open: &OpenPorts) -> R<Lowered> {
    let (Some(id), Some(architecture)) = (
        resolve::unit_id(db, h.entity),
        resolve::unit_id(db, h.arch).and_then(|i| i.secondary),
    ) else {
        return broken("the design entity has no name");
    };
    let mut b = Build::new(db, project, h.entity);
    b.places = vec![Place::Unit(h.entity), Place::Unit(h.arch)];
    let (entity_span, architecture_span) = (SpanId(0), SpanId(1));
    let generics = h
        .generics
        .iter()
        .map(|(k, g)| b.generic(k, g))
        .collect::<R<_>>()?;
    let ports = h
        .ports
        .iter()
        .map(|(k, s)| {
            let open = open.iter().find(|(o, _)| o == k).map(|(_, s)| s);
            b.port(k, open.map_or(s.as_ref(), Ok).map_err(|e| *e))
        })
        .collect::<R<_>>()?;
    let unit = Unit {
        library: id.library,
        entity: id.primary,
        architecture,
        entity_span,
        architecture_span,
        declarations: b.declarations,
        types: b.types,
        unknowns: b.unknowns,
        generics,
        ports,
        objects: b.objects,
        globals: Vec::new(),
        regions: vec![Region {
            parent: None,
            label: None,
            kind: RegionKind::DesignEntity,
            span: architecture_span,
        }],
        instances: Vec::new(),
        processes: Vec::new(),
        subprograms: Vec::new(),
        exprs: Vec::new(),
        stmts: Vec::new(),
        attributes: Vec::new(),
        pending: PENDING.to_vec(),
    };
    Ok(Lowered {
        unit: Arc::new(unit),
        places: b.places,
        gaps: b.gaps,
    })
}

/// The expanded names of the named declarations of a design unit, in order:
/// an attribute specification has the name of the attribute and declares none.
#[cfg(test)]
pub(crate) fn declaration_names(db: &dyn Db, project: Project, unit: UnitSource) -> Vec<String> {
    let table = table(db, Arena::Unit(unit));
    let mut b = Build::new(db, project, unit);
    let ids: Vec<DeclarationId> = table
        .keys
        .iter()
        .flatten()
        .filter(|k| {
            let kind = ty::decl_kind(db, k);
            !matches!(kind, Some(DeclKind::AttributeSpec { .. }))
        })
        .map(|k| b.declaration(k).unwrap())
        .collect();
    ids.into_iter()
        .map(|d| expanded_name(&b.declarations, d))
        .collect()
}

fn table(db: &dyn Db, arena: Arena) -> Arc<Table> {
    let (file, ast, key) = crate::infer::split(arena);
    resolve::table_query(db, file, ast, key)
}

/// The declaration a subtype is lowered for: what an index range left open
/// is reported at, once for the declaration.
struct Holder {
    what: String,
    span: SpanId,
    open: Option<UnknownId>,
}

/// What elaboration gives a generic.
enum Actual<'a> {
    Value(&'a Result<eval::Const, Stop>),
    Package(&'a eval::PackageActual),
    NotElaborated,
}

/// The tables of a unit while it is lowered.
struct Build<'a> {
    db: &'a dyn Db,
    project: Project,
    /// The declarations of the entity with their static subtypes.
    tree: Arc<crate::hir::ItemTree>,
    table: Arc<Table>,
    statics: Arc<eval::ArenaValues>,
    declared: FastMap<Container, DeclarationId>,
    declarations: Vec<Declaration>,
    interned: FastMap<Type, TypeId>,
    types: Vec<Type>,
    unknowns: Vec<Unknown>,
    objects: Vec<Object>,
    places: Vec<Place>,
    gaps: Vec<Gap>,
}

impl<'a> Build<'a> {
    /// Empty tables for a unit of the design entity `entity`.
    fn new(db: &'a dyn Db, project: Project, entity: UnitSource) -> Self {
        let arena = Arena::Unit(entity);
        Self {
            db,
            project,
            tree: crate::hir::item_tree(db, entity),
            table: table(db, arena),
            statics: eval::arena_values(db, project, arena),
            declared: FastMap::default(),
            declarations: Vec::new(),
            interned: FastMap::default(),
            types: Vec::new(),
            unknowns: Vec::new(),
            objects: Vec::new(),
            places: Vec::new(),
            gaps: Vec::new(),
        }
    }

    fn span(&mut self, key: &DeclKey) -> SpanId {
        self.places.push(Place::Decl(key.clone()));
        SpanId((self.places.len() - 1) as u32)
    }

    fn unknown(&mut self, gap: Gap, what: String, span: SpanId) -> UnknownId {
        self.unknowns.push(Unknown { what, span });
        self.gaps.push(gap);
        UnknownId((self.unknowns.len() - 1) as u32)
    }

    fn object(&mut self, object: Object) -> ObjectId {
        self.objects.push(object);
        ObjectId((self.objects.len() - 1) as u32)
    }

    fn declaration_of(&self, key: &DeclKey) -> R<DeclId> {
        match self.table.find(key) {
            Some(d) => Ok(d),
            None => broken(format!("{} is not declared by the entity", key.name)),
        }
    }

    /// The subtype indication of an object, as typing sees it.
    fn indication(&self, key: &DeclKey) -> Option<Subtype> {
        match ty::decl_type(self.db, self.project, key) {
            DeclTy::Object(s) => Some(s),
            _ => None,
        }
    }

    fn generic(&mut self, key: &DeclKey, g: &elab::Generic) -> R<Generic> {
        let d = self.declaration_of(key)?;
        let kind = self.tree.decl(d).kind.clone();
        let actual = match g {
            elab::Generic::Value(v) => Actual::Value(v),
            elab::Generic::Package(p) => Actual::Package(p),
            elab::Generic::Other => Actual::NotElaborated,
            // Only an instantiation gives a generic type an actual.
            elab::Generic::Type { .. } => {
                return broken(format!(
                    "generic type {} of the root has an actual",
                    key.name
                ));
            }
        };
        self.generic_as(key, &kind, actual)
    }

    /// The generic `key`, declared as `kind`, with its actual.
    fn generic_as(&mut self, key: &DeclKey, kind: &DeclKind, actual: Actual<'_>) -> R<Generic> {
        let span = self.span(key);
        let name = &key.name;
        let mut missing = |class| {
            let what = format!("what generic {class} {name} denotes");
            self.unknown(Gap::Unsupported("is not elaborated"), what, span)
        };
        let kind = match (kind, actual) {
            (_, Actual::Value(v)) => GenericKind::Constant(self.constant(key, v, span)?),
            (_, Actual::Package(p)) => GenericKind::Package(Known::Known(self.package(key, p)?)),
            (DeclKind::InterfaceType, _) => GenericKind::Type(Known::Unknown(missing("type"))),
            (DeclKind::InterfacePackage { .. }, _) => {
                GenericKind::Package(Known::Unknown(missing("package")))
            }
            (DeclKind::InterfaceSubprogram { .. }, _) => {
                GenericKind::Subprogram(Callee::Unknown(missing("subprogram")))
            }
            _ => return broken(format!("generic {name} has no value")),
        };
        Ok(Generic {
            name: name.clone(),
            kind,
            span,
        })
    }

    /// The package instance the generic package `key` denotes.
    fn package(&mut self, key: &DeclKey, actual: &eval::PackageActual) -> R<PackageActual> {
        let p = match actual {
            eval::PackageActual::Named(c) => {
                return Ok(PackageActual::Library(self.container(c)?));
            }
            eval::PackageActual::Elaborated(p) => p,
        };
        let site = Container::Decl(key.clone());
        let types = ty::instance_types(self.db, self.project, site.clone());
        let Some(of @ Uninstantiated::Package(package)) = &types.of else {
            return broken(format!("generic package {} is of no package", key.name));
        };
        let Some(shape) = ty::shape(self.db, self.project, &site, of) else {
            return broken(format!(
                "the package of generic {} is not declared",
                key.name
            ));
        };
        let package = self.container(package)?;
        let instance = Arc::new(Instance::new(site, shape.inst.depth));
        let mut generics = Vec::with_capacity(types.formals.len());
        for f in &types.formals {
            let seen = DeclKey {
                instance: Some(instance.clone()),
                ..f.key.clone()
            };
            let nested = p.generic_package(&f.key);
            let actual = match (p.generic(self.db, &f.key), &nested) {
                (Some(DeclVal::Constant(v)), _) => Actual::Value(v),
                (_, Some(p)) => Actual::Package(p),
                _ => Actual::NotElaborated,
            };
            generics.push(self.generic_as(&seen, &f.kind, actual)?);
        }
        Ok(PackageActual::Local { package, generics })
    }

    fn constant(
        &mut self,
        key: &DeclKey,
        v: &Result<eval::Const, Stop>,
        span: SpanId,
    ) -> R<ObjectId> {
        let name = &key.name;
        let mut holder = Holder {
            what: format!("generic {name}"),
            span,
            open: None,
        };
        let indication = self.indication(key);
        // No generic constant is of an access type (LRM 6.5.2): its value is
        // that of a declaration with an error.
        let known = match v {
            Ok(c) => value(&c.value).map(|v| (c, v)).ok_or(Stop::Failed),
            Err(stop) => Err(*stop),
        };
        let (ty, value) = match known {
            Ok((c, v)) => {
                let Some(d) = &indication else {
                    return broken(format!("generic {name} has a value and no type"));
                };
                (self.subtype(&c.sub, d, &mut holder)?, Known::Known(v))
            }
            Err(stop) => {
                let value = self.unknown(
                    Gap::Stopped {
                        key: key.clone(),
                        stop,
                        subtype: false,
                    },
                    format!("the value of generic {name}"),
                    span,
                );
                // An open index range is as unknown as the value that would
                // give it.
                holder.open = Some(value);
                // The entity's own generics keep their static subtype.
                let fixed = self
                    .table
                    .find(key)
                    .and_then(|d| self.statics.decls.get(d.0 as usize).cloned());
                let ty = match (&indication, fixed) {
                    (Some(d), Some(DeclVal::Object(Ok(s)))) => self.subtype(&s, d, &mut holder)?,
                    _ => Known::Unknown(value),
                };
                (ty, Known::Unknown(value))
            }
        };
        Ok(self.object(Object {
            name: name.clone(),
            kind: ObjectKind::Constant,
            ty,
            init: Some(Init::Value(value)),
            region: RegionId(0),
            span,
        }))
    }

    fn port(&mut self, key: &DeclKey, sub: Result<&Sub, Stop>) -> R<Port> {
        let span = self.span(key);
        let name = &key.name;
        let DeclKind::InterfaceObject { mode, .. } = self.tree.decl(self.declaration_of(key)?).kind
        else {
            return broken(format!("{name} is no port"));
        };
        let mut holder = Holder {
            what: format!("port {name}"),
            span,
            open: None,
        };
        let stopped = |stop| Gap::Stopped {
            key: key.clone(),
            stop,
            subtype: true,
        };
        let indication = self.indication(key);
        let ty = match (sub, &indication) {
            (Ok(s), Some(d)) => self.subtype(s, d, &mut holder)?,
            (Ok(_), None) => return broken(format!("port {name} has a subtype and no type")),
            (Err(stop), _) => Known::Unknown(self.unknown(
                stopped(stop),
                format!("the subtype of port {name}"),
                span,
            )),
        };
        let resolution = match &indication {
            Some(s) => self.resolution(s, 0)?,
            None => None,
        };
        let resolution = match (resolution, &ty) {
            (Some(r), _) => r,
            // One entry is enough where the subtype is not known either.
            (None, Known::Unknown(u)) => Resolution::Unknown(*u),
            // An indication with an error, or parts nested past the limit.
            (None, Known::Known(_)) => Resolution::Unknown(self.unknown(
                stopped(Stop::NotStatic(eval::Why::Typing)),
                format!("how port {name} is resolved"),
                span,
            )),
        };
        let object = self.object(Object {
            name: name.clone(),
            kind: ObjectKind::Port { resolution },
            ty,
            init: None,
            region: RegionId(0),
            span,
        });
        Ok(Port {
            object,
            mode: mode.into(),
        })
    }

    fn intern(&mut self, t: Type) -> TypeId {
        if let Some(&id) = self.interned.get(&t) {
            return id;
        }
        let id = TypeId(self.types.len() as u32);
        self.types.push(t.clone());
        self.interned.insert(t, id);
        id
    }

    /// The entry of the evaluated subtype `s` that `d` indicates, after
    /// those it is made of.
    fn subtype(&mut self, s: &Sub, d: &Subtype, holder: &mut Holder) -> R<Known<TypeId>> {
        if let Ty::Decl(k) = &d.base
            && matches!(ty::decl_kind(self.db, k), Some(DeclKind::InterfaceType))
        {
            let what = format!("the subtype of {}", holder.what);
            let gap = Gap::Unsupported("is of a generic type, which is not elaborated");
            return Ok(Known::Unknown(self.unknown(gap, what, holder.span)));
        }
        let kind = match s {
            Sub::Scalar(s) => {
                let mark = d.mark.as_ref().filter(|_| d.constraint.is_none());
                return Ok(Known::Known(self.scalar(s, &d.base, mark, holder)?));
            }
            Sub::Array(a) => match self.array(a, d, holder)? {
                Ok(kind) => kind,
                Err(u) => return Ok(Known::Unknown(u)),
            },
            Sub::Record(r) => {
                let Some(ty::TypeKind::Record { fields: declared }) = self.definition(&d.base)
                else {
                    return broken(format!("{} has a record subtype of no record", holder.what));
                };
                if declared.len() != r.fields.len() {
                    return broken(format!("{} has a record of another type", holder.what));
                }
                let mut fields = Vec::with_capacity(r.fields.len());
                for ((name, sub), (_, d)) in r.fields.iter().zip(declared.iter()) {
                    match self.subtype(sub, d, holder)? {
                        Known::Known(ty) => fields.push(Field {
                            name: name.clone(),
                            ty,
                        }),
                        unknown => return Ok(unknown),
                    }
                }
                TypeKind::Record { fields }
            }
            // An access, file or protected type, which no generic constant
            // and no port has (LRM 6.5.2): an error typing reports.
            Sub::Other(_) => {
                let Place::Decl(key) = self.places[holder.span.index()].clone() else {
                    return broken(format!("{} has no declaration", holder.what));
                };
                return Ok(Known::Unknown(self.unknown(
                    Gap::Stopped {
                        key,
                        stop: Stop::Failed,
                        subtype: true,
                    },
                    format!("the subtype of {}", holder.what),
                    holder.span,
                )));
            }
        };
        // The mark names the subtype unless a constraint follows it, or a
        // value or actual gave it an index range.
        let mut of_key = |k: &DeclKey| ty::decl_type(self.db, self.project, k);
        let filled = closed(s) && ty::fully_constrained(d, &mut of_key) == Some(false);
        let mark = d
            .mark
            .as_ref()
            .filter(|_| d.constraint.is_none() && !filled);
        Ok(Known::Known(self.entry(&d.base, mark, kind)?))
    }

    fn definition(&self, t: &Ty) -> Option<ty::TypeKind> {
        ty::type_def(self.db, self.project, t).map(|d| d.kind)
    }

    fn entry(&mut self, base: &Ty, mark: Option<&DeclKey>, kind: TypeKind) -> R<TypeId> {
        let base = match base {
            Ty::Decl(k) => BaseType::Declared(self.declaration(k)?),
            Ty::UniversalInteger => BaseType::UniversalInteger,
            Ty::UniversalReal => BaseType::UniversalReal,
            Ty::Error => return broken("a subtype of an erroneous type was evaluated"),
        };
        let mark = mark.map(|k| self.declaration(k)).transpose()?;
        Ok(self.intern(Type { base, mark, kind }))
    }

    fn scalar(
        &mut self,
        s: &Scalar,
        base: &Ty,
        mark: Option<&DeclKey>,
        holder: &Holder,
    ) -> R<TypeId> {
        let kind = match (s.kind, s.range.left, s.range.right) {
            (Kind::Real, Num::R(left), Num::R(right)) => TypeKind::Floating {
                range: Bounds::Static(Range {
                    left: Real::new(left.get()),
                    direction: s.range.dir.into(),
                    right: Real::new(right.get()),
                }),
            },
            (kind, Num::I(left), Num::I(right)) => {
                let range = Bounds::Static(Range {
                    left,
                    direction: s.range.dir.into(),
                    right,
                });
                match (kind, self.definition(base)) {
                    (Kind::Enum(_), Some(ty::TypeKind::Enumeration { literals })) => {
                        TypeKind::Enumeration {
                            literals: literals.to_vec(),
                            range,
                        }
                    }
                    (Kind::Phys, Some(ty::TypeKind::Physical { units })) => TypeKind::Physical {
                        units: self.units(base, &units, holder)?,
                        range,
                    },
                    (Kind::Int, _) => TypeKind::Integer { range },
                    _ => return broken(format!("{} has a scalar of another type", holder.what)),
                }
            }
            _ => return broken(format!("{} has a range of another type", holder.what)),
        };
        self.entry(base, mark, kind)
    }

    /// The units of a physical type with their positions, which are
    /// locally static (LRM 5.2.4.1).
    fn units(&mut self, t: &Ty, units: &[Name], holder: &Holder) -> R<Vec<PhysicalUnit>> {
        let Ty::Decl(key) = t else {
            return broken("a physical type is not declared");
        };
        let table = table(self.db, key.arena);
        let values = eval::arena_values(self.db, self.project, key.arena);
        let mut out = Vec::with_capacity(units.len());
        for name in units {
            let found = table.keys.iter().zip(&values.decls).find_map(|(k, v)| {
                let k = k.as_ref()?;
                match v {
                    DeclVal::Unit(p) if k.name == *name && k.region == key.region => {
                        Some((k.clone(), *p))
                    }
                    _ => None,
                }
            });
            let position = match found {
                Some((_, Ok(p))) => Known::Known(p),
                Some((key, Err(stop))) => Known::Unknown(self.unknown(
                    Gap::Stopped {
                        key,
                        stop,
                        subtype: false,
                    },
                    format!("the position of physical unit {name}"),
                    holder.span,
                )),
                None => return broken(format!("physical unit {name} is not declared")),
            };
            out.push(PhysicalUnit {
                name: name.clone(),
                position,
            });
        }
        Ok(out)
    }

    fn array(
        &mut self,
        a: &ArraySub,
        d: &Subtype,
        holder: &mut Holder,
    ) -> R<Result<TypeKind, UnknownId>> {
        let Some(ty::TypeKind::Array {
            indices, element, ..
        }) = self.definition(&d.base)
        else {
            return broken(format!("{} has an array subtype of no array", holder.what));
        };
        if indices.len() != a.index.len() {
            return broken(format!("{} has an array of another type", holder.what));
        }
        let mut indexes = Vec::with_capacity(a.index.len());
        for (i, (s, d_index)) in a.index.iter().zip(&indices).enumerate() {
            let ty = match &d_index.subtype {
                Some(t) => {
                    let mark = t.mark.as_ref().filter(|_| t.constraint.is_none());
                    self.scalar(s, &t.base, mark, holder)?
                }
                None => self.scalar(s, &beside(&s.ty, &d.base), None, holder)?,
            };
            let range = match a.bounds.as_ref().and_then(|b| b.get(i)) {
                Some(b) => IndexRange::Static(range(b)),
                None => IndexRange::Unknown(self.open(holder)),
            };
            indexes.push(Index { ty, range });
        }
        Ok(match self.subtype(&a.element, &element, holder)? {
            Known::Known(element) => Ok(TypeKind::Array { indexes, element }),
            Known::Unknown(u) => Err(u),
        })
    }

    fn open(&mut self, holder: &mut Holder) -> UnknownId {
        if let Some(u) = holder.open {
            return u;
        }
        let u = self.unknown(
            Gap::Open,
            format!("an index range of {}", holder.what),
            holder.span,
        );
        holder.open = Some(u);
        u
    }

    /// The entry of a declaration outside the unit's own tables.
    fn declaration(&mut self, k: &DeclKey) -> R<DeclarationId> {
        self.container(&Container::Decl(k.clone()))
    }

    /// The entry of a design unit or of a declaration.
    fn container(&mut self, c: &Container) -> R<DeclarationId> {
        if let Some(&id) = self.declared.get(c) {
            return Ok(id);
        }
        let ((library, path), uninstantiated, place) = match c {
            Container::Unit(u) => (self.unit_path(*u)?, None, Place::Unit(*u)),
            Container::Decl(k) => {
                let uninstantiated = match k.instance {
                    Some(_) => Some(self.declaration(&k.uninstantiated())?),
                    None => None,
                };
                (self.path(k)?, uninstantiated, Place::Decl(k.clone()))
            }
        };
        self.places.push(place);
        let span = SpanId((self.places.len() - 1) as u32);
        let id = DeclarationId(self.declarations.len() as u32);
        self.declarations.push(Declaration {
            library,
            path,
            uninstantiated,
            span,
        });
        self.declared.insert(c.clone(), id);
        Ok(id)
    }

    /// The way to a declaration from its library: through the package
    /// instance it is seen through, if any, and then the regions around it.
    fn path(&mut self, k: &DeclKey) -> R<(Name, Vec<Segment>)> {
        let ((library, mut path), from) = match (&k.instance, k.arena) {
            (Some(i), _) => {
                let outer = match &i.container {
                    Container::Unit(u) => self.unit_path(*u)?,
                    Container::Decl(c) => self.path(c)?,
                };
                (outer, i.depth as usize)
            }
            (None, Arena::Unit(u)) => (self.unit_path(u)?, 0),
            // No slice yet names a declaration of a process or subprogram.
            (None, Arena::Body(_)) => return broken(format!("{} is local to a body", k.name)),
        };
        // The regions around the declaration, then the declaration, each as
        // the uninstantiated package declares it.
        for (i, seg) in k.region.iter().enumerate().skip(from) {
            let RegionSeg::Decl(name, which) = seg else {
                return broken(format!("{} is local to a statement", k.name));
            };
            path.push(self.segment(&DeclKey {
                arena: k.arena,
                region: k.region[..i].into(),
                name: name.clone(),
                which: which.clone(),
                instance: None,
            })?);
        }
        path.push(self.segment(&k.uninstantiated())?);
        Ok((library, path))
    }

    /// The step to the declaration `k`, of no instance, from the region
    /// that declares it.
    fn segment(&mut self, k: &DeclKey) -> R<Segment> {
        let table = table(self.db, k.arena);
        if table.find(k).is_none() {
            return broken(format!("{} is not declared", k.name));
        }
        let profile = self.profile(k);
        // The declarations of one name are few, those of a region many.
        let homograph = if table.homograph_count(&k.region, &k.name) < 2 {
            0
        } else {
            let of = table.keys.iter().flatten();
            of.filter(|o| o.name == k.name && o.region == k.region)
                .take_while(|o| *o != k)
                .filter(|o| self.profile(o) == profile)
                .count() as u32
        };
        let signature = match profile {
            None => None,
            Some(None) => Some(Signature::Unknown),
            Some(Some((parameters, result))) => Some(Signature::Types {
                parameters: parameters
                    .into_iter()
                    .map(|t| self.signature_type(t))
                    .collect::<R<_>>()?,
                result: result.map(|t| self.signature_type(t)).transpose()?,
            }),
        };
        Ok(Segment::Name {
            name: k.name.clone(),
            signature,
            homograph,
        })
    }

    /// The types that tell an overloadable declaration from others of its
    /// name (LRM 4.5.3): none for any other declaration, and none within
    /// where typing gives it no profile.
    fn profile(&self, k: &DeclKey) -> Option<Option<Profile>> {
        if !resolve::overloadable(&ty::decl_kind(self.db, k)?) {
            return None;
        }
        let signature = match ty::decl_type(self.db, self.project, k) {
            DeclTy::Subprogram(p) | DeclTy::Alias(AliasTy::Subprogram { profile: p, .. }) => {
                p.signature()
            }
            DeclTy::Literal(t) => ty::Signature {
                params: Vec::new(),
                result: Some(t),
            },
            _ => return Some(None),
        };
        let of = |t: Ty| match t {
            Ty::Error => None,
            t => Some(match own_type(&t, k) {
                Some(path) => ProfileType::Own(path),
                None => ProfileType::Other(t),
            }),
        };
        let parameters: Option<Vec<ProfileType>> = signature.params.into_iter().map(of).collect();
        let result = match signature.result.map(of) {
            Some(None) => return Some(None),
            r => r.flatten(),
        };
        Some(parameters.map(|p| (p, result)))
    }

    fn signature_type(&mut self, t: ProfileType) -> R<SignatureType> {
        match t {
            ProfileType::Own(path) => Ok(SignatureType::Generic(path)),
            ProfileType::Other(Ty::Decl(t)) => Ok(SignatureType::Declared(self.declaration(&t)?)),
            ProfileType::Other(_) => broken("a signature has a type without a declaration"),
        }
    }

    fn unit_path(&self, u: UnitSource) -> R<(Name, Vec<Segment>)> {
        let Some(id) = resolve::unit_id(self.db, u) else {
            return broken("a design unit has no name");
        };
        let mut path = vec![Segment::Name {
            name: id.primary,
            signature: None,
            homograph: 0,
        }];
        match (id.kind, id.secondary) {
            (_, Some(a)) => path.push(Segment::Architecture(a)),
            (UnitKind::PackageBody, None) => path.push(Segment::Body),
            _ => {}
        }
        Ok((id.library, path))
    }

    /// How a subtype resolves the sources of a signal (LRM 6.3, 6.4.2.3):
    /// by the resolution indication nearest to it among those of its mark,
    /// or as the parts of its type do. None where that is not known.
    fn resolution(&mut self, s: &Subtype, depth: u32) -> R<Option<Resolution>> {
        if depth > NESTING {
            return Ok(None);
        }
        let mut s = s.clone();
        for _ in 0..MARKS {
            if let Some(r) = &s.resolution {
                return self.indicated(r, &s.base, depth);
            }
            match s
                .mark
                .as_ref()
                .map(|m| ty::decl_type(self.db, self.project, m))
            {
                Some(DeclTy::Subtype(next)) => s = next,
                _ => return self.of_type(&s.base, depth),
            }
        }
        Ok(None)
    }

    fn of_type(&mut self, t: &Ty, depth: u32) -> R<Option<Resolution>> {
        match self.definition(t) {
            Some(
                ty::TypeKind::Enumeration { .. }
                | ty::TypeKind::Integer
                | ty::TypeKind::Floating
                | ty::TypeKind::Physical { .. },
            ) => Ok(Some(Resolution::Unresolved)),
            Some(ty::TypeKind::Array { element, .. }) => {
                Ok(self.resolution(&element, depth + 1)?.map(elements))
            }
            Some(ty::TypeKind::Record { fields: list }) => {
                let mut out = Vec::with_capacity(list.len());
                for (_, f) in list.iter() {
                    match self.resolution(f, depth + 1)? {
                        Some(r) => out.push(r),
                        None => return Ok(None),
                    }
                }
                Ok(Some(fields(out)))
            }
            _ => Ok(None),
        }
    }

    fn indicated(&mut self, r: &ResolutionInd, base: &Ty, depth: u32) -> R<Option<Resolution>> {
        if depth > NESTING {
            return Ok(None);
        }
        match (r, r_kind(r, || self.definition(base))) {
            (ResolutionInd::Function(k), _) => Ok(Some(Resolution::Function(self.declaration(k)?))),
            (ResolutionInd::Element(inner), Some(ty::TypeKind::Array { element, .. })) => Ok(self
                .indicated(inner, &element.base, depth + 1)?
                .map(elements)),
            (ResolutionInd::Record(given), Some(ty::TypeKind::Record { fields: list })) => {
                let given: FastMap<&Name, &ResolutionInd> =
                    given.iter().map(|(n, r)| (n, r)).collect();
                let mut out = Vec::with_capacity(list.len());
                for (n, f) in list.iter() {
                    let part = match given.get(n) {
                        Some(r) => self.indicated(r, &f.base, depth + 1)?,
                        None => self.resolution(f, depth + 1)?,
                    };
                    match part {
                        Some(r) => out.push(r),
                        None => return Ok(None),
                    }
                }
                Ok(Some(fields(out)))
            }
            _ => Ok(None),
        }
    }
}

/// The parameter types and the result type of a [`Signature`].
type Profile = (Vec<ProfileType>, Option<ProfileType>);

/// A type of a [`Profile`]: one of the generic list of the subprogram, by
/// its path from there, or another.
#[derive(PartialEq)]
enum ProfileType {
    Own(Vec<Name>),
    Other(Ty),
}

/// The names that lead from the subprogram `k` to the type `t`, where its
/// own generic list declares `t` or the generic package `t` is seen through.
fn own_type(t: &Ty, k: &DeclKey) -> Option<Vec<Name>> {
    let Ty::Decl(t) = t else {
        return None;
    };
    // The names after the region of `k`, of what a declaration is seen
    // through first.
    fn names(t: &DeclKey, k: &DeclKey) -> Option<Vec<Name>> {
        let (mut names, from) = match &t.instance {
            Some(i) => match &i.container {
                Container::Decl(c) => (names(c, k)?, i.depth as usize),
                Container::Unit(_) => return None,
            },
            None => {
                let inside = t.arena == k.arena
                    && t.region.starts_with(&k.region)
                    && matches!(t.region.get(k.region.len()),
                        Some(RegionSeg::Decl(n, w)) if *n == k.name && *w == k.which);
                if !inside {
                    return None;
                }
                (Vec::new(), k.region.len() + 1)
            }
        };
        let around = t.region.iter().skip(from).map(|s| match s {
            RegionSeg::Decl(n, _) => Some(n.clone()),
            _ => None,
        });
        names.extend(around.collect::<Option<Vec<_>>>()?);
        names.push(t.name.clone());
        Some(names)
    }
    names(t, k)
}

/// The definition of the type a resolution indication applies to, where
/// the indication reaches into it.
fn r_kind(r: &ResolutionInd, of: impl FnOnce() -> Option<ty::TypeKind>) -> Option<ty::TypeKind> {
    match r {
        ResolutionInd::Element(_) | ResolutionInd::Record(_) => of(),
        ResolutionInd::Function(_) | ResolutionInd::Unknown => None,
    }
}

/// How deeply nested composite types are followed for their resolution.
const NESTING: u32 = 64;

/// How many subtype declarations in a row are followed to the type.
const MARKS: u32 = 1024;

/// The type `t` that evaluation found in the definition of `of`: seen
/// through the package instance `of` is seen through when the same
/// uninstantiated package declares both.
fn beside(t: &Ty, of: &Ty) -> Ty {
    if let (Ty::Decl(k), Ty::Decl(of)) = (t, of)
        && k.instance.is_none()
        && let Some(i) = &of.instance
        && k.arena == of.arena
        && let depth = i.depth as usize
        && k.region
            .get(..depth)
            .is_some_and(|r| Some(r) == of.region.get(..depth))
    {
        return Ty::Decl(DeclKey {
            instance: of.instance.clone(),
            ..k.clone()
        });
    }
    t.clone()
}

/// Whether a subtype leaves no index range open.
fn closed(s: &Sub) -> bool {
    match s {
        Sub::Scalar(_) | Sub::Other(_) => true,
        Sub::Array(a) => a.bounds.is_some() && closed(&a.element),
        Sub::Record(r) => r.fields.iter().all(|(_, f)| closed(f)),
    }
}

/// The resolution of an array whose elements resolve as `r`: an array no
/// part of which is resolved is unresolved.
fn elements(r: Resolution) -> Resolution {
    match r {
        Resolution::Unresolved => Resolution::Unresolved,
        r => Resolution::Elements(Box::new(r)),
    }
}

/// The resolution of a record whose elements resolve as `list`.
fn fields(list: Vec<Resolution>) -> Resolution {
    if list.iter().all(|r| *r == Resolution::Unresolved) {
        Resolution::Unresolved
    } else {
        Resolution::Fields(list)
    }
}

impl From<Dir> for Direction {
    fn from(d: Dir) -> Self {
        match d {
            Dir::To => Self::To,
            Dir::Downto => Self::Downto,
        }
    }
}

impl From<crate::hir::Mode> for Mode {
    fn from(m: crate::hir::Mode) -> Self {
        use crate::hir::Mode as M;
        match m {
            M::In => Self::In,
            M::Out => Self::Out,
            M::Inout => Self::Inout,
            M::Buffer => Self::Buffer,
            M::Linkage => Self::Linkage,
        }
    }
}

fn range(b: &eval::value::Bounds) -> Range {
    Range {
        left: b.left,
        direction: b.dir.into(),
        right: b.right,
    }
}

/// A value of evaluation; none for one that holds an access value, file or
/// protected object, which belongs to the evaluation that made it.
fn value(v: &eval::Value) -> Option<Value> {
    Some(match v {
        eval::Value::Int(i) => Value::Integer(*i),
        eval::Value::Real(r) => Value::Real(Real::new(r.get())),
        eval::Value::Array(a) => Value::Array(ArrayValue {
            ranges: a.dims.iter().map(range).collect(),
            elements: match &a.data {
                ArrayData::Bytes(b) => Elements::Positions(b.clone()),
                ArrayData::Ints(v) => Elements::Integers(v.clone()),
                ArrayData::Reals(v) => {
                    Elements::Reals(v.iter().map(|r| Real::new(r.get())).collect())
                }
                ArrayData::Boxed(v) => {
                    Elements::Values(v.iter().map(value).collect::<Option<_>>()?)
                }
            },
        }),
        eval::Value::Record(r) => Value::Record(r.iter().map(value).collect::<Option<_>>()?),
        eval::Value::Access(_) | eval::Value::File(_) | eval::Value::Protected(_) => return None,
    })
}
