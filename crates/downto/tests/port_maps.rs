//! Random port and generic maps whose formals are associated by their parts and
//! through conversions, with the actual of every scalar (LRM 1076-2008 5.3.2.2,
//! 6.5.7, 9.2.3).
//!
//! A source has nested array and record types, and an entity with ports and
//! generics of them that is instantiated directly, through a component with
//! other index ranges, as a component without an entity, or stands for a block
//! statement. The generator cuts each formal into elements, slices and fields
//! and knows what it associates each with. It works on the positions of the
//! scalars of a formal alone and shares no code with the tool.
use downto::api::{DesignReport, ElabRequest};
use downto::base::Severity;
use downto::design::{
    BaseType, Binding, Bounds, Callee, Connection, Conversion, Direction, Elements, ExprId,
    ExprKind, GenericKind, IndexRange, Init, Known, Mode, ObjectId, Range, RegionKind, Selector,
    TypeId, TypeKind, Unit, Value,
};
use std::fmt::Write as _;

mod common;
use common::mutate::Rng;
use common::pool;
use common::session::Reused;

/// The scalars of a type, from the left and the first element on.
#[derive(Clone, Debug, PartialEq)]
enum Form {
    Bit,
    /// The index values of each dimension, from the left.
    Array(Vec<Vec<i64>>, Box<Form>),
    Record(Vec<Form>),
}

impl Form {
    fn count(&self) -> usize {
        match self {
            Form::Bit => 1,
            Form::Array(dims, e) => dims.iter().map(Vec::len).product::<usize>() * e.count(),
            Form::Record(fields) => fields.iter().map(Form::count).sum(),
        }
    }
}

/// A type as the source writes it.
#[derive(Clone)]
enum Ty {
    Bit,
    /// An array type with one open index range, by its name, and its element.
    Array(String, Box<Ty>),
    /// A type with a constrained array of two dimensions.
    Matrix(String, Vec<Vec<i64>>, Box<Ty>),
    Record(String, Vec<(String, Ty)>),
    /// An array type with an index range.
    Ranged(String, Vec<i64>, Box<Ty>),
}

/// Whether the elements of the type of this name are declared without index
/// ranges, those of a record in each element that is an array.
fn loose(n: &str) -> bool {
    n.starts_with("loose")
}

/// The other array type of the same elements.
fn twin(n: &str) -> String {
    n.strip_suffix("_twin").map_or_else(|| format!("{n}_twin"), str::to_owned)
}

fn labels(r: &mut Rng, len: usize, least: i64) -> Vec<i64> {
    let first = least + r.below(6) as i64;
    let mut out: Vec<i64> = (first..first + len as i64).collect();
    if r.below(2) == 0 {
        out.reverse();
    }
    out
}

/// Another index range for `l`, of the array type `n`. That of an aggregate
/// ascends, so the direction alone is changed below it.
fn other_range(way: usize, n: &str, l: &mut Vec<i64>) {
    match way {
        0 if l.len() > 1 && !loose(n) => l.reverse(),
        1 if l.len() > 1 && l[0] > l[1] => l.insert(0, l[0] + 1),
        1 => l.push(l[l.len() - 1] + 1),
        _ => l.iter_mut().for_each(|x| *x += 1),
    }
}

/// The range from the first of `l` to the last. One value has either
/// direction, `up` says which.
fn span(l: &[i64], up: bool) -> String {
    let (a, b) = (l[0], l[l.len() - 1]);
    let word = if a < b || (a == b && up) { "to" } else { "downto" };
    format!("{a} {word} {b}")
}

impl Ty {
    fn form(&self) -> Form {
        match self {
            Ty::Bit => Form::Bit,
            Ty::Array(..) => panic!("an open array has no form"),
            Ty::Matrix(_, dims, e) => Form::Array(dims.clone(), Box::new(e.form())),
            Ty::Record(_, fields) => Form::Record(fields.iter().map(|f| f.1.form()).collect()),
            Ty::Ranged(_, l, e) => Form::Array(vec![l.clone()], Box::new(e.form())),
        }
    }

    fn mark(&self) -> String {
        match self {
            Ty::Bit => "bit".to_owned(),
            Ty::Array(n, _) | Ty::Matrix(n, ..) => n.clone(),
            Ty::Record(n, _) => format!("{n}{}", self.constraint()),
            Ty::Ranged(n, ..) => format!("{n}{}", self.constraint()),
        }
    }

    /// The index ranges that the declaration of the type leaves open.
    fn constraint(&self) -> String {
        match self {
            Ty::Ranged(n, l, e) => {
                let rest = if loose(n) { e.constraint() } else { String::new() };
                format!("({}){rest}", span(l, true))
            }
            Ty::Record(n, fields) if loose(n) => {
                let of = |(f, t): &(String, Ty)| {
                    let c = t.constraint();
                    (!c.is_empty()).then(|| format!("{f}{c}"))
                };
                let list: Vec<String> = fields.iter().filter_map(of).collect();
                match list.is_empty() {
                    true => String::new(),
                    false => format!("({})", list.join(", ")),
                }
            }
            _ => String::new(),
        }
    }

    /// The type with every range that its declaration leaves open changed by
    /// `f`, but the first of an array if `whole` is not set.
    fn relabelled(&self, whole: bool, f: &mut dyn FnMut(&str, &mut Vec<i64>)) -> Ty {
        match self {
            Ty::Ranged(n, l, e) => {
                let mut l = l.clone();
                if whole {
                    f(n, &mut l);
                }
                let e = if loose(n) { e.relabelled(true, f) } else { (**e).clone() };
                Ty::Ranged(n.clone(), l, Box::new(e))
            }
            Ty::Record(n, fields) if loose(n) => {
                let of = |(m, t): &(String, Ty)| (m.clone(), t.relabelled(true, f));
                Ty::Record(n.clone(), fields.iter().map(of).collect())
            }
            t => t.clone(),
        }
    }

    /// Whether a literal of the type, which gives the ranges left open, has
    /// those of it: each starts at the least index value (LRM 9.3.2, 9.3.3.3).
    fn plain(&self, whole: bool) -> bool {
        let mut ok = true;
        self.relabelled(whole, &mut |n, l| {
            ok &= n == "bit_vector" && (0..).zip(&*l).all(|(i, x)| i == *x);
        });
        ok
    }

    /// Whether a value of the type has an array of several elements whose
    /// index ranges the declaration of the type leaves open.
    fn varies(&self) -> bool {
        match self {
            Ty::Ranged(n, l, e) if loose(n) => l.len() > 1 || e.varies(),
            Ty::Record(n, fields) if loose(n) => fields.iter().any(|f| f.1.varies()),
            _ => false,
        }
    }

