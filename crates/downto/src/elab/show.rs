//! How elaborated subtypes and values are printed: as text for the dump,
//! and in the fact form of decision 0030 for comparison with the reference
//! tools.
use crate::db::{Db, Project};
use crate::eval::{Kind, Num, Sub, Value, value::ArrayData};
use crate::ty::Ty;
use crate::validate::Printer;

/// What could not be given: the fact counts as unknown.
pub(crate) const UNKNOWN: &str = "?";

pub(crate) struct Show<'a> {
    printer: Printer<'a>,
}

impl<'a> Show<'a> {
    pub(crate) fn new(db: &'a dyn Db, project: Project) -> Self {
        Self {
            printer: Printer { db, project },
        }
    }

    pub(super) fn db(&self) -> &'a dyn Db {
        self.printer.db
    }

    pub(super) fn ty_name(ty: &Ty) -> String {
        match ty {
            Ty::Decl(k) => k.name.to_string(),
            Ty::UniversalInteger => "universal_integer".into(),
            Ty::UniversalReal => "universal_real".into(),
            Ty::Error => UNKNOWN.into(),
        }
    }

    pub(super) fn bound(&self, i: i64, index: Option<&crate::eval::subtype::Scalar>) -> String {
        match index {
            Some(s) => self.printer.scalar(&Value::Int(i), &s.ty, s.kind),
            None => i.to_string(),
        }
    }

    /// A range of values of the scalar subtype `of`: `1 to 3`, or one value
    /// alone when both bounds are equal.
    pub(super) fn range(
        &self,
        r: &crate::eval::subtype::Range,
        of: &crate::eval::subtype::Scalar,
    ) -> String {
        if r.left == r.right {
            return self.printer.scalar(&r.left.value(), &of.ty, of.kind);
        }
        self.full_range(r, of)
    }

    /// A range of values of the scalar subtype `of` with both bounds:
    /// `1 to 3`, `0 to 0`.
    pub(super) fn full_range(
        &self,
        r: &crate::eval::subtype::Range,
        of: &crate::eval::subtype::Scalar,
    ) -> String {
        let show = |n: Num| self.printer.scalar(&n.value(), &of.ty, of.kind);
        format!("{} {} {}", show(r.left), r.dir.word(), show(r.right))
    }

    /// A subtype as a type mark with its constraint: `natural`,
    /// `integer range 0 to 7`, `std_ulogic_vector(7 downto 0)`, with one
    /// parenthesised group per array level.
    pub(crate) fn sub(&self, s: &Sub) -> String {
        match s {
            Sub::Scalar(s) => match &s.name {
                Some(n) => n.to_string(),
                None => {
                    let show = |n: Num| self.printer.scalar(&n.value(), &s.ty, s.kind);
                    format!(
                        "{} range {} {} {}",
                        Self::ty_name(&s.ty),
                        show(s.range.left),
                        s.range.dir.word(),
                        show(s.range.right)
                    )
                }
            },
            Sub::Array(a) => {
                let mut text = a
                    .name
                    .as_ref()
                    .map_or_else(|| Self::ty_name(&a.ty), ToString::to_string);
                if a.name.is_none() {
                    let mut level = Some(s);
                    while let Some(Sub::Array(x)) = level {
                        text.push_str(&self.group(x));
                        level = match &x.element {
                            e @ Sub::Array(inner) if inner.name.is_none() => Some(e),
                            _ => None,
                        };
                    }
                }
                text
            }
            Sub::Record(r) => r
                .name
                .as_ref()
                .map_or_else(|| Self::ty_name(&r.ty), ToString::to_string),
            Sub::Other(o) => Self::ty_name(&o.ty),
        }
    }

    /// The index ranges of one array level: `(0 to 3, 7 downto 0)`, or
    /// `(<>)` per index left open.
    pub(super) fn group(&self, a: &crate::eval::subtype::ArraySub) -> String {
        let dims: Vec<String> = match &a.bounds {
            Some(b) => b
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let idx = a.index.get(i);
                    format!(
                        "{} {} {}",
                        self.bound(b.left, idx),
                        b.dir.word(),
                        self.bound(b.right, idx)
                    )
                })
                .collect(),
            None => a.index.iter().map(|_| "<>".to_owned()).collect(),
        };
        format!("({})", dims.join(", "))
    }

    /// A value as the eval stage prints it.
    pub(crate) fn value(&self, v: &Value, s: &Sub) -> String {
        self.printer.value(v, s)
    }

    /// A generic value in the fact form: an integer, an enumeration or
    /// character literal, a string literal for a one-dimensional array of
    /// character literals, `N unit` for a physical value in its primary
    /// unit, and `?` for a real (neither tool prints one exactly), for a
    /// string with a quotation mark and for any other composite value.
    pub(crate) fn fact_value(&self, v: &Value, s: &Sub) -> String {
        match s {
            Sub::Scalar(sc) => match (sc.kind, v) {
                (Kind::Real, _) => UNKNOWN.into(),
                (Kind::Phys, Value::Int(i)) => {
                    format!("{i} {}", self.printer.primary(&sc.ty).to_ascii_lowercase())
                }
                (_, Value::Int(_)) => self.printer.scalar(v, &sc.ty, sc.kind),
                _ => UNKNOWN.into(),
            },
            Sub::Array(a) if a.index.len() == 1 => {
                let Value::Array(x) = v else {
                    return UNKNOWN.into();
                };
                let lits = self.printer.literals(a.element.ty());
                let glyph = |i: i64| {
                    usize::try_from(i)
                        .ok()
                        .and_then(|i| lits.get(i))
                        .and_then(|l| l.as_str().strip_prefix('\'')?.strip_suffix('\''))
                        .map(str::to_owned)
                };
                if lits.is_empty() {
                    return UNKNOWN.into();
                }
                let mut text = String::from("\"");
                let items: Vec<i64> = match &x.data {
                    ArrayData::Bytes(b) => b.iter().map(|&i| i64::from(i)).collect(),
                    d => {
                        let mut out = Vec::new();
                        for item in d.iter() {
                            match item.int() {
                                Some(i) => out.push(i),
                                None => return UNKNOWN.into(),
                            }
                        }
                        out
                    }
                };
                for i in items {
                    match glyph(i) {
                        Some(g) if g != "\"" => text.push_str(&g),
                        _ => return UNKNOWN.into(),
                    }
                }
                text.push('"');
                text
            }
            _ => UNKNOWN.into(),
        }
    }

    /// The bounds of a port or signal in the fact form: `-` for a scalar,
    /// `record` for a record, one parenthesised group of index ranges per
    /// array level followed by `record` for elements that are records, and
    /// `?` where a range is not known.
    pub(crate) fn bounds(&self, s: &Sub) -> String {
        match s {
            Sub::Scalar(_) => "-".into(),
            Sub::Record(_) => "record".into(),
            Sub::Other(_) => UNKNOWN.into(),
            Sub::Array(_) => {
                let mut text = String::new();
                let mut level = s;
                loop {
                    match level {
                        Sub::Array(a) => {
                            let Some(b) = &a.bounds else {
                                return UNKNOWN.into();
                            };
                            let dims: Vec<String> = b
                                .iter()
                                .enumerate()
                                .map(|(i, b)| {
                                    let idx = a.index.get(i);
                                    format!(
                                        "{} {} {}",
                                        self.bound(b.left, idx),
                                        b.dir.word(),
                                        self.bound(b.right, idx)
                                    )
                                })
                                .collect();
                            text.push_str(&format!("({})", dims.join(", ")));
                            level = &a.element;
                        }
                        Sub::Record(_) => {
                            text.push_str("record");
                            break;
                        }
                        Sub::Scalar(_) => break,
                        Sub::Other(_) => return UNKNOWN.into(),
                    }
                }
                text
            }
        }
    }
}
