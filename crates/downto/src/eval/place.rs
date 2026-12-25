//! The part of an object a static name denotes (LRM 8.1), as an interval
//! of its scalar subelements: the drivers and sensitivity sets that
//! elaboration takes from the longest static prefixes of names (LRM 14.7.2,
//! 10.2).
//!
//! The scalar subelements of an object are numbered in order: the fields
//! of a record in the order of their declarations, the elements of an
//! array from left to right in each index range, the last index varying
//! fastest. An element, a field or a slice of an object is then one
//! contiguous interval of those numbers, so two names of the same object
//! denote overlapping parts exactly when their intervals overlap.
use super::direct::Ev;
use super::subtype::Sub;
use super::value::Bounds;
use super::{DeclVal, Stop};
use crate::hir::{Actual, Expr, ExprId};
use crate::infer::Via;
use crate::resolve::DeclKey;

/// The scalar subelements `lo..hi` of the object or alias `key`, and the
/// subtype of the part of it a name denotes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SignalPlace {
    pub key: DeclKey,
    pub lo: u64,
    pub hi: u64,
    pub sub: Sub,
    /// The subtype of the whole object or alias `key`.
    pub whole: Sub,
    /// For the object of an external name, its path (LRM 8.7): `key` is
    /// then a declaration of the design entity that declares it.
    pub ext: Option<std::sync::Arc<str>>,
}

/// The number of scalar subelements of an object of subtype `s`, if its
/// constraints are known.
pub(crate) fn scalars(s: &Sub) -> Option<u64> {
    match s {
        Sub::Scalar(_) => Some(1),
        Sub::Array(a) => {
            let mut n = scalars(&a.element)?;
            for b in a.bounds.as_ref()? {
                n = n.checked_mul(u64::try_from(b.len()).ok()?)?;
            }
            Some(n)
        }
        Sub::Record(r) => r
            .fields
            .iter()
            .try_fold(0u64, |n, (_, f)| n.checked_add(scalars(f)?)),
        Sub::Other(_) => None,
    }
}

