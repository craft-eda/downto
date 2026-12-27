//! Access types and the objects their values designate (LRM 5.4, 8.1).
//!
//! The designated subtype can lead back to the access type, and types can
//! designate one another in a chain as long as the source. An access type
//! met again while it is lowered, or too deep in others, gets an entry whose
//! designated subtype is filled in later.
use super::actual::Named;
use super::subprogram::Declared;
use super::*;
use crate::eval::subtype::Opaque;
use crate::hir::TypeDef;
use std::collections::VecDeque;

/// How many subtypes around each other are lowered before a designated
/// subtype waits for them to end.
const INLINE: u32 = 64;

/// What tells an access subtype of a unit from the others.
#[derive(Clone, PartialEq, Eq, Hash)]
struct AccessKey {
    base: DeclKey,
    /// The block, process or callee that elaborates the type, and the
    /// package instance that has it.
    place: Option<Scope>,
    held: usize,
    mark: Option<DeclKey>,
    /// The designated subtype, where a constraint gives it.
    designated: Option<Result<Sub, Stop>>,
    /// The generic types visible, by address.
    scope: usize,
}

/// What an entry was made from, to make it again.
#[derive(Clone)]
pub(super) struct Recipe {
    pub sub: Sub,
    pub subtype: Subtype,
    pub scope: Option<Arc<TypeScope>>,
}

/// An access subtype whose designated subtype is being lowered.
struct Opening {
    key: AccessKey,
    /// Its entry, if something in the designated subtype has it.
    id: Option<TypeId>,
    /// The outermost one of these that something within it has.
    reaches: usize,
}

/// One whose designated subtype is not lowered yet.
struct Waiting {
    id: TypeId,
    key: AccessKey,
    recipe: Recipe,
    what: String,
    span: SpanId,
}

/// The access subtypes of a unit.
#[derive(Default)]
pub(super) struct Accesses {
    found: FastMap<AccessKey, TypeId>,
    /// The keys of each entry, and what it was made from.
    made: FastMap<TypeId, (Vec<AccessKey>, Recipe)>,
    /// Those that lead back to themselves, by base type and mark.
    cyclic: FastMap<(BaseType, Option<DeclarationId>), Vec<TypeId>>,
    opening: Vec<Opening>,
    waiting: VecDeque<Waiting>,
    /// How many subtypes around each other are being lowered.
    pub depth: u32,
}

/// A designated subtype before it is lowered.
enum Designated {
    Subtype(Box<(Sub, Subtype)>),
    Entry(Known<TypeId>),
}

/// What to call the object that `what` designates, at any distance.
fn designated_by(what: &str) -> String {
    match what.starts_with("what ") {
        true => what.to_owned(),
        false => format!("what {what} designates"),
    }
}

impl Accesses {
    /// Forget the entries `types`, which came last and go.
    pub fn forget(&mut self, from: usize, types: &[Type]) {
        for (i, t) in types.iter().enumerate() {
            if !matches!(t.kind, TypeKind::Access { .. }) {
                continue;
            }
            let id = TypeId((from + i) as u32);
            for key in self.made.remove(&id).into_iter().flat_map(|m| m.0) {
                self.found.remove(&key);
            }
            if let Some(list) = self.cyclic.get_mut(&(t.base, t.mark)) {
                list.retain(|t| *t != id);
            }
        }
        for o in &mut self.opening {
            o.id = o.id.filter(|t| t.index() < from);
        }
        self.waiting.retain(|w| w.id.index() < from);
    }

    fn keep(&mut self, id: TypeId, key: AccessKey, r: &Recipe) {
        let made = self.made.entry(id);
        let made = made.or_insert_with(|| (Vec::new(), r.clone()));
        made.0.push(key.clone());
        self.found.insert(key, id);
    }

    pub fn is_waiting(&self) -> bool {
        self.depth == 0 && !self.waiting.is_empty()
    }

    /// What the entry `t` was made from.
    pub fn recipe(&self, t: TypeId) -> Option<&Recipe> {
        self.made.get(&t).map(|(_, r)| r)
    }
}

