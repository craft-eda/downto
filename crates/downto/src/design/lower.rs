//! One design entity elaborated for one header, lowered to a [`Unit`].
use super::model::*;
use crate::base::{FastMap, Name};
use crate::db::{Db, Project};
use crate::elab::{self, Header};
use crate::eval::subtype::{ArraySub, Scalar};
use crate::eval::value::{ArrayData, Dir};
use crate::eval::{self, DeclVal, Kind, Num, Stop, Sub};
use crate::hir::{DeclId, DeclKind};
use crate::index::UnitSource;
use crate::resolve::{self, Arena, DeclKey, Def, Table};
use crate::ty::{self, DeclTy, ResolutionInd, Subtype, Ty};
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

/// A unit with the place of each [`SpanId`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lowered {
    pub unit: Arc<Unit>,
    pub places: Vec<Place>,
}

/// The unit of the design entity elaborated with `header`. Equal headers
/// share it, and so do the texts before and after an edit that changes
/// nothing the unit holds.
#[salsa::tracked(returns(clone))]
pub fn design_unit_query(db: &dyn Db, project: Project, header: Header) -> Arc<Lowered> {
    db.note_execution("design_unit");
    Arc::new(unit(db, project, &header))
}

fn unit(db: &dyn Db, project: Project, h: &Header) -> Lowered {
    let id = resolve::unit_id(db, h.entity);
    let architecture = resolve::unit_id(db, h.arch).and_then(|i| i.secondary);
    let arena = Arena::Unit(h.entity);
    let (file, ast, key) = crate::infer::split(arena);
    let mut b = Build {
        db,
        project,
        tree: crate::hir::item_tree(db, h.entity),
        table: resolve::table_query(db, file, ast, key),
        statics: eval::arena_values(db, project, arena),
        interned: FastMap::default(),
        types: Vec::new(),
        unknowns: Vec::new(),
        places: vec![Place::Unit(h.entity), Place::Unit(h.arch)],
    };
    let (entity_span, architecture_span) = (SpanId(0), SpanId(1));
    let generics = h.generics.iter().map(|(k, g)| b.generic(k, g)).collect();
    let mut ports = Vec::with_capacity(h.ports.len());
    let mut objects = Vec::with_capacity(h.ports.len());
    for (k, s) in h.ports.iter() {
        ports.push(Port {
            object: ObjectId(objects.len() as u32),
            mode: b.mode(k),
            default: None,
        });
        objects.push(b.port(k, s));
    }
    let missing = || Name::new("?");
    let unit = Unit {
        library: id.as_ref().map_or_else(missing, |i| i.library.clone()),
        entity: id.map_or_else(missing, |i| i.primary),
        architecture: architecture.unwrap_or_else(missing),
        entity_span,
        architecture_span,
        types: b.types,
        unknowns: b.unknowns,
        generics,
        ports,
        objects,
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
    Lowered {
        unit: Arc::new(unit),
        places: b.places,
    }
}

/// The declaration a subtype is lowered for: what an index range left open
/// is reported at, once for the declaration.
struct Holder {
    what: String,
    span: SpanId,
    open: Option<UnknownId>,
}

/// The tables of a unit while it is lowered.
struct Build<'a> {
    db: &'a dyn Db,
    project: Project,
    /// The declarations of the entity with their static subtypes.
    tree: Arc<crate::hir::ItemTree>,
    table: Arc<Table>,
    statics: Arc<eval::ArenaValues>,
    interned: FastMap<Type, TypeId>,
    types: Vec<Type>,
    unknowns: Vec<Unknown>,
    places: Vec<Place>,
}

