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
        let Some(via) = self.fact(e).map(|t| t.via.clone()) else {
            return Ok(None);
        };
        match (self.expr(e), via) {
            (Expr::Paren(x), _) => self.signal_place_of(x),
            (Expr::Name(_) | Expr::Selected { .. }, Via::Value) => {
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
            (Expr::External { subtype, .. }, _) => {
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
            (Expr::Selected { prefix, .. }, Via::Element(name)) => {
                let Some(p) = self.signal_place_of(prefix)? else {
                    return Ok(None);
                };
                let Sub::Record(r) = &p.sub else {
                    return Ok(None);
                };
                let mut lo = p.lo;
                for (n, f) in &r.fields {
                    let size = scalars(f).ok_or(Stop::Failed)?;
                    if *n == name {
                        return Ok(Some(SignalPlace {
                            key: p.key.clone(),
                            whole: p.whole.clone(),
                            ext: p.ext.clone(),
                            lo,
                            hi: lo.checked_add(size).ok_or(Stop::Failed)?,
                            sub: f.clone(),
                        }));
                    }
                    lo = lo.checked_add(size).ok_or(Stop::Failed)?;
                }
                Ok(None)
            }
            (Expr::Apply { prefix, args }, Via::Index) => {
                let Some(p) = self.signal_place_of(prefix)? else {
                    return Ok(None);
                };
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
                    key: p.key.clone(),
                    whole: p.whole.clone(),
                    ext: p.ext.clone(),
                    lo,
                    hi: lo.checked_add(size).ok_or(Stop::Failed)?,
                    sub: a.element.clone(),
                }))
            }
            (Expr::Apply { prefix, args }, Via::Slice) => {
                let Some(p) = self.signal_place_of(prefix)? else {
                    return Ok(None);
                };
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
                    key: p.key.clone(),
                    whole: p.whole.clone(),
                    ext: p.ext.clone(),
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
        let mut steps = Vec::new();
        let key = self.written_place_of(e, &mut steps, 0);
        self.issues.truncate(before);
        key.map(|k| (k, steps))
    }

    fn written_place_of(
        &mut self,
        e: ExprId,
        steps: &mut Vec<NameStep>,
        depth: u32,
    ) -> Option<DeclKey> {
        if depth > 64 {
            return None;
        }
        let via = self.fact(e).map(|t| t.via.clone())?;
        match (self.expr(e), via) {
            (Expr::Paren(x), _) => self.written_place_of(x, steps, depth + 1),
            (Expr::Name(_) | Expr::Selected { .. }, Via::Value) | (Expr::External { .. }, _) => {
                self.signal_place(e).map(|p| p.key)
            }
            (Expr::Selected { prefix, .. }, Via::Element(name)) => {
                let key = self.written_place_of(prefix, steps, depth + 1)?;
                steps.push(NameStep::Field(name));
                Some(key)
            }
            (Expr::Apply { prefix, args }, Via::Index) => {
                let key = self.written_place_of(prefix, steps, depth + 1)?;
                let index = match self.signal_place(prefix).map(|p| p.sub) {
                    Some(Sub::Array(a)) => a.index.clone(),
                    _ => Vec::new(),
                };
                let mut values = Vec::new();
                for (d, arg) in args.iter().enumerate() {
                    let Actual::Expr(x) = arg.actual else {
                        return None;
                    };
                    let v = self.expr_in(x, None).ok()?.int()?;
                    values.push((v, index.get(d).cloned()));
                }
                steps.push(NameStep::Index(values));
                Some(key)
            }
            (Expr::Apply { prefix, .. }, Via::Slice) => {
                let key = self.written_place_of(prefix, steps, depth + 1)?;
                let Sub::Array(a) = self.signal_place(e)?.sub else {
                    return None;
                };
                steps.push(NameStep::Slice(a));
                Some(key)
            }
            _ => None,
        }
    }
}