impl Ev<'_> {
    /// The part a static name `e` denotes of the signal, port or alias it
    /// names, or None when `e` is not such a name or a value it needs is
    /// not known. The caller has decided that `e` is a static name; an
    /// index or slice outside its prefix is not reported here, as the
    /// statement that holds the name reports it when it runs.
    pub(crate) fn signal_place(&mut self, e: ExprId) -> Option<SignalPlace> {
        let before = self.issues.len();
        let p = self.signal_place_of(e).ok().flatten();
        self.issues.truncate(before);
        p
    }

    fn signal_place_of(&mut self, e: ExprId) -> Result<Option<SignalPlace>, Stop> {
        let (root, links) = self.parts(e);
        match self.signal_root(root)? {
            Some(p) => self.signal_parts(p, &links),
            None => Ok(None),
        }
    }

    /// The part of the part `p` that the last of the names `links` denotes,
    /// each an element, slice or record element of the one before it and the
    /// first of `p`.
    pub(super) fn signal_parts(
        &mut self,
        p: SignalPlace,
        links: &[ExprId],
    ) -> Result<Option<SignalPlace>, Stop> {
        let mut p = Some(p);
        for &x in links {
            let Some(whole) = p else {
                return Ok(None);
            };
            p = self.signal_part(x, whole)?;
        }
        Ok(p)
    }

    /// The part the name `e` of a whole signal, port or alias denotes.
    fn signal_root(&mut self, e: ExprId) -> Result<Option<SignalPlace>, Stop> {
        let via = self.fact(e).map(|t| t.via.clone());
        // The prefix of an attribute whose value does not depend on that of
        // the prefix is not typed, nor is a name below one that is deferred.
        if via.is_none() && self.reported_or_undecided(e) {
            return Ok(None);
        }
        match (self.expr(e), via) {
            (Expr::Name(_) | Expr::Selected { .. }, Some(Via::Value) | None) => {
                let Some(key) = self.decl_of(e) else {
                    return Ok(None);
                };
                let sub = match self.env.as_ref().and_then(|env| env.alias(&key)) {
                    Some(s) => s.clone(),
                    None => match self.decl_val_at(&key, e) {
                        DeclVal::Object(Ok(s)) => s,
                        _ => return Ok(None),
                    },
                };
                let Some(hi) = scalars(&sub) else {
                    return Ok(None);
                };
                Ok(Some(SignalPlace {
                    key,
                    lo: 0,
                    hi,
                    whole: sub.clone(),
                    sub,
                    ext: None,
                }))
            }
            // The signal an external name denotes, viewed with the name's
            // subtype (LRM 8.7), whose scalars match the object's from the
            // left.
            (Expr::External { subtype, .. }, Some(_)) => {
                let Some(b) = self.external_bind(e) else {
                    return Ok(None);
                };
                let crate::eval::ExtWhat::Object { sub, key } = b.what else {
                    return Ok(None);
                };
                let view = self.external_view(subtype, &sub)?;
                let Some(hi) = scalars(&view) else {
                    return Ok(None);
                };
                Ok(Some(SignalPlace {
                    key,
                    lo: 0,
                    hi,
                    whole: view.clone(),
                    sub: view,
                    ext: b.target,
                }))
            }
            _ => Ok(None),
        }
    }

    /// The part that the element, slice or record element `e` of the part
    /// `p` denotes.
    fn signal_part(&mut self, e: ExprId, p: SignalPlace) -> Result<Option<SignalPlace>, Stop> {
        let Some(via) = self.fact(e).map(|t| t.via.clone()) else {
            return Ok(None);
        };
        match (self.expr(e), via) {
            (Expr::Selected { .. }, Via::Element(name)) => {
                let Sub::Record(r) = &p.sub else {
                    return Ok(None);
                };
                let mut lo = p.lo;
                for (n, f) in &r.fields {
                    let size = scalars(f).ok_or(Stop::Failed)?;
                    if *n == name {
                        return Ok(Some(SignalPlace {
                            key: p.key,
                            whole: p.whole,
                            ext: p.ext,
                            lo,
                            hi: lo.checked_add(size).ok_or(Stop::Failed)?,
                            sub: f.clone(),
                        }));
                    }
                    lo = lo.checked_add(size).ok_or(Stop::Failed)?;
                }
                Ok(None)
            }
            (Expr::Apply { args, .. }, Via::Index) => {
                let Sub::Array(a) = &p.sub else {
                    return Ok(None);
                };
                let Some(dims) = a.bounds.clone() else {
                    return Ok(None);
                };
                if args.len() != dims.len() {
                    return Ok(None);
                }
                let size = scalars(&a.element).ok_or(Stop::Failed)?;
                let mut flat: u64 = 0;
                for (arg, b) in args.iter().zip(&dims) {
                    let Actual::Expr(x) = arg.actual else {
                        return Ok(None);
                    };
                    let Some(v) = self.expr_in(x, None)?.int() else {
                        return Ok(None);
                    };
                    let Some(o) = b.offset(v) else {
                        return Ok(None);
                    };
                    let len = u64::try_from(b.len()).map_err(|_| Stop::Failed)?;
                    flat = flat
                        .checked_mul(len)
                        .and_then(|f| f.checked_add(o as u64))
                        .ok_or(Stop::Failed)?;
                }
                let lo = flat
                    .checked_mul(size)
                    .and_then(|o| p.lo.checked_add(o))
                    .ok_or(Stop::Failed)?;
                Ok(Some(SignalPlace {
                    key: p.key,
                    whole: p.whole,
                    ext: p.ext,
                    lo,
                    hi: lo.checked_add(size).ok_or(Stop::Failed)?,
                    sub: a.element.clone(),
                }))
            }
            (Expr::Apply { args, .. }, Via::Slice) => {
                let Sub::Array(a) = &p.sub else {
                    return Ok(None);
                };
                let [arg] = args.as_slice() else {
                    return Ok(None);
                };
                let Actual::Expr(r) = arg.actual else {
                    return Ok(None);
                };
                let Some([b]) = a.bounds.as_deref() else {
                    return Ok(None);
                };
                let b: Bounds = *b;
                let (range, _) = self.range(r)?;
                let Some(s) = range.bounds() else {
                    return Ok(None);
                };
                let size = scalars(&a.element).ok_or(Stop::Failed)?;
                let (lo, len) = if s.is_null() {
                    (0, 0)
                } else if s.dir != b.dir || !b.contains(s.left) || !b.contains(s.right) {
                    return Ok(None);
                } else {
                    (
                        b.offset(s.left).unwrap_or(0) as u64,
                        u64::try_from(s.len()).map_err(|_| Stop::Failed)?,
                    )
                };
                let lo = lo
                    .checked_mul(size)
                    .and_then(|o| p.lo.checked_add(o))
                    .ok_or(Stop::Failed)?;
                Ok(Some(SignalPlace {
                    key: p.key,
                    whole: p.whole,
                    ext: p.ext,
                    lo,
                    hi: len
                        .checked_mul(size)
                        .and_then(|n| lo.checked_add(n))
                        .ok_or(Stop::Failed)?,
                    sub: Sub::constrained(a, vec![s]),
                }))
            }
            _ => Ok(None),
        }
    }
}