    /// The same type with the index range `l`, if it is an array with one.
    fn ranged(&self, l: Vec<i64>) -> Ty {
        match self {
            Ty::Array(n, e) | Ty::Ranged(n, _, e) => Ty::Ranged(n.clone(), l, e.clone()),
            t => t.clone(),
        }
    }

    /// The least index value that the generator uses for the type.
    fn least(&self) -> i64 {
        match self {
            Ty::Array(n, _) | Ty::Ranged(n, ..) if n == "bit_vector" => 0,
            _ => -3,
        }
    }
}

/// What the source associates a part of a formal with.
#[derive(Clone, Debug, PartialEq)]
enum Actual {
    Open,
    /// The value of each scalar.
    Value(Vec<bool>),
    /// Scalars of an object from a place on, through a conversion.
    Signal(Option<String>, String, usize, usize),
    /// Any other expression, by the name of its operator.
    Operator(String),
}

/// An association by the scalars of the formal, from a place on.
#[derive(Clone, Debug, PartialEq)]
struct Link {
    formal: usize,
    first: usize,
    count: usize,
    conversion: Option<String>,
    actual: Actual,
}

/// A part of a formal: its name, type and first scalar.
#[derive(Clone)]
struct Piece {
    name: String,
    ty: Ty,
    first: usize,
    /// Whether it is a slice, which `others` can always be associated with.
    slice: bool,
    from: From,
}

/// Which index ranges a part has from its actual alone (LRM 5.3.2.2 e 3).
#[derive(Clone, Copy, PartialEq, Debug)]
enum From {
    Nothing,
    /// Those of its elements, as a slice.
    Elements,
    All,
}

impl From {
    /// That of an element of a part of the type `n`, if it is of `ty`.
    fn element(self, n: &str, ty: &Ty) -> From {
        match self {
            From::Elements | From::All if loose(n) && !ty.constraint().is_empty() => From::All,
            _ => From::Nothing,
        }
    }
}

struct Source {
    r: Rng,
    types: String,
    list: Vec<Ty>,
    functions: String,
    bodies: String,
    signals: String,
    n: usize,
}

impl Source {
    fn fresh(&mut self, of: &str) -> String {
        self.n += 1;
        format!("{of}{}", self.n)
    }

    /// A type for an object, with every index range.
    fn whole(&mut self) -> Ty {
        let t = self.list[self.r.below(self.list.len())].clone();
        self.closed(&t, 5)
    }

    fn closed(&mut self, t: &Ty, most: usize) -> Ty {
        let len = 1 + self.r.below(most);
        match t {
            Ty::Array(n, e) | Ty::Ranged(n, _, e) => {
                let l = labels(&mut self.r, len, t.least());
                let e = if loose(n) { self.closed(e, 3) } else { (**e).clone() };
                Ty::Ranged(n.clone(), l, Box::new(e))
            }
            Ty::Record(n, fields) if loose(n) => {
                let fields = fields.iter().map(|(f, t)| (f.clone(), self.closed(t, 3)));
                Ty::Record(n.clone(), fields.collect())
            }
            t => t.clone(),
        }
    }

    /// Declare the types. Each array type has a twin of the same elements, as
    /// type conversions need (LRM 9.3.6).
    fn declare(&mut self) {
        let bits = Ty::Array("bit_vector".to_owned(), Box::new(Ty::Bit));
        self.list = vec![Ty::Bit, bits];
        for _ in 0..2 + self.r.below(4) {
            let n = self.fresh("t");
            let of = self.list[self.r.below(self.list.len())].clone();
            let open = matches!(&of, Ty::Array(..)) || matches!(&of, Ty::Record(n, _) if loose(n));
            let bare = of.clone();
            let of = self.closed(&of, 3);
            let t = match self.r.below(6) {
                3 | 4 if open => {
                    let n = format!("loose_{n}");
                    let e = bare.mark();
                    let _ = writeln!(self.types, "  type {n} is array (integer range <>) of {e};");
                    Ty::Array(n, Box::new(bare))
                }
                3..=5 if open => {
                    let n = format!("loose_{n}");
                    let e = bare.mark();
                    let _ = writeln!(self.types, "  type {n} is record f0 : bit; f1 : {e}; end record;");
                    Ty::Record(n, vec![("f0".to_owned(), Ty::Bit), ("f1".to_owned(), bare)])
                }
                0 => {
                    let mut dims = Vec::new();
                    for _ in 0..2 {
                        let len = 1 + self.r.below(2);
                        dims.push(labels(&mut self.r, len, -2));
                    }
                    let ranges: Vec<String> = dims.iter().map(|d| span(d, true)).collect();
                    let (list, e) = (ranges.join(", "), of.mark());
                    let _ = writeln!(self.types, "  type {n} is array ({list}) of {e};");
                    Ty::Matrix(n, dims, Box::new(of))
                }
                1 | 2 => {
                    let mut fields = Vec::new();
                    let _ = write!(self.types, "  type {n} is record");
                    for i in 0..1 + self.r.below(3) {
                        let t = self.whole();
                        let _ = write!(self.types, " f{i} : {};", t.mark());
                        fields.push((format!("f{i}"), t));
                    }
                    let _ = writeln!(self.types, " end record;");
                    Ty::Record(n, fields)
                }
                _ => {
                    let e = of.mark();
                    for n in [&n, &format!("{n}_twin")] {
                        let _ = writeln!(self.types, "  type {n} is array (integer range <>) of {e};");
                    }
                    Ty::Array(n, Box::new(of))
                }
            };
            if self.count(&t) <= 60 {
                self.list.push(t);
            }
        }
    }

    fn count(&self, t: &Ty) -> usize {
        match t {
            Ty::Array(_, e) => 5 * self.count(e),
            Ty::Record(_, fields) => fields.iter().map(|f| self.count(&f.1)).sum(),
            t => t.form().count(),
        }
    }

