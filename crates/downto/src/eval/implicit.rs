//! The implicit signals that a static signal name denotes with the
//! attributes `'DELAYED`, `'STABLE`, `'QUIET` and `'TRANSACTION` (LRM 8.1,
//! 16.2.4), and the parts of them. The prefix of such an attribute is a
//! signal name itself, which can hold another, so the names are taken apart
//! in a loop.
use super::direct::Ev;
use super::place::{SignalPlace, scalars};
use super::subtype::Sub;
use crate::base::Name;
use crate::hir::{Expr, ExprId};
use crate::infer::Via;

/// One implicit signal of a name, with the part of it the name goes on
/// with.
#[derive(Debug, Clone)]
pub(crate) struct Implicit {
    pub attribute: Name,
    /// The elements, slices and record elements of it, the first first.
    pub parts: Vec<ExprId>,
}

impl Implicit {
    /// The implicit signal of the part `p` of a signal, as a whole object:
    /// one `'DELAYED` denotes has the subtype of its prefix. The others are
    /// scalars, which have no parts to name: None.
    pub(crate) fn signal(&self, p: SignalPlace) -> Option<SignalPlace> {
        if self.attribute.as_str() != "delayed" {
            return None;
        }
        let whole: Sub = p.sub.clone();
        Some(SignalPlace {
            lo: 0,
            hi: scalars(&whole)?,
            whole,
            ..p
        })
    }
}

impl Ev<'_> {
    /// The signal name in the static signal name `e` that no attribute
    /// encloses, and the implicit signals from it outwards.
    pub(crate) fn implicit_signals(&self, e: ExprId) -> (ExprId, Vec<Implicit>) {
        let mut out = Vec::new();
        let mut e = e;
        loop {
            let (root, parts) = self.parts(e);
            let a = match self.expr(root) {
                Expr::Apply { prefix, .. } => prefix,
                _ => root,
            };
            let (
                Expr::Attribute {
                    prefix,
                    designator: Some(attribute),
                    ..
                },
                Some(Via::Attribute(_)),
            ) = (self.expr(a), self.fact(root).map(|t| &t.via))
            else {
                break;
            };
            out.push(Implicit { attribute, parts });
            e = prefix;
        }
        out.reverse();
        (e, out)
    }

    /// The part of the whole object `whole` that the last of `parts`
    /// denotes, as [`Ev::signal_place`] finds that of a signal.
    pub(crate) fn implicit_part(
        &mut self,
        whole: &SignalPlace,
        parts: &[ExprId],
    ) -> Option<SignalPlace> {
        let before = self.issues.len();
        let p = self.signal_parts(whole.clone(), parts).ok().flatten();
        self.issues.truncate(before);
        p
    }
}
