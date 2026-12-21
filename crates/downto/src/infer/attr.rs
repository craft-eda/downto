//! Attribute names in expressions (LRM 2008 16.2): the predefined
//! attributes of types, arrays, signals and named entities whose result
//! type follows from the prefix, and user-defined attributes, whose type is
//! the attribute declaration's.
//!
//! Attributes that denote types, subtypes or ranges in a value position,
//! and attributes of prefixes the engine cannot type, are deferred.
use super::engine::{Engine, Meaning, Set, Want};
use super::model::{Deferral, Fact, Via};
use crate::base::Name;
use crate::hir::{Actual, Assoc, Expr, ExprId};
use crate::resolve::{Def, Res};
use crate::ty::{self, Class, DeclTy, Lang, Ty, TypeKind};

/// What the prefix of an attribute name is.
#[derive(Debug, Clone)]
enum Prefix {
    /// A type or subtype mark.
    Type(Ty),
    /// A value of this type: an object or a function call.
    Value(Ty),
    /// A named entity that is not typed: a label, unit or subprogram.
    Named,
    /// A prefix whose type is not known here.
    Unknown,
}

/// What an attribute name yields.
#[derive(Debug, Clone)]
enum Yields {
    /// A value of this type, universal for `'LENGTH` and `'POS`.
    Value(Ty),
    /// A range of this index or scalar type, when known.
    Range(Option<Ty>),
    Defer,
}

struct Info {
    yields: Yields,
    /// What the first argument must be.
    argument: Option<Want>,
    /// Whether the prefix is a value expression to type.
    prefix_value: Option<Ty>,
}