    /// Cut what `name` names into parts.
    fn cut(&mut self, p: Piece, top: bool, out: &mut Vec<Piece>) {
        let Piece { name, ty, first, from, .. } = p.clone();
        if !top && self.r.below(3) == 0 {
            out.push(p);
            return;
        }
        match ty {
            Ty::Bit | Ty::Array(..) => out.push(p),
            Ty::Record(n, fields) => {
                let mut first = first;
                for (f, ty) in fields {
                    let count = ty.form().count();
                    let name = format!("{name}.{f}");
                    let from = from.element(&n, &ty);
                    self.cut(Piece { name, ty, first, slice: false, from }, false, out);
                    first += count;
                }
            }
            Ty::Matrix(_, dims, e) => {
                let count = e.form().count();
                for (i, a) in dims[0].iter().enumerate() {
                    for (j, b) in dims[1].iter().enumerate() {
                        let piece = Piece {
                            name: format!("{name}({a}, {b})"),
                            ty: (*e).clone(),
                            first: first + (i * dims[1].len() + j) * count,
                            slice: false,
                            from: From::Nothing,
                        };
                        self.cut(piece, false, out);
                    }
                }
            }
            Ty::Ranged(ref n, ref l, ref e) => {
                let count = e.form().count();
                let mut i = 0;
                while i < l.len() {
                    let first = first + i * count;
                    let len = 1 + self.r.below(l.len() - i);
                    // The first of all is no slice of the whole.
                    if self.r.below(2) == 0 && len < l.len() {
                        let part = l[i..i + len].to_vec();
                        // The direction is that of the prefix (LRM 8.5).
                        let up = l.len() == 1 || l[0] < l[1];
                        let piece = Piece {
                            name: format!("{name}({})", span(&part, up)),
                            ty: Ty::Ranged(n.clone(), part.clone(), e.clone()),
                            first,
                            slice: true,
                            from: if from == From::Nothing { from } else { From::Elements },
                        };
                        // A slice of one value would forget its direction.
                        if part.len() == 1 {
                            out.push(piece);
                        } else {
                            self.cut(piece, false, out);
                        }
                        i += len;
                        continue;
                    }
                    let name = format!("{name}({})", l[i]);
                    let from = from.element(n, e);
                    let piece = Piece { name, ty: (**e).clone(), first, slice: false, from };
                    self.cut(piece, false, out);
                    i += 1;
                }
            }
        }
    }

    /// Declare a signal with a part of the type `ty`: its name, and the object
    /// with the first scalar of the part. It has other index values where
    /// `from` does not say that the formal takes those of it.
    fn signal(&mut self, ty: &Ty, from: From) -> (String, String, usize) {
        let n = self.fresh("s");
        match (self.r.below(4), ty) {
            (0, Ty::Ranged(_, l, e)) if from != From::All => {
                let (before, after) = (self.r.below(3), self.r.below(3));
                let own = labels(&mut self.r, l.len() + before + after, ty.least());
                let up = own.len() == 1 || own[0] < own[1];
                let part = span(&own[before..before + l.len()], up);
                let mark = ty.ranged(own).mark();
                let _ = writeln!(self.signals, "  signal {n} : {mark};");
                (format!("{n}({part})"), n, before * e.form().count())
            }
            (1, _) => {
                let w = self.fresh("w");
                let _ = writeln!(self.types, "  type {w} is record x : bit; y : {}; end record;", ty.mark());
                let _ = writeln!(self.signals, "  signal {n} : {w};");
                (format!("{n}.y"), n, 1)
            }
            _ => {
                let ty = match ty {
                    Ty::Ranged(_, l, _) if from != From::All => {
                        let l = labels(&mut self.r, l.len(), ty.least());
                        ty.ranged(l)
                    }
                    t => t.clone(),
                };
                let _ = writeln!(self.signals, "  signal {n} : {};", ty.mark());
                (n.clone(), n, 0)
            }
        }
    }

    /// An expression of the type `ty` with the value of each scalar.
    fn literal(&mut self, ty: &Ty, values: &mut Vec<bool>) -> String {
        let element = |s: &mut Self, l: &[i64], e: &Ty, values: &mut Vec<bool>| {
            let list: Vec<String> = l.iter().map(|_| s.literal(e, values)).collect();
            match list.as_slice() {
                [one] => format!("({} => {one})", l[0]),
                _ => format!("({})", list.join(", ")),
            }
        };
        match ty {
            Ty::Bit => {
                values.push(self.r.below(2) == 0);
                format!("'{}'", u8::from(*values.last().unwrap()))
            }
            Ty::Array(..) => panic!("a literal of an open array"),
            Ty::Ranged(_, l, e) => match **e {
                Ty::Bit => {
                    let bits: String = l
                        .iter()
                        .map(|_| {
                            values.push(self.r.below(2) == 0);
                            if values[values.len() - 1] { '1' } else { '0' }
                        })
                        .collect();
                    format!("\"{bits}\"")
                }
                _ => element(self, l, e, values),
            },
            Ty::Matrix(_, dims, e) => {
                let rows: Vec<String> = (dims[0].iter())
                    .map(|i| format!("{i} => {}", element(self, &dims[1], e, values)))
                    .collect();
                format!("({})", rows.join(", "))
            }
            Ty::Record(_, fields) => {
                let list: Vec<String> = (fields.iter())
                    .map(|(n, t)| format!("{n} => {}", self.literal(t, values)))
                    .collect();
                format!("({})", list.join(", "))
            }
        }
    }

    /// An aggregate of the type `ty`, in which what gives index ranges stands
    /// at each element for itself. With `fault` one element of an array has
    /// others than those beside it, at any level and place: another direction,
    /// another length or other index values.
    fn uneven(&mut self, ty: &Ty, fault: bool) -> String {
        match ty {
            Ty::Ranged(n, l, e) if loose(n) => {
                let deeper = fault && e.varies() && (l.len() == 1 || self.r.below(2) == 0);
                let first = usize::from(!deeper);
                let at = if fault { first + self.r.below(l.len() - first) } else { 0 };
                let list: Vec<String> = (l.iter().enumerate())
                    .map(|(i, x)| {
                        let text = match fault && i == at {
                            true if deeper => self.uneven(e, true),
                            true => {
                                let way = self.r.below(3);
                                let e = e.relabelled(true, &mut |n, l| other_range(way, n, l));
                                self.uneven(&e, false)
                            }
                            false => self.uneven(e, false),
                        };
                        format!("{x} => {text}")
                    })
                    .collect();
                format!("({})", list.join(", "))
            }
            Ty::Record(n, fields) if loose(n) => {
                let list: Vec<String> = (fields.iter())
                    .map(|(f, t)| format!("{f} => {}", self.uneven(t, fault && t.varies())))
                    .collect();
                format!("({})", list.join(", "))
            }
            Ty::Bit => "'0'".to_owned(),
            ty => {
                let text = self.literal(ty, &mut Vec::new());
                let x = self.fresh("x");
                let _ = writeln!(self.types, "  subtype {x} is {};", ty.mark());
                format!("{x}'({text})")
            }
        }
    }

