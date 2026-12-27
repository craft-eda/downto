//! Access types and the objects their values designate (LRM 5.4, 8.1).
//!
//! The designated subtype can lead back to the access type, and types can
//! designate one another in a chain as long as the source. An access type
//! met again while it is lowered, or too deep in others, gets an entry whose
//! designated subtype is filled in later. Entries that are equal then become
//! one (DS-3).
use super::actual::Named;
use super::subprogram::{Declared, parts_of, put_parts};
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
    /// The entries that lead to each other, by what [`ring`] gives for them.
    rings: FastMap<Rc<Vec<Type>>, Vec<TypeId>>,
    /// The keys of `rings`, each with the last entry of the ring.
    ringed: Vec<(TypeId, Rc<Vec<Type>>)>,
    opening: Vec<Opening>,
    waiting: VecDeque<Waiting>,
    /// Whether an entry was added before what it designates.
    pub late: bool,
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
        }
        while let Some((_, key)) = self.ringed.pop_if(|r| r.0.index() >= from) {
            self.rings.remove(&key);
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
        self.accesses.opening.push(Opening { key, id: None });
        let to = self.lower_designated(designated, holder)?;
        let Some(done) = self.accesses.opening.pop() else {
            return broken("an access type is not open");
        };
        let ty = open(to);
        let id = match done.id {
            None => self.intern(ty),
            Some(id) => {
                self.fill(id, ty);
                id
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
        self.accesses.late = true;
        self.types.push(t);
        TypeId((self.types.len() - 1) as u32)
    }

    fn fill(&mut self, id: TypeId, t: Type) {
        self.types[id.index()] = t.clone();
        self.interned.entry(t).or_insert(id);
    }

    /// Make one entry of those that are equal, among the ones after `before`
    /// and those there already. An entry that was added before what it
    /// designates was compared with none. Gives what `t` is then.
    pub(super) fn unite(&mut self, before: &Mark, t: Known<TypeId>) -> Known<TypeId> {
        let first = before.types;
        let late = self.types.get(first..).unwrap_or_default();
        let n = late.len();
        if n == 0 {
            return t;
        }
        // What stands for each entry: one of before, or the first met of
        // those equal to it.
        let mut stand: Vec<TypeId> = (first..first + n).map(|i| TypeId(i as u32)).collect();
        let by = |stand: &[TypeId], t: TypeId| match t.index().checked_sub(first) {
            Some(i) => stand[i],
            None => t,
        };
        let mut single: FastMap<Type, TypeId> = FastMap::default();
        let mut rings: FastMap<Vec<Type>, Vec<TypeId>> = FastMap::default();
        for part in components(late, first) {
            let alone = match part.as_slice() {
                [i] if !leads_to(&late[*i].kind).any(|t| t.index() == first + i) => Some(*i),
                _ => None,
            };
            if let Some(i) = alone {
                let ty = led(&late[i], |t| by(&stand, t));
                let own = stand[i];
                stand[i] = match self.interned.get(&ty) {
                    Some(old) if old.index() < first => *old,
                    _ => *single.entry(ty).or_insert(own),
                };
                continue;
            }
            let list = part.iter().map(|i| {
                let ty = led(&late[*i], |t| match is_in(&part, t, first) {
                    true => t,
                    false => by(&stand, t),
                });
                (TypeId((first + i) as u32), ty)
            });
            let (key, order) = ring(list.collect());
            let same = match self.accesses.rings.get(&key) {
                Some(old) => old.clone(),
                None => rings.entry(key).or_insert_with(|| order.clone()).clone(),
            };
            for (t, to) in order.into_iter().zip(same) {
                stand[t.index() - first] = to;
            }
        }
        // Each keeps the place of the first of its equals, so what an array
        // or record is made of stays before it.
        let mut place: Vec<Option<TypeId>> = vec![None; n];
        let mut kept = Vec::new();
        for (i, to) in stand.iter().enumerate() {
            if let Some(class) = to.index().checked_sub(first)
                && place[class].is_none()
            {
                place[class] = Some(TypeId((first + kept.len()) as u32));
                kept.push(i);
            }
        }
        let at = |t: TypeId| {
            let to = by(&stand, t);
            let class = to.index().checked_sub(first);
            class.and_then(|c| place[c]).unwrap_or(to)
        };
        let types: Vec<Type> = kept.iter().map(|i| led(&late[*i], at)).collect();
        let mut rings: Vec<Vec<TypeId>> = (rings.into_values())
            .map(|r| r.into_iter().map(at).collect())
            .collect();
        rings.sort_by_key(|r| r.iter().max().copied());
        let made = (first..first + n).filter_map(|i| {
            let t = TypeId(i as u32);
            Some((at(t), self.accesses.made.remove(&t)?))
        });
        let made: Vec<_> = made.collect();
        let t = match t {
            Known::Known(t) => Known::Known(at(t)),
            t => t,
        };
        for (keys, _) in made.iter().map(|m| &m.1) {
            for key in keys {
                self.accesses.found.remove(key);
            }
        }
        self.drop_types(before);
        for ty in types {
            self.intern(ty);
        }
        for (t, (keys, recipe)) in made {
            for key in keys {
                self.accesses.keep(t, key, &recipe);
            }
        }
        for r in rings {
            let last = r.iter().max().copied();
            let list = r.into_iter().map(|t| (t, self.types[t.index()].clone()));
            let (key, order) = ring(list.collect());
            let key = Rc::new(key);
            self.accesses.ringed.extend(last.map(|t| (t, key.clone())));
            self.accesses.rings.insert(key, order);
        }
        t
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

/// The entries that a type is made of, and the one it designates.
fn leads_to(kind: &TypeKind) -> impl Iterator<Item = TypeId> {
    let designated = match kind {
        TypeKind::Access { designated } => designated.known().copied(),
        _ => None,
    };
    parts_of(kind).chain(designated)
}

/// The type `t` with `to` of each entry that it leads to.
fn led(t: &Type, to: impl Fn(TypeId) -> TypeId) -> Type {
    let mut t = t.clone();
    if let TypeKind::Access {
        designated: Known::Known(d),
    } = &mut t.kind
    {
        *d = to(*d);
    } else {
        let parts: Vec<TypeId> = parts_of(&t.kind).map(to).collect();
        put_parts(&mut t.kind, &parts);
    }
    t
}

/// Whether the sorted `part` of the entries from `first` on has `t`.
fn is_in(part: &[usize], t: TypeId, first: usize) -> bool {
    (t.index().checked_sub(first)).is_some_and(|i| part.binary_search(&i).is_ok())
}

/// The entries `types`, which are those from `first` on, by which lead to each
/// other. Each part is sorted and comes after those it leads to.
fn components(types: &[Type], first: usize) -> Vec<Vec<usize>> {
    const NONE: usize = usize::MAX;
    let to: Vec<Vec<usize>> = (types.iter())
        .map(|t| {
            leads_to(&t.kind)
                .filter_map(|t| t.index().checked_sub(first))
                .collect()
        })
        .collect();
    let mut found = Vec::new();
    // When each was met, and the earliest it leads to that has no part yet.
    let (mut met, mut low) = (vec![NONE; types.len()], vec![NONE; types.len()]);
    let mut done = vec![false; types.len()];
    let mut open = Vec::new();
    let mut count = 0;
    for root in 0..types.len() {
        if met[root] != NONE {
            continue;
        }
        let mut path = vec![(root, 0)];
        while let Some((i, next)) = path.last_mut() {
            let i = *i;
            if *next == 0 && met[i] == NONE {
                (met[i], low[i]) = (count, count);
                count += 1;
                open.push(i);
            }
            if let Some(&j) = to[i].get(*next) {
                *next += 1;
                if met[j] == NONE {
                    path.push((j, 0));
                } else if !done[j] {
                    low[i] = low[i].min(met[j]);
                }
                continue;
            }
            path.pop();
            if let Some((above, _)) = path.last() {
                low[*above] = low[*above].min(low[i]);
            }
            if low[i] == met[i] {
                let from = open.iter().rposition(|j| *j == i).unwrap_or(0);
                let mut part = open.split_off(from);
                part.iter().for_each(|j| done[*j] = true);
                part.sort_unstable();
                found.push(part);
            }
        }
    }
    found
}

/// Entries that lead to each other, in an order that does not depend on their
/// numbers, and what they are with their places in that order in place of the
/// numbers. Two such rings are the same types when the latter are equal.
fn ring(list: Vec<(TypeId, Type)>) -> (Vec<Type>, Vec<TypeId>) {
    let place = |n: usize| TypeId(u32::MAX - n as u32);
    let types: FastMap<TypeId, &Type> = list.iter().map(|(t, ty)| (*t, ty)).collect();
    let hash = std::hash::BuildHasherDefault::<crate::base::FastHasher>::default();
    let hash = |t: &dyn Fn(&mut crate::base::FastHasher)| {
        let mut h = std::hash::BuildHasher::build_hasher(&hash);
        t(&mut h);
        std::hash::Hasher::finish(&h)
    };
    let from = |start: TypeId| {
        let mut places = FastMap::default();
        places.insert(start, 0);
        let (mut order, mut key) = (vec![start], Vec::with_capacity(types.len()));
        while let Some(ty) = order.get(key.len()).and_then(|t| types.get(t)) {
            for t in leads_to(&ty.kind).filter(|t| types.contains_key(t)) {
                places.entry(t).or_insert_with(|| {
                    order.push(t);
                    order.len() - 1
                });
            }
            key.push(led(ty, |t| places.get(&t).map_or(t, |n| place(*n))));
        }
        (key, order)
    };
    // It begins at the one that looks least without the others.
    let looks = list.iter().map(|(t, ty)| {
        let ty = led(ty, |t| if types.contains_key(&t) { place(0) } else { t });
        (hash(&|h| std::hash::Hash::hash(&ty, h)), *t)
    });
    let looks: Vec<(u64, TypeId)> = looks.collect();
    let least = looks.iter().map(|l| l.0).min();
    (looks.iter().filter(|l| Some(l.0) == least))
        .map(|l| from(l.1))
        .min_by_key(|r| hash(&|h| std::hash::Hash::hash(&r.0, h)))
        .unwrap_or_default()
}