impl Engine<'_> {
    fn prefix_of(&mut self, p: ExprId) -> Prefix {
        let named = matches!(self.expr(p), Expr::Name(_) | Expr::Selected { .. });
        if named {
            match &*self.meaning(p) {
                Meaning::Type(t) => return Prefix::Type(t.clone()),
                Meaning::Object(t) => return Prefix::Value(t.clone()),
                Meaning::Unit(_) | Meaning::Other => return Prefix::Named,
                Meaning::Unknown(_) => return Prefix::Unknown,
                Meaning::Callees { .. } | Meaning::Field => {}
            }
        }
        let s: Set = self.cands(p);
        match s.single() {
            Some(t) if !self.unknown(&t) => Prefix::Value(t),
            _ if s.is_empty() && named => Prefix::Named,
            _ => Prefix::Unknown,
        }
    }

    /// The index subtype of dimension `n` (from 1) of an array type, or of
    /// the array an access type designates.
    fn index_of(&mut self, t: &Ty, n: usize) -> Option<Option<Ty>> {
        match self.def(t)?.kind {
            TypeKind::Array { indices, .. } => Some(
                indices
                    .get(n.saturating_sub(1))
                    .and_then(|i| i.subtype.as_ref().map(|s| s.base.clone())),
            ),
            TypeKind::Access { designated } => {
                let d = designated.base;
                match self.def(&d)?.kind {
                    TypeKind::Array { indices, .. } => Some(
                        indices
                            .get(n.saturating_sub(1))
                            .and_then(|i| i.subtype.as_ref().map(|s| s.base.clone())),
                    ),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The dimension an array attribute's argument names: a literal, or 1.
    fn dimension(&self, args: &[Assoc]) -> Option<usize> {
        match args {
            [] => Some(1),
            [
                Assoc {
                    actual: Actual::Expr(x),
                    ..
                },
            ] => match self.expr(*x) {
                Expr::Literal(crate::hir::Literal::Integer(n)) => usize::try_from(n).ok(),
                _ => None,
            },
            _ => None,
        }
    }

    fn info(&mut self, a: ExprId, args: &[Assoc]) -> Info {
        let defer = Info {
            yields: Yields::Defer,
            argument: None,
            prefix_value: None,
        };
        let Expr::Attribute {
            prefix,
            designator: Some(d),
            ..
        } = self.expr(a)
        else {
            return defer;
        };
        match self.res.get(&a).cloned() {
            Some(Res::PredefinedAttribute) => {}
            Some(Res::Def(Def::Decl(k))) => {
                // A user-defined attribute: its value has the attribute's
                // type, whatever the prefix (LRM 7.2).
                return match ty::decl_type(self.db, self.project, &k) {
                    DeclTy::Attribute(s) if args.is_empty() => Info {
                        yields: Yields::Value(s.base),
                        argument: None,
                        prefix_value: None,
                    },
                    _ => defer,
                };
            }
            _ => return defer,
        }
        let boolean = self.lang_ty(Lang::Boolean);
        let time = self.lang_ty(Lang::Time);
        let string = self.lang_ty(Lang::String);
        let p = self.prefix_of(prefix);
        let value = |t: Ty| Info {
            yields: Yields::Value(t),
            argument: None,
            prefix_value: None,
        };
        let scalar = |e: &mut Self, t: &Ty| e.class(t).is_some_and(Class::is_scalar);
        let word = d.as_str();
        let (t, is_value) = match &p {
            Prefix::Type(t) => (Some(t.clone()), false),
            Prefix::Value(t) => (Some(t.clone()), true),
            _ => (None, false),
        };
        let prefix_value = if is_value { t.clone() } else { None };
        let mut out = match (word, &p) {
            ("simple_name" | "path_name" | "instance_name", _) => value(string),
            (_, Prefix::Unknown | Prefix::Named) => return defer,
            ("left" | "right" | "high" | "low", _) => {
                let t = t.unwrap_or(Ty::Error);
                if scalar(self, &t) && args.is_empty() && !is_value {
                    value(t)
                } else {
                    match self.dimension(args).and_then(|n| self.index_of(&t, n)) {
                        Some(Some(i)) => value(i),
                        _ => return defer,
                    }
                }
            }
            ("ascending", _) => value(boolean),
            ("length", _) => match self.dimension(args).and_then(|n| {
                let t = t.clone().unwrap_or(Ty::Error);
                self.index_of(&t, n)
            }) {
                Some(_) => value(Ty::UniversalInteger),
                None => return defer,
            },
            ("range" | "reverse_range", _) => {
                let t = t.unwrap_or(Ty::Error);
                let r = if scalar(self, &t) && !is_value {
                    Some(t)
                } else {
                    match self.dimension(args).and_then(|n| self.index_of(&t, n)) {
                        Some(i) => i,
                        None => return defer,
                    }
                };
                Info {
                    yields: Yields::Range(r),
                    argument: None,
                    prefix_value: None,
                }
            }
            ("image", Prefix::Type(t)) => Info {
                yields: Yields::Value(string),
                argument: Some(Want::Ty(t.clone())),
                prefix_value: None,
            },
            ("image", Prefix::Value(_)) if args.is_empty() => value(string),
            ("value", Prefix::Type(t)) => Info {
                yields: Yields::Value(t.clone()),
                argument: Some(Want::Ty(string)),
                prefix_value: None,
            },
            ("pos", Prefix::Type(t)) => Info {
                yields: Yields::Value(Ty::UniversalInteger),
                argument: Some(Want::Ty(t.clone())),
                prefix_value: None,
            },
            ("val", Prefix::Type(t)) => Info {
                yields: Yields::Value(t.clone()),
                argument: Some(Want::Unknown),
                prefix_value: None,
            },
            ("succ" | "pred" | "leftof" | "rightof", Prefix::Type(t)) => Info {
                yields: Yields::Value(t.clone()),
                argument: Some(Want::Ty(t.clone())),
                prefix_value: None,
            },
            ("event" | "active" | "driving", Prefix::Value(_)) => value(boolean),
            ("stable" | "quiet", Prefix::Value(_)) => Info {
                yields: Yields::Value(boolean),
                argument: Some(Want::Ty(time)),
                prefix_value: None,
            },
            ("last_event" | "last_active", Prefix::Value(_)) => value(time),
            ("last_value" | "driving_value", Prefix::Value(t)) => value(t.clone()),
            ("delayed", Prefix::Value(t)) => Info {
                yields: Yields::Value(t.clone()),
                argument: Some(Want::Ty(time)),
                prefix_value: None,
            },
            ("transaction", Prefix::Value(_)) => value(self.lang_ty(Lang::Bit)),
            _ => return defer,
        };
        out.prefix_value = prefix_value;
        // Attributes taking no argument must have none, and the others at
        // most one.
        let takes = out.argument.is_some()
            || matches!(
                word,
                "left"
                    | "right"
                    | "high"
                    | "low"
                    | "length"
                    | "range"
                    | "reverse_range"
                    | "ascending"
            );
        if (!takes && !args.is_empty()) || args.len() > 1 {
            return defer;
        }
        out
    }

    /// Why the value of an attribute name has a type this stage does not
    /// know, if it has: an attribute it defers, or a range of an unknown
    /// type.
    pub(super) fn attr_unknown(&mut self, a: ExprId, args: &[Assoc]) -> Option<Deferral> {
        match self.info(a, args).yields {
            Yields::Value(t) | Yields::Range(Some(t)) if self.unknown(&t) => {
                Some(Deferral::Generic)
            }
            Yields::Value(_) | Yields::Range(Some(_)) => None,
            Yields::Range(None) | Yields::Defer => Some(Deferral::Attribute),
        }
    }

    /// Whether the prefix of an attribute name is a value typed with it.
    pub(super) fn attr_value_prefix(&mut self, a: ExprId, args: &[Assoc]) -> bool {
        self.info(a, args).prefix_value.is_some()
    }

    /// The types an attribute name can have.
    pub(super) fn attr_set(&mut self, a: ExprId, args: &[Assoc]) -> Set {
        for arg in args {
            if let Actual::Expr(x) = arg.actual {
                self.cands(x);
            }
        }
        match self.info(a, args).yields {
            Yields::Value(t) => self.of(&t),
            Yields::Range(_) | Yields::Defer => Set {
                any: true,
                ..Set::default()
            },
        }
    }

    fn attr_parts(&mut self, a: ExprId, args: &[Assoc], info: &Info) {
        if let (Some(t), Expr::Attribute { prefix, .. }) = (&info.prefix_value, self.expr(a)) {
            let t = t.clone();
            self.check(prefix, &Want::Ty(t));
        }
        match (&info.argument, args) {
            (
                Some(w),
                [
                    Assoc {
                        actual: Actual::Expr(x),
                        ..
                    },
                ],
            ) => {
                let w = w.clone();
                self.check(*x, &w);
            }
            (
                None,
                [
                    Assoc {
                        actual: Actual::Expr(x),
                        ..
                    },
                ],
            ) => {
                // The dimension of an array attribute: a universal
                // integer.
                self.check(*x, &Want::Ty(Ty::UniversalInteger));
            }
            _ => {}
        }
    }

    fn attr_name(&self, a: ExprId) -> Name {
        match self.expr(a) {
            Expr::Attribute {
                designator: Some(d),
                ..
            } => d,
            _ => Name::new(""),
        }
    }

    /// Type an attribute name in a value position. `e` is the expression
    /// that gets the fact: the attribute name, or the applied name around
    /// it.
    pub(super) fn attr_check(
        &mut self,
        e: ExprId,
        a: ExprId,
        args: &[Assoc],
        want: &Want,
    ) -> Option<Ty> {
        let info = self.info(a, args);
        match info.yields.clone() {
            Yields::Value(t) => {
                self.attr_parts(a, args, &info);
                let name = self.attr_name(a);
                if self.fits(&t, want) {
                    self.typed(e, t, want, Via::Attribute(name))
                } else {
                    let s = self.of(&t);
                    self.mismatch(e, &s, want);
                    None
                }
            }
            Yields::Range(_) => {
                self.attr_range(e, a, args);
                None
            }
            Yields::Defer => {
                self.defer_tree(e, Deferral::Attribute);
                None
            }
        }
    }

    /// Type a range attribute; its type, when known.
    pub(super) fn attr_range(&mut self, e: ExprId, a: ExprId, args: &[Assoc]) -> Option<Ty> {
        let info = self.info(a, args);
        match info.yields.clone() {
            Yields::Range(t) => {
                self.attr_parts(a, args, &info);
                match &t {
                    Some(t) => {
                        let name = self.attr_name(a);
                        self.set_fact(e, Fact::typed(t.clone(), None, Via::Attribute(name)));
                    }
                    None => self.set_fact(e, Fact::Deferred(Deferral::Attribute)),
                }
                t
            }
            _ => {
                self.defer_tree(e, Deferral::Attribute);
                None
            }
        }
    }
}