    /// A conversion from `from` to a type like `to`: its name, the text before
    /// the argument, and the type that it has.
    fn conversion(&mut self, from: &Ty, given: From, r: usize) -> (String, Ty) {
        if let Ty::Ranged(n, l, e) = from
            && n != "bit_vector"
            && !loose(n)
            && given == From::Nothing
            && r == 0
        {
            let to = twin(n);
            return (to.clone(), Ty::Ranged(to, l.clone(), e.clone()));
        }
        let to = self.whole();
        let a = from.mark();
        // A parameter without index ranges takes those of the argument.
        let a = match from {
            Ty::Ranged(n, ..) if given == From::Nothing && self.r.below(2) == 0 => n.clone(),
            _ => a,
        };
        (self.function(&a, &to.mark()), to)
    }

    /// Declare a function with a parameter and a result of these subtypes.
    fn function(&mut self, a: &str, b: &str) -> String {
        let f = self.fresh("c");
        // The result has a type mark (LRM 4.2.1).
        let _ = writeln!(self.types, "  subtype {f}_r is {b};");
        let b = format!("{f}_r");
        let _ = writeln!(self.functions, "  function {f} (v : {a}) return {b};");
        let _ = writeln!(self.bodies, "  function {f} (v : {a}) return {b} is");
        let _ = writeln!(self.bodies, "    variable r : {b};\n  begin\n    return r;\n  end function;");
        f
    }

    /// Associate the part `p` of a port of the mode `mode`: the formal part,
    /// the text of the actual, and what they are.
    fn associate(&mut self, formal: usize, p: &Piece, mode: Mode) -> (String, String, Link) {
        let (first, count) = (p.first, p.ty.form().count());
        let mut link = Link { formal, first, count, conversion: None, actual: Actual::Open };
        let mut name = p.name.clone();
        let choice = self.r.below(8);
        if mode == Mode::In && choice < 4 {
            let (text, actual) = self.value(p, choice);
            link.actual = actual;
            return (name, text, link);
        }
        let mut ty = p.ty.clone();
        if mode != Mode::In && self.r.below(4) == 0 {
            let way = self.r.below(2);
            let (f, to) = self.conversion(&p.ty, p.from, way);
            name = format!("{f}({name})");
            link.conversion = Some(f);
            ty = to;
        }
        let mut back = None;
        if mode != Mode::Out && (self.r.below(4) == 0 || (mode == Mode::Inout && link.conversion.is_some())) {
            let from = match (&link.conversion, mode) {
                (Some(_), _) => ty.clone(),
                _ => {
                    let same = self.whole();
                    if mode == Mode::Inout { p.ty.clone() } else { same }
                }
            };
            back = Some(match &p.ty {
                Ty::Ranged(n, l, e)
                    if mode == Mode::In
                        && n != "bit_vector"
                        && !loose(n)
                        && p.from == From::Nothing
                        && self.r.below(2) == 0 =>
                {
                    ty = Ty::Ranged(twin(n), l.clone(), e.clone());
                    n.clone()
                }
                _ => {
                    ty = from;
                    let a = ty.mark();
                    self.function(&a, &p.ty.mark())
                }
            });
        }
        // Of a conversion the port has the ranges of its parameter or result,
        // and with one in the actual part alone also those of the object.
        let given = match (&link.conversion, &back, mode) {
            (None, Some(_), Mode::Inout) | (None, None, _) => p.from,
            _ => From::Nothing,
        };
        let (mut text, object, first) = self.signal(&ty, given);
        if let Some(f) = &back {
            text = format!("{f}({text})");
        }
        link.actual = Actual::Signal(back, object, first, ty.form().count());
        (name, text, link)
    }

    /// An actual of a port of mode `in` or a generic that is no name.
    fn value(&mut self, p: &Piece, choice: usize) -> (String, Actual) {
        match (&p.ty, choice) {
            (Ty::Bit, 0) => {
                let (a, b) = (self.signal(&Ty::Bit, From::Nothing).0, self.signal(&Ty::Bit, From::Nothing).0);
                let word = ["", "inertial "][self.r.below(2)];
                (format!("{word}{a} and {b}"), Actual::Operator("and".to_owned()))
            }
            // The index range of `others` is that of the slice, or of the
            // element (LRM 9.3.3.3 a).
            (Ty::Ranged(_, l, e), 1) if **e == Ty::Bit && p.from != From::All => {
                let v = self.r.below(2) == 0;
                let text = format!("(others => '{}')", u8::from(v));
                (text, Actual::Value(vec![v; l.len()]))
            }
            (ty, _) => {
                let mut values = Vec::new();
                let mut text = self.literal(ty, &mut values);
                if p.from != From::Nothing && !ty.plain(p.from == From::All) {
                    let x = self.fresh("x");
                    let _ = writeln!(self.types, "  subtype {x} is {};", ty.mark());
                    text = format!("{x}'({text})");
                }
                (text, Actual::Value(values))
            }
        }
    }
}

impl PartialEq for Ty {
    fn eq(&self, other: &Self) -> bool {
        self.mark() == other.mark()
    }
}

/// A formal of the map: as the interface list of the map declares it.
struct Formal {
    name: String,
    ty: Ty,
    /// Whether its declaration leaves the index range to the associations.
    open: bool,
    generic: bool,
    mode: Mode,
    /// The value of its default.
    default: Option<(String, Vec<bool>)>,
    /// Whether it is associated by its parts.
    parts: bool,
}

/// What the map is of.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Entity,
    /// A component bound to an entity with other index ranges.
    Component,
    BlackBox,
    Block,
}

/// A fault put into the map of a formal (LRM 6.5.7.1).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fault {
    Gap,
    Overlap,
    WholeToo,
    Open,
    /// One element has other index ranges (LRM 5.3.2.2).
    Jagged,
    /// One element of a value has other index ranges than the rest of it.
    Uneven,
}

struct Case {
    text: String,
    kind: Kind,
    formals: Vec<Formal>,
    links: Vec<Link>,
    /// The formals whose index ranges are those of their type here.
    given: Vec<usize>,
    fault: Option<(usize, Fault)>,
}

impl Formal {
    fn declared(&self, ty: &Ty, open: bool, value: Option<&str>) -> String {
        let mode = match (self.generic, self.mode) {
            (true, _) => "",
            (_, Mode::In) => "in ",
            (_, Mode::Out) => "out ",
            _ => "inout ",
        };
        let mark = match ty {
            Ty::Ranged(n, ..) if open => n.clone(),
            Ty::Record(n, _) if open => n.clone(),
            t => t.mark(),
        };
        let value = value.map_or(String::new(), |v| format!(" := {v}"));
        format!("{} : {mode}{mark}{value}", self.name)
    }
}

