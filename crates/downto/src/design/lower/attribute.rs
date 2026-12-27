//! User-defined attributes (LRM 6.7, 7.2). Typing says what each attribute
//! specification decorates. Its value is evaluated where the specification
//! is elaborated (LRM 14.4.3.2), and the entries are made when the rest of
//! the unit is there: the statement of a label is lowered after the
//! declarative part that decorates it.
use super::*;
use crate::hir::{BodyId, ExprId as Hir};
use crate::resolve::Def;

/// The attribute specifications elaborated so far, and what the labels they
/// name stand for.
#[derive(Default)]
pub(super) struct Attributes {
    list: Vec<Specified>,
    /// What each label is that a specification names, in the order it is
    /// lowered: a generate statement is all its blocks.
    labels: FastMap<Label, Vec<Attributed>>,
}

/// A label by the block that has it, the statement part and its name.
type Label = (RegionId, Arena, Name);

/// An attribute specification with its value.
struct Specified {
    key: DeclKey,
    attribute: DeclKey,
    /// The subtype of the attribute.
    sub: Result<Sub, Stop>,
    /// None where that is not known.
    value: Option<Result<eval::Value, Stop>>,
    of: Vec<Named>,
    region: RegionId,
    scope: Option<Arc<TypeScope>>,
}

/// A named entity that is decorated.
enum Named {
    Is(Attributed),
    Declaration(DeclKey),
    Label(Label, DeclKey),
}

