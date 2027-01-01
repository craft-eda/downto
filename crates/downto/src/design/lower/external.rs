//! External names (LRM 8.7): the objects that elaboration bound them to. One
//! of the unit itself is that object. Any other is an entry of the table of
//! objects outside the unit, with its path from the root.
use super::actual::Named;
use super::*;
use crate::eval::{ExtBind, ExtWhat};
use crate::hir::{Expr as HirExpr, ExprId as Hir};
use crate::resolve::RegionSeg;

/// What one that is not bound to an object is, in words.
const UNBOUND: &str = "is an external name whose object is not known";
const VARIABLE: &str = "is an external name of a variable, which is not lowered";
const ALIAS: &str = "is an external name of an alias, which is not followed";
const PACKAGED: &str =
    "is an external name of an object of a package in a block, which is not lowered";
const LONGER: &str =
    "is an external name with more elements than its object has, which is not lowered";
const UNSETTLED: &str =
    "is an external name of a signal of the unit whose subtype or resolution is not known";

/// The entries of the objects that external names denote.
#[derive(Default)]
pub(super) struct Externals {
    /// By the path from the root. The place in the unit, as the path of the
    /// block and the name, is there for an object of the unit.
    known: FastMap<Arc<str>, (GlobalId, Option<Local>)>,
}

type Local = (Arc<str>, Name);

impl Externals {
    /// Take the entry of the object at `path` out.
    pub(super) fn forget(&mut self, path: &str) {
        self.known.remove(path);
    }
}

/// How the index ranges that a name gives an object compare with its own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Same,
    Other,
    /// There are more elements than the object has.
    Longer,
}

/// The gap of the external name `x`, which has no object where elaboration
/// stopped.
fn unbound(arena: Arena, x: Hir) -> Gap {
    Gap::Read {
        at: vec![(arena, Loc::Expr(x))],
        around: None,
        stop: Stop::NotStatic(Why::External),
        limit: Some(UNBOUND),
    }
}