/// The generic and port clause of `formals`, each with the text `of` gives.
fn header(formals: &[Formal], of: &mut dyn FnMut(&Formal) -> String) -> String {
    let mut out = String::new();
    for (generic, word) in [(true, "generic"), (false, "port")] {
        let list: Vec<String> = formals.iter().filter(|f| f.generic == generic).map(&mut *of).collect();
        if !list.is_empty() {
            let _ = writeln!(out, "    {word} ({});", list.join("; "));
        }
    }
    out
}

fn random(seed: u64) -> Case {
    let mut s = Source {
        r: Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1),
        types: String::new(),
        list: Vec::new(),
        functions: String::new(),
        bodies: String::new(),
        signals: String::new(),
        n: 0,
    };
    s.r.next();
    s.declare();
    let kind = [Kind::Entity, Kind::Component, Kind::BlackBox, Kind::Block][s.r.below(4)];
    let mut formals = Vec::new();
    for i in 0..2 + s.r.below(4) {
        let generic = s.r.below(4) == 0;
        let mode = [Mode::In, Mode::Out, Mode::Inout][s.r.below(3)];
        let mode = if generic { Mode::In } else { mode };
        let mut ty = s.whole();
        // Values with elements of open subtypes, which few of the types have.
        for _ in 0..12 {
            if mode == Mode::In && !ty.varies() {
                ty = s.whole();
            }
        }
        let mut open = false;
        let of_loose = matches!(&ty, Ty::Ranged(n, ..) if loose(n));
        if matches!(ty, Ty::Ranged(..)) && s.r.below(if of_loose { 2 } else { 3 }) == 0 {
            // Such a range ascends from the least index value (LRM 5.3.2.2).
            open = true;
            let r = &mut s.r;
            let zero = r.below(2) == 0;
            ty = ty.relabelled(true, &mut |n, l| {
                l.sort_unstable();
                if zero && n == "bit_vector" {
                    *l = (0..l.len() as i64).collect();
                }
            });
        }
        let default = (mode == Mode::In && !open && s.r.below(3) == 0).then(|| {
            let mut v = Vec::new();
            (s.literal(&ty, &mut v), v)
        });
        let parts = s.r.below(4) > 0 && ty != Ty::Bit;
        formals.push(Formal { name: format!("d{i}"), ty, open, generic, mode, default, parts });
    }
    // The associations of each formal, in the order of the source.
    let mut maps: Vec<(usize, Vec<String>)> = Vec::new();
    let mut links = Vec::new();
    let mut fault = None;
    // The formals that the source gives every index range.
    let mut given: Vec<usize> = Vec::new();
    for (i, f) in formals.iter().enumerate() {
        if f.parts || !f.open {
            given.push(i);
        }
        let from = if f.open { From::All } else { From::Nothing };
        let whole = Piece { name: f.name.clone(), ty: f.ty.clone(), first: 0, slice: false, from };
        let mut pieces = vec![whole.clone()];
        if f.parts {
            pieces.clear();
            s.cut(whole.clone(), true, &mut pieces);
            for j in (1..pieces.len()).rev() {
                let k = s.r.below(j + 1);
                pieces.swap(j, k);
            }
        } else if (f.default.is_some() || (f.mode == Mode::Out && !f.open)) && s.r.below(3) == 0 {
            let count = f.ty.form().count();
            let actual = match (&f.default, kind) {
                (Some((_, v)), _) if f.generic => Actual::Value(v.clone()),
                // The default of the component (LRM 6.5.6.3).
                (Some((_, v)), Kind::Component) => Actual::Value(v.clone()),
                _ => Actual::Open,
            };
            links.push(Link { formal: i, first: 0, count, conversion: None, actual });
            if s.r.below(2) == 0 {
                maps.push((i, vec![format!("{} => open", f.name)]));
            }
            continue;
        }
        if fault.is_none() && f.parts && !f.open && pieces.len() > 1 && s.r.below(6) == 0 {
            let kinds = [Fault::Gap, Fault::Overlap, Fault::WholeToo, Fault::Open];
            fault = Some((i, kinds[s.r.below(4)]));
        }
        let mut at = s.r.below(pieces.len());
        if fault.is_none()
            && f.parts
            && f.open
            && let Ty::Ranged(n, l, e) = &f.ty
            && loose(n)
            && l.len() > 1
            && s.r.below(4) == 0
        {
            // A part that is an element, or a slice of them, beside another.
            let count = e.form().count();
            let is = |p: &Piece| match &p.ty {
                Ty::Ranged(m, k, _) if m == n && p.slice => k.len() < l.len(),
                t => p.from == From::All && t.form().count() == count && t.mark() == e.mark() && p.first.is_multiple_of(count),
            };
            if let Some(j) = pieces.iter().position(is) {
                let whole = !pieces[j].slice;
                pieces[j].ty = pieces[j].ty.relabelled(whole, &mut |_, l| {
                    l.iter_mut().for_each(|x| *x += 1);
                });
                at = j;
                fault = Some((i, Fault::Jagged));
            }
        }
        // In a value for a part, or for the whole of a port.
        if fault.is_none()
            && f.open
            && f.mode == Mode::In
            && (f.parts || !f.generic)
            && s.r.below(2) == 0
            && let Some(j) = pieces.iter().position(|p| p.from != From::Nothing && p.ty.varies())
        {
            at = j;
            fault = Some((i, Fault::Uneven));
        }
        match fault {
            Some((of, Fault::Gap)) if of == i => {
                pieces.remove(at);
            }
            Some((of, Fault::Overlap)) if of == i => {
                let mut again = Vec::new();
                s.cut(whole.clone(), true, &mut again);
                let one = again[s.r.below(again.len())].clone();
                pieces.insert(at, one);
            }
            Some((of, Fault::WholeToo)) if of == i => pieces.insert(at, whole),
            _ => {}
        }
        let mut list = Vec::new();
        for (j, p) in pieces.iter().enumerate() {
            if matches!(fault, Some((of, Fault::Open)) if of == i) && j == at {
                list.push(format!("{} => open", p.name));
                continue;
            }
            if matches!(fault, Some((of, Fault::Uneven)) if of == i) && j == at {
                let word = if !f.generic && s.r.below(4) == 0 { "inertial " } else { "" };
                list.push(format!("{} => {word}{}", p.name, s.uneven(&p.ty, true)));
                continue;
            }
            if !f.parts && f.open {
                // The index range is that of the actual.
                let (text, actual) = match f.generic {
                    true => {
                        let mut v = Vec::new();
                        let text = s.literal(&f.ty, &mut v);
                        let (n, l) = match &f.ty {
                            Ty::Ranged(n, l, _) => (n, l),
                            _ => unreachable!(),
                        };
                        (format!("{n}'({text})"), (l.len(), Actual::Value(v)))
                    }
                    // That of the parameter or result of a function between
                    // them (LRM 5.3.2.2 e 3).
                    false if s.r.below(2) == 0 => {
                        let (a, b) = (s.whole(), f.ty.mark());
                        let into = s.function(&b, &a.mark());
                        let back = s.function(&a.mark(), &b);
                        let (text, object, first) = s.signal(&a, From::Nothing);
                        let (name, conversion) = match f.mode {
                            Mode::In => (p.name.clone(), None),
                            _ => (format!("{into}({})", p.name), Some(into)),
                        };
                        let (text, back) = match f.mode {
                            Mode::Out => (text, None),
                            _ => (format!("{back}({text})"), Some(back)),
                        };
                        let actual = Actual::Signal(back, object, first, a.form().count());
                        let count = f.ty.form().count();
                        links.push(Link { formal: i, first: 0, count, conversion, actual });
                        list.push(format!("{name} => {text}"));
                        given.push(i);
                        continue;
                    }
                    false => {
                        let (text, object, first) = s.signal(&f.ty, From::Nothing);
                        let count = f.ty.form().count();
                        (text, (0, Actual::Signal(None, object, first, count)))
                    }
                };
                let count = f.ty.form().count();
                links.push(Link { formal: i, first: 0, count, conversion: None, actual: actual.1 });
                list.push(format!("{} => {text}", p.name));
                continue;
            }
            if f.generic {
                let choice = 1 + s.r.below(3);
                let choice = if p.slice || !f.parts || p.ty != Ty::Bit { choice } else { 2 };
                let (text, actual) = s.value(p, choice);
                let count = p.ty.form().count();
                links.push(Link { formal: i, first: p.first, count, conversion: None, actual });
                list.push(format!("{} => {text}", p.name));
                continue;
            }
            let (name, text, link) = s.associate(i, p, f.mode);
            links.push(link);
            list.push(format!("{name} => {text}"));
        }
        maps.push((i, list));
    }
    for j in (1..maps.len()).rev() {
        let k = s.r.below(j + 1);
        maps.swap(j, k);
    }
    // The order of the source stays among the links of one formal.
    let map = |generic: bool| {
        let list: Vec<String> = (maps.iter())
            .filter(|(i, _)| formals[*i].generic == generic)
            .flat_map(|(_, l)| l.clone())
            .collect();
        let word = if generic { "generic" } else { "port" };
        match list.is_empty() {
            true => String::new(),
            false => format!("    {word} map (\n      {})", list.join(",\n      ")),
        }
    };
    let (generics, ports) = (map(true), map(false));
    let mut own = |f: &Formal| {
        let value = f.default.as_ref().map(|d| d.0.as_str());
        f.declared(&f.ty, f.open, value)
    };
    let clauses = header(&formals, &mut own);
    // An entity below a component has other index ranges, or takes those of
    // the component.
    let r = &mut s.r;
    let mut other = |f: &Formal| {
        let mut ty = f.ty.clone();
        let mut open = f.open;
        if !f.generic
            && let Ty::Ranged(_, l, _) = &f.ty
        {
            let l = labels(r, l.len(), ty.least());
            ty = ty.ranged(l);
            open = r.below(3) == 0;
        }
        f.declared(&ty, open, None)
    };
    let below = match kind {
        Kind::Component => header(&formals, &mut other),
        _ => clauses.clone(),
    };
    let mut text = format!(
        "package p is\n{}{}end package;\npackage body p is\n{}end package body;\n",
        s.types, s.functions, s.bodies
    );
    if matches!(kind, Kind::Entity | Kind::Component) {
        let _ = writeln!(
            text,
            "use work.p.all;\nentity leaf is\n{below}end entity;\narchitecture rtl of leaf is\nbegin\nend architecture;"
        );
    }
    let _ = writeln!(text, "use work.p.all;\nentity top is\nend entity;\narchitecture rtl of top is");
    if matches!(kind, Kind::Component | Kind::BlackBox) {
        let _ = writeln!(text, "  component leaf is\n{clauses}  end component;");
    }
    let _ = writeln!(text, "{}begin", s.signals);
    let _ = match kind {
        Kind::Block => {
            let end = |m: &String| if m.is_empty() { String::new() } else { format!("{m};\n") };
            // Each clause has its map after it (LRM 11.2).
            let at = clauses.find("    port (").unwrap_or(clauses.len());
            let (g, p) = clauses.split_at(at);
            writeln!(text, "  x : block\n{g}{}{p}{}  begin\n  end block;", end(&generics), end(&ports))
        }
        _ => {
            let of = if kind == Kind::Entity { "entity work.leaf" } else { "leaf" };
            writeln!(text, "  x : {of}\n{generics}\n{ports};")
        }
    };
    text += "end architecture;\n";
    Case { text, kind, formals, links, given, fault }
}