impl Build<'_> {
    /// Whether the declaration `k` is of an object that can have no access
    /// type (LRM 4.2.2.1, 5.4.1, 6.4.2.2 to 6.4.2.5, 6.5.2, 6.7).
    fn is_no_access(&self, k: &DeclKey) -> bool {
        match ty::decl_kind(self.db, k) {
            Some(DeclKind::Variable { shared }) => shared,
            Some(DeclKind::InterfaceObject { class, .. }) => {
                class != hir::ObjectClass::Variable || self.contexts.is_empty()
            }
            Some(
                DeclKind::Signal(_)
                | DeclKind::Constant { .. }
                | DeclKind::GenerateParameter
                | DeclKind::File
                | DeclKind::Attribute,
            ) => true,
            _ => false,
        }
    }

    /// The entry of the access subtype `o` that `d` indicates. A constraint is
    /// that of the designated subtype (LRM 5.4.1).
    pub(super) fn access(
        &mut self,
        o: &Arc<Opaque>,
        d: &Subtype,
        holder: &Holder,
    ) -> R<Known<TypeId>> {
        if let Place::Decl(k) = &self.places[holder.span.index()]
            && self.is_no_access(k)
        {
            // An error typing reports.
            let gap = self.stopped(k, Stop::Failed, true);
            let what = format!("the subtype of {}", holder.what);
            return Ok(Known::Unknown(self.unknown(gap, what, holder.span)));
        }
        let Ty::Decl(base) = &d.base else {
            return broken(format!("{} is of no declared access type", holder.what));
        };
        // The constraint of a record or array around it leaves no mark.
        let mark = match (&o.designated, &d.mark) {
            _ if d.constraint.is_some() => None,
            (None, m) => Some(m.as_ref().unwrap_or(base).clone()),
            (Some(_), Some(m)) if m != base => {
                let own = Subtype {
                    mark: Some(m.clone()),
                    ..Subtype::of(d.base.clone())
                };
                match self.sub_of(&own)? {
                    Ok(Sub::Other(s)) if s == *o => Some(m.clone()),
                    _ => None,
                }
            }
            (Some(_), _) => None,
        };
        let key = AccessKey {
            base: base.clone(),
            place: match self.declared_at(base) {
                Declared::At(i) => Some(self.contexts[i].scope),
                Declared::Library | Declared::Elsewhere => None,
            },
            held: self.held_by(base),
            mark: mark.clone(),
            designated: o.designated.clone(),
            scope: self.scope.as_ref().map_or(0, |s| Arc::as_ptr(s) as usize),
        };
        // Two constraints without a value need not be equal, nor have one cause.
        let apart = mark.is_none() && matches!(o.designated, Some(Err(_)));
        if let Some(&t) = self.accesses.found.get(&key)
            && !apart
        {
            return Ok(Known::Known(t));
        }
        let recipe = Recipe {
            sub: Sub::Other(o.clone()),
            subtype: Subtype {
                mark: mark.clone(),
                ..Subtype::of(d.base.clone())
            },
            scope: self.scope.clone(),
        };
        let base_type = self.base(&d.base)?;
        let own = mark.as_ref().map(|k| self.declaration(k)).transpose()?;
        let open = |designated| Type {
            base: base_type,
            mark: own,
            kind: TypeKind::Access { designated },
        };
        let hole = Known::Unknown(UnknownId(u32::MAX));
        if let Some(i) = self.accesses.opening.iter().rposition(|o| o.key == key) {
            if let Some(last) = self.accesses.opening.last_mut() {
                last.reaches = last.reaches.min(i);
            }
            let id = match self.accesses.opening[i].id {
                Some(id) => id,
                None => self.push_type(open(hole)),
            };
            self.accesses.opening[i].id = Some(id);
            return Ok(Known::Known(id));
        }
        let designated = self.designated(o, &recipe.subtype, holder)?;
        let levels = match &designated {
            Designated::Subtype(s) => s.0.levels() + 1,
            Designated::Entry(_) => 0,
        };
        if self.accesses.depth > 0 && self.accesses.depth.saturating_add(levels) > INLINE {
            let id = self.push_type(open(hole));
            if let Some(last) = self.accesses.opening.last_mut() {
                last.reaches = 0;
            }
            self.accesses.keep(id, key.clone(), &recipe);
            self.accesses.waiting.push_back(Waiting {
                id,
                key,
                recipe,
                what: holder.what.clone(),
                span: holder.span,
            });
            return Ok(Known::Known(id));
        }
        let before = self.mark();
        let at = self.accesses.opening.len();
        self.accesses.opening.push(Opening {
            key,
            id: None,
            reaches: usize::MAX,
        });
        let to = self.lower_designated(designated, holder)?;
        let Some(done) = self.accesses.opening.pop() else {
            return broken("an access type is not open");
        };
        if let Some(last) = self.accesses.opening.last_mut() {
            last.reaches = last.reaches.min(done.reaches);
        }
        let ty = open(to);
        let id = match done.id {
            None => self.intern(ty),
            Some(id) => {
                self.fill(id, ty.clone());
                // The same subtype in another call or block.
                let old = self.accesses.cyclic.get(&(ty.base, ty.mark));
                let same = |t: &&TypeId| self.is_same(**t, id);
                let old = (old.filter(|_| done.reaches >= at))
                    .and_then(|list| list.iter().find(same).copied());
                match old {
                    Some(old) => {
                        self.undo(&before);
                        old
                    }
                    None => {
                        let of = (ty.base, ty.mark);
                        self.accesses.cyclic.entry(of).or_default().push(id);
                        id
                    }
                }
            }
        };
        self.accesses.keep(id, done.key, &recipe);
        Ok(Known::Known(id))
    }

    /// Lower the designated subtypes that wait, unless subtypes around them
    /// are being lowered.
    pub(super) fn settle_accesses(&mut self) -> R<()> {
        while self.accesses.depth == 0
            && let Some(w) = self.accesses.waiting.pop_front()
        {
            let holder = Holder::new(&w.what, w.span);
            let Recipe {
                sub,
                subtype,
                scope,
            } = w.recipe;
            let Sub::Other(o) = &sub else {
                return broken(format!("{} is of no access type", w.what));
            };
            self.accesses.depth = 1;
            self.accesses.opening.push(Opening {
                key: w.key,
                id: Some(w.id),
                reaches: usize::MAX,
            });
            let to = self.within(scope, |b| {
                let to = b.designated(o, &subtype, &holder)?;
                b.lower_designated(to, &holder)
            })?;
            self.accesses.opening.pop();
            self.accesses.depth = 0;
            let ty = Type {
                kind: TypeKind::Access { designated: to },
                ..self.types[w.id.index()].clone()
            };
            self.fill(w.id, ty);
        }
        Ok(())
    }

    /// Add an entry that is filled in later.
    fn push_type(&mut self, t: Type) -> TypeId {
        self.types.push(t);
        TypeId((self.types.len() - 1) as u32)
    }

    fn fill(&mut self, id: TypeId, t: Type) {
        self.types[id.index()] = t.clone();
        self.interned.entry(t).or_insert(id);
    }

    /// Whether the entries `a` and `b` are the same subtype, though they lead
    /// to entries of their own.
    fn is_same(&self, a: TypeId, b: TypeId) -> bool {
        let mut met = FastSet::default();
        let mut todo = vec![(a, b)];
        while let Some((a, b)) = todo.pop() {
            if a == b || !met.insert((a, b)) {
                continue;
            }
            let (x, y) = (&self.types[a.index()], &self.types[b.index()]);
            if (x.base, x.mark) != (y.base, y.mark) {
                return false;
            }
            match (&x.kind, &y.kind) {
                (
                    TypeKind::Array {
                        indexes: i,
                        element: x,
                    },
                    TypeKind::Array {
                        indexes: j,
                        element: y,
                    },
                ) if i.len() == j.len() && i.iter().zip(j).all(|(i, j)| i.range == j.range) => {
                    todo.extend(i.iter().zip(j).map(|(i, j)| (i.ty, j.ty)));
                    todo.push((*x, *y));
                }
                (TypeKind::Record { fields: x }, TypeKind::Record { fields: y })
                    if x.len() == y.len() && x.iter().zip(y).all(|(x, y)| x.name == y.name) =>
                {
                    todo.extend(x.iter().zip(y).map(|(x, y)| (x.ty, y.ty)));
                }
                (
                    TypeKind::Access {
                        designated: Known::Known(x),
                    },
                    TypeKind::Access {
                        designated: Known::Known(y),
                    },
                ) => todo.push((*x, *y)),
                (x, y) if x == y => {}
                _ => return false,
            }
        }
        true
    }

    fn lower_designated(&mut self, d: Designated, holder: &Holder) -> R<Known<TypeId>> {
        let (sub, subtype) = match d {
            Designated::Entry(t) => return Ok(t),
            Designated::Subtype(s) => *s,
        };
        // An index range left open is that of each object (LRM 5.3.2.2).
        let mut inner = Holder::new(&designated_by(&holder.what), holder.span);
        inner.free = true;
        self.accesses.depth += 1;
        let t = self.subtype(&sub, &subtype, &mut inner);
        self.accesses.depth -= 1;
        t
    }

    /// The designated subtype of the access subtype `o` of the type of `d`.
    fn designated(&mut self, o: &Opaque, d: &Subtype, holder: &Holder) -> R<Designated> {
        let (Some(ty::TypeKind::Access { designated: to }), Ty::Decl(k)) =
            (self.definition(&d.base), &d.base)
        else {
            return broken(format!("{} is of no access type", holder.what));
        };
        let bare = Subtype::of(to.base.clone());
        let what = designated_by(&holder.what);
        let (stop, at) = match (&o.designated, &to.constraint) {
            (Some(Ok(s)), _) => return Ok(Designated::Subtype(Box::new((s.clone(), bare)))),
            (Some(Err(stop)), _) => {
                let at = match (&d.mark, &self.places[holder.span.index()]) {
                    (Some(m), _) => Some(m.clone()),
                    (None, Place::Decl(k)) => Some(k.clone()),
                    _ => None,
                };
                (*stop, at)
            }
            (None, None) => {
                let mark = to.mark.as_ref();
                match self.sub_of(&to)? {
                    Ok(s) => return Ok(Designated::Subtype(Box::new((s, to)))),
                    Err(_) if let Some(t) = mark.and_then(|m| self.dynamics.get(m)) => {
                        return Ok(Designated::Entry(Known::Known(*t)));
                    }
                    Err(stop) => {
                        let at = match (mark, &to.base) {
                            (Some(m), _) | (None, Ty::Decl(m)) => Some(m.clone()),
                            _ => None,
                        };
                        (stop, at)
                    }
                }
            }
            (None, Some(_)) => {
                let (source, i) = self.declaration_of(&k.uninstantiated())?;
                let Some(DeclData::Type(TypeDef::Access(x))) = source.data().get(i.0 as usize)
                else {
                    return broken(format!("{} designates nothing", k.name));
                };
                let s = self.evaluate(k, |ev| ev.indication(*x))?;
                match s.unwrap_or(Err(Stop::NotStatic(Why::Instance))) {
                    Ok(s) => return Ok(Designated::Subtype(Box::new((s, bare)))),
                    Err(stop) => (stop, Some(k.clone())),
                }
            }
        };
        let gap = match at {
            Some(k) => self.stopped(&k, stop, true),
            None => Gap::Unsupported("has a constraint that is not evaluated"),
        };
        let u = self.unknown(gap, what, holder.span);
        Ok(Designated::Entry(Known::Unknown(u)))
    }

    /// The object that the access value `n` designates, where it is one: the
    /// prefix of a name stands for it (LRM 8.1). Its place is that of the
    /// prefix.
    pub(super) fn through_access(&mut self, n: Named) -> Named {
        let span = self.exprs[n.expr.index()].span;
        self.dereference(n, span).unwrap_or(n)
    }

    /// The object that the access value `n` designates; none for a value of
    /// another type.
    pub(super) fn dereference(&mut self, n: Named, span: SpanId) -> Option<Named> {
        let Known::Known(t) = n.ty else {
            return None;
        };
        let TypeKind::Access { designated: ty } = self.types[t.index()].kind else {
            return None;
        };
        let expr = self.expr(ty, ExprKind::Dereference(n.expr), span);
        Some(Named { expr, ty })
    }

    /// The subtype that an object of the access type `s` leads to, or `s`.
    pub(super) fn sub_through(&mut self, arena: Arena, s: Sub) -> R<Result<Sub, Stop>> {
        let Sub::Other(o) = &s else {
            return Ok(Ok(s));
        };
        if let Some(d) = &o.designated {
            return Ok(d.clone());
        }
        let ev = self.replay()?.ev(arena);
        let d = ev.designated_sub(&o.ty);
        ev.take_issues();
        Ok(d)
    }
}