impl Build<'_> {
    fn span(&mut self, key: &DeclKey) -> SpanId {
        self.places.push(Place::Decl(key.clone()));
        SpanId((self.places.len() - 1) as u32)
    }

    fn unknown(&mut self, reason: Reason, message: String, span: SpanId) -> UnknownId {
        self.unknowns.push(Unknown {
            reason,
            message,
            span,
        });
        UnknownId((self.unknowns.len() - 1) as u32)
    }

    /// Why evaluation gave no `what`.
    fn stopped(&mut self, stop: Stop, what: &str, span: SpanId) -> UnknownId {
        match stop {
            Stop::Failed => self.unknown(
                Reason::Error,
                format!("{what} is not known because of an error in the design"),
                span,
            ),
            Stop::NotStatic(why) => self.unknown(
                Reason::Unsupported,
                format!("{what} is not evaluated ({})", why.word()),
                span,
            ),
        }
    }

    fn declaration(&self, key: &DeclKey) -> Option<DeclId> {
        self.table.find(key)
    }

    fn mode(&self, key: &DeclKey) -> Mode {
        match self.declaration(key).map(|d| &self.tree.decl(d).kind) {
            Some(DeclKind::InterfaceObject { mode, .. }) => *mode,
            _ => Mode::In,
        }
    }

    /// The subtype a declaration of the entity has whatever the values of
    /// the generics are, which can leave index ranges open.
    fn declared(&self, key: &DeclKey) -> Option<Sub> {
        let d = self.declaration(key)?;
        match self.statics.decls.get(d.0 as usize)? {
            DeclVal::Object(Ok(s)) => Some(s.clone()),
            _ => None,
        }
    }

    fn generic(&mut self, key: &DeclKey, g: &elab::Generic) -> Generic {
        let span = self.span(key);
        let name = &key.name;
        let mut holder = Holder {
            what: format!("generic {name}"),
            span,
            open: None,
        };
        // The subtype of a value has no marks within it, so the declared one
        // is the better where it leaves nothing to the value.
        let declared = self.declared(key).filter(closed);
        let kind = match g {
            elab::Generic::Value(Ok(c)) => GenericKind::Constant {
                ty: self.subtype(declared.as_ref().unwrap_or(&c.sub), &mut holder),
                value: match value(&c.value) {
                    Some(v) => Known::Known(v),
                    None => Known::Unknown(self.unknown(
                        Reason::Unsupported,
                        format!("the value of generic {name} is an object of its evaluation"),
                        span,
                    )),
                },
            },
            elab::Generic::Value(Err(stop)) => {
                let value = self.stopped(*stop, &format!("the value of generic {name}"), span);
                // An open index range is as unknown as the value that would
                // give it.
                holder.open = Some(value);
                GenericKind::Constant {
                    ty: match self.declared(key) {
                        Some(s) => self.subtype(&s, &mut holder),
                        None => Known::Unknown(value),
                    },
                    value: Known::Unknown(value),
                }
            }
            elab::Generic::Type { sub, .. } => GenericKind::Type {
                ty: self.subtype(sub, &mut holder),
            },
            elab::Generic::Other => {
                let kind = self.declaration(key).map(|d| &self.tree.decl(d).kind);
                let (class, make): (_, fn(UnknownId) -> GenericKind) = match kind {
                    Some(DeclKind::InterfaceType) => ("type", |u| GenericKind::Type {
                        ty: Known::Unknown(u),
                    }),
                    Some(DeclKind::InterfacePackage { .. }) => {
                        ("package", |u| GenericKind::Package {
                            denotes: Known::Unknown(u),
                        })
                    }
                    _ => ("subprogram", |u| GenericKind::Subprogram {
                        denotes: Known::Unknown(u),
                    }),
                };
                make(self.unknown(
                    Reason::Unsupported,
                    format!("what generic {class} {name} denotes is not elaborated"),
                    span,
                ))
            }
        };
        Generic {
            name: name.clone(),
            kind,
            span,
        }
    }

    fn port(&mut self, key: &DeclKey, sub: &Result<Sub, Stop>) -> Object {
        let span = self.span(key);
        let name = &key.name;
        let mut holder = Holder {
            what: format!("port {name}"),
            span,
            open: None,
        };
        let declared = match ty::decl_type(self.db, self.project, key) {
            DeclTy::Object(s) => Some(s),
            _ => None,
        };
        let ty = match sub {
            Ok(s) => self.subtype(s, &mut holder),
            Err(stop) => match (self.declared(key), &declared) {
                (Some(s), _) if *stop != Stop::Failed => self.subtype(&s, &mut holder),
                (_, Some(d)) if *stop != Stop::Failed && self.leaves_open(d) => {
                    Known::Unknown(self.open(&mut holder))
                }
                _ => Known::Unknown(self.stopped(
                    *stop,
                    &format!("the subtype of port {name}"),
                    span,
                )),
            },
        };
        let resolution = match declared.and_then(|s| self.resolution(&s, 0)) {
            Some(r) => r,
            // One reason is enough where the subtype is not known either.
            None => Resolution::Unknown(match ty {
                Known::Unknown(u) => u,
                Known::Known(_) => self.unknown(
                    Reason::Unsupported,
                    format!("how port {name} is resolved is not known"),
                    span,
                ),
            }),
        };
        Object {
            name: name.clone(),
            kind: ObjectKind::Port { resolution },
            ty,
            value: None,
            region: RegionId(0),
            span,
        }
    }

    /// Whether a subtype indication leaves an index range open.
    fn leaves_open(&self, s: &Subtype) -> bool {
        let mut of_key = |k: &DeclKey| ty::decl_type(self.db, self.project, k);
        ty::fully_constrained(s, &mut of_key) == Some(false)
    }

    fn open(&mut self, holder: &mut Holder) -> UnknownId {
        if let Some(u) = holder.open {
            return u;
        }
        let u = self.unknown(
            Reason::Unconstrained,
            format!(
                "{} leaves an index range open that no actual gives (LRM 5.3.2.2, 14.2)",
                holder.what
            ),
            holder.span,
        );
        holder.open = Some(u);
        u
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

    /// The entry of an evaluated subtype, after those it is made of.
    fn subtype(&mut self, s: &Sub, holder: &mut Holder) -> Known<TypeId> {
        let made = match s {
            Sub::Scalar(s) => self.scalar(s, holder),
            Sub::Array(a) => self.array(a, holder),
            Sub::Record(r) => {
                let mut fields = Vec::with_capacity(r.fields.len());
                for (name, sub) in &r.fields {
                    match self.subtype(sub, holder) {
                        Known::Known(ty) => fields.push(Field {
                            name: name.clone(),
                            ty,
                        }),
                        unknown => return unknown,
                    }
                }
                Ok(self.entry(&r.ty, r.name.clone(), TypeKind::Record { fields }))
            }
            // An access, file or protected type, which no generic constant
            // and no port has (LRM 6.5.2).
            Sub::Other(t) => Err(self.unknown(
                Reason::Unsupported,
                format!("{} is of type {}", holder.what, self.path(t)),
                holder.span,
            )),
        };
        match made {
            Ok(id) => Known::Known(id),
            Err(u) => Known::Unknown(u),
        }
    }

    fn entry(&mut self, ty: &Ty, mark: Option<Name>, kind: TypeKind) -> TypeId {
        let base = self.path(ty);
        self.intern(Type { base, mark, kind })
    }

    fn scalar(&mut self, s: &Scalar, holder: &mut Holder) -> Result<TypeId, UnknownId> {
        let direction = direction(s.range.dir);
        let kind = match (s.kind, s.range.left, s.range.right) {
            (Kind::Real, Num::R(left), Num::R(right)) => TypeKind::Floating {
                range: RealRange {
                    left,
                    direction,
                    right,
                },
            },
            (Kind::Int, Num::I(left), Num::I(right)) => TypeKind::Integer {
                range: Range {
                    left,
                    direction,
                    right,
                },
            },
            (Kind::Enum(_), Num::I(left), Num::I(right)) => TypeKind::Enumeration {
                literals: match ty::type_def(self.db, self.project, &s.ty).map(|d| d.kind) {
                    Some(ty::TypeKind::Enumeration { literals }) => literals,
                    _ => Vec::new(),
                },
                range: Range {
                    left,
                    direction,
                    right,
                },
            },
            (Kind::Phys, Num::I(left), Num::I(right)) => TypeKind::Physical {
                units: self.units(&s.ty, holder),
                range: Range {
                    left,
                    direction,
                    right,
                },
            },
            _ => {
                return Err(self.unknown(
                    Reason::Unsupported,
                    format!(
                        "the range of the subtype of {} is not evaluated",
                        holder.what
                    ),
                    holder.span,
                ));
            }
        };
        Ok(self.entry(&s.ty, s.name.clone(), kind))
    }

    /// The units of a physical type with their positions, which are
    /// locally static (LRM 5.2.4.1).
    fn units(&mut self, t: &Ty, holder: &Holder) -> Vec<PhysicalUnit> {
        let (Ty::Decl(key), Some(ty::TypeKind::Physical { units })) =
            (t, ty::type_def(self.db, self.project, t).map(|d| d.kind))
        else {
            return Vec::new();
        };
        let (file, ast, body) = crate::infer::split(key.arena);
        let table = resolve::table_query(self.db, file, ast, body);
        let values = eval::arena_values(self.db, self.project, key.arena);
        let mut out = Vec::with_capacity(units.len());
        for name in units {
            let position = table
                .keys
                .iter()
                .zip(&values.decls)
                .find_map(|(k, v)| match (k, v) {
                    (Some(k), DeclVal::Unit(p)) if k.name == name && k.region == key.region => {
                        p.ok()
                    }
                    _ => None,
                });
            let position = match position {
                Some(p) => Known::Known(p),
                None => Known::Unknown(self.unknown(
                    Reason::Unsupported,
                    format!("the position of physical unit {name} is not evaluated"),
                    holder.span,
                )),
            };
            out.push(PhysicalUnit { name, position });
        }
        out
    }

    fn array(&mut self, a: &ArraySub, holder: &mut Holder) -> Result<TypeId, UnknownId> {
        let mut indexes = Vec::with_capacity(a.index.len());
        for (i, s) in a.index.iter().enumerate() {
            let ty = self.scalar(s, holder)?;
            let range = match a.bounds.as_ref().and_then(|b| b.get(i)) {
                Some(b) => Known::Known(range(b)),
                None => Known::Unknown(self.open(holder)),
            };
            indexes.push(Index { ty, range });
        }
        let element = match self.subtype(&a.element, holder) {
            Known::Known(t) => t,
            Known::Unknown(u) => return Err(u),
        };
        let kind = TypeKind::Array { indexes, element };
        Ok(self.entry(&a.ty, a.name.clone(), kind))
    }

    fn path(&self, t: &Ty) -> Arc<str> {
        match t {
            Ty::Decl(k) => self.name(k),
            Ty::UniversalInteger => "universal_integer".into(),
            Ty::UniversalReal => "universal_real".into(),
            Ty::Error => "?".into(),
        }
    }

    /// A declaration as an expanded name.
    fn name(&self, k: &DeclKey) -> Arc<str> {
        let text = resolve::describe(self.db, &Def::Decl(k.clone()), &k.name);
        text.rsplit_once('@').map_or(&*text, |(p, _)| p).into()
    }

    /// How a subtype resolves the sources of a signal (LRM 6.3, 6.4.2.3):
    /// by the resolution indication nearest to it among those of its mark,
    /// or as the parts of its type do. None where that is not known.
    fn resolution(&self, s: &Subtype, depth: u32) -> Option<Resolution> {
        if depth > NESTING {
            return None;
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
        None
    }

    fn of_type(&self, t: &Ty, depth: u32) -> Option<Resolution> {
        match ty::type_def(self.db, self.project, t)?.kind {
            ty::TypeKind::Enumeration { .. }
            | ty::TypeKind::Integer
            | ty::TypeKind::Floating
            | ty::TypeKind::Physical { .. } => Some(Resolution::Unresolved),
            ty::TypeKind::Array { element, .. } => {
                Some(elements(self.resolution(&element, depth + 1)?))
            }
            ty::TypeKind::Record { fields: list } => {
                let list = list.iter().map(|(_, f)| self.resolution(f, depth + 1));
                Some(fields(list.collect::<Option<_>>()?))
            }
            _ => None,
        }
    }

    fn indicated(&self, r: &ResolutionInd, base: &Ty, depth: u32) -> Option<Resolution> {
        if depth > NESTING {
            return None;
        }
        let kind = || ty::type_def(self.db, self.project, base).map(|d| d.kind);
        match r {
            ResolutionInd::Function(k) => Some(Resolution::Function(self.name(k))),
            ResolutionInd::Unknown => None,
            ResolutionInd::Element(inner) => match kind()? {
                ty::TypeKind::Array { element, .. } => {
                    Some(elements(self.indicated(inner, &element.base, depth + 1)?))
                }
                _ => None,
            },
            ResolutionInd::Record(given) => match kind()? {
                ty::TypeKind::Record { fields: list } => {
                    let given: FastMap<&Name, &ResolutionInd> =
                        given.iter().map(|(n, r)| (n, r)).collect();
                    let list = list.iter().map(|(n, f)| match given.get(n) {
                        Some(r) => self.indicated(r, &f.base, depth + 1),
                        None => self.resolution(f, depth + 1),
                    });
                    Some(fields(list.collect::<Option<_>>()?))
                }
                _ => None,
            },
        }
    }
}

/// How deeply nested composite types are followed for their resolution.
const NESTING: u32 = 64;

/// How many subtype declarations in a row are followed to the type.
const MARKS: u32 = 1024;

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

fn direction(d: Dir) -> Direction {
    match d {
        Dir::To => Direction::To,
        Dir::Downto => Direction::Downto,
    }
}

fn range(b: &crate::eval::value::Bounds) -> Range {
    Range {
        left: b.left,
        direction: direction(b.dir),
        right: b.right,
    }
}

/// A value of evaluation; none for an access value, file or protected
/// object, which belongs to the evaluation that made it.
fn value(v: &eval::Value) -> Option<Value> {
    Some(match v {
        eval::Value::Int(i) => Value::Integer(*i),
        eval::Value::Real(r) => Value::Real(*r),
        eval::Value::Array(a) => Value::Array(ArrayValue {
            ranges: a.dims.iter().map(range).collect(),
            elements: match &a.data {
                ArrayData::Bytes(b) => Elements::Positions(b.clone()),
                ArrayData::Ints(v) => Elements::Integers(v.clone()),
                ArrayData::Reals(v) => Elements::Reals(v.clone()),
                ArrayData::Boxed(v) => {
                    Elements::Composites(v.iter().map(value).collect::<Option<_>>()?)
                }
            },
        }),
        eval::Value::Record(r) => Value::Record(r.iter().map(value).collect::<Option<_>>()?),
        eval::Value::Access(_) | eval::Value::File(_) | eval::Value::Protected(_) => return None,
    })
}