/// The name of the declaration that the path `text` leads to.
fn last(text: &str) -> String {
    let path = text.split('[').next().unwrap_or_default();
    path.rsplit('.').next().unwrap_or_default().to_owned()
}

fn values(r: &Range) -> Vec<i64> {
    match r.direction {
        Direction::To => (r.left..=r.right).collect(),
        Direction::Downto => (r.right..=r.left).rev().collect(),
    }
}

/// The names of the array types of the unit, and what its tables say.
struct Reader<'a> {
    unit: &'a Unit,
}

impl Reader<'_> {
    fn form(&self, t: TypeId) -> Form {
        match &self.unit.types[t.index()].kind {
            TypeKind::Array { indexes, element } => {
                let dims = indexes.iter().map(|i| match &i.range {
                    IndexRange::Static(r) => values(r),
                    r => panic!("an index range that is not known: {r:?}"),
                });
                Form::Array(dims.collect(), Box::new(self.form(*element)))
            }
            TypeKind::Record { fields } => {
                Form::Record(fields.iter().map(|f| self.form(f.ty)).collect())
            }
            _ => Form::Bit,
        }
    }

    fn known(&self, t: &Known<TypeId>) -> Form {
        self.form(*t.known().expect("a known type"))
    }

    fn type_name(&self, t: TypeId) -> String {
        match self.unit.types[t.index()].base {
            BaseType::Declared(d) => last(&self.unit.expanded_name(d)),
            b => format!("{b:?}"),
        }
    }

    fn callee(&self, c: &Callee) -> String {
        match c {
            Callee::Subprogram(s) => {
                last(&self.unit.expanded_name(self.unit.subprograms[s.index()].declaration))
            }
            c => format!("{c:?}"),
        }
    }

    /// The scalars of a name: the object, the first of them and their form.
    fn name(&self, x: ExprId) -> (String, usize, Form) {
        let integer = |x: &ExprId| match self.unit.exprs[x.index()].kind {
            ExprKind::Value(Value::Integer(i)) => i,
            ref k => panic!("an index that is not known: {k:?}"),
        };
        match &self.unit.exprs[x.index()].kind {
            ExprKind::Object(o) => {
                let o = &self.unit.objects[o.index()];
                (o.name.to_string(), 0, self.known(&o.ty))
            }
            ExprKind::Index { prefix, indexes } => {
                let (n, first, form) = self.name(*prefix);
                let at = Selector::Index(indexes.iter().map(integer).collect());
                let (skip, form) = step(form, &at);
                (n, first + skip, form)
            }
            ExprKind::Slice { prefix, range: Bounds::Static(r) } => {
                let (n, first, form) = self.name(*prefix);
                let (skip, form) = step(form, &Selector::Slice(*r));
                (n, first + skip, form)
            }
            ExprKind::Field { prefix, field } => {
                let (n, first, form) = self.name(*prefix);
                let (skip, form) = step(form, &Selector::Field(*field));
                (n, first + skip, form)
            }
            k => panic!("no name: {k:?}"),
        }
    }

    fn actual(&self, x: ExprId) -> Actual {
        let named = |x: ExprId, by: Option<String>| {
            let (n, first, form) = self.name(x);
            Actual::Signal(by, n, first, form.count())
        };
        let e = &self.unit.exprs[x.index()];
        match &e.kind {
            ExprKind::Value(v) => {
                let mut out = Vec::new();
                bits(v, &mut out);
                Actual::Value(out)
            }
            ExprKind::Convert(x) => {
                named(*x, e.ty.known().map(|t| self.type_name(*t)))
            }
            ExprKind::Call(c) if matches!(c.callee, Callee::Subprogram(_)) => {
                named(c.arguments[0].expect("an argument"), Some(self.callee(&c.callee)))
            }
            ExprKind::Call(_) => Actual::Operator("and".to_owned()),
            _ => named(x, None),
        }
    }

    /// The association of `c`, with a port of the form `form` that the type
    /// `ty` has. `outer` is the form of the port of the component.
    fn link(&self, c: &Connection, form: &Form, outer: &Form, base: &str) -> Link {
        let (mut first, mut form, mut outer) = (0, form.clone(), outer.clone());
        for s in &c.part {
            // The part of the component at the same place.
            let from = step(form.clone(), s);
            outer = same_step(&form, outer, s);
            first += from.0;
            form = from.1;
        }
        let mut names: Vec<String> = Vec::new();
        for (i, v) in c.conversions.iter().enumerate() {
            match v {
                // To the index ranges of the component, before the function.
                Conversion::Type(t) if i + 1 < c.conversions.len() => {
                    assert_eq!(self.form(*t), outer, "{base}");
                }
                Conversion::Type(t) => names.push(self.type_name(*t)),
                Conversion::Function(f) => names.push(self.callee(f)),
            }
        }
        assert!(names.len() < 2, "{names:?}");
        Link {
            formal: c.port as usize,
            first,
            count: form.count(),
            conversion: names.pop(),
            actual: c.actual.map_or(Actual::Open, |x| self.actual(x)),
        }
    }
}