impl Build<'_> {
    /// Evaluate the attribute specification `d` of `source`, seen through
    /// `instance`, in the block or process being lowered.
    pub(super) fn specified(
        &mut self,
        source: &Source,
        d: DeclId,
        instance: Option<&Arc<Instance>>,
    ) -> R<()> {
        let typed = crate::infer::infer_arena(self.db, self.project, source.arena);
        let list = &typed.decorations;
        let at = list.partition_point(|x| x.spec < d);
        let (Some(found), Some(DeclData::AttributeSpec { value, .. }), Some(key)) = (
            list.get(at).filter(|x| x.spec == d),
            source.data().get(d.0 as usize),
            source.table.key(d),
        ) else {
            // It decorates nothing, or an error says why it does not.
            return Ok(());
        };
        self.db
            .note_steps("design attribute", 1 + found.entities.len());
        let key = DeclKey {
            instance: instance.cloned(),
            ..key.clone()
        };
        // What the specification names is of the instance (LRM 4.9).
        let subst = instance.and_then(|i| self.subst(&i.container));
        let seen = |k: &DeclKey| {
            let mut k = k.clone();
            if let Some(s) = &subst {
                s.key(&mut k);
            }
            k
        };
        let attribute = seen(&found.attribute);
        let mut of = Vec::with_capacity(found.entities.len());
        for e in &found.entities {
            of.push(match e {
                Def::Decl(k) => match self.named_entity(seen(k)) {
                    Some(n) => n,
                    None => continue,
                },
                Def::Unit(u) if self.entity == Some(*u) => Named::Is(Attributed::Entity),
                Def::Unit(u) if self.arch == *u => Named::Is(Attributed::Architecture),
                // An uninstantiated package that names itself is the instance.
                Def::Unit(_) => match instance.map(|i| &i.container) {
                    Some(Container::Decl(k)) => Named::Declaration(k.clone()),
                    _ => continue,
                },
                _ => continue,
            });
        }
        if of.is_empty() {
            return Ok(());
        }
        for n in &of {
            if let Named::Label(l, _) = n {
                self.attributes.labels.entry(l.clone()).or_default();
            }
        }
        let sub = self.attribute_subtype(&attribute)?;
        let value = match &sub {
            Ok(sub) => Some(self.attribute_value(&key, *value, sub)?),
            Err(_) => None,
        };
        self.attributes.list.push(Specified {
            key,
            attribute,
            sub,
            value,
            of,
            region: self.region,
            scope: self.scope.clone(),
        });
        Ok(())
    }

    /// The declaration `k` as something to decorate. None for the full
    /// declaration of a deferred constant, which declares none of its own
    /// (LRM 6.4.2.2).
    fn named_entity(&self, k: DeclKey) -> Option<Named> {
        if let Some(o) = self.named.get(&k) {
            return Some(Named::Is(Attributed::Object(*o)));
        }
        Some(match ty::decl_kind(self.db, &k) {
            Some(DeclKind::Constant { .. }) => return None,
            Some(DeclKind::Label(_)) => {
                let part = match k.arena {
                    Arena::Unit(u) => Arena::Body(BodyId::Concurrent(u)),
                    body => body,
                };
                Named::Label((self.region, part, k.name.clone()), k)
            }
            _ => Named::Declaration(k),
        })
    }

    /// The subtype that the type mark of the attribute `k` denotes.
    fn attribute_subtype(&mut self, k: &DeclKey) -> R<Result<Sub, Stop>> {
        let mark = match self.decl_type(k) {
            DeclTy::Attribute(s) => s.mark,
            _ => return Ok(Err(Stop::Failed)),
        };
        let Some(mark) = mark else {
            return Ok(Err(Stop::NotStatic(Why::Typing)));
        };
        let arena = self.declaring_arena(&mark);
        Ok(match self.replay()?.ev(arena).decl_value(&mark) {
            // No attribute is of an access, file or protected type (LRM 6.7).
            DeclVal::Subtype(Ok(Sub::Other(_))) => Err(Stop::Failed),
            DeclVal::Subtype(s) => s,
            _ => Err(Stop::NotStatic(Why::Typing)),
        })
    }

    /// The value `x` of the specification `key` for an attribute of the
    /// subtype `sub`, to which it is converted where that is constrained
    /// (LRM 14.4.3.2).
    fn attribute_value(
        &mut self,
        key: &DeclKey,
        x: Hir,
        sub: &Sub,
    ) -> R<Result<eval::Value, Stop>> {
        let v = self.evaluate(key, |ev| {
            let v = ev.expr_in(x, Some(sub))?;
            Ok(ev.convert_to(x, v, sub)?.0)
        })?;
        Ok(v.unwrap_or(Err(Stop::NotStatic(Why::Instance))))
    }

    /// Take note that `what` has the label `name` in the block and statement
    /// part being lowered.
    pub(super) fn labels(&mut self, name: Option<&Name>, what: Attributed) {
        if self.attributes.labels.is_empty() {
            return;
        }
        if let Some(name) = name {
            let label = (self.region, self.statement_arena(), name.clone());
            if let Some(list) = self.attributes.labels.get_mut(&label) {
                list.push(what);
            }
        }
    }

    /// The table of attributes, once everything else is lowered.
    pub(super) fn attributes(&mut self) -> R<Vec<Attribute>> {
        let Attributes { list, labels } = std::mem::take(&mut self.attributes);
        let mut out = Vec::new();
        self.named_statement = None;
        for s in list {
            self.region = s.region;
            let span = self.span(&s.key);
            let declaration = self.declaration(&s.attribute)?;
            let (ty, value) = self.within(s.scope.clone(), |b| b.attributed(&s, span))?;
            let mut add = |of| {
                out.push(Attribute {
                    declaration,
                    of,
                    ty,
                    value: value.clone(),
                    span,
                });
            };
            for n in s.of {
                let k = match n {
                    Named::Is(of) => {
                        add(of);
                        continue;
                    }
                    Named::Label(l, k) => match labels.get(&l) {
                        Some(all) if !all.is_empty() => {
                            all.iter().copied().for_each(&mut add);
                            continue;
                        }
                        // The unit has no entry for the statement.
                        _ => k,
                    },
                    Named::Declaration(k) => k,
                };
                add(Attributed::Declaration(self.declaration(&k)?));
            }
        }
        self.region = RegionId(0);
        Ok(out)
    }

    /// The subtype and the value of an attribute.
    fn attributed(&mut self, s: &Specified, span: SpanId) -> R<(Known<TypeId>, Known<Value>)> {
        let what = format!("attribute {}", s.attribute.name);
        let indication = match self.decl_type(&s.attribute) {
            DeclTy::Attribute(d) => Some(d),
            _ => None,
        };
        let (sub, d) = match (&s.sub, &indication) {
            (Ok(sub), Some(d)) => (sub, d),
            (sub, _) => {
                let stop = sub.as_ref().err().copied().unwrap_or(Stop::Failed);
                let gap = self.stopped(&s.attribute, stop, false);
                let u = self.unknown(gap, format!("the subtype of {what}"), span);
                return Ok((Known::Unknown(u), Known::Unknown(u)));
            }
        };
        let mut holder = Holder::new(&what, span);
        let known = match s.value.as_ref().unwrap_or(&Err(Stop::Failed)) {
            Ok(v) => value_of_constant(v).map(|w| (v, w)).ok_or(Stop::Failed),
            Err(stop) => Err(*stop),
        };
        match known {
            Ok((v, w)) => {
                holder.gap = Gap::Unsupported(NO_ELEMENT);
                Ok((
                    self.subtype(&constrained(sub, v), d, &mut holder)?,
                    Known::Known(w),
                ))
            }
            Err(stop) => {
                let gap = self.stopped(&s.key, stop, false);
                let u = self.unknown(gap, format!("the value of {what}"), span);
                // The value would give an index range left open.
                holder.open = Some(u);
                Ok((self.subtype(sub, d, &mut holder)?, Known::Unknown(u)))
            }
        }
    }
}