impl Build<'_> {
    /// The object that the external name `x` denotes, with the index ranges
    /// that its subtype indication gives, or why it is not known.
    pub(super) fn external(
        &mut self,
        arena: Arena,
        x: Hir,
        what: &str,
        span: SpanId,
    ) -> R<Result<Named, Gap>> {
        let ev = self.replay()?.ev(arena);
        let (found, ty) = (ev.external_object(x), ev.seen_type(x));
        ev.take_issues();
        let Some((bind, view)) = found else {
            return Ok(Err(unbound(arena, x)));
        };
        let (Some(path), Some(ty)) = (bind.target.clone(), ty) else {
            return Ok(Err(unbound(arena, x)));
        };
        // Elaboration compares the types unless the indication has an error.
        let own = match &bind.what {
            ExtWhat::Constant(c) => Some(c.sub.ty()),
            ExtWhat::Object { sub, .. } => Some(sub.ty()),
            _ => None,
        };
        let seen = view.as_ref().map_or(&ty, Sub::ty);
        if own.is_some_and(|own| !eval::same_ty(seen, own)) {
            return Ok(Err(unbound(arena, x)));
        }
        let of = match &bind.what {
            ExtWhat::None(_) => return Ok(Err(unbound(arena, x))),
            ExtWhat::Constant(c) => {
                let init = match value(&c.value) {
                    Some(v) => v,
                    None => return Ok(Err(unbound(arena, x))),
                };
                let of = Subtype::of(ty.clone());
                let t = self.subtype(&c.sub, &of, &mut Holder::new(what, span))?;
                if matches!(c.sub, Sub::Scalar(_)) {
                    let expr = self.expr(t, ExprKind::Value(init), span);
                    return Ok(Ok(Named { expr, ty: t }));
                }
                let init = Some(Init::Value(Known::Known(init)));
                self.outside_unit(&path, None, (ObjectKind::Constant, t, init), span)
            }
            // A package is one wherever its objects are named.
            ExtWhat::Decl(key) => self.object_name(key, span)?,
            ExtWhat::Object { key, .. } if eval::library_key(self.db, key) => {
                self.object_name(key, span)?
            }
            ExtWhat::Object { sub, key } => {
                let (sub, key) = (sub.clone(), key.clone());
                match self.external_signal(&bind, &path, (&key, &sub, &ty), what, span)? {
                    Ok(n) => n,
                    Err(why) => return Ok(Err(Gap::Unsupported(why))),
                }
            }
        };
        let (Ok(view), Known::Known(own)) = (view, of.ty) else {
            return Ok(Ok(of));
        };
        let mark = self.mark();
        let t = self.subtype(&view, &Subtype::of(ty), &mut Holder::new(what, span))?;
        let Known::Known(seen) = t else {
            let expr = self.expr(t, ExprKind::Convert(of.expr), span);
            return Ok(Ok(Named { expr, ty: t }));
        };
        Ok(match self.seen_as(own, seen) {
            View::Same => {
                self.undo(&mark);
                Ok(of)
            }
            View::Longer => Err(Gap::Unsupported(LONGER)),
            View::Other => {
                let expr = self.expr(t, ExprKind::Convert(of.expr), span);
                Ok(Named { expr, ty: t })
            }
        })
    }

    /// The signal `key` of the subtype `sub` at `path`, or why it is not
    /// lowered.
    fn external_signal(
        &mut self,
        bind: &ExtBind,
        path: &Arc<str>,
        (key, sub, ty): (&DeclKey, &Sub, &Ty),
        what: &str,
        span: SpanId,
    ) -> R<Result<Named, &'static str>> {
        let kind = match ty::decl_kind(self.db, key) {
            Some(DeclKind::Alias { .. }) => return Ok(Err(ALIAS)),
            Some(DeclKind::Variable { .. }) => return Ok(Err(VARIABLE)),
            Some(kind) => kind,
            None => return broken(format!("the object {} is not declared", key.name)),
        };
        let packaged = key.region.iter().any(|s| matches!(s, RegionSeg::Decl(..)));
        if packaged || key.instance.is_some() {
            return Ok(Err(PACKAGED));
        }
        if let Some(n) = self.entered(path, span) {
            return Ok(Ok(n));
        }
        let unknowns = self.unknowns.len();
        // As its declaration says, unless a generic type of another unit is there.
        let of = self.indication(key).filter(|d| d.base == *ty);
        let of = of.unwrap_or_else(|| Subtype::of(ty.clone()));
        let t = self.subtype(sub, &of, &mut Holder::new(what, span))?;
        let resolution = self.signal_resolution(key, what, &t, span)?;
        let kind = match kind {
            DeclKind::InterfaceObject { .. } => ObjectKind::Port { resolution },
            DeclKind::Signal(k) => ObjectKind::Signal {
                resolution,
                guarded: match k {
                    hir::SignalKind::Plain => None,
                    hir::SignalKind::Register => Some(SignalKind::Register),
                    hir::SignalKind::Bus => Some(SignalKind::Bus),
                },
            },
            _ => return broken(format!("the object {} is no signal", key.name)),
        };
        let own = bind.local.as_ref().filter(|l| l.hops.is_empty());
        let own = own.map(|l| (l.rel.clone(), l.name.clone()));
        // The entry of an object of the unit does not stay, and nothing else
        // would name what is not known of it.
        if own.is_some() && self.unknowns.len() > unknowns {
            return Ok(Err(UNSETTLED));
        }
        Ok(Ok(self.outside_unit(path, own, (kind, t, None), span)))
    }

    /// The name of the object at `path`, whose entry is made from its kind,
    /// subtype and initial value where there is none.
    fn outside_unit(
        &mut self,
        path: &Arc<str>,
        own: Option<Local>,
        (kind, ty, init): (ObjectKind, Known<TypeId>, Option<Init>),
        span: SpanId,
    ) -> Named {
        if let Some(n) = self.entered(path, span) {
            return n;
        }
        let id = GlobalId(self.globals.len() as u32);
        self.externals.known.insert(path.clone(), (id, own));
        self.globals.push(Global {
            origin: GlobalOrigin::External(Known::Known(path.clone())),
            kind,
            ty,
            init,
            span,
        });
        let expr = self.expr(ty, ExprKind::Global(id), span);
        Named { expr, ty }
    }

    /// The name of the object at `path`, if it has an entry.
    fn entered(&mut self, path: &str, span: SpanId) -> Option<Named> {
        let id = self.externals.known.get(path)?.0;
        let ty = self.globals[id.index()].ty;
        let expr = self.expr(ty, ExprKind::Global(id), span);
        Some(Named { expr, ty })
    }

    /// How the type `seen` of a name compares with the type `own` of its
    /// object (LRM 8.7, 9.2.3). A type nests as deep as its declaration.
    fn seen_as(&self, own: TypeId, seen: TypeId) -> View {
        let mut out = View::Same;
        let mut todo = vec![(own, seen)];
        while let Some((own, seen)) = todo.pop() {
            if own == seen {
                continue;
            }
            match (
                &self.types[own.index()].kind,
                &self.types[seen.index()].kind,
            ) {
                (
                    TypeKind::Array {
                        indexes: a,
                        element,
                    },
                    TypeKind::Array {
                        indexes: b,
                        element: other,
                    },
                ) => {
                    for (a, b) in a.iter().zip(b) {
                        match (&a.range, &b.range) {
                            (IndexRange::Static(a), IndexRange::Static(b)) => {
                                if expr::length(a) != expr::length(b) {
                                    return View::Longer;
                                }
                                if a != b {
                                    out = View::Other;
                                }
                            }
                            (a, b) if a == b => {}
                            _ => out = View::Other,
                        }
                    }
                    todo.push((*element, *other));
                }
                (TypeKind::Record { fields: a }, TypeKind::Record { fields: b }) => {
                    todo.extend(a.iter().zip(b).map(|(a, b)| (a.ty, b.ty)));
                }
                _ => {}
            }
        }
        out
    }

    /// Name each object of the unit that an external name denotes as what it
    /// is. Its block can stand after the name, so that is done once all are
    /// there.
    pub(super) fn own_externals(&mut self) {
        let known = std::mem::take(&mut self.externals.known);
        let own: FastMap<GlobalId, Local> = known
            .into_values()
            .filter_map(|(g, own)| Some((g, own?)))
            .collect();
        if own.is_empty() {
            return;
        }
        // The path of each block from the unit, which stands after the block
        // around it.
        let mut paths: Vec<String> = Vec::with_capacity(self.regions.len());
        for (r, s) in self.regions.iter().zip(&self.steps) {
            let around = r.parent.map_or("", |p| paths[p.index()].as_str());
            paths.push(format!("{around}{}", s.path));
        }
        let of_path: FastMap<&str, RegionId> = (paths.iter().map(String::as_str))
            .zip((0..).map(RegionId))
            .collect();
        let wanted: FastMap<(RegionId, &Name), GlobalId> = own
            .iter()
            .filter_map(|(g, (rel, name))| Some(((*of_path.get(&**rel)?, name), *g)))
            .collect();
        let mut objects: FastMap<GlobalId, ObjectId> = FastMap::default();
        for (i, o) in (0..).map(ObjectId).zip(&self.objects) {
            let is_signal = matches!(o.kind, ObjectKind::Port { .. } | ObjectKind::Signal { .. });
            if is_signal
                && o.package.is_none()
                && let Some(&g) = wanted.get(&(o.region, &o.name))
            {
                objects.insert(g, i);
            }
        }
        // The others keep their order.
        let mut next = 0;
        let place: Vec<Result<ObjectId, GlobalId>> = (0..self.globals.len() as u32)
            .map(|g| match objects.get(&GlobalId(g)) {
                Some(&o) => Ok(o),
                None => {
                    next += 1;
                    Err(GlobalId(next - 1))
                }
            })
            .collect();
        for x in &mut self.exprs {
            if let ExprKind::Global(g) = &x.kind {
                match place[g.index()] {
                    Ok(o) => {
                        x.ty = self.objects[o.index()].ty;
                        x.kind = ExprKind::Object(o);
                    }
                    Err(g) => x.kind = ExprKind::Global(g),
                }
            }
        }
        let mut stays = place.iter().map(Result::is_err);
        self.globals.retain(|_| stays.next().unwrap_or(true));
    }

    /// The declaration of the signal or variable that the name `x` denotes by an
    /// external name, directly or through aliases, if elaboration bound it.
    pub(super) fn external_key(&mut self, arena: Arena, x: Hir) -> R<Option<DeclKey>> {
        Ok(match self.external_bound(arena, x)?.map(|b| b.what) {
            Some(ExtWhat::Object { key, .. }) => Some(key),
            _ => None,
        })
    }

    /// What the external name in `x`, directly or through aliases, is bound to.
    pub(super) fn external_bound(&mut self, arena: Arena, x: Hir) -> R<Option<ExtBind>> {
        let (mut arena, mut x) = (arena, x);
        // Aliases that name each other are an error.
        for _ in 0..256 {
            let ev = self.replay()?.ev(arena);
            let (root, _) = ev.parts(x);
            if let HirExpr::External { .. } = ev.expr_of(root) {
                let found = ev.external_object(root);
                ev.take_issues();
                return Ok(found.map(|f| f.0));
            }
            let alias = ev.seen_decl(root).filter(|k| {
                k.instance.is_none()
                    && matches!(ty::decl_kind(self.db, k), Some(DeclKind::Alias { .. }))
            });
            let Some(k) = alias else { return Ok(None) };
            (arena, x) = (k.arena, self.alias_target(&k)?.1);
        }
        Ok(None)
    }
}