/// How many scalars of `form` stand before the part `s`, and that part.
fn step(form: Form, s: &Selector) -> (usize, Form) {
    let at = |l: &[i64], v: i64| l.iter().position(|x| *x == v).expect("an index in range");
    match (form, s) {
        (Form::Array(dims, e), Selector::Index(v)) => {
            assert_eq!(dims.len(), v.len());
            let place = dims.iter().zip(v).fold(0, |n, (d, v)| n * d.len() + at(d, *v));
            (place * e.count(), *e)
        }
        (Form::Array(dims, e), Selector::Slice(r)) => {
            let part = values(r);
            let first = at(&dims[0], part[0]);
            assert_eq!(dims[0][first..first + part.len()], part, "the direction of the prefix");
            (first * e.count(), Form::Array(vec![part], e))
        }
        (Form::Record(mut fields), Selector::Field(i)) => {
            let i = *i as usize;
            (fields[..i].iter().map(Form::count).sum(), fields.swap_remove(i))
        }
        (form, s) => panic!("{s:?} of {form:?}"),
    }
}

/// The part of `outer` at the place that `s` has in `form`.
fn same_step(form: &Form, outer: Form, s: &Selector) -> Form {
    match (form, outer, s) {
        (Form::Array(dims, _), Form::Array(other, e), Selector::Slice(r)) => {
            let part = values(r);
            let first = dims[0].iter().position(|x| *x == part[0]).unwrap();
            Form::Array(vec![other[0][first..first + part.len()].to_vec()], e)
        }
        (_, Form::Array(_, e), _) => *e,
        (_, Form::Record(mut fields), Selector::Field(i)) => fields.swap_remove(*i as usize),
        (_, f, _) => f,
    }
}

fn bits(v: &Value, out: &mut Vec<bool>) {
    match v {
        Value::Integer(i) => out.push(*i == 1),
        Value::Array(a) => match &a.elements {
            Elements::Positions(l) => out.extend(l.iter().map(|x| *x == 1)),
            Elements::Integers(l) => out.extend(l.iter().map(|x| *x == 1)),
            Elements::Values(l) => l.iter().for_each(|v| bits(v, out)),
            Elements::Reals(_) => panic!("a real"),
        },
        Value::Record(l) => l.iter().for_each(|v| bits(v, out)),
        v => panic!("{v:?}"),
    }
}