/// One step of a static signal name after its prefix, with its index
/// values evaluated: what a name that denotes no scalar is printed with.
pub(crate) enum NameStep {
    Field(crate::base::Name),
    /// The values of the indices with their index subtypes.
    Index(Vec<(i64, Option<super::subtype::Scalar>)>),
    /// The subtype of the slice, whose index range the step names.
    Slice(std::sync::Arc<super::subtype::ArraySub>),
}

impl Ev<'_> {
    /// The signal a static signal name denotes and the steps that name the
    /// part of it, evaluated: for a name whose part has no scalar
    /// subelement, which no interval of scalars can name.
    pub(crate) fn written_place(&mut self, e: ExprId) -> Option<(DeclKey, Vec<NameStep>)> {
        let before = self.issues.len();
        let written = self.written_place_of(e);
        self.issues.truncate(before);
        written
    }

    fn written_place_of(&mut self, e: ExprId) -> Option<(DeclKey, Vec<NameStep>)> {
        let (root, links) = self.parts(e);
        let at = self.signal_root(root).ok().flatten()?;
        Some((at.key.clone(), self.written_steps(at, &links)?))
    }

    /// The steps `links` of a name, evaluated, from the part `at` on.
    pub(crate) fn written_steps(
        &mut self,
        at: SignalPlace,
        links: &[ExprId],
    ) -> Option<Vec<NameStep>> {
        let mut at = Some(at);
        let mut steps = Vec::new();
        for &x in links {
            let via = self.fact(x).map(|t| t.via.clone())?;
            let whole = at.take();
            // The index subtypes of the prefix, for the values of its
            // indices.
            let index = match (&via, whole.as_ref().map(|p| &p.sub)) {
                (Via::Index, Some(Sub::Array(a))) => a.index.clone(),
                _ => Vec::new(),
            };
            at = whole.and_then(|p| self.signal_part(x, p).ok().flatten());
            steps.push(match (self.expr(x), via) {
                (_, Via::Element(name)) => NameStep::Field(name),
                (Expr::Apply { args, .. }, Via::Index) => {
                    let mut values = Vec::new();
                    for (d, arg) in args.iter().enumerate() {
                        let Actual::Expr(x) = arg.actual else {
                            return None;
                        };
                        let v = self.expr_in(x, None).ok()?.int()?;
                        values.push((v, index.get(d).cloned()));
                    }
                    NameStep::Index(values)
                }
                (_, Via::Slice) => {
                    let Sub::Array(a) = &at.as_ref()?.sub else {
                        return None;
                    };
                    NameStep::Slice(a.clone())
                }
                _ => return None,
            });
        }
        Some(steps)
    }
}