/// What is wrong with the design of a legal source.
fn check(case: &Case, report: &DesignReport) {
    let errors: Vec<_> = report.diagnostics.iter().map(|(_, d)| (d.code, &d.message)).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let design = &report.design;
    let top = &design.units[design.top.expect("a top").index()];
    let unit = &*top.unit;
    let here = Reader { unit };
    let object = |u: &Unit, o: ObjectId| {
        let o = &u.objects[o.index()];
        let value = match &o.init {
            Some(Init::Value(Known::Known(v))) => Some(v.clone()),
            _ => None,
        };
        (Reader { unit: u }.known(&o.ty), value)
    };
    let constants = |u: &Unit, list: &[downto::design::Generic]| -> Vec<(Form, Option<Value>)> {
        let of = |g: &downto::design::Generic| match &g.kind {
            GenericKind::Constant(o) => object(u, *o),
            k => panic!("{k:?}"),
        };
        list.iter().map(of).collect()
    };
    let forms = |u: &Unit, l: &[downto::design::Port]| -> Vec<Form> {
        l.iter().map(|p| object(u, p.object).0).collect()
    };
    let (connections, ports, generics) = match case.kind {
        Kind::Block => {
            let RegionKind::Block { generics, ports, connections, .. } = &unit.regions[1].kind else {
                panic!("no block");
            };
            (connections, forms(unit, ports), constants(unit, generics))
        }
        _ => {
            let x = &unit.instances[0];
            match &x.binding {
                Binding::Unit { unit: child, .. } => {
                    let below = &design.units[top.children[child.index()].index()].unit;
                    (&x.connections, forms(below, &below.ports), constants(below, &below.generics))
                }
                Binding::BlackBox { generics, ports, .. } => {
                    use downto::design::BlackBoxGenericKind as K;
                    let of = |g: &downto::design::BlackBoxGeneric| match &g.kind {
                        K::Constant { ty, value } => (here.known(ty), value.known().cloned()),
                        k => panic!("{k:?}"),
                    };
                    let forms = ports.iter().map(|p| here.known(&p.ty)).collect();
                    (&x.connections, forms, generics.iter().map(of).collect())
                }
                b => panic!("{b:?}"),
            }
        }
    };
    let of = |generic: bool| (0..).zip(&case.formals).filter(move |(_, f)| f.generic == generic);
    for ((i, f), (form, value)) in of(true).zip(&generics) {
        let mut want = vec![None; f.ty.form().count()];
        for l in case.links.iter().filter(|l| l.formal == i) {
            let Actual::Value(v) = &l.actual else {
                panic!("{l:?}");
            };
            (0..).zip(v).for_each(|(j, v): (usize, _)| want[l.first + j] = Some(*v));
        }
        let mut got = Vec::new();
        bits(value.as_ref().unwrap_or_else(|| panic!("generic {} has no value", f.name)), &mut got);
        assert_eq!(got.into_iter().map(Some).collect::<Vec<_>>(), want, "generic {}", f.name);
        if case.given.contains(&i) {
            assert_eq!(*form, f.ty.form(), "the subtype of generic {}", f.name);
        }
    }
    let mut want = Vec::new();
    for (at, (i, f)) in of(false).enumerate() {
        want.extend(case.links.iter().filter(|l| l.formal == i).map(|l| Link { formal: at, ..l.clone() }));
        if case.kind != Kind::Component && case.given.contains(&i) {
            assert_eq!(ports[at], f.ty.form(), "the subtype of port {}", f.name);
        }
    }
    let outer: Vec<&Formal> = of(false).map(|(_, f)| f).collect();
    let got: Vec<Link> = (connections.iter())
        .map(|c| {
            let f = outer[c.port as usize];
            here.link(c, &ports[c.port as usize], &f.ty.form(), &f.name)
        })
        .collect();
    assert_eq!(got, want);
}

/// A fault is reported, and what it is in has no associations.
fn check_fault(case: &Case, i: usize, report: &DesignReport) {
    let error = |d: &&downto::api::Diagnostic| d.severity == Severity::Error;
    let errors = report.diagnostics.iter().map(|(_, d)| d).filter(error).count();
    assert!(errors > 0, "no error");
    if matches!(case.fault, Some((_, Fault::Jagged | Fault::Uneven))) {
        let ranges = report.diagnostics.iter().any(|(_, d)| d.code == "DT0472");
        assert!(ranges, "no error of the index ranges");
    }
    let f = &case.formals[i];
    let at = case.formals[..i].iter().filter(|g| g.generic == f.generic).count();
    let units = report.design.units.iter().map(|u| &*u.unit);
    for u in units {
        // The whole of a port keeps its actual, and has no known type.
        if !f.parts {
            for x in &u.instances {
                if let Binding::BlackBox { ports, .. } = &x.binding {
                    assert!(ports[at].ty.known().is_none(), "{:?}", ports[at]);
                }
            }
            continue;
        }
        let instances = u.instances.iter().map(|x| &x.connections);
        let blocks = u.regions.iter().filter_map(|r| match &r.kind {
            RegionKind::Block { connections, .. } => Some(connections),
            _ => None,
        });
        for c in instances.chain(blocks).flatten() {
            if !f.generic && c.port as usize == at {
                let x = c.actual.expect("an actual");
                assert!(matches!(u.exprs[x.index()].kind, ExprKind::Unknown(_)), "{c:?}");
            }
        }
        for o in &u.objects {
            if f.generic && o.name.as_str() == f.name {
                assert!(matches!(o.init, Some(Init::Value(Known::Unknown(_)))), "{o:?}");
            }
        }
    }
}

/// Every scalar of a formal has the actual that the source gives it, and a map
/// that leaves one out or associates one twice is an error. `FUZZ_DESIGNS` sets
/// the number of sources for a larger run.
#[test]
fn random_maps_associate_every_scalar_once() {
    let sources = std::env::var("FUZZ_DESIGNS").ok();
    let sources = sources.and_then(|s| s.parse().ok()).unwrap_or(400);
    let seeds: Vec<u64> = (1..=sources).collect();
    let parts: Vec<&[u64]> = seeds.chunks(25).collect();
    let results = pool::map(
        &parts,
        |c| format!("seeds from {}", c[0]),
        Reused::new,
        |session, part| {
            let (mut wrong, mut faults, mut links) = (Vec::new(), [0, 0], 0);
            for &seed in *part {
                let case = random(seed);
                let s = session.load(&[("t.vhd", "work", &case.text)]);
                let report = s.design(&ElabRequest::new("work", "top")).expect("root");
                let found = std::panic::catch_unwind(|| match case.fault {
                    Some((i, _)) => check_fault(&case, i, &report),
                    None => check(&case, &report),
                });
                faults[0] += usize::from(case.fault.is_some());
                faults[1] += usize::from(matches!(case.fault, Some((_, Fault::Uneven))));
                links += case.links.len();
                if let Err(e) = found {
                    let e = e.downcast_ref::<String>().cloned();
                    let e = e.unwrap_or_else(|| "an assertion".to_owned());
                    wrong.push(format!("seed {seed}, {:?}, {:?}: {e}\n{}", case.kind, case.fault, case.text));
                }
            }
            (wrong, faults, links)
        },
    );
    let (mut wrong, mut faults, mut links) = (Vec::new(), [0, 0], 0);
    for (w, f, l) in results {
        wrong.extend(w);
        faults = [faults[0] + f[0], faults[1] + f[1]];
        links += l;
    }
    let [all, uneven] = faults;
    println!("{sources} sources, {all} with a fault, {uneven} in the elements of a value, {links} associations, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{} of {sources}:\n{}", wrong.len(), wrong[..wrong.len().min(3)].join("\n"));
    assert!(uneven > 0 && links > 0);
}
